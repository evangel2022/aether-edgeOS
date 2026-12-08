# AEOS-002-C/D/E — Device Manager、System Monitor、Runtime/IPC、Aether TUI

| 阶段 | 状态 |
|---|---|
| C — Device Manager + System Monitor | ✅ PASS |
| D — Runtime + IPC | ✅ PASS |
| E — Aether TUI | ✅ PASS |

---

## AEOS-002-C — Device Manager + System Monitor

### C.1 Device Manager（`aether-device`）

数据源全部为只读的 `sysfs` / `procfs`，无特权 ioctl、无内核模块：

| 分类 | 来源 | 例 |
|---|---|---|
| storage | `/sys/class/block` | `vda`, `vdb`（`virtio_blk`） |
| network | `/sys/class/net` | `eth0`（`virtio_net`）, `lo` |
| serial | `/sys/class/tty` | `ttyAMA0`, `console`（**已过滤** `vcs*`/`ttyN` 虚拟控制台） |
| input | `/sys/class/input` | 无设备时为空 |
| virtio | `/sys/bus/virtio/devices` | 展示 VirtIO 传输设备 |

**故障容错（要求：设备信息读取失败不能造成系统崩溃）**：
每个读取器返回"能读到的部分"，缺失属性为 `None` 而非错误；
`enumerate()` 永不返回 `Err`。单测 `enumerate_never_panics` 覆盖。

**实测输出（QEMU 中）**：`devices` 页显示 8 条有效设备，
storage `vda`/`vdb` 驱动 `virtio_blk`，network `eth0` 驱动 `virtio_net`。

> 修复记录：初版未过滤 `/sys/class/tty` 的 581 个虚拟控制台条目，
> 导致设备列表膨胀到 589 条。已加入 `is_reportable_tty()` 过滤并补充单测。

### C.2 System Monitor（`aether-monitor`）

**采样策略（要求：事件驱动或合理低频采样，避免高频轮询）**：

- 默认 **1 Hz**（`monitor.interval_ms = 1000`）；
- 配置层硬性上限 **5000 ms**（`validate()` 拒绝 >5000 与 ==0）；
- 单测 `default_sampling_is_low_frequency` 断言 ≥250 ms；
- `Monitor::due()` / `maybe_sample()` 是唯一的采样决策点，
  调用方无法绕过间隔门控（单测 `interval_gating_prevents_busy_polling`）；
- CPU 使用率由**相邻样本差值**计算，不额外读 `/proc/stat`；
- 历史为定长环形缓冲（默认 60），不会无限增长（单测 `history_is_bounded`）。

**CPU 百分比语义**：第一个样本为 `None`（无前值可比），
IPC 载荷 `cpu_measured=false`；第二个样本起报告真实值。

**实测（QEMU TCG）**：CPU 0.5%、内存 21/488 MiB、Load 1m、uptime、CPU 趋势 sparkline 均正常渲染。

### C.3 Storage / Network 页

| 页 | 数据 | 实测 |
|---|---|---|
| Storage | `/proc/partitions` + `/proc/mounts` + `statvfs` | `vda` 131072 KiB, ext4, `/`, 12%；`vdb` 65536 KiB 未挂载 |
| Network | `/sys/class/net/*` + `/proc/net/route` | `eth0` up, MAC `52:54:00:12:34:56`, `virtio_net`, RX 742 / TX 1293 bytes |

---

## AEOS-002-D — Runtime + IPC

### D.1 Runtime（`aether-runtime`）

| 能力 | 实现 |
|---|---|
| 进程状态查询 | `/proc/<pid>/{stat,status,cmdline}`；`comm` 含括号也正确解析（单测覆盖） |
| 应用启动/停止 | `Supervisor::start/stop`，绝对路径校验、文件存在校验 |
| 服务状态管理 | `ServiceState`: Stopped / Running / Failed / BackingOff / Disabled |
| 服务健康检查 | `tick()` 用 `try_wait` **非阻塞**回收子进程 |
| 异常检测与恢复 | 非零退出 → 指数退避重启（上限 30 s），超过 `max_restarts` 后放弃并置 Failed |
| 失败隔离 | 一个单元反复失败不影响其他单元（单测 `one_failing_unit_does_not_affect_others`） |

**实测（QEMU 中）**：`aether-heartbeat` 单元运行时被 `kill -9`，
`aetherd` 在 ~3 s 内自动重启它（集成测试 14 PASS，实测"HB_RESTARTED"）。

### D.2 IPC（`aether-ipc`）

**帧格式**：`len:u32 | kind:u8 | payload(UTF-8 key=value)`，`MAX_FRAME = 1 MiB`。

| 要求 | 实现 |
|---|---|
| 协议轻量 | 5 字节头 + 行式文本；无序列化框架 |
| 本地通信优先 | Unix domain socket `/run/aether/aetherd.sock`，目录 0770、socket 0660 |
| 避免阻塞核心服务 | 每连接独立线程；`max_clients` 上限（超限直接关闭而非排队）；读超时后断开空闲连接 |
| 请求超时与错误处理 | 客户端 `read/write` 超时；服务端 `read_timeout`；`ErrorKind` 区分 invalid/permission/timeout/… |
| 客户端身份与权限检查 | **`SO_PEERCRED` 获取 uid/gid/pid**；变更类请求（service start/stop/restart）**在服务端**校验 `uid == 0`，不满足则拒绝并记日志 |

请求/响应/事件：`Kind::{Request, Response, Error, Event, Ping, Pong}`；
`Event` 支持 `service-state` / `sample` / `shutdown`。

**关键安全设计**：授权在 `handlers.rs` 中**重复断言**一次（纵深防御），
即使未来重构误删服务端检查，也仍会拒绝。单测 `privileged_request_authorisation` 覆盖。

**性能（实测，QEMU TCG）**：IPC p95 = **0.605 ms**，中位数 0.255 ms（目标 ≤5 ms）。

---

## AEOS-002-E — Aether TUI（`aether-tui`）

技术栈：**Rust + Ratatui 0.29 + Crossterm 0.28**，无图形桌面依赖。

### E.1 八个页面（全部实现，实测均可打开）

| # | 页面 | 内容 | 实测数据 |
|---|---|---|---|
| 1 | Dashboard | CPU/内存仪表、负载、uptime、服务汇总、CPU 趋势 sparkline | CPU 0.5%，内存 21/488 MiB，Load 0.00，uptime 25s，1 running / 0 failed |
| 2 | Devices | 设备清单（分类/bus/名称/驱动） | storage vda/vdb ∈ virtio_blk |
| 3 | Processes | PID/状态/RSS/UID/命令 | 实时进程列表 |
| 4 | Services | 服务状态 + 启停/重启操作 | `aether-heartbeat` running |
| 5 | Network | 接口/状态/MAC/驱动/RX-TX | eth0 up virtio_net |
| 6 | Storage | 块设备/文件系统/挂载/使用率 | vda ext4 / 12% |
| 7 | System Settings | 生效配置 + 日志尾部 | aether.conf 全部生效值 |
| 8 | Robotics | **明确的占位**：声明无硬件、列出计划接口 | "No robotics hardware… not implemented" |

**Robotics 诚实性**：该页不查询任何数据源（单测 `robotics_page_has_no_fake_data_source`），
文案明确"未实现"，不虚构设备能力。

### E.2 交互（要求逐项）

| 要求 | 实现 |
|---|---|
| 键盘优先 | 全部操作可键盘完成 |
| 方向键 / Tab / Enter / Esc | ←→/Tab 切页；↑↓ 选择；Enter 重启选中服务；Esc 退出 |
| 快捷键 | `1`-`8` 直接跳页；`s` 启动、`x` 停止、`r` 刷新、`q` 退出 |
| 页面切换迅速 | **P95 = 3.668 ms**（目标 ≤50 ms） |
| 实时数据更新 | 按数据集分档刷新：Snapshot 1 s、Services 1.5 s、Processes 2 s、Devices 5 s（静态数据不刷新） |
| 差异渲染 | Ratatui 双缓冲**天然只写变化单元格**；代码层再加"仅在状态变化时重绘"（`dirty` 标志） |
| 无图形桌面依赖 | 纯终端（Crossterm） |
| TUI 退出/崩溃不影响核心服务 | TUI 是守护进程的客户端；实测退出后 `aetherd` 仍存活（集成测试 13） |
| 权限由系统服务执行 | TUI 只能发请求；授权判定在 `aetherd`（`SO_PEERCRED`），UI 隐藏不构成授权 |

### E.3 架构（性能前提）

```
键盘线程 ──(KeyEvent)──┐
                       ▼
              App::on_key ──> Action
                       │
worker 线程 ◄──────────┘      IPC 不在 UI 线程执行
（Unix socket）               → 守护进程卡住只会导致数据陈旧，界面不冻结
```

事件循环**阻塞等待**下一个事件（键/回复/刷新 tick），空闲时不轮询；
`dirty` 标志确保只有状态变化才重绘。

**实测性能（QEMU TCG）**：空闲 CPU **0.00%**，RSS **2.31 MiB**，
按键到重绘 p95 **3.56 ms**，首帧 **20.56 ms**。

### E.4 自动化可验证性

TUI 提供两个非交互模式，供 CI 与本次验收使用：

- `--dump-pages`：连守护进程取全部数据，逐页渲染到 stdout（无需 TTY）；
- `--bench N`：在 guest 内测量页面切换/按键/IPC 延迟与自身 CPU/内存，输出 `BENCH key=value`。

---

## 阶段 C/D/E 验收状态

| 编号 | 任务书验收项 | 结果 | 证据 |
|---|---|---|---|
| 10 | TUI 所有核心页面可以打开 | ✅ | 8/8 页渲染成功 |
| 11 | TUI 可以查看系统状态 | ✅ | Dashboard/Devices/Network 显示真实数据 |
| 12 | TUI 可执行授权范围内服务管理 | ✅ | Services 页可操作；授权在守护进程侧校验 |
| 9 | IPC 请求响应正常 | ✅ | p95 0.605 ms |
| 7 | Device Manager 正常 | ✅ | 8 条有效设备 |
| 8 | Monitor 准确且更新 | ✅ | 首样本无伪造值，之后 1 Hz 更新 |

---

*生成时间：2026-12-02 19:55 (Asia/Shanghai)*
