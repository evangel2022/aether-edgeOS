# AEOS-003-B — 资源隔离设计

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-B |
| 模式 | **设计文档**（READ-ONLY：未修改内核配置、未挂载 cgroup） |
| 证据日期 | 2026-12-02 |

> ⚠️ 本文件基于**实际读取的内核配置**（`output/build/linux-6.18.66/.config`）判断可用性，
> **不假设 cgroups v2 已启用**。

---

## 1. 内核能力实测（FACT）

### 1.1 cgroups

| 配置项 | 状态 | 说明 |
|---|---|---|
| `CONFIG_CGROUPS` | ✅ =y | cgroup 基础框架存在 |
| `CONFIG_CGROUP_SCHED` | ✅ =y | 调度控制组 |
| `CONFIG_FAIR_GROUP_SCHED` | ✅ =y | CFS 带宽分配的基础 |
| `CONFIG_CGROUP_CPUACCT` | ✅ =y | CPU 统计 |
| `CONFIG_MEMCG` | ✅ =y | **内存控制组可用** |
| `CONFIG_CGROUP_DEVICE` | ✅ =y | 设备访问控制 |
| `CONFIG_CGROUP_WRITEBACK` | ✅ =y | 回写控制 |
| **`CONFIG_CFS_BANDWIDTH`** | ❌ **NOT SET** | **无 CPU 配额（cpu.max）** |
| **`CONFIG_CGROUP_PIDS`** | ❌ **NOT SET** | **无 PID 数量限制** |
| **`CONFIG_CGROUP_FREEZER`** | ❌ **NOT SET** | **无冻结能力** |
| `CONFIG_RT_GROUP_SCHED` | ❌ NOT SET | 无实时组调度 |

### 1.2 命名空间

| 配置项 | 状态 |
|---|---|
| `CONFIG_NAMESPACES` | ✅ =y |
| `CONFIG_NET_NS` | ✅ =y |
| `CONFIG_PID_NS` | ✅ =y |
| `CONFIG_IPC_NS` | ✅ =y |
| `CONFIG_UTS_NS` | ✅ =y |
| **`CONFIG_USER_NS`** | ❌ **NOT SET** |

### 1.3 安全与资源

| 配置项 | 状态 |
|---|---|
| `CONFIG_SECCOMP` | ✅ =y |
| `CONFIG_SECCOMP_FILTER` | ✅ =y |
| `CONFIG_CPUSETS` | ✅ =y |
| `CONFIG_SYSVIPC` | ✅ =y |
| `CONFIG_POSIX_MQUEUE` | ✅ =y |
| `CONFIG_SHMEM` / `CONFIG_TMPFS` | ✅ =y |

### 1.4 cgroup2 是否已挂载（FACT）

| 检查 | 结果 |
|---|---|
| `/etc/fstab` 含 cgroup 条目 | ❌ **无** |
| `init.d` 中有挂载 cgroup 的脚本 | ❌ **无** |
| **`BR2_PACKAGE_CGROUPFS_V2_MOUNT`** | ❌ **未设置**（FACT，`output/.config`） |
| `BR2_PACKAGE_CGROUPFS_MOUNT`（v1） | ❌ 未设置 |
| `BR2_PACKAGE_LIBCGROUP` | ❌ 未设置 |
| `BR2_INIT` | `busybox`（无 systemd 的 cgroup 集成） |

**结论（FACT）**：内核**部分**支持 cgroups，但：
1. **未挂载** cgroup2（Buildroot 的挂载选项未启用）；
2. **缺少 CPU 配额（CFS_BANDWIDTH）**——无法限制 CPU 使用率；
3. **缺少 PID 限制（CGROUP_PIDS）**——无法限制进程数量；
4. **缺少冻结（CGROUP_FREEZER）**——无法暂停进程组。

> 上一版列为 TO_VERIFY 的"镜像启动后 `/sys/fs/cgroup` 是否挂载"已通过
> `BR2_PACKAGE_CGROUPFS_V2_MOUNT` 的构建配置**静态确认**：镜像**不会**挂载 cgroup2。

---

## 2. 可用的隔离机制（基于实测配置）

| 机制 | 可用性 | 依据 | ROS 适用性 |
|---|---|---|---|
| **rlimit（CPU/内存/进程数/文件描述符）** | ✅ **可用**（内核无关，POSIX） | 始终可用 | 🟢 **首选** |
| cgroups v2 **内存限制**（`memory.max`） | ⚠️ 需挂载 + MEMCG=有 | `CONFIG_MEMCG=y` | 🟡 需先挂载 |
| cgroups v2 **CPU 配额**（`cpu.max`） | ❌ **不可用** | `CFS_BANDWIDTH` 未设 | 🔴 需改内核 |
| cgroups v2 **PID 限制**（`pids.max`） | ❌ **不可用** | `CGROUP_PIDS` 未设 | 🔴 需改内核 |
| cgroups v2 **冻结** | ❌ 不可用 | `FREEZER` 未设 | 🔴 需改内核 |
| **nice / renice**（优先级） | ✅ 可用 | 标准 | 🟢 可用 |
| **CPU affinity**（`taskset`） | ✅ 可用（CPUSETS=y） | 标准 | 🟢 可用 |
| **OOM 评分**（`oom_score_adj`） | ⚠️ 需 MEMCG 或全局 | 标准 | 🟡 |
| **net namespace** | ✅ 可用（NET_NS=y） | 需 iproute2 支持 | 🟡 可选 |
| **seccomp** | ✅ 可用（SECCOMP_FILTER=y） | 需编写策略 | 🟡 高复杂度 |

---

## 3. 推荐隔离方案（分阶段）

### 阶段 1：**rlimit + nice + affinity**（**无需改内核**，可立即实施）

这是本阶段推荐主路径，因为它在**当前内核配置下立即可用**。

| 资源 | 手段 | 建议值 |
|---|---|---|
| CPU 时间上限 | `RLIMIT_CPU`（软/硬） | 软 = 不限，硬 = 由监督策略决定 |
| 虚拟内存 | `RLIMIT_AS` | ROS 节点建议 512 MiB（可配置） |
| 常驻内存 | `RLIMIT_RSS`（仅 advisory，Linux 不强制） | 不依赖此值 |
| 进程数 | **`RLIMIT_NPROC`**（按 UID 全局） | `ros` 用户设 256 |
| 文件描述符 | **`RLIMIT_NOFILE`** | 4096 |
| 栈大小 | `RLIMIT_STACK` | 8 MiB |
| 核心转储 | `RLIMIT_CORE` | **0**（禁止 dump，避免写满磁盘） |
| 优先级 | `nice -n +5`（ROS 降低优先级） | 确保 Aether Core 优先 |
| CPU 亲和性 | `taskset` 将 ROS 绑定到 CPU 1 | 保留 CPU 0 给 Aether Core |

**实施位置**：`aether-ros-agent` 在 `fork` 后、`exec` 前调用 `setrlimit()`，
并使用 `prctl(PR_SET_PDEATHSIG, SIGTERM)` 确保 agent 死亡时子进程退出。

> **注意**：`RLIMIT_NPROC` 是**按 UID 全局**的，不是按进程树。因此所有 ROS 节点共享
> 同一个 `ros` UID 的配额——这既是优点（限制 ROS 总进程数）也是缺点（单个失控节点
> 可能耗尽配额影响其他节点）。**该权衡需在实测中验证。**

### 阶段 2：**cgroups v2 内存限制**（需挂载，**内核已支持**）

前提：`CONFIG_MEMCG=y`（✅ 已有）。

```text
# 需要在 fstab 或 init 脚本中挂载：
cgroup2 /sys/fs/cgroup cgroup2 nosuid,nodev,noexec 0 0

# 创建子组
mkdir -p /sys/fs/cgroup/aether-ros
echo 300M > /sys/fs/cgroup/aether-ros/memory.max
echo 0    > /sys/fs/cgroup/aether-ros/memory.swap.max
# 将 ROS 进程加入
echo <pid> > /sys/fs/cgroup/aether-ros/cgroup.procs
```

**可用能力**：内存上限、内存统计、OOM 优先级（`memory.oom.group`）。
**不可用能力**：CPU 配额、进程数限制、冻结（对应内核选项未启用）。

### 阶段 3：**内核配置补充**（需授权修改 `linux.config`）

若要启用完整 cgroups v2 能力，需增加：

```text
CONFIG_CFS_BANDWIDTH=y      # CPU 配额 cpu.max
CONFIG_CGROUP_PIDS=y        # 进程数限制 pids.max
CONFIG_CGROUP_FREEZER=y     # 冻结能力
```

**影响评估**：这些选项增加内核体积很小（估计 <20 KiB，**ASSUMPTION，未实测**），
且对现有功能无影响。**建议在 AEOS-003 实施阶段一并启用**，以换取完整的资源隔离能力。

> **但必须注意**：任务书要求"资源限制不能反过来损害 Aether Core 的基本响应能力"。
> 因此 **Aether Core 不应放入受限 cgroup**，只有 ROS 放入。

---

## 4. 各资源手段的适用性评估

| 需求（任务书 B4） | 手段 | 当前可用 | 说明 |
|---|---|---|---|
| **cgroups v2** | cgroup2 挂载 | ⚠️ 需挂载 | 内核支持，未挂载 |
| **CPU 配额** | `cpu.max` | ❌ **不可用** | 需 `CFS_BANDWIDTH` |
| **内存限制** | `memory.max` | ✅ 内核支持 | 需挂载 cgroup2 |
| **进程数量限制** | `pids.max` / `RLIMIT_NPROC` | ⚠️ pids 不可用；rlimit 可用 | rlimit 是按 UID |
| **文件描述符限制** | `RLIMIT_NOFILE` | ✅ **可用** | 立即可用 |
| **OOM 行为** | `memory.oom.group` / `oom_score_adj` | ⚠️ 需 cgroup | 部分可用 |
| **进程优先级** | `nice` | ✅ **可用** | 立即可用 |
| **CPU affinity** | `taskset` | ✅ **可用** | 立即可用 |
| **进程退出与重启策略** | `aether-runtime` 监督器 | ✅ **已有** | AEOS-002 已实现 |

---

## 5. 与 Aether Core 的保护关系（关键要求）

任务书明确："**资源限制不能反过来损害 Aether Core 的基本响应能力**"。

设计要点：

| 措施 | 说明 |
|---|---|
| **Aether Core 不受 ROS 资源限制** | `aetherd` 不放入 ROS 的 cgroup/rlimit 域 |
| **CPU 优先级隔离** | `aetherd` 与 TUI 优先级高于 ROS（ROS `nice +5` 甚至 `+10`） |
| **CPU 亲和性隔离** | ROS 绑定 CPU 1；`aetherd`/TUI 优先 CPU 0 |
| **内存隔离** | ROS 的 `memory.max` 不影响 `aetherd` 的内存分配 |
| **OOM 保护** | 为 `aetherd` 设置低 `oom_score_adj`（-500），使其不易被 OOM 杀死 |
| **IPC 超时** | 已有 `read_timeout`/`request_timeout_ms`（FACT，AEOS-002） |
| **TUI 独立于 ROS** | TUI 只依赖 `aetherd`，**不依赖 ROS**（FACT，AEOS-002 架构） |

---

## 6. 待验证事项（TO_VERIFY）

1. 挂载 cgroup2 后 `memory.max` 的实际生效行为
2. `RLIMIT_NPROC` 按 UID 全局限制对多 ROS 节点的影响
3. 增加 `CFS_BANDWIDTH`/`CGROUP_PIDS`/`CGROUP_FREEZER` 后的内核体积增量
4. `taskset` 在 2 vCPU 环境下的实际效果（当前 QEMU 只有 2 vCPU）
5. OOM killer 在 `memory.max` 下的实际选择顺序

> 已关闭：镜像 cgroup2 挂载状态已由 `BR2_PACKAGE_CGROUPFS_V2_MOUNT` 未设置静态确认（§1.4）。

---

## 7. 实施所需授权

| # | 授权 | 说明 |
|---|---|---|
| R1 | 允许修改 `linux.config` 增加 CFS_BANDWIDTH/CGROUP_PIDS/CGROUP_FREEZER | 需重建内核 |
| R2 | 允许在 `fstab`/init 脚本中挂载 cgroup2 | 写文件 |
| R3 | 允许 `aether-ros-agent` 实现 rlimit/affinity | 新源码 |
| R4 | 重建镜像并实测隔离效果 | 构建 |

---

*本设计基于实测内核配置；未修改内核配置、未挂载 cgroup。所有"建议"待授权实施。*
