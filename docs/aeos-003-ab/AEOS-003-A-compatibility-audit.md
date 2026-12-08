# AEOS-003-A — ROS 2 兼容性审计

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A（ROS 2 兼容性审计） |
| 模式 | **READ-ONLY AUDIT**（未修改任何源码/配置/镜像） |
| 执行日期 | 2026-12-02 |
| 执行引擎 | DeepSeek Harness（唯一引擎，未切换） |
| 证据访问日期 | 2026-12-02 |

**结论摘要：ROS 2 Lyrical Luth 可用于 Aether-EdgeOS，但属于"从源码构建的 Tier 3 平台"路径，存在 3 个必须先解决的硬阻塞（Python 3.14 与端到端生态、ament/colcon 在 Buildroot 中完全缺失、目标侧构建工具链语义）。不得直接复制 Ubuntu 二进制包。**

---

## 1. 基线事实（FACT）

以下均由本机实际读取项目文件/构建产物得到，非推断。

| 项 | 实际值 | 证据 |
|---|---|---|
| 项目根目录 | `E:\OS\aether-edgeOS` | 目录存在且含 AEOS-001/002 全部产物 |
| Buildroot | **2026.02.3**（released June 16, 2026） | `linux/buildroot/CHANGES` 首行 |
| Linux 内核 | **6.18.66**（LTS） | `output/.config` `BR2_LINUX_KERNEL_VERSION`；`logs/boot-full-stdio.log` |
| C 库 | **glibc 2.42** | `output/target/lib/libc.so.6` → "GNU C Library (Buildroot) stable release version 2.42" |
| GCC | **14.3.0** | `aarch64-buildroot-linux-gnu-gcc --version` |
| C++ 运行时 | **libstdc++.so.6.0.33** 存在 | `output/target/usr/lib/`，最大符号 `GLIBCXX_3.4.33` / `CXXABI_1.3.15` |
| C++ 标准 | GCC 14 支持 **C++20**（已实测编译通过） | `-std=c++20` 编译 lambda 模板成功 |
| BusyBox | **1.37.0** | `output/build/busybox-1.37.0` |
| 目标 Python | **无**（镜像内不存在 python） | `output/target/usr/bin/python*` 不存在；`.config` 无 `BR2_PACKAGE_PYTHON3` |
| Buildroot Python3 包版本（若启用） | **3.14.5** | `package/python3/python3.mk` |
| Buildroot CMake 包版本 | **4.2.3** | `package/cmake/cmake.mk` |
| Buildroot Ninja 版本 | **1.13.2**（仅 host） | `package/ninja/ninja.mk`，`HOST_NINJA_INSTALL_CMDS` |
| Buildroot pkgconf | **2.3.0** | `package/pkgconf/pkgconf.mk` |
| Rust workspace | 9 crates，`aetherd` + `aether-tui` | `aether-core/crates/` |
| 镜像体积（已用） | 14,423 KiB | `logs/aeos-002/performance-result.json` |

### 1.2 Buildroot 中与 ROS 相关的包可用性（FACT，逐个核对 `package/` 目录）

**已存在**：`python3`、`cmake`、`ninja`(host)、`pkgconf`、`openssl`/`libopenssl`(3.6.2)、`boost`(1.83.0)、`tinyxml2`(11.0.0)、`libyaml`(0.2.5)、`yaml-cpp`(0.8.0)、`log4cxx`(1.7.0)、`spdlog`(1.17.0)、`fmt`(12.1.0)、`python-lark`(1.3.1)、`python-numpy`(2.4.0)、`python-pyyaml`(6.0.3)、`python-packaging`(25.0)、`python-argcomplete`(3.6.3)、`python-cryptography`(46.0.3)、`python-typing-extensions`(4.15.0)、`python-attrs`(25.4.0)、`python-pyparsing`(3.3.1)、`python-setuptools`、`python-importlib-metadata` 等。

**完全缺失（关键）**：
- `fastcdr`、`fastrtps`、**Fast DDS**、**Cyclone DDS** — 三个 DDS/RMW 相关包**全部不存在**
- `console_bridge`、`tinyxml`（v1，非 v2）
- `python-empy`（ROS 构建必需）
- `python-colcon-*`、`python-rosdistro`、`python-rosdep`、`python-vcstool`
- `ament`、`colcon`、`ros`（Buildroot 包树中**无任何 ROS 相关包**）

### 1.3 当前镜像未启用的包（FACT）

构建配置中 `BR2_PACKAGE_BOOST`、`BR2_PACKAGE_PYTHON3`、`BR2_PACKAGE_CMAKE` 均**未启用**。
即：上表"已存在"指 **Buildroot 提供该包**，并不代表当前镜像已含。

> 这是重要的区分：**Buildroot 有包 ≠ 镜像里有**。当前 Robotics 基线需要新增启用。

---

## 2. ROS 2 Lyrical Luth 关键规格（FACT，官方来源）

### 2.1 发行版状态

| 项 | 值 | 来源 |
|---|---|---|
| 代号 | `lyrical` | [ROS 2 Documentation: Lyrical](https://docs.ros.org/en/lyrical/) |
| 类型 | **LTS（长期支持）** | [Release-Lyrical-Luth](https://docs.ros.org/en/humble/Releases/Release-Lyrical-Luth.html) |
| 支持至 | **2031 年 5 月** | 同上 |
| GA 日期 | **2026-05-22** | [release-timeline](https://docs.ros.org/en/ros2_documentation/rolling/Releases/lyrical/release-timeline.html) |
| 补丁版本 | Patch Release 1 (2026-06-23)、**Patch Release 2 (2026-08-07)** | [ros2/ros2 releases](https://github.com/ros2/ros2/releases) |
| 位列 | 第 12 个 ROS 2 发行版 | Release-Lyrical-Luth |

**判定：Lyrical 是当前最新的 LTS，生命周期长（至 2031），作为首选候选合理（FACT）。**

### 2.2 平台支持矩阵（FACT，摘自官方 supported-platforms 表）

| 架构 | Ubuntu Resolute (26.04) | Ubuntu Noble (24.04) | RHEL 10 | OpenEmbedded/Yocto |
|---|---|---|---|---|
| amd64 | **Tier 1** | Tier 3 | Tier 2 | **Tier 3** |
| **arm64** | **Tier 1** | **Tier 3** | — | **Tier 3** |

- `[d]` = 可通过发行版包安装
- `[a]` = 可下载预编译归档（`ros2.repos` 中的全部包）
- **「要在任何 Tier 3 平台上使用 ROS Lyrical，必须从源码构建。」**（原文：*"To use ROS Lyrical on any Tier 3 platform, you must build ROS Lyrical from source."*）

**关键结论（FACT）**：
1. **arm64 在 Ubuntu Resolute 上才是 Tier 1**；在 Ubuntu Noble 上是 Tier 3。
2. **OpenEmbedded/Yocto（与 Buildroot 最接近的嵌入式构建体系）明确为 Tier 3**。
3. Buildroot **不在** ROS 官方支持平台列表中（任何 Tier 都没有）。
4. 因此 Aether-EdgeOS = **事实上的 Tier 3 之外的"非支持平台"**，只能走**从源码构建**路径。

> ⚠️ 这直接否定"因为 Ubuntu arm64 是 Tier 1，所以 Buildroot arm64 也兼容"的推断。
> 任务书明确禁止此类推断，本报告予以确认。

### 2.3 语言与工具链最低要求（FACT）

| 项 | 要求 | 来源 |
|---|---|---|
| C++ | **C++20** | [supported-platforms §Minimum Language Requirements](https://docs.ros.org/en/lyrical/Releases/lyrical/supported-platforms.html) |
| C | **C17** | 同上 |
| Python | **3.12 – 3.14** | 同上 |

### 2.4 依赖版本要求（FACT，官方表；"Required Support" 列）

| 依赖 | Resolute (26.04) | Noble (24.04) | OpenEmbedded | Aether 现状 |
|---|---|---|---|---|
| CMake | 4.2.3 | 3.28.3 | 4.3.2 | Buildroot 提供 **4.2.3** |
| EmPY | 4.2.1 | 3.3.4 | 3.3.2 | **缺失** |
| NumPy | 2.3.4 | 1.26.4 | — | 提供 **2.4.0** |
| OpenSSL | 3.5.5 | 3.0.13 | 3.5.6 | 提供 **3.6.2** |
| Python | 3.14.3 | 3.12.3 | 3.14.4 | 提供 **3.14.5** |
| Qt | 6.10.2 | 5.15.13 | N/A | 未启用（非必需） |
| OpenCV | 4.10.0 | 4.6.0 | 4.13.10 | 未启用（非必需） |

### 2.5 中间件（RMW）支持（FACT）

- **默认中间件：`rmw_fastrtps_cpp`**（Fast DDS）
- Tier 1 中间件：`rmw_fastrtps_cpp`、`rmw_connextdds`、`rmw_cyclonedds_cpp`、`rmw_zenoh_cpp`
- 版本（Lyrical 首发）：**Cyclone DDS 11.0.x**、**Fast-DDS 3.6.x**、Zenoh 1.8.0、Connext 7.7.0
- Connext 不支持 arm64

---

## 3. Buildroot 兼容性逐项评估

### 3.1 工具链层（FACT + 判断）

| 需求 | ROS 要求 | Aether 现状 | 判定 |
|---|---|---|---|
| C++20 | 必须 | GCC 14.3 **支持**（实测 `-std=c++20` 编译通过） | ✅ 满足 |
| C17 | 必须 | GCC 14 默认 C17 | ✅ 满足 |
| C++ 运行时 ABI | 与所构建包一致 | libstdc++ 6.0.33，`GLIBCXX_3.4.33` | ✅ 自洽 |
| glibc | 未固定版本 | 2.42（较新） | ✅ 无符号版本风险 |
| Python | **3.12–3.14** | Buildroot 提供 **3.14.5** | ⚠️ 在范围内但**处于上限** |
| CMake | 4.2.3 (Resolute) | **4.2.3** | ✅ 精确匹配 |
| EmPY | 4.2.1 / 3.3.4 | **完全缺失** | ❌ 阻塞 |
| ament / colcon | 必需（构建系统） | **完全缺失** | ❌ 阻塞 |

### 3.2 三个硬阻塞（FACT 级别）

#### 阻塞 1：Python 3.14 是"版本上限"，生态兼容性未验证

- FACT：Lyrical 支持 Python **3.12–3.14**。
- FACT：Buildroot 2026.02.3 的 python3 是 **3.14.5**。
- FACT：ROS 2 大量 Python 依赖包（`empy`、`catkin_pkg`、`catkin_pkg` 的依赖链、`lark`、`numpy` 等）在上游仓中针对 3.12/3.13 验证。
- **TO_VERIFY**：`empy` 4.2.1 与 `ament_python` 在 **3.14.5** 上能否正常构建与运行；ROS 2 核心中是否有依赖 `distutils`（Python 3.12 起从标准库移除）的包。
- 风险：**高**。Buildroot 只有 3.14，无法降到 3.12/3.13 以贴近 Noble 参考实现。

#### 阻塞 2：ament + colcon 生态在 Buildroot 中完全不存在

- FACT：`ls $BR/package | grep -iE '^ament|^colcon|^ros'` 返回**空**。
- FACT：`python-empy`、`python-catkin-pkg`、`python-rosdistro`、`python-rosdep`、`python-vcstool` **均不存在**。
- FACT：ROS 2 的构建系统是 **ament + colcon**，本身又是数十个 Python/CMake 包。
- 含义：**不是"缺几个依赖包"，而是缺整个构建基础设施**。要么在 BR2_EXTERNAL 中从零实现 ament/colcon 的 Buildroot 包（预计 30–60 个包），要么放弃 Buildroot 原生包路径（见 §4）。

#### 阻塞 3：目标侧构建工具语义不匹配

- FACT：Buildroot 的 `ninja` 只提供 **host** 版本（`HOST_NINJA_INSTALL_CMDS`），无 `BR2_PACKAGE_NINJA`。
- FACT：`cmake` 在 Buildroot 中主要是 **host** 工具（`cmake` 包默认面向 host 构建）。
- FACT：ROS 2 的 `rosidl` 在**构建期**需要执行**目标架构的 Python/代码生成器**，这让纯交叉编译非常困难。
- FACT：ROS 官方[交叉编译文档](https://docs.ros.org/en/lyrical/Developer-Tools/Build/About-Cross-Compilation.html)仅讨论"用交叉工具链替代本机工具链"的一般原则，**未提供 Buildroot 集成方案，也未提供 ament/colcon 交叉编译的官方支持路径**。

### 3.3 依赖矩阵摘要

完整逐项表格见 [`AEOS-003-A-dependency-matrix.md`](AEOS-003-A-dependency-matrix.md)。

---

## 4. ABI / 交叉编译风险清单

| # | 风险 | 等级 | 说明 | 依据 |
|---|---|---|---|---|
| R1 | **非支持平台** | 🔴 高 | Buildroot 不在 ROS 支持列表；任何问题无上游保障 | FACT（官方表） |
| R2 | **ament/colcon 缺失** | 🔴 高 | 需自建 30–60 个 Buildroot 包 | FACT |
| R3 | **Python 3.14 上限** | 🔴 高 | 无法降版本对齐 Noble；empy 等未验证 | FACT + TO_VERIFY |
| R4 | **rosidl 目标侧代码生成** | 🔴 高 | 交叉编译时需目标架构可执行的 Python | FACT（ROS 构建机制） |
| R5 | C++ ABI | 🟡 中 | 自洽（工具链统一），但第三方预编译库不可用 | FACT |
| R6 | glibc 符号版本 | 🟢 低 | glibc 2.42 较新，无向前兼容问题 | FACT |
| R7 | DDS 包全缺 | 🟡 中 | Fast DDS 3.6 / Cyclone 11 均需从零打包 | FACT |
| R8 | 镜像体积 | 🟡 中 | 完整 ROS Runtime 预计 +150~400 MiB | ASSUMPTION（未实测） |
| R9 | 启动时间 | 🟡 中 | 大量 Python 导入可能拖慢节点启动 | TO_VERIFY |
| R10 | 许可证 | 🟢 低 | 主体 Apache-2.0 / BSD-3；Cyclone DDS 为 EPL-2（含专利条款） | FACT（见 §5） |

### 4.1 明确排除的做法（FACT）

- ❌ **不得把 Ubuntu 的 ROS deb 包复制进 Buildroot RootFS**。原因：这些包绑定 Ubuntu Noble 的 glibc 2.39/Python 3.12 与 apt 依赖图，与 Aether 的 glibc 2.42/Python 3.14 不一致。（任务书已禁止，本审计确认该禁止是必要的。）
- ❌ **不得依赖 Ubuntu Tier 1 的 arm64 结论推导 Buildroot 兼容**。官方表明确显示 arm64 仅在 Resolute 上是 Tier 1。

---

## 5. 许可证（FACT）

| 组件 | 许可证 | 来源 |
|---|---|---|
| ROS 2 核心 | Apache-2.0 | ROS 2 项目惯例 |
| Fast DDS | **Apache-2.0** | [eProsima Fast DDS](https://www.eprosima.com/middleware/fast-dds) |
| Cyclone DDS | **EPL-2.0 或 BSD-3-Clause 双许可** | [Debian copyright](https://metadata.ftp-master.debian.org/changelogs//main/c/cyclonedds/cyclonedds_0.10.5-1_copyright) |
| CMake / Ninja / Boost | BSD / Apache-2.0 / BSL-1.0 | 上游 |

**注**：Cyclone DDS 的 EPL-2.0 含专利报复条款，若 Aether 未来需要闭源分发，需选择 BSD-3-Clause 分支并保留声明。**建议记录为后续合规事项。**

---

## 6. 未完成事项（本阶段未做，符合 READ-ONLY 约束）

| # | 未完成项 | 原因 |
|---|---|---|
| N1 | 未实际构建任何 ROS 包 | 任务书禁止执行完整 ROS 构建 |
| N2 | 未测量 ROS 的 CPU/内存/延迟 | 无实测环境，全部标 TO_VERIFY |
| N3 | 未验证 Python 3.14 上 empy/ament 可用性 | 需安装/构建，超出只读授权 |
| N4 | 未验证 Fast DDS 3.6 在 glibc 2.42 + GCC 14 上编译 | 同上 |
| N5 | 未评估 cgroup v2 实际挂载行为 | 镜像未挂载 cgroup2（FACT），需后续启用并实测 |

---

## 7. 建议决策（供决策者采纳）

1. **接受 Lyrical 作为目标发行版**（LTS 至 2031，生态最新）。
2. **明确承认 Aether-EdgeOS 处于"非支持平台"**，所有问题由项目自行承担，并在文档中如实标注（不得对外宣称"ROS 2 官方支持"）。
3. **优先解决 Python 版本策略**：评估是否在 Buildroot 中降级 python3 至 3.13（需 BR2_EXTERNAL 覆盖），以贴近上游验证矩阵。
4. **构建方式选择见 §8 与 [`AEOS-003-A-build-strategy.md`](AEOS-003-A-build-strategy.md)**。
5. **DDS 选择见 [`AEOS-003-A-dds-comparison.md`](AEOS-003-A-dds-comparison.md)**。

---

## 8. 开工前必须获得的授权（下一阶段）

| # | 授权事项 | 说明 |
|---|---|---|
| A1 | 允许在 WSL 中下载 ROS 2 源码（`ros2.repos`，预计 >1 GB） | 当前只读模式不允许 |
| A2 | 允许新增 Buildroot 包（`external/package/*`） | 需写文件 |
| A3 | 允许启用 Python3/Boost/CMake 等目标包并重建镜像 | 需修改 defconfig |
| A4 | 允许安装/构建宿主侧 colcon + ament（Python 环境） | 需安装软件 |
| A5 | 允许修改内核配置以启用 cgroup v2 所需选项 | 需改 linux.config |

---

*本报告为只读审计产物；未修改任何现有源码、配置、镜像或历史交付物。*
