# AEOS-003-C0-BATCH1 — 最终报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-003-C0-BATCH1**（ROS 2 构建链技术可行性验证） |
| 执行引擎 | DeepSeek Harness（唯一引擎） |
| 执行日期 | 2026-12-02 |
| 目标架构 | ARM64 / AArch64 |
| 构建系统 | Buildroot 2026.02.3 |
| ROS 目标发行版 | ROS 2 Lyrical Luth |
| **最终阶段结论** | **GO_WITH_CONDITIONS** |

---

## 0. 结论声明

> **本批次完成不代表 ROS 2 已集成，也不代表真实 ARM64 硬件验收完成。**
>
> 本批次**未**构建完整 ROS Runtime，**未**构建或运行任何 DDS，
> **未**集成正式 RootFS，**未**修改任何正式配置。
>
> 所有 AArch64 产物均为**交叉编译产物**，**未经 QEMU 或真实硬件运行验证**。

---

## 1. 阶段结论：**GO_WITH_CONDITIONS**

| 判定 | 是否适用 | 理由 |
|---|---|---|
| **GO**（可直接进入 Runtime 构建准备） | ❌ | 有 3 项明确阻塞需先解决 |
| **GO_WITH_CONDITIONS** | ✅ **采用** | 核心架构可行性**已实证**；阻塞项**均已定位且可修复** |
| NO_GO（存在重大架构障碍） | ❌ | **未发现**架构性障碍 |

**为何不是 NO_GO**：
- rosidl 的 host/target 分离**实证成立**（C0-3）
- C++20 → AArch64 编译链接**实证成立**（C0-4）
- `rmw` 抽象层**可独立于 DDS 交叉编译**（C0-4）
- 所有阻塞都是**配置缺口或版本决策**，不是架构不可能

**为何不是 GO**：
- `rcl`/`rclcpp` 尚未交叉构建成功
- DDS 版本在 `ros2.repos` 与官方文档间**存在矛盾**（未解决）
- 3 个正式配置项必须修改（超本批次授权）

---

## 2. 逐阶段判定汇总

| 阶段 | 判定 | 关键结果 |
|---|---|---|
| **C0-1** Python 3.14 | **PASS** | 隔离构建 3.14.5；empy 4.2.1 按 ROS 真实 API 工作 |
| **C0-2** ament/colcon | **PASS** | 23 个 ament 包 colcon 构建成功（3.82s，0 失败） |
| **C0-3** rosidl 交叉编译 | **PASS** | 7 文件生成 → 3 个 AArch64 .o + AArch64 .so |
| **C0-4** 最小 C++ 包 | **PASS（部分）** | 8 个 AArch64 库含 `librmw.so`；阻塞于 libyaml |
| **C0-5** cgroups/IPC | **NOT_TESTED** | 按任务书仅只读复核；4 阻塞项未变 |
| **C0-6** DDS 就绪度 | **NOT_TESTED** | 按任务书不构建 DDS；发现版本矛盾 |

---

## 3. 直接回答任务书 §14 的 8 个问题

### Q1：Python 3.14 是否适合当前 ROS 2 Lyrical 构建链？

**答：适合。** 已实证。

| 依据 | 结果 |
|---|---|
| 隔离构建 Python **3.14.5** | ✅ 成功（与 Buildroot 目标版本**完全一致**） |
| venv / pip / setuptools 79.0.1 | ✅ |
| **empy 4.2.1** 按 ROS 2 lyrical 真实 API | ✅ `Configuration` + `Interpreter` 路径工作 |
| catkin_pkg 1.1.1 解析 package.xml | ✅ |
| 23 个 ament 包在 Python 3.14 上构建 | ✅ 0 失败 |
| rosidl 生成器在 Python 3.14 上运行 | ✅ 生成 7 个文件 |

**但需注意**：`empy` 的 **3.x 风格 API**（`em.expand(**kwargs)`）在 4.2.1 下
**不可用**。ROS 2 核心已迁移，**第三方包可能未迁移**——这是残余风险。

---

### Q2：ament/colcon 是否能在隔离 host 环境运行？

**答：能。** 已实证。

| 项 | 结果 |
|---|---|
| colcon-core 0.21.3 + 112 个扩展 | ✅ |
| 工作空间识别 | ✅ |
| package.xml 依赖解析 | ✅ |
| 23 个 ament_cmake 包构建 | ✅ **3.82 秒，0 失败** |
| 是否需全局安装 | ❌ **否**（全部在 venv） |

**关键设计**：使用了 **Buildroot 自己的 host cmake 4.2.3 / ninja 1.13.2**，
消除了工具链漂移。

---

### Q3：rosidl 是否实现真正的交叉编译？

**答：是，且不需要执行 AArch64 Python。** 已实证。

| 项 | 结果 |
|---|---|
| 代码生成位置 | **host x86_64**（`pgrep qemu-aarch64` = 0） |
| 生成产物性质 | **架构中立文本源码**（7 个 .h/.c） |
| 编译位置 | target AArch64 gcc 14.3.0 |
| 产物架构 | **`Machine: AArch64`** ×4 |
| GLIBC 符号版本 | **`GLIBC_2.17`**（镜像 2.42，余量充足） |
| 是否执行过 AArch64 python | **否**（零次） |

**关键洞察**：rosidl 的代码生成是**纯 Python 文本处理，与目标架构无关**。
本项目**不存在**"必须执行 AArch64 Python"的场景。

---

### Q4：最小 ROS C++ 包是否成功生成 AArch64 产物？

**答：部分成功。**

| 范围 | 结果 |
|---|---|
| AArch64 C++20 编译 + 链接 | ✅ **完全成功**（PIE，`GLIBCXX_3.4`） |
| `librmw.so`（RMW 抽象层） | ✅ **AArch64** |
| rcutils / rcpputils / rosidl_* / rcl_logging_* | ✅ **8 个 AArch64 库** |
| **`rcl`** | ❌ **BLOCKED**（缺 target libyaml） |
| **`rclcpp`** | ❌ NOT_TESTED |
| **最小 C++ ROS 示例包** | ❌ **BLOCKED** |

**阻塞根因（FACT）**：`BR2_PACKAGE_LIBYAML` 未启用。
Buildroot **有** `libyaml 0.2.5` 包，但当前镜像未启用。

---

### Q5：方案 2 是否得到实证支持？

**答：是，方案 2 得到强力实证支持，但暴露了两个未预见的工程门槛。**

#### 支持证据（FACT）

| 方案 2 的假设 | 实证结果 |
|---|---|
| Buildroot 工具链可驱动 ROS 交叉编译 | ✅ C++20、8 个 ROS 库全部 AArch64 |
| Buildroot sysroot 可作 CMAKE_SYSROOT | ✅ glibc 2.42，`GLIBC_2.17` 上限 |
| Buildroot host cmake/ninja 可复用 | ✅ 4.2.3 / 1.13.2 直接使用 |
| colcon 可绕过 ament/colcon 的 Buildroot 打包 | ✅ 23 包无需任何 Buildroot 包 |
| rosidl 可 host 生成 + target 编译 | ✅ **核心假设成立** |
| ABI 安全隔离 | ✅ 错误架构库被 linker **硬拒绝** |

#### 新发现的工程门槛（AEOS-003-A 未预见）

| # | 门槛 | 说明 |
|---|---|---|
| **M1** | `ros2.repos` **不可直接使用** | `ament_cmake_ros` 分支 `main` **不存在**（实测） |
| **M2** | DDS 版本**与官方文档矛盾** | `ros2.repos` 说 Fast-DDS `2.3.x`，官方文档说 `3.6.x` |
| **M3** | 目标 sysroot **缺 libyaml** | 阻塞 `rcl`；Buildroot 有包但未启用 |
| **M4** | `rmw_implementation` **强制要求具体 RMW** | `rclcpp` 无法在零 DDS 下完成 |
| **M5** | vendor 包需要 `vcs` 工具 | `spdlog_vendor` 等需要 vcstool |

**方案 2 判定**：**核心可行性成立，工程复杂度高于 AEOS-003-A 的估算。**
AEOS-003-A 预估"colcon 路径避开 ament 打包工作量"是**正确的**，
但**低估了 sysroot 依赖缺口与版本元数据的混乱程度**。

---

### Q6：当前最严重的未解决问题是什么？

**答：DDS 版本锁定矛盾（`ros2.repos` vs 官方文档）。**

| 严重度 | 问题 | 为何最严重 |
|---|---|---|
| 🔴 **最高** | **Fast DDS 版本矛盾**：`ros2.repos`=`2.3.x`，官方 supported-platforms=`3.6.x` | 若按 2.3.x 构建，**RMW ABI 将是错误的**，且错误会在极晚阶段才暴露 |
| 🔴 高 | `cyclonedds` 固定为 `master` | **不可重复构建** |
| 🔴 高 | `ament_cmake_ros` 分支 `main` 不存在 | **`ros2.repos` 无法直接 import** |
| 🟡 中 | target sysroot 缺 libyaml | 已知可修复（启用包） |
| 🟡 中 | `rclcpp` 必须绑定一个具体 RMW | 架构决策，非技术障碍 |

**建议**：C1 **第一件事**是从 `rosdistro/lyrical/distribution.yaml`
获取权威版本，**不要**相信 `ros2.repos` 的版本字段。

---

### Q7：下一批需要修改哪些正式文件？

**答：需要修改 3 个正式文件（均需明确授权）。**

| # | 文件 | 修改内容 | 目的 | 风险 |
|---|---|---|---|---|
| **W1** | `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | 增加 `BR2_PACKAGE_LIBYAML=y` | 解锁 `rcl` 交叉构建 | 🟢 低（启用已有包） |
| **W2** | 同上 | 按 DDS 决策增加 `BR2_PACKAGE_BOOST=y`、确保 `BR2_PACKAGE_OPENSSL=y` | DDS 构建依赖 | 🟡 中（镜像体积增加） |
| **W3** | `external/package/`（**新增** `aether-ros` 相关） | 新增 BR2_EXTERNAL 包或 overlay 集成 ROS 产物 | 把建好的 ROS 放进镜像 | 🟡 中 |

**可能需要的额外修改**（视 C1 范围）：
| # | 文件 | 内容 |
|---|---|---|
| W4 | `external/board/aether-edgeos/linux.config` | 若需 cgroups（见 C0-5，属独立授权） |
| W5 | `external/board/aether-edgeos/post-build.sh` | 若需创建 ros 用户（见 C0-5，属独立授权） |

> **注意**：W4/W5 与"ROS 能否构建"**解耦**。它们是安全/资源底座，
> 应在 C1 之外**独立推进**。

---

### Q8：是否建议进入 AEOS-003-C1？

**答：建议进入，但必须满足 4 个入口条件。**

| # | 入口条件 | 状态 |
|---|---|---|
| **E1** | 授权的正式文件修改（W1） | ❌ 待授权 |
| **E2** | 从 `rosdistro` 获取权威 DDS 版本，解决 M2/M1 | ❌ 待执行 |
| **E3** | DDS 选型决策（Fast DDS 3.x vs Cyclone 11.x） | ❌ 待决策 |
| **E4** | 确认 `rclcpp` 的 RMW 绑定策略 | ❌ 待决策 |

**若 E1–E4 满足，建议进入 C1**，理由：
1. 核心架构风险（rosidl 分离、ABI、C++20）**已全部消解**
2. 剩余问题都是**工程配置**层面
3. 继续推迟不会降低风险，只会延后问题暴露

---

## 4. FACT / ASSUMPTION / TO_VERIFY 汇总

### 4.1 FACT（已验证，可复现）

| # | 事实 | 证据 |
|---|---|---|
| F1 | WSL 宿主 Python 3.8.10，无 3.12–3.14 | `check-env` |
| F2 | 隔离构建 Python 3.14.5 成功（SHA256 `7e32597b...`） | `C0-1-*` |
| F3 | empy 4.2.1 提供 `Configuration`/`Interpreter` API，ROS 使用此 API | `C0-1-empy-roscompat.log` |
| F4 | empy 4.2.1 **不**支持 3.x 风格 `em.expand(**kwargs)` | 实测异常 |
| F5 | colcon-core 0.21.3，112 扩展 | `C0-2-ament-colcon.log` |
| F6 | 23 个 ament_cmake 包构建成功，3.82s，0 失败 | `C0-2-ament_cmake-build.log` |
| F7 | ament_package 0.18.3 **仅含模板**，解析器在 catkin_pkg 1.1.1 | 源码核实 |
| F8 | `ros2.repos`（lyrical）SHA256 `863ac3a7...`，105 仓库 | `ros2.repos` |
| F9 | `ament_cmake_ros` 的 `main` 分支**不存在**（有 `lyrical`） | `git ls-remote` |
| F10 | `ros2.repos` 中 Fast-DDS=`2.3.x`、cyclonedds=`master` | `C0-ros2-repos-list.tsv` |
| F11 | Buildroot 工具链 `aarch64-buildroot-linux-gnu` gcc 14.3.0 | `--version` |
| F12 | sysroot glibc 2.42 | `libc.so.6` 字符串 |
| F13 | rosidl 生成 7 个文件（host） | `artifacts/generated/` |
| F14 | 3 个生成 C 文件编译为 AArch64 .o | `readelf` |
| F15 | `libaether_demo.so` AArch64，NEEDED 5 项，`GLIBC_2.17` | `readelf -d/-V` |
| F16 | host x86_64 librcutils 曾进入 target 链接，被 linker **拒绝** | `file in wrong format` |
| F17 | AArch64 C++20 编译链接成功，`GLIBCXX_3.4` | `probe.elf` |
| F18 | **8 个 AArch64 库**成功交叉构建，含 `librmw.so` | `artifacts/rcl-libs/` |
| F19 | `rmw` 无 DDS 依赖（`package.xml` 核实） | 源码 |
| F20 | `rcl_yaml_param_parser` 失败于缺 target libyaml | CMake 错误 |
| F21 | `libyaml` 在 Buildroot 中**存在**（0.2.5）但 `BR2_PACKAGE_LIBYAML` **未启用** | 实测 |
| F22 | 目标镜像 `/usr/bin/python*` **不存在** | `ls` |
| F23 | 正式镜像 SHA256 **与开工前完全一致** | `C0-baseline-verification.txt` |
| F24 | Rust workspace 31 文件、external 包树、历史报告**全部未变** | 同上 |
| F25 | 项目无 `.git` 目录 → 无 Git 写操作 | 实测 |

### 4.2 ASSUMPTION（未验证的推断）

| # | 假设 | 影响 |
|---|---|---|
| A1 | `ros2.repos` 的版本字段可能对正式发行无约束力 | 决定是否需要改用 rosdistro |
| A2 | Fast DDS 3.6 可在 GCC 14/glibc 2.42 上构建 | DDS 路线 |
| A3 | 启用 libyaml 后 `rcl` 可构建成功 | C1 第一步 |
| A4 | 完整 `rclcpp` 需要 1 个 DDS 实现（非 2 个） | 镜像体积 |
| A5 | ROS Runtime 镜像增量 150–400 MiB | 体积规划 |

### 4.3 TO_VERIFY（必须验证，不得当作结论）

| # | 待验证 | 阻塞 |
|---|---|---|
| T1 | `rosdistro/lyrical/distribution.yaml` 的**权威** DDS 版本 | **C1 首要** |
| T2 | 启用 libyaml 后 `rcl` 是否构建成功 | C1 |
| T3 | Fast DDS 3.6 能否在 Aether 工具链上构建 | C1 |
| T4 | Cyclone DDS 11 同上 | C1 |
| T5 | `rosidl_buffer_backend*` 是否必需（会拉入 rmw） | C1 |
| T6 | `rclcpp` 完整链需要哪些额外 vendor 包 | C1 |
| T7 | 所有 AArch64 产物能否在 QEMU 中**实际加载** | C1/C2 |
| T8 | Python 3.14 上所有 ROS 包的完整构建 | C1 |
| T9 | DDS 性能数据（全部） | C2 |

---

## 5. 环境与复现

### 5.1 工作区映射（FACT）

| 用途 | 路径 |
|---|---|
| **WSL 原生 ext4（大量构建）** | `/root/aeos-c0-batch1/` |
| **Windows 项目目录（证据/产物）** | `E:\OS\aether-edgeOS\work\aeos-003-c0-batch1\` |
| 项目 9p 挂载 | `/mnt/e/OS/aether-edgeOS`（**仅用于证据与小文件**） |

> 严格遵循任务书 §3：**未在 9p 挂载目录进行大量小文件构建**。

### 5.2 工具链（FACT）

```
gcc  : aarch64-buildroot-linux-gnu-gcc.br_real (Buildroot 2026.02.3) 14.3.0
g++  : aarch64-buildroot-linux-gnu-g++.br_real (Buildroot 2026.02.3) 14.3.0
cmake: 4.2.3  (Buildroot host)
ninja: 1.13.2 (Buildroot host)
sysroot glibc: 2.42
```

### 5.3 AArch64 产物清单（FACT，全部经 `readelf` 验证）

| 产物 | 类型 |
|---|---|
| `probe.elf` | PIE 可执行 |
| `aether_status__description.o` | 目标文件（rosidl 生成） |
| `aether_status__functions.o` | 目标文件（rosidl 生成） |
| `aether_status__type_support.o` | 目标文件（rosidl 生成） |
| `libaether_demo.so` | 共享库（rosidl 生成） |
| `librcutils.so` | 共享库 |
| `librcpputils.so` | 共享库 |
| `librosidl_buffer.so` | 共享库 |
| `librosidl_runtime_c.so` | 共享库 |
| `librosidl_dynamic_typesupport.so` | 共享库 |
| `librcl_logging_interface.so` | 共享库 |
| `librcl_logging_noop.so` | 共享库 |
| **`librmw.so`** | **共享库（RMW 抽象层）** |

共 **13 个 AArch64 二进制产物**，全部同步至 `work/aeos-003-c0-batch1/artifacts/`。

---

## 6. 合规声明

| 任务书要求 | 遵守 |
|---|---|
| 使用隔离工作区（WSL ext4） | ✅ `/root/aeos-c0-batch1` |
| 不覆盖现有工作区 | ✅ 新建独立目录 |
| 不覆盖历史构建产物 | ✅ 未触碰 AEOS-001/002 |
| 记录源码版本、来源、SHA256 | ✅ `C0-source-manifest.txt` |
| 同步源码/配置/报告/产物 | ✅ `artifacts/` 126 文件 |
| 中间缓存留 WSL | ✅ |
| 未修改 Windows 配置 | ✅ |
| 未启用 Windows 新功能 | ✅ |
| 未全局安装软件 | ✅ 全部在 venv / 隔离前缀 |
| 未修改系统 Python | ✅ 仍为 3.8.10 |
| 未修改正式 Buildroot 配置 | ✅ **已验证 SHA256 一致** |
| 未修改内核配置 | ✅ **已验证 SHA256 一致** |
| 未修改正式 RootFS / 镜像 | ✅ **已验证 SHA256 一致** |
| 未创建 ros 用户 | ✅ |
| 未修改 `/run/aether` 权限 | ✅ |
| 未修改 aetherd / IPC | ✅ **31 个 Rust 文件 SHA256 一致** |
| 未修改 TUI | ✅ |
| 未执行 Git 写操作 | ✅ 项目无 `.git` |
| 未伪造交叉编译成功 | ✅ **8 轮失败全部记录** |
| 未宣称 DDS 已运行 | ✅ 未构建任何 DDS |
| 未将交叉编译当作硬件验证 | ✅ 见 §0 |

### 停机条件检查

| 停机条件 | 是否触发 |
|---|---|
| 需要修改正式系统配置 | ⚠️ **已触发**（libyaml / DDS 依赖）→ **已停止并上报** |
| 需要修改正式内核 | ❌ 未触发 |
| 需要修改正式 RootFS | ❌ 未触发 |
| 需要创建正式账户 | ❌ 未触发 |
| 需要修改 IPC 权限 | ❌ 未触发 |
| 需要全局安装软件 | ❌ 未触发（全部隔离） |
| 需要启用 Windows 功能 | ❌ 未触发 |
| 需要覆盖已有文件 | ❌ 未触发 |
| 发现凭据泄漏 | ❌ 未触发 |
| 正式镜像校验和变化 | ❌ 未触发（**已验证一致**） |
| **host/target ABI 无法安全隔离** | ❌ **未触发**（linker 硬拒绝错误架构） |

> **触发停机条件后已立即停止**：C0-4 在 `rcl_yaml_param_parser` 缺 libyaml 处
> 停止，未自行修改启用 libyaml（那需要改正式 defconfig，超出本批次授权）。

---

## 7. 交付物

| 文件 | 内容 |
|---|---|
| [`C0-1-python314-smoke-test.md`](C0-1-python314-smoke-test.md) | Python 3.14 验证（**PASS**） |
| [`C0-2-ament-colcon-validation.md`](C0-2-ament-colcon-validation.md) | ament/colcon（**PASS**） |
| [`C0-3-rosidl-cross-compilation.md`](C0-3-rosidl-cross-compilation.md) | rosidl 交叉编译（**PASS**） |
| [`C0-4-minimal-ros-package-build.md`](C0-4-minimal-ros-package-build.md) | C++ 包（**PASS 部分**） |
| [`C0-5-cgroups-ipc-prerequisite-review.md`](C0-5-cgroups-ipc-prerequisite-review.md) | cgroups/IPC 复核（**NOT_TESTED**） |
| [`C0-6-dds-build-readiness.md`](C0-6-dds-build-readiness.md) | DDS 就绪度（**NOT_TESTED**） |
| [`AEOS-003-C0-BATCH1-evidence-manifest.md`](AEOS-003-C0-BATCH1-evidence-manifest.md) | 证据清单 |

配套产物：`E:\OS\aether-edgeOS\work\aeos-003-c0-batch1\`
—— `evidence/`（日志与清单）、`artifacts/`（126 个真实产物）。

---

## 8. 给决策者的一句话总结

**ROS 2 Lyrical 的交叉编译路线已被实证可行——rosidl 的 host/target 分离成立、
AArch64 产物正确、ABI 安全——但 `ros2.repos` 的版本元数据不可信，
且目标 sysroot 缺少 libyaml 等依赖；下一批需要授权修改 3 个正式配置项，
并先解决 DDS 版本锁定矛盾，才能继续到 `rcl`/`rclcpp`。**

---

*本批次为隔离式技术验证。ROS 2 未集成，无真实硬件验证，无 DDS 构建或运行。*
