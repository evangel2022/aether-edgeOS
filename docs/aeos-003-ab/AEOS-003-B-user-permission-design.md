# AEOS-003-B — ROS 非 root 用户与权限设计

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-B |
| 模式 | **设计文档**（READ-ONLY：未创建任何账户，未修改 `/etc/passwd`/`group`/`shadow`） |
| 证据日期 | 2026-12-02 |

> 本文件是**设计方案**，尚未实施。所有"应"字句为建议，不是现状。

---

## 1. 设计目标

1. **ROS 完全以非 root 运行**（任务书 B3 硬要求）。
2. ROS 节点**不得**获得不必要的系统管理权限。
3. Aether Core 与 ROS Runtime 之间有**明确的 IPC 权限边界**。
4. 设备访问通过**受控设备组**或**专门桥接服务**，不直通 root 权限。
5. TUI 隐藏按钮**不能**成为授权手段（授权必须在服务端）。
6. 不破坏 AEOS-002 已验证的安全基线（root 认证、无 telnetd、无明文凭据）。

---

## 2. 现状约束（FACT，来自 B-security-audit）

| # | 约束 | 影响 |
|---|---|---|
| C1 | 镜像中**只有 root 可登录**，无普通用户 | 需新建账户 |
| C2 | `/run/aether` 为 `root:root 0770` | **非 root 无法连 IPC** |
| C3 | 授权只有 root/非 root 两档 | 无法表达细粒度角色 |
| C4 | BusyBox init 无服务账户概念 | 需脚本内 `start-stop-daemon -c` |
| C5 | 无设备权限管理（无 udev） | 需设备组或桥接服务 |
| C6 | `/dev/shm` = 1777 | ROS 共享内存跨用户可见 |
| C7 | `aetherd` 以 root 运行，可启动任意绝对路径程序 | 潜在提权面 |

---

## 3. 目标账户模型

### 3.1 角色定义

| 角色 | UID 策略 | 职责 | 登录 | Shell |
|---|---|---|---|---|
| **root** | 0 | 系统管理、启动、受控特权操作 | ✅ 仅串口 | `/bin/sh` |
| **aether** | **系统账户**（建议 900） | Aether Core 系统服务（`aetherd` 降权后） | ❌ | `/bin/false` |
| **ros** | **系统账户**（建议 901） | ROS Runtime 与所有 ROS 节点、launch | ❌ | `/bin/false` |
| **operator** | **普通账户**（建议 1000） | 授权交互用户（TUI 使用者） | ✅ | `/bin/sh` |

**UID/GID 分配策略建议**：

- `0`：root（保留）
- `1–999`：系统账户（沿用 Linux 惯例）
- **`900–909`：Aether 专用系统账户段**（明确与发行版预留区分）
- `1000+`：普通用户

> 选择 900+ 而非 1–99 的原因：避开 Buildroot/Debian 常见的已占用范围，
> 降低未来合并上游骨架时的冲突概率。**该策略为 ASSUMPTION，需在实施时核对当前占用。**

### 3.2 组设计

| 组 | GID 建议 | 成员 | 用途 |
|---|---:|---|---|
| `aether` | 900 | `aether`, `operator` | **Aether IPC 访问组**（新增，解决 C2） |
| `ros` | 901 | `ros`, `operator` | ROS 工作空间与日志读写 |
| `robotdev` | 902 | `ros`, `operator` | **机器人设备组**（CAN/串口/GPIO），解决 C5 |
| `dialout` | **18（已存在）** | `ros`, `operator` | 串口（复用系统组） |
| `video` | **28（已存在）** | `ros` | 摄像头/显示（按需） |
| `disk` | 6（已存在） | **不加入** | ⚠️ 不应给 ROS 原始块设备访问 |

**关键决策**：ROS **不加入 `disk`、`kmem`、`wheel`、`shadow` 组**。
如需磁盘统计，由 `aetherd` 通过 IPC 提供（只读），而非给 ROS 直接设备访问。

### 3.3 目录与工作空间

| 路径 | 属主 | 权限 | 说明 |
|---|---|---|---|
| `/opt/ros/lyrical` | root:root | 0755 | ROS 安装树（**只读**） |
| `/opt/aether/robot_ws` | ros:ros | 0750 | ROS 工作空间根 |
| `/opt/aether/robot_ws/install` | ros:ros | 0750 | 构建产物（运行时只读语义） |
| `/opt/aether/robot_ws/log` | ros:ros | 0750 | ROS 日志（`ROS_LOG_DIR`） |
| `/etc/ros` | root:ros | 0750 | ROS 配置（ros 只读） |
| `/var/lib/aether/ros` | ros:ros | 0750 | ROS 运行时状态 |
| `/run/ros` | ros:ros | 0755 | ROS 运行时目录（放 launch 状态） |
| `/run/aether` | **root:aether** | **0770** | **修改点：属组从 root 改为 aether** |
| `/var/log/aether` | root:aether | 0750 | 日志可被 aether 组读 |

**C6 的处置**：建议为 ROS 单独挂载 `/dev/shm` 子目录，或将其改为 `0770 root:ros`。
**TO_VERIFY**：Fast DDS 共享内存段是否受目录权限约束。
**保守方案**：第一阶段**禁用共享内存传输**，走回环网络，避免跨用户数据暴露。

### 3.4 用户创建时机

**建议在 Buildroot `post-build.sh` 中通过 `mkusers` 或直接写 `/etc/passwd` 完成**
（这是唯一与 Buildroot 图片生成流程兼容的方式）。

```text
# 伪代码（尚未实施）
# 在 external/board/aether-edgeos/post-build.sh 中：
#   - 追加 aether:x:900:900 / ros:x:901:901 / operator:x:1000:1000
#   - 追加组 aether:x:900 / ros:x:901 / robotdev:x:902
#   - 为 ros/operator 设置锁定口令（*）
#   - chown/chmod 上述目录
#   - 调整 /run/aether 属组为 aether
```

> **不得**在运行时脚本里创建账户（会破坏镜像不可变性且需 root 且难审计）。

### 3.5 登录权限

| 角色 | 登录策略 |
|---|---|
| root | 仅 `ttyAMA0`（现有 `/etc/securetty`，FACT） |
| `ros` / `aether` | **禁止登录**（shell `/bin/false`，shadow `*`） |
| `operator` | 允许串口登录；口令由构建时注入（沿用 AEOS-002 的 hash 注入机制） |

---

## 4. 最小权限落实（B3）

### 4.1 ROS 进程权限

| 要求 | 设计 |
|---|---|
| 默认非 root | 所有 ROS 进程由 `runuser`/`setpriv` 或 `start-stop-daemon -c ros` 启动 |
| 禁止直接获得系统管理权限 | 不给 `wheel`/`disk`/`kmem`；不使用 `sudo`；不使用 SUID 二进制 |
| 设备访问受控 | 通过 `robotdev` 组 + 设备节点 `0660 root:robotdev` |
| 不得修改 Aether 配置 | `/etc/aether` 为 `root:*` 0755/0644，ros 只读 |
| TUI 隐藏不构成授权 | 维持 AEOS-002 的服务端 `SO_PEERCRED` 校验，并扩展为角色校验 |

### 4.2 IPC 权限边界扩展（关键）

**现状（FACT）**：只有 `uid==0` 才算特权；非 root **完全不能**连接（C2）。

**设计方案**：

| 步骤 | 变更 | 效果 |
|---|---|---|
| 1 | `/run/aether` 改为 `root:aether 0770` | `aether` 组成员可连接 |
| 2 | `PeerCred` 增加角色判定：`is_privileged()`（root）与 `is_member_of(gid)` | 支持组校验 |
| 3 | 方法分级：`ReadOnly` / `Privileged` / `OperatorOnly` | 细粒度 |
| 4 | 服务端按 `(uid, 组, 方法级)` 三元组判定 | 满足"明确 IPC 权限边界" |

**建议的方法分级**：

| 方法 | 级别 | 允许者 |
|---|---|---|
| `Info`, `Health`, `SystemSnapshot`, `DeviceList`, `NetworkList`, `StorageList`, `LogTail` | ReadOnly | `aether` 组任意成员（含 `operator`、`ros` 若加入） |
| `ProcessList` | ReadOnly（受限） | `aether` 组成员（数据来自 `/proc`，已脱敏） |
| `ServiceList` | ReadOnly | `aether` 组成员 |
| `SettingsGet` | ReadOnly | `aether` 组成员 |
| `ServiceStart/Stop/Restart` | **Privileged** | 仅 root（**保持 AEOS-002 现状**） |

> **重要**：本轮**不建议**把服务启停开放给非 root。ROS 管理器需要启停 ROS 时，
> 应由 `aetherd` 提供**专用的 ROS 方法**（`RosStart`/`RosStop`），并在服务端校验
> 调用者是否属于 `ros` 组 —— 而不是放宽通用的服务控制权限。

### 4.3 ROS 管理器 ↔ Aether Core 的边界

```
┌───────────────────────────────────────────────┐
│ aetherd (root)                                │
│  ├─ IPC server /run/aether/aetherd.sock 0770   │
│  │    属组 aether                               │
│  ├─ 通用服务监督（root 权限）                   │
│  └─ ROS 方法: RosStart/RosStop/RosStatus        │
│       只允许 aether 组 + ros 组调用              │
└───────────────▲───────────────────────────────┘
                │ Unix socket (SO_PEERCRED)
┌───────────────┴───────────────────────────────┐
│ aether-ros-agent (ros)                        │
│  ├─ 通过 IPC 上报状态、领取启停指令              │
│  └─ 用 ros 身份拉起 colcon/launch                │
└───────────────▲───────────────────────────────┘
                │ fork/exec
┌───────────────┴───────────────────────────────┐
│ ROS nodes (ros) — 全部非 root                  │
└───────────────────────────────────────────────┘
```

**关键**：`aetherd` 不直接 fork ROS 节点（否则就是 root 启动非 root 进程的复杂降权），
而是由 **`aether-ros-agent`（以 ros 身份运行）** 负责拉起节点。
`aetherd` 只通过 IPC 下发意图。

### 4.4 设备访问桥接

| 设备类型 | 访问方式 | 说明 |
|---|---|---|
| 串口（`/dev/ttyUSB*`, `/dev/ttyS*`） | `robotdev` 组 + `0660` | ROS 直接访问 |
| CAN（`/dev/can*`） | `robotdev` 组 + `0660` | ROS 直接访问 |
| GPIO（`/dev/gpiochip*`） | `robotdev` 组 + `0660` | ROS 直接访问 |
| 原始块设备 | **禁止** | 通过 `aetherd` 只读统计 |
| `/dev/mem` | **禁止** | 任何用户（含 root）不应常态开放 |

**实现方式**：由于**无 udev**（FACT），需在启动脚本中用 `chgrp robotdev` + `chmod 0660`
对匹配设备批量授权，或在 devtmpfs 上使用 `mdev.conf`（BusyBox mdev 已编译，但未启用）。

---

## 5. 与现有服务的隔离

| 服务 | 运行身份 | 变更建议 |
|---|---|---|
| `aetherd` | **root**（现状） | 保持 root（需要监督能力）；但**不**作为 ROS 的父进程 |
| `aether-ros-agent` | **ros**（新增） | 新增，非 root |
| ROS nodes | **ros** | 由 agent 拉起 |
| `aether-tui` | **operator**（交互用户） | 现在只有 root 能登录，需新增 operator |
| `crond` | root | 建议 Robotics Edition **关闭**（N1 风险） |

---

## 6. 不实施的事项（明确边界）

| 项 | 原因 |
|---|---|
| 本轮未创建任何账户 | READ-ONLY 审计 |
| 本轮未修改 `/etc/passwd`/`group`/`shadow` | 同上 |
| 本轮未修改 `/run/aether` 权限 | 同上 |
| 未引入 `sudo`/`su` 的 SUID | 增加攻击面，且 BusyBox 已提供 `su` |
| 未给 ROS `wheel` 组 | 违反最小权限 |

---

## 7. 实施所需的授权（后续阶段）

| # | 授权 | 说明 |
|---|---|---|
| B1 | 允许修改 `post-build.sh` 新增账户/组 | 写文件 |
| B2 | 允许修改 `/run/aether` 属组 | 涉及现有安全配置 |
| B3 | 允许新增 `aether-ros-agent` crate | 新增源码 |
| B4 | 允许扩展 IPC 方法分级 | 修改现有 `protocol.rs`/`server.rs` |
| B5 | 允许新增 `robotdev` 设备组与规则 | 涉及设备权限 |

---

## 8. 待验证事项（TO_VERIFY）

1. Fast DDS 共享内存段是否受 `/dev/shm` 目录权限约束（影响 C6 处置方案）
2. BusyBox `start-stop-daemon -c` 在无 systemd 环境下的降权可靠性
3. `mdev` 是否可替代 udev 做设备组授权
4. 900+ UID 段在 Buildroot 骨架中无冲突
5. `aetherd` 降权为 `aether` 用户后是否仍能完成所需操作（可能需要保留 root 的 capability）

---

*本设计未实施任何权限变更；所有"建议"为待授权方案。*
