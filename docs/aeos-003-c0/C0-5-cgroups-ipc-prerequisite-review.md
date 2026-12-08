# C0-5 — cgroups / IPC 前置条件复核

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-5 cgroups 与 IPC 前置条件（只读复核）** |
| **判定** | **NOT_TESTED**（按任务书要求：本批次**仅做方案复核**，不实施） |
| 复核日期 | 2026-12-02 |
| 性质 | **只读检查 + 设计复核，未做任何修改** |

> **任务书 §8 明确**：本批次允许只读检查，**禁止**修改内核配置、RootFS、
> 创建 ros 用户、修改 `/run/aether` 权限、修改 aetherd、修改 IPC 协议、
> 启用 cgroups、修改正式服务启动脚本。
> **本报告全部为只读复核结论，所有实施项保留为后续独立授权。**

---

## 1. 复核方法

本阶段**重新实测**了 AEOS-003-A/B 报告中记录的关键事实，
确保 C0 阶段没有出现基线漂移。

---

## 2. 内核 cgroup 配置（FACT，重新实测）

配置来源：`/root/aeos-build/output/build/linux-6.18.66/.config`

### 2.1 cgroup 基础

| 配置项 | 状态 |
|---|---|
| `CONFIG_CGROUPS` | ✅ =y |
| `CONFIG_CGROUP_SCHED` | ✅ =y |
| `CONFIG_FAIR_GROUP_SCHED` | ✅ =y |
| `CONFIG_CGROUP_CPUACCT` | ✅ =y |
| `CONFIG_MEMCG` | ✅ =y |
| `CONFIG_CGROUP_DEVICE` | ✅ =y |
| `CONFIG_CGROUP_WRITEBACK` | ✅ =y |

### 2.2 **缺失**的控制器（关键）

| 配置项 | 状态 | 影响 |
|---|---|---|
| **`CONFIG_CFS_BANDWIDTH`** | ❌ **NOT SET** | 无 CPU 配额（`cpu.max` 不可用） |
| **`CONFIG_CGROUP_PIDS`** | ❌ **NOT SET** | 无进程数限制（`pids.max` 不可用） |
| **`CONFIG_CGROUP_FREEZER`** | ❌ **NOT SET** | 无冻结能力 |
| `CONFIG_RT_GROUP_SCHED` | ❌ NOT SET | 无实时组调度 |

### 2.3 cgroup2 是否挂载（FACT）

| 检查 | 结果 |
|---|---|
| `output/.config` 中 `BR2_PACKAGE_CGROUPFS_V2_MOUNT` | ❌ **未设置** |
| `BR2_PACKAGE_CGROUPFS_MOUNT`（v1） | ❌ 未设置 |
| `BR2_PACKAGE_LIBCGROUP` | ❌ 未设置 |
| `/etc/fstab` 含 cgroup 条目 | ❌ 无 |
| init.d 中挂载 cgroup 的脚本 | ❌ 无 |
| `BR2_INIT` | `busybox`（无 systemd 集成） |

**结论（FACT）**：**cgroups v2 未被挂载**，且**无法限制 CPU / 进程数 / 冻结**。
仅有**内存限制（MEMCG）**在内核层面可用，但需先挂载才能实际生效。

---

## 3. `/run/aether` 当前权限（FACT）

| 项 | 值 |
|---|---|
| 路径 | `/run/aether` |
| 权限 | **`drwxrwx---` (0770)** |
| 属主 | **`root:root`** |
| 创建方式 | 运行时由 `S45aetherd` 的 `mkdir -p` + `chmod 770` 创建 |

**含义**：**任何非 root 用户（包括未来的 `ros` 用户）都无法访问该目录**，
因此**无法连接** `/run/aether/aetherd.sock`。

---

## 4. aetherd IPC 授权模型（FACT，源码复核）

| 层 | 位置 | 逻辑 |
|---|---|---|
| 传输 | Unix domain socket | `sock_mode 0660`、`dir_mode 0770` |
| 身份 | `getsockopt(SO_PEERCRED)` | `server.rs:201,219` |
| 获取失败 | 降级为 `uid = u32::MAX` | `server.rs:238`（= 非特权） |
| 特权判定 | `is_privileged()` = `uid == 0` | `server.rs:40-41` |
| 服务端授权 | `if method.is_privileged() && !cred.is_privileged()` → 拒绝 | `server.rs:309` |
| 纵深防御 | handler 内**再次**检查 | `handlers.rs:13` |
| 特权方法 | `ServiceStart` / `ServiceStop` / `ServiceRestart` | `protocol.rs` |

**结论**：授权**在服务端强制**，不依赖客户端隐藏。这是正确的设计。

---

## 5. 非 root ROS 的设计依赖（复核 AEOS-003-B 方案）

### 5.1 阻塞项（结论未变）

| # | 阻塞 | 现状 | 需要什么授权 |
|---|---|---|---|
| **D1** | 非 root 无法连接 IPC | `/run/aether` = `root:root 0770` | 修改属组为 `root:aether` |
| **D2** | 无 `ros` / `aether` 账户 | 镜像中均**不存在**（已复核） | 修改 `post-build.sh` |
| **D3** | 无法限制 ROS CPU/进程数 | `CFS_BANDWIDTH`/`CGROUP_PIDS` 未启用 | 修改 `linux.config` |
| **D4** | cgroups v2 未挂载 | `BR2_PACKAGE_CGROUPFS_V2_MOUNT` 未设 | 修改 defconfig/fstab |

### 5.2 复核确认：B 阶段设计仍然成立

AEOS-003-B 提出的四角色账户模型（root / aether / ros / operator）、
九类方法权限分级、四层故障域设计，在本阶段复核后**结论不变**。
C0 阶段没有产生任何推翻该设计的新证据。

### 5.3 新增观察：ROS 运行时的资源约束更紧迫

C0-3 实测表明，**rosidl 生成的代码 + rosidl_runtime_c + rcutils + rosidl_buffer
已是多个共享库**。完整 `rclcpp` 链会引入更多库与更多内存占用。

在**无 `CFS_BANDWIDTH` / 无 `CGROUP_PIDS`** 的条件下：
- 无法限制 ROS 节点的 CPU 使用率
- 无法限制 ROS 进程数量
- 只能靠 `nice` + `taskset` + `RLIMIT_*`（按 UID 全局）

**这使得 AEOS-003-B 报告中"场景 3：内存耗尽 → 🔴 高"的风险评级在 C0 之后
更加确凿**，建议在 C1 之前优先解决。

---

## 6. 本阶段**未做**的事（严格遵守任务书）

| 禁止项 | 遵守情况 |
|---|---|
| 修改内核配置 | ✅ **未做** |
| 修改 RootFS | ✅ **未做** |
| 创建 `ros` 用户 | ✅ **未做** |
| 修改 `/run/aether` 权限 | ✅ **未做** |
| 修改 aetherd | ✅ **未做** |
| 修改 IPC 协议 | ✅ **未做** |
| 启用 cgroups | ✅ **未做** |
| 修改正式服务启动脚本 | ✅ **未做** |

**基线校验**（见 `evidence/C0-baseline-verification.txt`）：
- `Image` / `rootfs.ext2` SHA256 **与开工前快照完全一致**
- `external/configs/*`、`external/board/*` SHA256 **完全一致**
- Rust workspace 31 个文件 **完全一致**
- `BR2_EXTERNAL` 包树 **完全一致**
- AEOS-002（8 份）、AEOS-003-AB（10 份）报告 **完全一致**

---

## 7. 判定

### **C0-5 = NOT_TESTED**

按任务书规定，本阶段**只做方案复核，不实施**。
复核结论：**前置条件与 AEOS-003-A/B 阶段一致，未发现基线漂移**，
四个阻塞项（D1–D4）全部仍然存在，且 C0-3 的实测使资源约束问题更加紧迫。

### 进入 C1 前必须的独立授权

| # | 授权项 | 影响 |
|---|---|---|
| **B1** | 在 `post-build.sh` 中创建 `aether`/`ros`/`operator` 账户与组 | 写文件 |
| **B2** | 将 `/run/aether` 属组改为 `aether` | **修改现有安全配置** |
| **B3** | 扩展 IPC 方法分级（只读方法对 `aether` 组开放） | 修改 `protocol.rs`/`server.rs` |
| **B4** | 在 `linux.config` 启用 `CFS_BANDWIDTH`/`CGROUP_PIDS`/`CGROUP_FREEZER` | 重建内核 |
| **B5** | 在 fstab/init 中挂载 cgroup2 | 写文件 |

> **建议**：这五项与 ROS Runtime 构建（C1）**解耦**推进。
> 它们属于"安全/资源底座"，与"ROS 能否编译"是两条独立工作流。

---

## 8. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C0-baseline-verification.txt` | 基线未变更的完整校验 |
| `evidence/BASELINE-SNAPSHOT.sha256` | 开工前基线的 93 个文件哈希 |

*本报告为只读复核；未修改内核、RootFS、账户、IPC 或任何正式配置。*
