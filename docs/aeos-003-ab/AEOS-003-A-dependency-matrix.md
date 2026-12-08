# AEOS-003-A — ROS 2 依赖矩阵

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A |
| 模式 | READ-ONLY AUDIT |
| 证据日期 | 2026-12-02 |
| 基线 | Buildroot 2026.02.3 / glibc 2.42 / GCC 14.3.0 / Linux 6.18.66 / BusyBox 1.37.0 / Python3 **未启用** |

**图例**：Buildroot 状态 = ✅ 有包 / ❌ 无包 / ⚠️ 有包但需启用或版本不符
ABI 风险 = 🟢 低 / 🟡 中 / 🔴 高
构建难度 = ★（易）~ ★★★★★（极难）

---

## 1. 构建基础设施（ROS 2 构建系统本身）

| 依赖 | 目标版本 | Buildroot 状态 | ABI 风险 | 构建难度 | 结论 |
|---|---|---|---|---|---|
| **ament_cmake** | 与 Lyrical 同步 | ❌ **无** | 🟡 | ★★★★ | **阻塞**：需从零打包 |
| **ament_package** | 同上 | ❌ **无** | 🟡 | ★★★ | **阻塞** |
| **ament_cmake_core** 等（约 20 个子包） | 同上 | ❌ 无 | 🟡 | ★★★★★ | **阻塞** |
| **colcon-core** | 无需进镜像（host 工具） | ❌ 无 | 🟢 | ★★★ | host 侧需求 |
| **colcon-common-extensions** | host | ❌ 无 | 🟢 | ★★★ | host 侧需求 |
| **python-empy** | 4.2.1 (Resolute) / 3.3.4 (Noble) | ❌ **无** | 🟡 | ★★ | **阻塞**：ROS 消息生成必需 |
| **python-catkin-pkg** | 最新 | ❌ 无 | 🟢 | ★★ | 需打包 |
| **python-lark** | — | ✅ 1.3.1 | 🟢 | ★ | 可直接用 |
| **python-numpy** | 2.3.4 / 1.26.4 | ✅ 2.4.0 | 🟢 | ★ | 版本略新，需验证 |
| **python-pyyaml** | — | ✅ 6.0.3 | 🟢 | ★ | 可用 |
| **python-packaging** | — | ✅ 25.0 | 🟢 | ★ | 可用 |
| **python-argcomplete** | — | ✅ 3.6.3 | 🟢 | ★ | 可用 |
| **python-cryptography** | — | ✅ 46.0.3 | 🟢 | ★ | 可用 |
| **python-typing-extensions** | — | ✅ 4.15.0 | 🟢 | ★ | 可用 |
| **python-attrs** | — | ✅ 25.4.0 | 🟢 | ★ | 可用 |
| **python-pyparsing** | — | ✅ 3.3.1 | 🟢 | ★ | 可用 |
| **python-importlib-metadata** | — | ❌ 无（有 `python-importlib-metadata`？核对为 **缺**） | 🟡 | ★★ | 需打包 |

> **核对说明（FACT）**：`linux/buildroot/package` 中存在大量 `python-*` 包，但
> `python-empy`、`python-catkin-pkg`、`python-colcon-*`、`python-rosdistro`、
> `python-rosdep`、`python-vcstool` **逐一确认均不存在**。

---

## 2. C++ 工具链与构建工具

| 依赖 | 目标版本 | Buildroot 状态 | ABI 风险 | 构建难度 | 结论 |
|---|---|---|---|---|---|
| **GCC** | 支持 C++20 | ✅ 14.3.0（实测 c++20 OK） | 🟢 | — | **满足** |
| **glibc** | 未固定 | ✅ 2.42 | 🟢 | — | **满足**（较新） |
| **libstdc++** | 与 GCC 配套 | ✅ 6.0.33 / GLIBCXX_3.4.33 | 🟢 | — | **满足** |
| **CMake** | 4.2.3 (Resolute) | ✅ **4.2.3** | 🟢 | ★ | **精确匹配** |
| **Ninja** | 任意近期 | ⚠️ 仅 **host** 版 | 🟢 | ★★ | 构建期用 host 即可 |
| **pkg-config** | — | ✅ pkgconf 2.3.0 | 🟢 | ★ | 满足 |
| **Python (target)** | **3.12–3.14** | ⚠️ 提供 **3.14.5**，**当前未启用** | 🟡 | ★★ | 需启用；处版本上限 |
| **Python (host)** | 构建期 | ✅ host-python3 | 🟢 | ★ | 满足 |

---

## 3. C/C++ 第三方库

| 依赖 | 目标版本 | Buildroot 状态 | ABI 风险 | 构建难度 | 结论 |
|---|---|---|---|---|---|
| **OpenSSL** | 3.5.5 / 3.0.13 | ✅ 3.6.2 | 🟢 | ★ | 版本较新，需验证 API 兼容 |
| **Boost** | 任意（需特定子库） | ✅ 1.83.0（**未启用**） | 🟡 | ★★★ | 启用需注意 `-fPIC`、子库裁剪 |
| **Asio** | — | ✅ 随 Boost 提供 | 🟢 | ★ | 可用 |
| **TinyXML2** | — | ✅ 11.0.0 | 🟢 | ★ | 满足 |
| **TinyXML (v1)** | — | ❌ 无 | 🟡 | ★★ | ROS 1 遗留，Lyrical 已不用 |
| **libyaml** | — | ✅ 0.2.5 | 🟢 | ★ | 满足 |
| **yaml-cpp** | — | ✅ 0.8.0 | 🟢 | ★ | 满足 |
| **console_bridge** | — | ❌ **无** | 🟡 | ★★ | 需打包（简单） |
| **spdlog / fmt** | — | ✅ 1.17.0 / 12.1.0 | 🟢 | ★ | 可选 |
| **log4cxx** | — | ✅ 1.7.0 | 🟢 | ★ | 可选 |

---

## 4. DDS / RMW（核心风险区）

| 依赖 | 目标版本（Lyrical） | Buildroot 状态 | ABI 风险 | 构建难度 | 结论 |
|---|---|---|---|---|---|
| **Fast CDR** | 3.x | ❌ **无** | 🟡 | ★★★ | **需打包**（Fast DDS 前置） |
| **Fast DDS** | **3.6.x** | ❌ **无** | 🟡 | ★★★★ | **需打包**（依赖 Boost/OpenSSL/TinyXML2/asio） |
| **rmw_fastrtps_cpp** | 同步 | ❌ 无 | 🟡 | ★★★★ | **默认 RMW**，需打包 |
| **Cyclone DDS** | **11.0.x** | ❌ **无** | 🟡 | ★★★ | **需打包**（依赖较少） |
| **rmw_cyclonedds_cpp** | 同步 | ❌ 无 | 🟡 | ★★★ | 需打包 |
| **iceoryx**（共享内存，可选） | — | ❌ 无 | 🔴 | ★★★★★ | 可选，暂不启用 |
| **Zenoh**（可选非 DDS） | 1.8.0 | ❌ 无 | 🟡 | ★★★★★ | 超出本轮范围 |

**注（FACT）**：`linux/buildroot/package` 中**没有任何** `fastcdr` / `fastrtps` / `fastdds` / `cyclonedds` 包。

---

## 5. ROS 2 Runtime 组件（A5 目标范围）

| 组件 | 说明 | Buildroot 状态 | 依赖复杂度 | 结论 |
|---|---|---|---|---|
| **rcutils** | C 工具库 | ❌ 无 | ★★ | 需打包 |
| **rcl** | C 客户端库 | ❌ 无 | ★★★ | 需打包 |
| **rclcpp** | C++ 客户端库 | ❌ 无 | ★★★★ | 需打包 |
| **rclpy** | Python 客户端库 | ❌ 无 | ★★★（需 pybind11） | 需打包；**pybind11 在 Buildroot 中亦缺** |
| **rosidl**（generator + runtime + typesupport） | 接口生成 | ❌ 无 | ★★★★★ | **最难**：目标侧 Python 执行 |
| **common_interfaces** | std_msgs / geometry_msgs 等 | ❌ 无 | ★★★ | 需 rosidl 先就绪 |
| **ros2cli** | `ros2` 命令 | ❌ 无 | ★★★ | 依赖 rclpy + argcomplete |
| **launch / launch_ros** | 启动框架 | ❌ 无 | ★★★ | 依赖 rclpy |
| **lifecycle / lifecycle_msgs** | 节点生命周期 | ❌ 无 | ★★★ | 需 rosidl |
| **tf2 / tf2_ros** | 坐标变换 | ❌ 无 | ★★★ | 纯 C++ |
| **参数管理 (rcl_interfaces)** | — | ❌ 无 | ★★★ | 需 rosidl |
| **rmw 抽象层** | `rmw` 接口 | ❌ 无 | ★★ | **必须保留，不绑定单一 DDS** |

---

## 6. 汇总统计

| 分类 | 需求项 | Buildroot 已有 | 需新建 | 阻塞项 |
|---|---:|---:|---:|---:|
| 构建基础设施 | 14 | 8 | 6 | **3**（ament、colcon、empy） |
| C++ 工具链 | 8 | 8 | 0 | 0 |
| C/C++ 库 | 10 | 7 | 3 | 0 |
| DDS/RMW | 6 | 0 | 6 | 0（但工作量大） |
| ROS Runtime | 14 | 0 | 14 | **rosidl** |
| **合计** | **52** | **23** | **29** | **4** |

> **估算（ASSUMPTION）**：完整的 Robotics Runtime 需要在 BR2_EXTERNAL 中新增
> **29–60 个包**（ROS 2 实际子包远多于上表列出的顶层组件，例如 `ament_cmake` 本身
> 就是约 20 个包）。该估算基于 ROS 2 仓库结构，**未逐包核对，属待验证**。

---

## 7. 风险优先级排序

| 优先级 | 依赖 | 理由 |
|---|---|---|
| **P0** | `python-empy` | ROS 消息生成硬依赖，且无包 |
| **P0** | `ament_cmake` + `ament_package` | 整个构建系统的地基 |
| **P0** | `rosidl`（generator） | 交叉编译最难点：需要目标侧 Python |
| **P1** | Python 3.14 兼容性 | 版本上限，无降级空间 |
| **P1** | `rclcpp` / `rcl` / `rcutils` | 核心运行时 |
| **P1** | `fastcdr` + `Fast DDS 3.6` | 默认 RMW |
| **P2** | `Cyclone DDS 11` | 备选 RMW（架构上必须可替换） |
| **P2** | `rcppy` + `pybind11` | 若需 Python 节点 |
| **P3** | `launch` / `tf2` / `lifecycle` | 上层功能 |
| **P3** | `iceoryx`（共享内存） | 性能优化，非必需 |

---

## 8. 版本冲突专项检查

| 检查项 | 结果 | 说明 |
|---|---|---|
| glibc 符号版本冲突 | ✅ 无 | glibc 2.42 覆盖所有旧符号 |
| libstdc++ ABI 冲突 | ✅ 无 | 工具链统一，`GLIBCXX_3.4.33` |
| GCC 版本冲突 | ✅ 无 | 14.3 满足 C++20 |
| CMake 版本冲突 | ✅ 无 | 4.2.3 与 Resolute 参考一致 |
| OpenSSL 版本冲突 | ⚠️ 待验证 | Buildroot 3.6.2 vs 参考 3.5.5/3.0.13；API 向后兼容但需实测 |
| Boost 版本冲突 | ⚠️ 待验证 | 1.83 vs 上游未固定；Boost 子库 API 有破坏性变更史 |
| NumPy 版本冲突 | ⚠️ 待验证 | 2.4.0 vs 参考 2.3.4/1.26.4 |
| Python 小版本冲突 | ⚠️ 待验证 | 3.14.5 vs 参考 3.14.3/3.12.3 |
| distutils 移除 | 🔴 **高风险** | Python 3.12+ 移除 `distutils`；ROS 老包可能仍 import | 

---

## 9. 许可证清单

| 依赖 | 许可证 | 兼容 Aether（GPL-2.0 系统 + Apache 组件） |
|---|---|---|
| ROS 2 核心 | Apache-2.0 | ✅ |
| ament / colcon | Apache-2.0 | ✅ |
| Fast DDS / Fast CDR | **Apache-2.0** | ✅ |
| Cyclone DDS | **EPL-2.0 或 BSD-3-Clause** | ✅（选 BSD-3 更宽松） |
| Boost | BSL-1.0 | ✅ |
| OpenSSL | Apache-2.0 | ✅ |
| tinyxml2 | Zlib | ✅ |
| yaml-cpp | MIT | ✅ |
| console_bridge | BSD-3-Clause | ✅ |
| Python | PSF | ✅ |

**无 GPL 传染风险**（除项目自身外）。**结论：许可证无阻塞。**

---

*依赖矩阵结束。所有"结论"列基于本机实际 `package/` 目录核对（FACT）+ 官方版本表（FACT）。*
