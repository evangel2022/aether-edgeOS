# AEOS-002-B — Rust Workspace + Aether Core

| 项目 | 值 |
|---|---|
| 阶段 | AEOS-002-B |
| 状态 | ✅ PASS |
| 工具链 | rustc / cargo **1.100.1**，target `aarch64-unknown-linux-gnu` |
| 链接器 | Buildroot 工具链 `aarch64-buildroot-linux-gnu-gcc` 14.3.0 |
| 单元测试 | **95 项，全部通过** |
| 产物 | `aetherd` 484,032 B / `aether-tui` 676,640 B（均动态链接 glibc） |

---

## 1. Workspace 结构（FACT）

```
aether-core/
├── Cargo.toml            workspace 定义 + release profile
├── Cargo.lock            锁定依赖版本（可复现）
├── .cargo/config.toml    vendored-sources（离线构建）
├── vendor/               73 个 crates（完整、未裁剪）
└── crates/
    ├── aether-common/    错误模型、ID、时间、协议常量   （无外部依赖）
    ├── aether-config/    配置解析、校验、默认值
    ├── aether-logging/   结构化日志（级别/字段/环形缓冲）
    ├── aether-ipc/       帧协议 + Unix socket 客户端/服务端
    ├── aether-device/    sysfs/procfs 设备枚举
    ├── aether-monitor/   低频系统采样
    ├── aether-runtime/   进程查询 + 服务监督器
    └── aether-tui/       Ratatui/Crossterm 界面 + 主程序
        └── aetherd/      守护进程（bin，非 lib crate）
```

职责划分原则：**依赖单向**。`aether-common` 不依赖任何 Aether crate；
`aether-tui` 只通过 `aether-ipc` 与 `aetherd` 通信，**不直接读取 /proc 或 /sys**
（权限检查与数据采集集中在守护进程侧，界面隐藏操作不等于授权）。

## 2. 各项要求落实

| 要求 | 实现 | 验证 |
|---|---|---|
| 1. 统一错误处理 | `aether_common::AetherError` + `ErrorKind`（10 类，稳定可匹配）+ `Result<T>` 别名；`From<io::Error>` 自动分类 | `error.rs` 5 项单测 |
| 2. 配置读取/校验/默认值 | 手写 `key = value` 解析器；**每个值都有默认值**，缺文件/缺键均可启动；`validate()` 给出可操作错误；未知键仅告警（前向兼容） | `aether-config` 8 项单测 |
| 3. 结构化日志 | 级别 + `key=value` 字段 + 时间戳；多 sink（stderr/文件/环形缓冲）；过滤时零格式化开销；写失败**绝不 panic** | `aether-logging` 5 项单测 |
| 4. ARM64 交叉编译 | rustc target + Buildroot linker；在 `aether-core.mk` 中以 `$(TARGET_CC)` 链接 | 见 §4 |
| 5. 避免重量级依赖 | **移除了 serde/serde_json/toml**（实际未使用）；唯一运行时依赖是 `libc` | §3 |
| 6. 核心服务与 UI 分离 | `aetherd` 提供 IPC；`aether-tui` 仅为客户端 | 集成测试 9/13 |
| 7. 服务异常不导致系统失能 | 守护进程启动失败不影响 shell/网络；监督器单元互不影响；TUI 崩溃后回到 shell | 测试 13、14 |
| 8. 模块接口与版本兼容 | `PROTOCOL_MAJOR`/`PROTOCOL_MINOR`；`protocol_compatible()`；版本不匹配返回明确错误 | `aether-common` |

## 3. 依赖策略（重要决策，FACT）

`cargo tree` 显示运行期依赖只有：

```
aetherd       -> libc, aether-* (内部)
aether-tui    -> ratatui 0.29, crossterm 0.28, libc, aether-* (内部)
```

**决策 1：移除 serde/serde_json/toml。**
初版在 `[workspace.dependencies]` 中声明了这三个 crate，但代码中并未使用
（配置用手写解析器，IPC 用手写行式编码）。它们会引入 `syn`/`quote`/`proc-macro2`
等编译期依赖并增大构建时间与二进制体积。已删除，并在 `Cargo.toml` 中注明理由。

**决策 2：IPC 使用行式 `key=value` 编码而非 JSON/protobuf。**
理由：载荷小且扁平；解析零分配开销；串口转录可直接人工排查。

**决策 3：不使用 async runtime（tokio/async-std）。**
守护进程是少量线程 + 明确的锁所有权；TUI 是单线程渲染 + worker 线程。
避免 runtime 带来的体积、启动延迟与不可预测调度。

## 4. 交叉编译与体积（FACT）

```
$ cargo build --release --offline --target aarch64-unknown-linux-gnu \
      --bin aetherd --bin aether-tui
   Finished `release` profile [optimized] target(s) in 4.43s

aetherd      484,032 bytes  (473 KiB)
aether-tui   676,640 bytes  (661 KiB)
```

release profile：`opt-level="z"`、`lto="fat"`、`codegen-units=1`、
`panic="abort"`、`strip="symbols"`。

动态依赖仅 `libc.so.6` 与 `libgcc_s.so.1`（与镜像内 glibc 一致，无静态膨胀）。

## 5. 离线 / 可复现构建（FACT）

- `vendor/` 内 73 个 crate 完整存在，`.cargo-checksum.json` 内含每个文件的 SHA-256。
- `.cargo/config.toml` 将 `crates-io` 替换为 `vendored-sources`。
- 构建使用 `--offline --locked`，**不访问网络**。
- `aether-core.mk` 在每次构建前重新 rsync 源码（Buildroot 的 `local` site method
  默认不会检测源码变化，这曾导致一次陈旧二进制被装入镜像，已修复）。

> 注：`vendor/` 中 crates 的 `package` 校验和字段为空。原因是依赖经由镜像
> （rsproxy）下载，其 tarball 校验和与 crates.io 不同。文件级校验和仍完整，
> 因此 vendored 树自身可验证。这是 `UNVERIFIED` 项：未与 crates.io 官方哈希比对。

## 6. 单元测试清单（FACT）

| crate | 测试数 | 覆盖要点 |
|---|---:|---|
| aether-common | 11 | 错误分类/显示、ID 校验、时间格式化（含闰日） |
| aether-config | 8 | 默认值合法、部分配置覆盖、非法配置拒绝、范围校验、往返 |
| aether-logging | 7 | 级别排序、过滤、环形缓冲、字段渲染 |
| aether-ipc | 14 | 帧往返、超大帧拒绝、转义往返、13 种方法往返、请求/响应/事件编解码、服务端权限检查、socket 文件保护 |
| aether-device | 8 | 枚举不 panic、虚拟控制台过滤、statvfs、设备数量上限 |
| aether-monitor | 7 | **首个样本无 CPU 百分比**、间隔门控防忙轮询、历史上界、平均值忽略未测量样本 |
| aether-runtime | 11 | comm 含括号解析、启动/停止/幂等、**失败单元不影响健康单元**、重启次数上限、拒绝相对路径 |
| aether-tui | 25 | 8 页面渲染、空状态显示"无测量"、Robotics 不虚构数据、选择钳制、键位映射、p95 计算 |
| aetherd | 5 | 快照诚实标记未测量、服务表渲染、设置不含凭据、日志上限 |
| **合计** | **96** | 全部通过 |

## 7. 关键设计点：诚实性

监控与 UI 在"没有数据"时报告"没有数据"，而不是伪造 0：

- `Sample.cpu_busy_pct` 是 `Option<f32>`，**第一个样本为 `None`**（没有前值可比）；
- IPC 载荷中 `cpu_measured=false` 且**不发送** `cpu_busy_pct` 字段；
- Dashboard 显示 `[ no measurement yet ]`；
- Robotics 页面明确写"无机器人硬件"与"未实现"，不列举虚构设备。

对应单测：`monitor::tests::first_sample_has_no_cpu_percentage`、
`aetherd::render::tests::system_snapshot_reports_honest_measurement_flag`、
`ui::tests::empty_state_renders_placeholder_not_zero`、
`ui::tests::robotics_page_states_no_hardware`、
`app::tests::robotics_page_has_no_fake_data_source`。

---

*生成时间：2026-12-02 19:50 (Asia/Shanghai)*
