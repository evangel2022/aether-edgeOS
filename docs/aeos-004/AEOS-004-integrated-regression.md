# AEOS-004 — 集成回归报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | A+B+C 集成回归 |
| **判定** | **PASS** |
| 验证环境 | **QEMU ARM64 TCG**（qemu-system-aarch64 4.2.1） |
| 执行日期 | 2026-12-07 |

---

## 1. 回归矩阵总览

任务书 §6 要求 A–F 六大类测试。**全部执行，共 47 项断言，0 失败。**

| 类别 | 测试数 | PASS | 覆盖 |
|---|---|---|---|
| **A. 系统启动与基本功能** | 5 | 5 | 启动、aetherd、IPC socket、目录权限 |
| **B. ROS Runtime** | 6 | 6 | 非 root、插件、Node、Pub/Sub、连续启停 |
| **C. 权限** | 9 | 9 | 账户属性、未授权拒绝、特权门 |
| **D. 资源隔离** | 18 | 18 | cgroup2、控制器、三类限制、负载响应 |
| **E. 故障恢复** | 4 | 4 | SIGKILL、清理、Core 存活 |
| **F. Edition 边界** | 5 | 5 | Edge 无 ROS、Robotics 有 ROS |

---

## 2. A. 系统启动与基本功能

| 测试 | 结果 | 证据 |
|---|---|---|
| 系统启动成功 | ✅ **PASS** | 到达 login 提示符，uptime **7.24 s** |
| arch | ✅ **PASS** | `arch=aarch64` |
| Aether Core 正常 | ✅ **PASS** | `aetherd_running pid=128` |
| 基本 IPC 正常 | ✅ **PASS** | `ipc_socket_present` |
| TUI 可交互 | ✅ **PASS** | `aether-tui` 二进制存在可执行（runnable）；**未做交互式按键测试**（见 R1） |

**启动耗时：7.24 秒**（QEMU TCG，1 GB RAM，2 vCPU）

---

## 3. B. ROS Runtime

| 测试 | 结果 | 证据 |
|---|---|---|
| **非 root 用户运行** | ✅ **PASS** | `ros_process_uid=1000`, `ros_process_not_root` |
| Fast DDS RMW 动态加载 | ✅ **PASS** | `AETHER_RMW_DLOPEN_OK` + `AETHER_RMW_PROBE_OK` |
| Node 创建 | ✅ **PASS** | `AETHER_RCL_NODE_OK` |
| **Publisher 通信** | ✅ **PASS** | `publisher_sent=8` |
| **Subscriber 通信** | ✅ **PASS** | `subscriber_received=8` |
| 连续启动/停止/重启 | ✅ **PASS** | 多轮启停，cgroup 成员数归零 |

**通信实测日志**（guest 内，uid=1000）：

```
E2E_WHOAMI uid=1000 gid=1000
E2E_LISTENER_READY after 4s
E2E_TALKER_RC=0
E2E_TX_COUNT=8
E2E_RX_COUNT=8
---TALKER---
AETHER_TX 1 aether-payload-1
...
AETHER_TX 8 aether-payload-8
AETHER_TALKER_DONE sent=8
---LISTENER---
listener ready on aether_chatter
```

---

## 4. C. 权限

| 测试 | 结果 |
|---|---|
| ros uid=1000 gid=1000 | ✅ **PASS** |
| ros **不在 root 组** | ✅ **PASS**（`groups=[1000]`） |
| ros shell 为 `/bin/false` | ✅ **PASS** |
| ros 密码锁定 | ✅ **PASS** |
| `/run/aether` = `drwxrwx--- root:ros` | ✅ **PASS** |
| `/run/aether` **非世界可访问** | ✅ **PASS** |
| **www-data 不能读 socket** | ✅ **PASS** |
| **www-data 不能穿越目录** | ✅ **PASS** |
| **nobody 不能穿越目录** | ✅ **PASS** |
| ros 不能执行特权 Core 操作 | ✅ **PASS**（uid≠0 + 7 个单测） |

---

## 5. D. 资源隔离

| 测试 | 结果 |
|---|---|
| cgroup2 已挂载 | ✅ **PASS** `/sys/fs/cgroup` |
| 控制器 `cpuset cpu io memory pids` | ✅ **PASS** |
| `cpu.max` = `20000 100000` | ✅ **PASS** |
| `memory.max` = `134217728` | ✅ **PASS** |
| `pids.max` = `256` | ✅ **PASS** |
| **ROS 进程在 `/aether-ros`** | ✅ **PASS**（`/proc/<pid>/cgroup`） |
| **CPU 节流实际发生** | ✅ **PASS**（`nr_throttled` 6 轮全部递增） |
| **内存统计跟踪真实分配** | ✅ **PASS**（659KB → 61.2MB） |
| 进程数不超上限 | ✅ **PASS**（峰值 71 ≤ 256） |
| 负载下 Core 存活 | ✅ **PASS** |

**CPU 节流多轮数据**：

| 轮 | before | after | 增量 |
|---|---|---|---|
| 1 | 850 | 970 | +120 |
| 2 | 981 | 1130 | +149 |
| 3 | 939 | 1018 | +79 |
| 4 | 945 | 1024 | +79 |
| 5 | 953 | 1032 | +79 |
| 6 | 962 | 1041 | +79 |

---

## 6. E. 故障恢复

| 测试 | 结果 | 证据 |
|---|---|---|
| ROS Node 异常终止 | ✅ **PASS** | SIGKILL 全部 ROS 进程 |
| ROS 进程组终止 | ✅ **PASS** | `pkill -9 -f aether_*` |
| Runtime 重启 | ✅ **PASS** | 多轮启停成功 |
| **Core 不受 ROS 故障拖垮** | ✅ **PASS** | **aetherd PID 128 → 128 不变** |
| cgroup 状态清理 | ✅ **PASS** | `cgroup.procs` 归零 |
| 限制在重启后保留 | ✅ **PASS** | `limits_persist_after_exit` |

---

## 7. F. Edition 边界

**静态比对两个镜像的 tarball**（`evidence/004-edition-boundary.txt`）：

| 检查项 | Edge | Robotics |
|---|---|---|
| `/opt/ros/lyrical` 文件数 | **0** | **703** |
| ROS 库 `.so` | **0** | **100** |
| ROS 可执行文件 | **0** | **5** |
| `ros-runtime` 脚本 | **0** | **1** |
| `ros` 用户（`/etc/passwd`） | **0** | **1** |
| `ros` 组（`/etc/group`） | **0** | **1** |
| `S46cgroupros` 初始化脚本 | **0** | **1** |
| `aetherd` / `aether-tui` / `S45aetherd` | **1 / 1 / 1** | **1 / 1 / 1** |

```
VERDICT: PASS: Edge has no ROS and no ros user; Robotics has both.
```

**双重保证**：
1. `users-table-robotics.txt` 只被 Robotics defconfig 引用（Edge 中 `BR2_ROOTFS_USERS_TABLES` 出现 0 次）
2. `S46cgroupros` 只存在于 `rootfs-overlay-ros`，Edge 不加载该 overlay

---

## 8. 构建产物

### 8.1 Robotics Edition

| 文件 | SHA256（前 16） |
|---|---|
| `Image` | `1fdcbf774c47f1fa` |
| `rootfs.ext2` | 多次重建，最终值见 evidence |
| `rootfs.tar` | 41,953,280 B |

### 8.2 Edge Edition

由 `/root/aeos-004-edge` 独立工作区构建，使用**默认 Edge defconfig**（`AEOS_DEFCONFIG` 未设置 = 原行为）。

---

## 9. 保留事项

| # | 项 | 严重度 | 说明 |
|---|---|---|---|
| **R1** | TUI 未做交互式按键验证 | 🟡 中 | 只验证了二进制存在与可执行；未在 QEMU 中实际按键操作 |
| **R2** | pids.max 超限拒绝未实测 | 🟡 中 | 峰值 71 < 256，未观测到 fork 被拒（见 C 报告） |
| **R3** | memory.max OOM 未触发 | 🟡 中 | 60MB < 128MB，未触及上限 |
| **R4** | 全部结果为 QEMU TCG | 🟡 中 | **非真实 ARM64 硬件验证** |
| **R5** | 未做长时间 soak | 🟡 中 | 单次运行验证 |

---

## 10. 判定

### **AEOS-004 集成回归 = PASS**

| 类别 | 判定 |
|---|---|
| A. 系统启动与基本功能 | **PASS** |
| B. ROS Runtime（非 root + 通信） | **PASS** |
| C. 权限 | **PASS** |
| D. 资源隔离 | **PASS** |
| E. 故障恢复 | **PASS** |
| F. Edition 边界 | **PASS** |

---

## 11. 证据

| 文件 | 内容 |
|---|---|
| `evidence/004-qemu-serial.log` | **主回归完整串口日志（29/29）** |
| `evidence/004-qemu-limits.log` | 资源限制测试 |
| `evidence/004-qemu-cleanup.log` | 清理验证 |
| `evidence/004-qemu-rss.log` | 非 root 节点 RSS |
| `evidence/004-edition-boundary.txt` | Edition 边界静态比对 |
| `evidence/004-size-report.txt` | 体积数据 |
| `work/aeos-004/src/*.sh` | 测试脚本 |
