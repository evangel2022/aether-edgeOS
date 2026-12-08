# AEOS-003-AB — 最终报告

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A（ROS 2 兼容性审计）+ AEOS-003-B（非 root 权限设计） |
| 执行模式 | **READ-ONLY AUDIT** |
| 执行日期 | 2026-12-02 |
| 执行引擎 | DeepSeek Harness（唯一引擎，未调用 Codex，未切换） |
| 证据访问日期 | 2026-12-02 |
| **最终状态** | **PASS_WITH_RESERVATIONS** |

> **本任务完成不代表 ROS 2 已经集成，也不代表获得真实 ARM64 硬件验证。**
> 本轮未构建任何 ROS 组件、未测量任何 DDS 性能、未创建任何账户、未修改任何系统配置。

---

## 0. 判定说明

| 判定 | 是否适用 | 理由 |
|---|---|---|
| PASS | ❌ | 存在 3 个硬阻塞（Python 版本、ament/colcon 缺失、rosidl 交叉生成），且本轮为审计而非集成 |
| **PASS_WITH_RESERVATIONS** | ✅ **采用** | 审计任务本身**已完整交付且结论有据**；但审计揭示的重大约束使"ROS 可立即集成"**不成立**，需决策与授权后才能继续 |
| FAIL | ❌ | 审计目标已达成，无造假、无跳过、无越界 |
| BLOCKED | ❌ | 审计可继续推进，阻塞点在于**需要授权才能实施**，而非无法得出结论 |

**PASS_WITH_RESERVATIONS 的具体含义**：
- 审计范围完整覆盖任务书要求（A1–A6、B1–B6）
- 所有结论可追溯到证据（58 项本地证据 + 11 项外部资料）
- **但**：ROS 2 在本项目上的可行性**受限于 3 个必须先解决的硬阻塞**
- **且**：引入普通用户前必须先修复 SUID 提权面（本轮新发现）

---

## 1. 直接回答任务书 §8 的 8 个问题

### Q1：ROS 2 Lyrical 是否适合当前 Buildroot 基线？

**答：适合作为目标发行版，但必须明确承认"非支持平台"身份，且不能立即集成。**

| 维度 | 结论 | 依据 |
|---|---|---|
| 发行版本身 | ✅ **适合**——LTS 至 2031-05，最新生态 | FACT [W3] |
| arm64 架构 | ✅ 受支持（但仅在 Ubuntu Resolute 上为 Tier 1） | FACT [W2] |
| **Buildroot 平台** | ❌ **不在官方支持列表**（连 Tier 3 都没有；OpenEmbedded 才是 Tier 3） | FACT [W2] |
| 语言要求 | ✅ C++20 / C17 / Python 3.12–3.14 —— Aether 的 GCC 14.3 满足 C++20 | FACT [W2] + 本地实测 |
| Python 版本 | ⚠️ Buildroot 只有 **3.14.5**，处于支持**上界**，无法降到 3.12 对齐 Noble | FACT |
| CMake | ✅ Buildroot 4.2.3 与 Resolute 参考**精确一致** | FACT |

**结论**：Lyrical 是**正确的目标**，但属于"从源码构建的非支持平台"路径，
所有问题由项目自行承担，**不得对外宣称"ROS 2 官方支持"**。

---

### Q2：哪些依赖是最大阻塞点？

**答：4 个 P0 阻塞，前 3 个是"缺失基础设施"，第 4 个是"架构性难题"。**

| # | 阻塞 | 性质 | 证据 |
|---|---|---|---|
| **B1** | **`python-empy` 缺失** | 无包 | `ls package/python-empy` → absent（FACT） |
| **B2** | **`ament_cmake` + `ament_package` 缺失** | 无包（约 20 个子包） | `ls package \| grep ament` → 空（FACT） |
| **B3** | **`colcon` 全生态缺失** | 无包 | 同上；`python-colcon-*`/`rosdistro`/`rosdep`/`vcstool` 全缺（FACT） |
| **B4** | **`rosidl` 交叉编译** | 架构性：构建期需执行**目标架构** Python 代码生成器 | ROS 构建机制（FACT） |

**次要阻塞**：

| 依赖 | 状态 |
|---|---|
| Fast CDR / Fast DDS / Cyclone DDS | **全部无包**（FACT） |
| console_bridge | 无包 |
| Boost | 有包（1.83.0）但**未启用** |
| Python3 | 有包（3.14.5）但**未启用** |

**最大阻塞是 B2+B3**：不是"缺几个依赖"，而是**整个 ROS 构建基础设施不存在**。
在 Buildroot 中从零实现 ament/colcon 意味着 30–60 个新包。

---

### Q3：应采用哪种 ROS 2 交叉构建方式？

**答：推荐【方案 2】——Buildroot 工具链 + sysroot 驱动的 colcon 交叉构建，
并以【方案 1】子集作为长期收敛目标。**

| 方案 | 可重复性 | 工具链一致性 | 依赖管理 | 维护成本 | 推荐 |
|---|---|---|---|---|---|
| 方案 1：BR 原生包 | 🟢 最强 | 🟢 最强 | 🔴 最难 | 🔴 最高 | 长期目标 |
| **方案 2：BR 工具链 + colcon** | 🟡 中 | 🟢 强 | 🟢 好 | 🟡 中 | ✅ **首选** |
| 方案 3：独立工作空间 | 🟡 中 | 🔴 弱 | 🟢 好 | 🟢 低 | ❌ ABI 风险高 |

**核心理由**：
1. **绕过 ament/colcon 缺失**（B2/B3）——直接用 ROS 官方构建系统
2. **满足 rosidl 目标侧生成**（B4）——colcon 的 toolchain file 机制可在 host 运行生成器
3. **保证 ABI 一致**——强制 `CMAKE_SYSROOT` 指向 Buildroot sysroot
4. **贴近上游**——得不到官方支持时，最小改动路径风险最低

**实施路径**（分 3 阶段）：
- **R1 最小验证**：rcutils → rcl → rclcpp → fastcdr → FastDDS → rmw_fastrtps_cpp → rosidl → std_msgs，跑通 talker/listener
- **R2 完整 Runtime**：+ rclpy、ros2cli、launch、tf2、lifecycle、参数管理
- **R3 收敛**：稳定包迁移为 BR2_EXTERNAL 原生 package

详见 [`AEOS-003-A-build-strategy.md`](AEOS-003-A-build-strategy.md)。

---

### Q4：Fast DDS 与 Cyclone DDS 应如何进入后续实测？

**答：Fast DDS 作为首个 RMW，Cyclone DDS 必须并行验证以证明 RMW 可替换。**

| 决策 | 内容 |
|---|---|
| **阶段 1 RMW** | **Fast DDS 3.6.x**——Lyrical 默认、内置 SHM（无需 root 守护进程）、纯 Apache-2.0、有 Discovery Server |
| **阶段 2 必须并行** | **Cyclone DDS 11.0.x**——依赖更少、许可证可选 BSD-3 |
| **架构约束** | 管理层**不得直接链接 DDS API**，只经 `rcl`/`ros2` CLI；DDS 由 `RMW_IMPLEMENTATION` 切换 |

**关键发现**：Cyclone DDS 若要用共享内存需 **iceoryx**（需 root 的 RouDi 守护进程），
这与"ROS 全非 root"目标冲突。Fast DDS 内置 SHM 无此问题。**这是选择 Fast DDS 为首个 RMW 的决定性理由之一。**

**必须实测的 10 项**（全部 TO_VERIFY）：单节点 RSS、发现时间、小消息延迟、
大消息吞吐、多节点并发（10/50/100）、断网恢复、SHM vs 网络对比、Domain 隔离、
网卡绑定验证。**两套 DDS 都要测**，否则无法证明抽象未被绑定。

详见 [`AEOS-003-A-dds-comparison.md`](AEOS-003-A-dds-comparison.md)。

---

### Q5：ROS 是否能完全以非 root 运行？

**答：技术上可以，但当前两个前置条件不满足。**

| 前置条件 | 当前状态 | 结论 |
|---|---|---|
| 需有非 root 账户 | ❌ 镜像中**无** `ros` 用户（FACT，计数 0） | 需新增 |
| 需能访问 Aether IPC | ❌ `/run/aether` 为 `root:root 0770`（FACT） | **阻塞**，需改为 `root:aether` |
| 需能访问设备 | ❌ 无 `robotdev` 组、无 udev（FACT） | 需新增设备组机制 |
| 需非 root 服务启动方式 | ⚠️ BusyBox init 无服务账户概念 | 需 `start-stop-daemon -c ros` |
| **SUID 配置** | 🟡 **`/bin/busybox` SUID 且无 `/etc/busybox.conf`**（本轮新发现） | **应配置 busybox.conf** |

**结论**：ROS **可以**完全非 root 运行，但必须先完成 B2/B3 设计的账户与权限改造。

**关于 SUID 的精确结论（已按源码核实）**：
- `/bin/busybox` 为 SUID，`/etc/busybox.conf` **不存在**（FACT）。
- 无配置时 busybox 走 **fallback suid method**：`BB_SUID_DROP` 类 applet（含 `sh`）
  **主动丢弃**特权，`BB_SUID_REQUIRE` 类（9 个，含 `su`/`passwd`/`crontab`）
  **以 euid=0 运行**。
- 因此 **`busybox sh` 不能直接提权**；但 `su` 成为需 root 口令的提权入口，
  `passwd`/`crontab`（空口令或非 root 可写时）存在间接风险。
- **等级：🟡 中**——建议在引入 `operator` 前配置 `/etc/busybox.conf`，
  但**不构成阻塞**。

详见 [`AEOS-003-B-user-permission-design.md`](AEOS-003-B-user-permission-design.md)。

---

### Q6：Aether Core、TUI 与 ROS 如何实现故障隔离？

**答：四层故障域 + 进程隔离 + IPC 超时 + 资源限制。**

```
故障域 0  关键系统（init / aetherd / 网络 / 串口登录）——永不受 ROS 影响
故障域 1  Aether TUI（operator）——崩溃可重新登录恢复
故障域 2  ROS Runtime（ros 用户）——可独立启停，不依赖也不影响 0/1
故障域 3  单个 ROS 节点——崩溃由 agent 重启
```

**已验证的基础（AEOS-002，FACT）**：
- TUI 退出不影响 `aetherd`（集成测试 13 PASS）
- 服务崩溃自动重启（集成测试 14 PASS）
- 失败单元不影响健康单元（单测 PASS）
- 守护进程缺失时 UI 不冻结（单测 PASS）

**八类故障场景中，7 个等级 🟢/🟡，1 个 🔴**：

| 场景 | 等级 | 原因 |
|---|---|---|
| **内存耗尽** | 🔴 **高** | **无 cgroup 隔离**（`CFS_BANDWIDTH`/`CGROUP_PIDS` 未启用，cgroup2 未挂载），ROS 泄漏可触发全局 OOM 杀掉 aetherd |
| 高 CPU | 🟡 | 有 `nice`+`taskset`，无硬配额 |
| 其余 6 类 | 🟢 | 进程隔离 + agent 监督 |

**同时发现的既有缺口**：`aetherd` 由 `S45aetherd`（sysinit）一次性启动，
**BusyBox init 不会自动重启它**——这是 AEOS-002 遗留的可靠性问题，应在下一阶段修正。

详见 [`AEOS-003-B-fault-boundary-design.md`](AEOS-003-B-fault-boundary-design.md)。

---

### Q7：是否具备进入 AEOS-003 下一阶段的条件？

**答：具备"进入实施准备"的条件，但不具备"直接开始 ROS 集成"的条件。**

| 条件 | 状态 |
|---|---|
| 基线完整、结论有据 | ✅ |
| 阻塞点已识别 | ✅（4 个 P0） |
| 构建方案已推荐 | ✅（方案 2） |
| 权限/隔离方案已设计 | ✅ |
| **Python 3.14 兼容性已解决** | ❌ 未验证 |
| **ament/colcon 方案已定** | ⚠️ 推荐了 colcon 路径，但未验证 |
| **SUID 提权面已修复** | ❌ 未处理 |
| **cgroup 内存隔离已启用** | ❌ 未启用 |

**结论**：可进入下一阶段的**第一项工作是"最小可行性验证"**（R1），
但需先取得 §8 的授权。

---

### Q8：下一阶段需要哪些明确授权？

| # | 授权项 | 用途 | 风险 |
|---|---|---|---|
| **A1** | 下载 ROS 2 源码（`ros2.repos`，预计 >1 GB） | 构建 | 磁盘占用 |
| **A2** | 新增 Buildroot 包（`external/package/*`） | 写文件 | 需评审 |
| **A3** | 启用 Python3/Boost/CMake 目标包并重建镜像 | 改 defconfig | 镜像体积增加 |
| **A4** | 在 WSL 安装 colcon/ament（Python venv） | 构建工具 | 软件安装 |
| **A5** | 修改内核配置（CFS_BANDWIDTH/CGROUP_PIDS/CGROUP_FREEZER） | 资源隔离 | 需重建内核 |
| **A6** | 修改 `post-build.sh` 新增账户/组 | 权限模型 | 安全敏感 |
| **A7** | 修改 `/run/aether` 属组 | IPC 访问 | 安全敏感 |
| **A8** | 审查并收紧 `/etc/busybox.conf`（SUID） | 安全加固 | 可能影响现有功能 |
| **A9** | 新增 `aether-ros-agent` crate | 源码 | — |

**建议授权顺序**：先 A8（安全前置）→ A1/A4（下载与工具）→ R1 最小验证 →
验证通过后再申请 A2/A3/A5/A6/A7/A9。

---

## 2. FACT / ASSUMPTION / TO_VERIFY 汇总

### 2.1 FACT（已验证事实，共 58 项，详见证据清单）

**项目基线**
1. Buildroot **2026.02.3**（released June 16, 2026）
2. Linux 内核 **6.18.66**
3. glibc **2.42**
4. GCC **14.3.0**，支持 C++20（实测编译通过）
5. libstdc++ **6.0.33**，`GLIBCXX_3.4.33` / `CXXABI_1.3.15`
6. BusyBox **1.37.0**
7. Buildroot 的 python3 包版本 **3.14.5**，**当前未启用**
8. 镜像内**无任何 Python**（FACT：`/usr/bin/python*` 不存在）
9. Buildroot CMake **4.2.3**、Ninja **1.13.2**（仅 host）、pkgconf **2.3.0**

**Buildroot 包可用性**
10. **`ament`/`colcon`/`ros*` 包：全部不存在**
11. **`fastcdr`/`fastrtps`/`fastdds`/`cyclonedds`：全部不存在**
12. `python-empy`/`python-catkin-pkg`/`python-colcon-*`/`rosdistro`/`rosdep`/`vcstool`：**全部不存在**
13. `console_bridge`、`tinyxml`(v1)：不存在
14. 已有：openssl 3.6.2、boost 1.83.0、tinyxml2 11.0.0、libyaml 0.2.5、yaml-cpp 0.8.0、log4cxx 1.7.0、spdlog 1.17.0、fmt 12.1.0
15. 已有 Python 包：lark 1.3.1、numpy 2.4.0、pyyaml 6.0.3、packaging 25.0、argcomplete 3.6.3、cryptography 46.0.3 等

**内核能力**
16. cgroups：`CGROUPS`/`CGROUP_SCHED`/`FAIR_GROUP_SCHED`/`CGROUP_CPUACCT`/**`MEMCG`**/`CGROUP_DEVICE`/`CGROUP_WRITEBACK` = y
17. **`CFS_BANDWIDTH`/`CGROUP_PIDS`/`CGROUP_FREEZER` = NOT SET**
18. 命名空间：`NET_NS`/`PID_NS`/`IPC_NS`/`UTS_NS` = y；**`USER_NS` = NOT SET**
19. `SECCOMP`/`SECCOMP_FILTER`/`CPUSETS` = y
20. **cgroup2 不挂载**（`BR2_PACKAGE_CGROUPFS_V2_MOUNT` 未设置）
21. `/dev/shm` = `tmpfs mode=1777`
22. `/etc/securetty` 仅含 `ttyAMA0`

**账户与权限**
23. 镜像中**无 `aether` 用户、无 `ros` 用户**（grep 计数 = 0）
24. **仅 root 设置了口令**（`$5$`），其余账户 `*` 锁定
25. `/run/aether` = `root:root 0770`（运行时创建）
26. `/etc/aether` = `root:root 0755`（**loop 挂载实测确认**）
27. `/root` = `root:root 0700`（同上确认）
28. `/var/lib/aether`、`/home` **不存在**
29. **3 个 SUID 二进制**：`/bin/busybox`、`/bin/ping`、`/usr/bin/clockdiff`
30. 已启动服务：banner/seedrng/syslogd/klogd/sysctl/modules/network/ifplugd/**aetherd**/**crond**
31. `aetherd` 以 `root:root` 运行（`start-stop-daemon -c root:root`）

**IPC 权限（源码级）**
32. 使用 `SO_PEERCRED` 获取对端 uid
33. 获取失败降级为 `uid=u32::MAX`（非特权）
34. `is_privileged()` = `uid == 0`
35. 服务端强制校验（`server.rs:309`）
36. handler 二次断言（`handlers.rs:13`）
37. 特权方法仅 `ServiceStart`/`ServiceStop`/`ServiceRestart`
38. socket 0660、目录 0770、`max_clients=16`、`read_timeout=1500ms`

**AEOS-002 已验证行为**
39. TUI 退出不影响 aetherd（集成 13 PASS）
40. 服务崩溃自动恢复（集成 14 PASS）
41. 失败单元不影响健康单元（单测 PASS）
42. 守护进程缺失 UI 不冻结（单测 PASS）
43. 安全基线 6/6 PASS（认证/telnetd/无明文凭据）

**ROS 2 官方资料（访问 2026-12-02）**
44. Lyrical 是 **LTS，支持至 2031-05**
45. GA 日期 **2026-05-22**；最新补丁 **Patch Release 2 (2026-08-07)**
46. **arm64 仅在 Ubuntu Resolute 为 Tier 1；Ubuntu Noble 为 Tier 3**
47. **OpenEmbedded/Yocto 为 Tier 3**
48. **Buildroot 不在任何 Tier 列表**
49. **"在任何 Tier 3 平台必须从源码构建"（官方原文）**
50. 语言要求：**C++20、C17、Python 3.12–3.14**
51. 依赖参考：CMake 4.2.3(Resolute)、EmPY 4.2.1、OpenSSL 3.5.5、Python 3.14.3、NumPy 2.3.4
52. **默认中间件 `rmw_fastrtps_cpp`（Fast DDS）**
53. 中间件版本：**Fast-DDS 3.6.x、Cyclone DDS 11.0.x**
54. **Fast DDS：Apache-2.0**
55. **Cyclone DDS：EPL-2.0 或 BSD-3-Clause**
56. ROS 官方交叉编译文档**未提供 Buildroot 方案**
57. Fast DDS 最新稳定版 **3.6.1（2026-06-28）**
58. Lyrical 为第 12 个 ROS 2 发行版

### 2.2 ASSUMPTION（合理假设，未验证）

| # | 假设 | 影响 |
|---|---|---|
| A1 | 完整 ROS Runtime 镜像增量约 **+150~400 MiB** | 体积规划 |
| A2 | 新增 Buildroot 包约 **29–60 个** | 工作量估算 |
| A3 | 增加 3 个 cgroup 内核选项的增量 **<20 KiB** | 内核体积 |
| A4 | 900+ UID 段在 Buildroot 骨架无冲突 | 账户设计 |
| A5 | Fast DDS 无架构特定汇编，Cyclone DDS 部分有 | 交叉编译难度 |
| A6 | Cyclone DDS 的 Buildroot 集成成本低于 Fast DDS | DDS 选择 |
| A7 | 真实 ARM64 硬件性能优于 QEMU TCG | 性能预期 |

### 2.3 TO_VERIFY（待验证，**不得当作结论**）

| # | 待验证项 | 阻塞哪个决策 |
|---|---|---|
| T1 | **`empy`/`ament_python` 在 Python 3.14.5 上能否工作** | **整个 ROS 集成可行性** |
| T2 | ROS 核心包是否仍依赖已移除的 `distutils` | 同上 |
| T3 | Fast DDS 3.6 在 glibc 2.42 + GCC 14.3 上编译 | RMW 实现 |
| T4 | Cyclone DDS 11 同上 | RMW 实现 |
| T5 | `rosidl` 交叉编译的可行性与具体工具链文件 | 构建方案 |
| T6 | `/etc/busybox.conf` 内容与 SUID 实际可利用性 | **安全前置** |
| T7 | Fast DDS/Cyclone DDS 全部性能数据（内存/CPU/延迟/吞吐） | DDS 选择 |
| T8 | cgroup2 挂载后 `memory.max` 的实际行为 | 资源隔离 |
| T9 | `RLIMIT_NPROC` 按 UID 全局限制的影响 | 资源隔离 |
| T10 | `aetherd` 崩溃后是否自动重启（疑似缺口） | 可靠性 |
| T11 | Fast DDS 共享内存段是否受 `/dev/shm` 权限约束 | 安全设计 |
| T12 | iceoryx 在非 root 下的可行性 | SHM 方案 |
| T13 | SROS2 与 Buildroot 集成复杂度 | 安全路线 |
| T14 | 多节点并发上限 | 容量规划 |
| T15 | 断网恢复时间 | 鲁棒性 |

---

## 3. 风险登记册

| # | 风险 | 等级 | 说明 | 缓解 |
|---|---|---|---|---|
| **R1** | **非支持平台** | 🔴 高 | Buildroot 不在 ROS 支持列表，问题无上游保障 | 文档明示；自建测试 |
| **R2** | **ament/colcon 缺失** | 🔴 高 | 需 30–60 个新包或改用 colcon 路径 | 推荐方案 2 |
| **R3** | **Python 3.14 上界** | 🔴 高 | 无法降版本；empy 等未验证 | **R1 验证先行** |
| **R4** | **rosidl 交叉生成** | 🔴 高 | 需目标侧 Python 执行 | colcon toolchain file |
| **R5** | **SUID busybox 无配置** | 🟡 中 | `sh` 会 DROP；`su`/`passwd`/`crontab` 以 root 运行且无访问控制 | 配置 `/etc/busybox.conf` |
| **R6** | **无 cgroup 内存隔离** | 🔴 高 | ROS 泄漏可触发全局 OOM 杀 aetherd | 启用内核选项 + 挂载 |
| **R7** | 非 root 无法访问 IPC | 🟡 中 | `/run/aether` 0770 root:root | 改为 `root:aether` |
| **R8** | 无设备访问控制 | 🟡 中 | 无 udev/设备组 | 新增 `robotdev` 组 |
| **R9** | 镜像体积 | 🟡 中 | 预计 +150~400 MiB | 按需裁剪 |
| **R10** | DDS 网络默认暴露 | 🟡 中 | 组播暴露所有网卡 | 网卡绑定 + Discovery Server |
| **R11** | `aetherd` 无自动重启 | 🟡 中 | BusyBox init 不 respawn sysinit 脚本 | 改 inittab respawn |
| **R12** | `/dev/shm` 1777 | 🟡 中 | ROS SHM 跨用户可见 | 收紧权限或禁用 SHM |
| **R13** | 无审计日志 | 🟢 低 | 越权不可追溯 | 增加审计 sink |
| **R14** | crond 默认启用 | 🟢 低 | 非必需面 | Robotics Edition 可关闭 |
| **R15** | PyPI 镜像依赖 | 🟢 低 | 构建依赖网络镜像 | 使用可复现 tarball |

---

## 4. 未完成事项

| # | 事项 | 原因 |
|---|---|---|
| U1 | 未构建任何 ROS 包 | 任务书禁止完整 ROS 构建 |
| U2 | 未测量任何 DDS 性能 | 需先构建 |
| U3 | 未验证 Python 3.14 兼容性 | 需安装/构建（超出只读授权） |
| U4 | 未创建账户 | READ-ONLY |
| U5 | 未修改内核/配置/镜像 | READ-ONLY |
| U6 | 未获取 ROS 仓库精确 commit | 禁止 Git 写操作 |
| U7 | REP-2000 全文未获取 | web_fetch 超时（核心结论已由 supported-platforms 页覆盖） |

---

## 5. 下一阶段入口条件（Gate Criteria）

在开始 ROS 集成**之前**，必须**全部**满足：

| # | 条件 | 对应阻塞 |
|---|---|---|
| G1 | 配置 `/etc/busybox.conf`（限制 su/passwd/crontab 执行组） | R5（🟡 中，非硬阻塞） |
| G2 | Python 3.14.5 上 `empy` + `ament_package` 冒烟通过 | R3/T1 |
| G3 | colcon 交叉构建链路（含 rosidl）在 host 跑通 | R2/R4 |
| G4 | 已获授权 A1–A9 | 全部 |
| G5 | 内核 cgroup 选项已评估并决定是否启用 | R6 |
| G6 | 账户模型已评审通过（UID/GID/组） | R7/R8 |

**建议的第一项工作**：**G2**（Python 3.14 冒烟测试）——它成本最低、能最快证伪最大的风险。

---

## 6. 交付物清单

| 文件 | 内容 |
|---|---|
| [`AEOS-003-A-compatibility-audit.md`](AEOS-003-A-compatibility-audit.md) | A 阶段完整审计 |
| [`AEOS-003-A-dependency-matrix.md`](AEOS-003-A-dependency-matrix.md) | 52 项依赖逐条矩阵 |
| [`AEOS-003-A-build-strategy.md`](AEOS-003-A-build-strategy.md) | 三方案对比与推荐 |
| [`AEOS-003-A-dds-comparison.md`](AEOS-003-A-dds-comparison.md) | Fast DDS vs Cyclone DDS |
| [`AEOS-003-B-security-audit.md`](AEOS-003-B-security-audit.md) | 权限模型审计（含 SUID 新发现） |
| [`AEOS-003-B-user-permission-design.md`](AEOS-003-B-user-permission-design.md) | 四角色账户模型 |
| [`AEOS-003-B-resource-isolation-design.md`](AEOS-003-B-resource-isolation-design.md) | cgroup/rlimit 设计 |
| [`AEOS-003-B-fault-boundary-design.md`](AEOS-003-B-fault-boundary-design.md) | 四层故障域 |
| [`AEOS-003-AB-evidence-manifest.md`](AEOS-003-AB-evidence-manifest.md) | 58 项本地 + 11 项外部证据 |

---

## 7. 合规声明

| 规则（任务书 §0） | 遵守 |
|---|---|
| 1. 只用 DSH，未调用 Codex | ✅ |
| 2. 仅只读审计，未修改源码/配置/镜像 | ✅ |
| 3. 未覆盖 AEOS-001/002 交付物 | ✅（仅新增 `docs/aeos-003-ab/`） |
| 4. AEOS-001/002 基线完整 | ✅（已核验存在） |
| 5. 未执行任何 Git 写操作 | ✅ |
| 6. 未修改 Windows 系统配置 | ✅ |
| 7. 未启用虚拟化功能 | ✅（未启动 QEMU） |
| 8. 未安装/替换/升级系统组件 | ✅ |
| 9. 未复制 Ubuntu ROS 包 | ✅（且论证其不可行） |
| 10. 所有结论标记 FACT/ASSUMPTION/TO_VERIFY | ✅ |
| 11. 未将 TCG 结果宣称为真实硬件验证 | ✅（本轮无任何性能实测） |
| 12. 遇到需扩大授权处即停止 | ✅（列出 A1–A9 待授权项，未自行执行） |

**停机条件检查**：本轮**均未触发**——未需要修改配置才能继续、未安装软件、
未覆盖历史产物、未发现凭据泄漏、许可证均可确认、未发现不可解决的 ABI 冲突。

---

*本报告完成于 2026-12-02。所有 FACT 可经证据清单 §5 命令复现。*
