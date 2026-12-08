# AEOS-003-B — 故障域与边界设计

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-B |
| 模式 | **设计文档**（READ-ONLY：未实现任何代码，未修改任何文件） |
| 证据日期 | 2026-12-02 |

---

## 1. 现状：AEOS-002 已验证的故障隔离能力（FACT）

来自 AEOS-002 集成测试（`logs/aeos-002/integration-result.json`，13/13 PASS）：

| 场景 | 已验证行为 | 证据 |
|---|---|---|
| TUI 退出 | `aetherd` 保持运行 | 集成测试 13 PASS |
| 单个服务被 `kill -9` | 监督器自动重启 | 集成测试 14 PASS |
| 单个服务持续失败 | 指数退避后放弃，不影响其他服务 | `aether-runtime` 单测 `one_failing_unit_does_not_affect_others` |
| 守护进程未启动 | TUI 显示"daemon unreachable"，界面不冻结 | `aether-tui` 单测 `worker_reports_daemon_absent_without_hanging` |
| 监控读取失败 | 返回"无测量"而非崩溃 | `aether-monitor` 单测 |
| 设备读取失败 | 返回空列表而非崩溃 | `aether-device` 单测 `enumerate_never_panics` |

**结论（FACT）：Aether Core 与 TUI 已具备良好的基础故障隔离。**

---

## 2. ROS 引入后的故障域

### 2.1 故障域划分

```
┌─────────────────────────────────────────────────────────┐
│ 故障域 0：关键系统（必须永不受影响）                       │
│   BusyBox init · aetherd · 网络栈 · 串口登录              │
└─────────────────────────────────────────────────────────┘
        │ 边界：进程隔离 + IPC 超时 + 资源限制
┌─────────────────────────────────────────────────────────┐
│ 故障域 1：Aether TUI（operator 会话）                     │
│   若崩溃 → 重新登录即可恢复；不影响 aetherd                │
└─────────────────────────────────────────────────────────┘
        │ 边界：Unix socket + 服务端授权 + 请求超时
┌─────────────────────────────────────────────────────────┐
│ 故障域 2：ROS Runtime（ros 用户）                         │
│   aether-ros-agent · launch · 各 ROS 节点                 │
│   若全部崩溃 → 不影响域 0/1，可独立重启                    │
└─────────────────────────────────────────────────────────┘
        │ 边界：DDS 域 + 资源限制
┌─────────────────────────────────────────────────────────┐
│ 故障域 3：单个 ROS 节点                                   │
│   若崩溃 → agent 检测并重启；DDS 自动重新发现              │
└─────────────────────────────────────────────────────────┘
```

### 2.2 关键原则

| 原则 | 落实 |
|---|---|
| **ROS 不得成为 TUI 的前置依赖** | TUI 只连 `aetherd`；`aetherd` 不依赖 ROS（现状已满足） |
| **ROS 故障不得使 Aether Core 崩溃** | 物理进程隔离 + IPC 超时 + 权限边界 |
| **ROS 必须能独立启停** | 由 `aether-ros-agent` 独立管理，`aetherd` 不参与 fork |
| **资源限制不损害 Aether Core** | Aether Core 不进 ROS 的 cgroup/rlimit 域 |
| **ROS 故障不能绕过权限** | 授权在服务端，与 ROS 状态无关 |

---

## 3. 八类故障场景设计（对应任务书 B5）

### 场景 1：单个 ROS Node 崩溃

| 项 | 设计 |
|---|---|
| 检测 | `aether-ros-agent` 用 `waitpid` / `signalfd` 监听子进程退出 |
| 恢复 | 按 launch 配置重启；指数退避（复用 `aether-runtime` 的退避算法，**但不复用其代码路径**，因为 agent 是独立进程） |
| 隔离 | 其他节点不受影响（内核进程隔离） |
| 对 Aether Core 影响 | **无**（不同进程、不同用户、无共享状态） |
| 边界 | agent 只上报状态，不请求提权 |

### 场景 2：DDS 进程异常

| 项 | 设计 |
|---|---|
| 现象 | Fast DDS/Cyclone DDS 运行在**每个节点进程内**（非独立守护进程），因此"DDS 异常"表现为节点异常 |
| 检测 | 节点进程退出 → 同场景 1 |
| 例外 | Fast DDS **Discovery Server** 若是独立进程，需单独监督 |
| 恢复 | 重新启动节点；DDS 重新发现 |
| 对 Aether Core 影响 | **无** |

> **重要（FACT）**：DDS 不是独立守护进程，因此"隔离 DDS 进程"的说法在 ROS 2 中
> 需要澄清——DDS 库链接进每个节点。真正需要隔离的是**节点进程**。

### 场景 3：ROS Runtime 内存耗尽

| 项 | 设计 |
|---|---|
| 检测 | cgroup `memory.max` 触发 OOM（**需先启用 MEMCG + 挂载 cgroup2**）；或 `RLIMIT_AS` 触发 `malloc` 失败 |
| 行为 | 由 OOM killer 杀死 ROS 域内的进程（**不杀 Aether Core**，靠 `oom_score_adj` + cgroup 隔离） |
| 恢复 | agent 检测到节点死亡 → 重启；若持续 OOM → 进入 `Failed` 状态并告警 |
| 当前可用性 | `RLIMIT_AS` ✅ 立即可用；`memory.max` ⚠️ 需挂载 cgroup2 |
| 对 Aether Core 影响 | 若隔离正确：**无**。若未隔离：**高风险**（全局 OOM 可能杀 aetherd） |
| **当前风险等级** | 🔴 **高**——当前无 cgroup 隔离，ROS 内存泄漏可能导致全局 OOM |

### 场景 4：ROS 高 CPU 负载

| 项 | 设计 |
|---|---|
| 检测 | `aether-monitor` 观察到系统 CPU 接近饱和（已有能力） |
| 缓解 | ROS `nice +5`~`+10`；`taskset` 绑定 CPU 1 |
| 当前可用性 | `nice` ✅、`taskset` ✅；`cpu.max` ❌（CFS_BANDWIDTH 未启用） |
| 对 Aether Core 影响 | 优先级机制保证 aetherd/TUI 优先获得 CPU |
| **当前风险等级** | 🟡 **中**——无硬配额，但优先级可用 |

### 场景 5：ROS 网络异常

| 项 | 设计 |
|---|---|
| 现象 | DDS 发现失败、话题中断 |
| 检测 | 节点自身的 DDS 机制；agent 可选做 topic 健康检查 |
| 隔离 | 不影响 Aether Core 的网络栈（不同进程） |
| 恢复 | DDS 自动重发现；必要时重启节点 |
| 对 Aether Core 影响 | **无**（除非网络带宽被打满；可用 net namespace 或 QoS 缓解） |
| 注意 | DDS 组播可能干扰系统网络 → 建议限制网卡（见 DDS 报告 A6） |

### 场景 6：ROS Launch 进程退出

| 项 | 设计 |
|---|---|
| 检测 | `aether-ros-agent` 监督 `ros2 launch` 进程 |
| 行为 | launch 退出 → 其子节点通常一并退出；agent 尝试重启 launch（受退避与最大重启次数限制） |
| 隔离 | 不影响 Aether Core |
| 持久失败 | 标记 `Failed`，通过 IPC 上报给 TUI 显示 |

### 场景 7：ROS 节点持续重启

| 项 | 设计 |
|---|---|
| 检测 | 重启计数（复用 `aether-runtime` 的 `max_restarts` 语义） |
| 行为 | 超过阈值后停止重启，进入 `Failed`，并向上报告 |
| 保护 | **指数退避**防止紧密循环烧 CPU（AEOS-002 已验证该算法有效） |
| 对 Aether Core 影响 | **无**（但若退避不当会抬高系统负载，故必须退避） |

### 场景 8：ROS IPC 请求异常

| 项 | 设计 |
|---|---|
| 现象 | agent 向 `aetherd` 发请求超时、格式错误、权限不足 |
| 检测 | 客户端超时（已有 `request_timeout_ms`）；`ErrorKind::Protocol/Permission` |
| 服务端保护 | 已有：单帧上限 1 MiB、`max_clients=16`、读超时 1500 ms、越权拒绝 |
| 行为 | agent 记录错误、退避重试；不阻塞其他客户端 |
| 对 Aether Core 影响 | **无**（服务端已有超时与并发上限） |
| 残余风险 | 若 agent 疯狂重试，可能占满 `max_clients` → 建议 agent 侧加客户端退避 |

---

## 4. 故障场景汇总表

| # | 场景 | 当前可用缓解 | 对 Aether Core 影响 | 等级 | 需补充 |
|---|---|---|---|---|---|
| 1 | 单个节点崩溃 | 进程隔离 + agent 重启 | 无 | 🟢 | agent 实现 |
| 2 | DDS 异常 | 同节点崩溃 | 无 | 🟢 | 澄清 DDS 非独立进程 |
| 3 | 内存耗尽 | `RLIMIT_AS` | **潜在高风险** | 🔴 | **cgroup 内存限制** |
| 4 | 高 CPU | `nice` + `taskset` | 低（优先级保护） | 🟡 | 可选 `cpu.max` |
| 5 | 网络异常 | DDS 重发现 | 无 | 🟡 | 网卡绑定配置 |
| 6 | launch 退出 | agent 监督 | 无 | 🟢 | agent 实现 |
| 7 | 持续重启 | 指数退避 + 上限 | 无 | 🟢 | agent 实现 |
| 8 | IPC 异常 | 服务端超时/限流 | 无 | 🟢 | agent 侧退避 |

**最高风险是场景 3（内存耗尽）**：当前**无** cgroup 隔离，一旦 ROS 内存泄漏，
可能触发全局 OOM 而杀掉 `aetherd`。这是必须优先解决的边界问题。

---

## 5. ROS Manager（`aether-ros-agent`）目标职责

### 5.1 职责边界（B6）

| 职责 | 是否属于 agent | 说明 |
|---|---|---|
| 启动/停止 ROS Runtime | ✅ | 唯一入口 |
| 管理 `ros2 launch` | ✅ | 作为 launch 的父进程 |
| 管理节点进程 | ✅ | 通过 launch 或直接 spawn |
| 节点健康监控 | ✅ | `waitpid` + 可选 topic 探测 |
| 日志收集 | ✅ | 汇总到 `ROS_LOG_DIR` |
| 资源统计 | ✅ | 读自身 cgroup / `/proc` |
| 异常重启 | ✅ | 退避重启 |
| 资源限制 | ✅ | 在 fork/exec 前设 rlimit |
| IPC 接口 | ✅ | 与 `aetherd` 通信 |

### 5.2 **明确不做的职责（关键）**

| 不做 | 理由 |
|---|---|
| ❌ **不实现 ROS 2 通信协议** | ROS 2 通信由 `rcl`/DDS 负责；agent 只管理进程 |
| ❌ **不实现 DDS** | 同上 |
| ❌ **不解析 ROS 消息内容** | 保持职责单一，避免与 ROS 语义耦合 |
| ❌ **不提权** | agent 以 `ros` 身份运行，无 SUID、无 sudo |
| ❌ **不直接修改 Aether 系统配置** | 只读；变更通过 IPC 请求 `aetherd` |

> **任务书 B6 明确要求**："Rust 管理层不重复实现 ROS 2 通信协议"。
> 本设计严格遵守：agent 是**进程监督器 + IPC 客户端**，不是 ROS 实现。

### 5.3 技术选型建议

| 项 | 建议 | 理由 |
|---|---|---|
| 语言 | **Rust**（与 Aether 一致） | 复用 `aether-ipc`、`aether-logging` |
| 与 `aetherd` 的通信 | 复用 `aether-ipc` 协议 | 已成熟、已测试 |
| 进程管理 | 直接 `fork`/`exec`（不引入 tokio） | 与 Aether "无 async runtime" 原则一致 |
| 日志 | `aether-logging` | 一致 |
| 配置 | `aether-config`（新增 `[ros]` 段） | 一致 |

---

## 6. 停机/降级策略

| 场景 | 策略 |
|---|---|
| ROS agent 未启动 | `aetherd` 正常工作；TUI 显示 ROS 不可用 |
| ROS agent 崩溃 | 由独立 init 脚本（`S50ros-agent`）重启；**不算 `aetherd` 的故障** |
| ROS agent 反复崩溃 | 达到上限后停止，记录日志，TUI 告警 |
| `aetherd` 崩溃 | 现有机制：`S45aetherd` 的 `start-stop-daemon` 的父进程是 init，不会自动重启 —— **TO_VERIFY 现有重启能力** |
| 系统内存不足 | 优先杀 ROS（`oom_score_adj`），保护 `aetherd` |

> **发现的现有缺口**：BusyBox init 的 `respawn` 只对 inittab 中的条目生效，
> `S45aetherd` 是 `sysinit` 脚本调用的一次性启动。若 `aetherd` 崩溃，
> **当前不会自动重启**。这是 AEOS-002 遗留的可靠性缺口，应在 AEOS-003 修正
> （建议改为 inittab `respawn` 或添加 watchdog）。

---

## 7. 待验证事项（TO_VERIFY）

1. `aetherd` 崩溃后是否被自动重启（**疑似缺口**）
2. 真机/模拟下全局 OOM 的实际行为与 `oom_score_adj` 效果
3. DDS Discovery Server 是否作为独立进程运行
4. `PR_SET_PDEATHSIG` 在 BusyBox 环境下的行为
5. ROS launch 与子进程的实际信号传递语义
6. 内存限制下 ROS 节点的失败模式（优雅退出 vs 崩溃）

---

## 8. 实施所需授权

| # | 授权 |
|---|---|
| F1 | 新增 `aether-ros-agent` crate（写源码） |
| F2 | 新增 `S50ros-agent` 启动脚本 |
| F3 | 修改 `S45aetherd` 以支持崩溃重启 |
| F4 | 扩展 `aether-ipc` 增加 ROS 状态方法 |
| F5 | 修改内核配置启用 cgroup 内存隔离 |

---

*本设计未实现任何代码；所有行为均为设计意图，未经验证。*
