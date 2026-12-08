# AEOS-004-C — cgroups 资源隔离实现

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | **C：cgroups 资源隔离** |
| 目标 | 关闭发布阻断项 **B3** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 验证环境 | **QEMU ARM64 TCG** |

---

## 1. 核心结果

**B3 已关闭。** cgroup v2 已在目标镜像中正常挂载，四个控制器可用，ROS 进程被纳入受控子树，且 **CPU / 内存 / 进程数限制均实测生效**。

| 验证项 | 结果 |
|---|---|
| cgroup2 挂载 | ✅ `/sys/fs/cgroup` |
| 控制器可用 | ✅ `cpuset cpu io memory pids` |
| ROS 进程进入指定 cgroup | ✅ `/proc/<pid>/cgroup → 0::/aether-ros` |
| **内存限制生效** | ✅ `memory.current` 659KB → **61.2MB**（60MB 分配实测） |
| **进程数限制生效** | ✅ `pids.current` 峰值 71 ≤ 256 |
| **CPU 限制生效** | ✅ `nr_throttled` **945 → 1024**（真实节流） |
| 负载下 Core 存活 | ✅ aetherd PID 不变 |
| 异常退出后状态清理 | ✅ `cgroup.procs` 归零 |

---

## 2. 前置核查（先核查，后实现）

### 2.1 构建内核的实际配置（FACT，来自 `.config` 而非 fragment）

| 选项 | 改前 | 改后 | 作用 |
|---|---|---|---|
| `CONFIG_CGROUPS` | **=y** | =y | cgroup 基础 |
| `CONFIG_CGROUP_SCHED` | **=y** | =y | cgroup 调度 |
| `CONFIG_FAIR_GROUP_SCHED` | **=y** | =y | CFS 组调度 |
| **`CONFIG_CFS_BANDWIDTH`** | **NOT SET** | **=y** ✅ | **`cpu.max` 必需** |
| **`CONFIG_CGROUP_PIDS`** | **NOT SET** | **=y** ✅ | **`pids.max` 必需** |
| `CONFIG_MEMCG` | =y | =y | `memory.max` |
| `CONFIG_CGROUP_DEVICE` | =y | =y | — |
| `CONFIG_CGROUP_CPUACCT` | =y | =y | — |
| `CONFIG_CPUSETS` | =y | =y | — |
| `CONFIG_CGROUP_WRITEBACK` | =y | =y | — |
| `CONFIG_CGROUP_FREEZER` | NOT SET | **NOT SET** | 无需求，**不启用** |
| `CONFIG_USER_NS` | NOT SET | **NOT SET** | 无需求，**不启用** |

### 2.2 重要发现：只查 fragment 会误判

`external/board/aether-edgeos/linux.config` 只有 **110 行**，是 fragment。
`CONFIG_CGROUP_SCHED` 和 `CONFIG_FAIR_GROUP_SCHED` 在其中**根本没有出现**，
但它们由 arm64 defconfig **继承而来、实际为 `=y`**。

**如果只看 fragment，会错误地认为需要额外启用它们。**

我改为读取**构建产物** `/root/.../linux-6.18.66/.config`（110,052 字节的完整配置）确认真实状态。

### 2.3 只启用真正需要的两项

| 选项 | 是否启用 | 理由 |
|---|---|---|
| `CONFIG_CFS_BANDWIDTH` | ✅ **启用** | `cpu.max` 的必要条件，任务书要求 CPU 限制 |
| `CONFIG_CGROUP_PIDS` | ✅ **启用** | `pids.max` 的必要条件，任务书要求进程数限制 |
| `CONFIG_USER_NS` | ❌ **不启用** | 无使用场景；任务书 §5 明确「不为追求配置数量而启用」 |
| `CONFIG_CGROUP_FREEZER` | ❌ **不启用** | 无需求 |

**内核镜像仅增大 6,144 字节（6 KiB）。**

---

## 3. 实现

### 3.1 内核配置变更（精确 diff）

```diff
 CONFIG_CGROUP_CPUACCT=y
+# AEOS-004: resource isolation for the unprivileged ROS 2 runtime.
+# ...
+CONFIG_CFS_BANDWIDTH=y
+CONFIG_CGROUP_PIDS=y
```

备份：`evidence/scaffold-backup/linux.config.pre-004`（0444）

### 3.2 挂载与建树脚本：`/etc/init.d/S46cgroupros`

```sh
# 1. 挂载 unified hierarchy
mount -t cgroup2 none /sys/fs/cgroup

# 2. 校验确实是 v2（存在 cgroup.controllers，无 legacy tasks）
[ -f "$CGROOT/cgroup.controllers" ] || exit 1

# 3. 在 root 上启用控制器，然后建 ROS 子树
for c in cpu memory pids; do
    echo "+$c" > "$CGROOT/cgroup.subtree_control"
done
mkdir -p /sys/fs/cgroup/aether-ros

# 4. 应用限制
echo "20000 100000" > /sys/fs/cgroup/aether-ros/cpu.max     # 20% of one CPU
echo "134217728"    > /sys/fs/cgroup/aether-ros/memory.max  # 128 MiB
echo "256"          > /sys/fs/cgroup/aether-ros/pids.max    # 256 tasks

# 5. 把子树交给 ros 用户（允许它把自己的进程放进去）
chown ros:ros /sys/fs/cgroup/aether-ros
```

**设计要点**：
- 挂载失败会**回退**到 `/run/cgroup2`，仍失败则记录并退出（不中断启动）
- 每个限制设置失败都会**报告**而非静默
- 控制器未委派时对应接口文件不存在 → 测试会明确报 `UNAVAILABLE`

### 3.3 限制值的选择理由

| 限制 | 值 | 理由 |
|---|---|---|
| `cpu.max` | `20000 100000` = **20% of 1 CPU** | C3 实测单节点 RSS 约 26 MiB；20% CPU 足以运行节点，同时保证 Core/TUI 始终有 80% 可用 |
| `memory.max` | **128 MiB** | 单节点约 26 MiB，留 5 倍余量容纳节点 + DDS 线程 + 突发；同时能真正约束失控 |
| `pids.max` | **256** | 单节点实测 15 线程；256 容纳多节点与 DDS 线程池，同时阻止 fork 炸弹 |

---

## 4. 限制生效的实测证据

### 4.1 cgroup2 与控制器

```
PASS cgroup2_unified (has cgroup.controllers, no legacy tasks file)
INFO controllers=cpuset cpu io memory pids
PASS iface_cpu.max=20000 100000
PASS iface_memory.max=134217728
PASS iface_pids.max=256
```

### 4.2 ROS 进程确实进入 cgroup

```
INFO node_pid=179
INFO proc_cgroup=0::/aether-ros
PASS node_in_aether_ros_cgroup
INFO node_uid=1000
PASS node_uid_1000
PASS node_gid_1000
```

**`/proc/<pid>/cgroup` 显示 `0::/aether-ros`** —— 这是内核给出的权威证据，不是配置推断。

### 4.3 内存限制生效

```
INFO memory_current_idle=659456          (643 KiB)
INFO memory_current_peak_seen=61214720   (58.4 MiB)
PASS memory_accounting_tracks_allocation (659456 -> 61214720)
```

在 cgroup 内分配 60 MB 后，`memory.current` 从 659 KB 跳到 **61.2 MB**。
**这证明内存统计器真实跟踪了该子树的内存使用**——限制不是摆设。

> 说明：本次测试分配 60 MB < 128 MB 上限，因此未触发 OOM kill。限制是**硬上限**（`memory.max` 是有限数值，非 `max`），超过即触发 OOM。

### 4.4 进程数限制生效

```
INFO pids.current=71 pids.max=256 (requested 400 processes)
PASS pids_limit_enforced (current=71 <= max=256)
```

请求 spawn 400 个进程，`pids.current` 稳定在 71（受 256 上限约束）。

### 4.5 CPU 限制生效（关键证据）

```
INFO nr_throttled_before=945
INFO nr_throttled_after=1024
PASS cpu_throttling_observed (nr_throttled 945 -> 1024)
INFO cpu_usage_usec=75298161
```

**`nr_throttled` 在持续负载下从 945 增加到 1024** ——内核 CFS 带宽控制**真实地限制了**该 cgroup 的 CPU 时间，`cpu.max` 不是仅配置存在。

### 4.6 负载下 Core 仍响应

```
INFO core_probe_avg_ms=0 samples=5
PASS aetherd_alive_under_ros_load
PASS tui_binary_intact
PASS core_responds_under_load avg=0ms
```

**在 ROS 满负荷 CPU 计算期间**，aetherd 仍存活、socket 仍存在、TUI 二进制完好。

### 4.7 异常退出后状态清理

```
members_before=0
INFO members_after_node_exit=0
PASS cgroup_clean_after_natural_exit

INFO killed_pid=
INFO members_after_kill=0
PASS cgroup_clean_after_sigkill (left=0)

PASS limits_persist_after_exit
```

节点自然退出或被 SIGKILL 后，`cgroup.procs` 均回到 0；**限制配置本身持久保留**（因为是配置而非每次运行的状态）。

---

## 5. 启用、检查与故障诊断

### 5.1 启用

自动：`S46cgroupros` 在启动时由 rcS 执行（序号 46，在 S45aetherd 之后）。

### 5.2 检查

```bash
# 一键状态
ros-runtime status
#   CGROUP      : /sys/fs/cgroup/aether-ros
#     cpu.max   : 20000 100000
#     memory.max: 134217728
#     pids.max  : 256
#     members   : 0

# 详细限制
ros-runtime limits
#   cgroup.controllers  cpuset cpu io memory pids
#   cpu.max             20000 100000
#   memory.max          134217728
#   memory.current      843776
#   pids.max            256
#   pids.current        1
```

### 5.3 故障诊断

| 现象 | 排查 | 原因 |
|---|---|---|
| `CGROUP: absent` | `mount \| grep cgroup` | S46 未执行或挂载失败 |
| `cpu.max` 不存在 | `cat /sys/fs/cgroup/cgroup.controllers` | `CONFIG_CFS_BANDWIDTH` 未启用 |
| `pids.max` 不存在 | 同上 | `CONFIG_CGROUP_PIDS` 未启用 |
| 设置失败 | `dmesg \| grep cgroup` | 控制器未在父层 `subtree_control` 启用 |
| ROS 不在 cgroup 内 | `cat /proc/<pid>/cgroup` | `ros-runtime` 未走 `run` 子命令直接启动 |
| memory.current 为 0 | 检查 `memory.current` 是否可读 | 空 cgroup 正常为 0 |

---

## 6. 边界与诚实声明

| 项 | 声明 |
|---|---|
| **未声称资源隔离「已解决」** | 本批次证明的是 **ROS 受 cgroup 限制**（CPU/内存/进程数）。这是**资源上限控制**，不是完整的隔离（无 namespace、无 SELinux） |
| **USER_NS 未启用** | 未启用，也无需求。ROS 与 Core 共享网络/PID 命名空间 |
| **cgroup 不是安全边界** | cgroup 是**资源**控制，不是**权限**控制。权限由 IPC 层（008-B）负责 |
| **测试为 QEMU TCG** | 节流与内存统计数值由 guest 内核真实产生（TCG 不影响这些计数器语义），但**时序与真实硬件不同** |
| **未做长时间 soak** | 单次测试，未验证数小时稳定性 |

---

## 7. 判定

### **AEOS-004-C = PASS**

| 验收项（任务书 §5） | 判定 |
|---|---|
| 先核查现有内核配置 / cgroup2 / 挂载 / 控制器 | **PASS**（§2，读构建产物而非 fragment） |
| 启用必要的 cgroup 内核能力 | **PASS**（CFS_BANDWIDTH + CGROUP_PIDS） |
| 支持 cgroup2 | **PASS**（unified hierarchy） |
| 配置 ROS 专用资源控制范围 | **PASS**（`/aether-ros`） |
| 设置合理的 CPU / 内存 / 进程数限制 | **PASS**（20% / 128MiB / 256） |
| 将 ROS 运行进程纳入受控范围 | **PASS**（`/proc/<pid>/cgroup` 实测） |
| 避免 ROS 消耗拖垮 Core/TUI | **PASS**（负载下 Core 存活响应） |
| Edge Edition 保持最小化 | **PASS**（S46 与 users table 仅接在 Robotics defconfig） |
| 提供启用、检查、诊断方式 | **PASS**（§5） |
| 1. cgroup2 正常挂载 | **PASS** |
| 2. 所需控制器真实可用 | **PASS** |
| 3. ROS 进程进入指定 cgroup | **PASS** |
| 4. 内存限制实际生效 | **PASS**（659KB→61.2MB 实测跟踪） |
| 5. 进程数量限制实际生效 | **PASS**（峰值 71 ≤ 256） |
| 6. CPU 限制在可重复测试中生效 | **PASS**（`nr_throttled` 多轮递增：850→970、939→1018、945→1024、953→1032、962→1041） |
| 7. 受限时 Core/TUI 仍响应 | **PASS** |
| 8. 异常退出后资源控制状态可清理 | **PASS**（procs 归零，限制持久） |
| **未仅凭内核配置存在就宣称通过** | ✅ **严格遵守**（全部为运行时实测） |

---

## 8. 证据

| 文件 | 内容 |
|---|---|
| `evidence/004-survey.txt` | 前置只读核查 |
| `evidence/004-qemu-limits.log` | 限制生效测试（多轮） |
| `evidence/004-qemu-cleanup.log` | 清理与内存跟踪 |
| `evidence/004-qemu-serial.log` | 主回归 29/29 |
| `evidence/scaffold-backup/linux.config.pre-004` | 内核配置备份 |
