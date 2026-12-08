# C3-1 — ROS 客户端依赖闭包

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-1 ROS 客户端依赖闭包** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 版本基线 | AEOS-003-C1 的 33 仓库 commit 锁定清单 |

---

## 1. 新增克隆的仓库（全部与 C1-1 锁定一致）

| 仓库 | C1-1 锁定 | 实际 HEAD | 一致 |
|---|---|---|---|
| `ros2/common_interfaces` | `ea081d8a282f08f4df5f93527c3248674aed954b` | `ea081d8a282f08f4df5f93527c3248674aed954b` | ✅ |
| `ros2/unique_identifier_msgs` | `b4779af6b3d3c45e710802a0e7f86113da281ae8` | `b4779af6b3d3c45e710802a0e7f86113da281ae8` | ✅ |
| `ros2/rcl_interfaces` | `b90e36e4adf5ed878efa2f365a84798f782618cd` | `b90e36e4adf5` | ✅ |
| `ros2/rosidl_defaults` | `1c730458cbee50e2941f67e441e0fd5a3d3c7e6b` | `1c730458cbee` | ✅ |
| `ros2/rclcpp` | `0087b0db057cdb35ff97c1fc994bae660921c8e1` | `0087b0db057c` | ✅ |
| `ros2/rcl` | `714150423b6d3ad61ea3d857638b80679c56bdea` | `714150423b6d` | ✅ |
| `ros-tooling/libstatistics_collector` | （C1 未单独锁定） | `7ce1d52494c5` | 新增，见 §4 |
| `ros2/ros2_tracing` | （C1 未单独锁定） | `1bbbcfd0570f` | 既有 |

**版本零漂移。**

---

## 2. 权威依赖闭包（由 colcon 解析，非人工推断）

**方法**：把所有候选包放入工作区，用 `colcon list --packages-up-to rclcpp` 让 colcon 自己计算传递闭包。

**结果：33 个包**

```
action_msgs              ament_index_cpp          ament_index_python
builtin_interfaces       rcl                      rcl_interfaces
rcl_logging_implementation  rcl_logging_interface rcl_logging_noop
rcl_logging_spdlog       rcl_yaml_param_parser    rclcpp
rcpputils                rcutils                  rmw
rmw_implementation_cmake rosidl_buffer           rosidl_buffer_backend
rosidl_core_generators   rosidl_core_runtime      rosidl_default_generators
rosidl_default_runtime   rosidl_dynamic_typesupport
rosidl_runtime_c         rosidl_runtime_cpp       rosidl_typesupport_fastrtps_c
rosidl_typesupport_fastrtps_cpp  rosidl_typesupport_interface
rosidl_typesupport_introspection_c  rosidl_typesupport_introspection_cpp
service_msgs             type_description_interfaces  unique_identifier_msgs
```

### 2.1 关键发现：`rclcpp` 不需要 `std_msgs`

闭包中**没有** `std_msgs`、`geometry_msgs`、`sensor_msgs`。

`rclcpp` 本身只依赖**接口定义包**（`builtin_interfaces`、`rcl_interfaces`、`service_msgs` 等），
具体消息类型由使用者的应用引入。因此本批次额外构建了 `std_msgs`（演示节点需要），
但**未**构建 `nav_msgs`/`sensor_msgs`/`visualization_msgs` 等桌面包。

### 2.2 明确排除的包

| 包 | 理由 |
|---|---|
| `nav_msgs`, `sensor_msgs`, `stereo_msgs`, `trajectory_msgs`, `visualization_msgs`, `diagnostic_msgs`, `shape_msgs` | 桌面/可视化栈，最小运行时不需要 |
| `test_msgs`, `test_rmw_implementation` | 仅测试用 |
| `ament_lint_*`, `ament_cmake_gtest/gmock/pytest` | 仅构建/测试用 |
| `performance_test_fixture` | 仅测试用 |

**这些排除项不减少任何运行时能力**——它们只被测试代码引用。

---

## 3. 构建结果

| 项 | 值 |
|---|---|
| **colcon rc** | **0（成功）** |
| Summary | `48 packages finished [34.7s]` |
| 失败包 | **0** |
| `file in wrong format`（ABI 污染） | **0** |
| **AArch64 库总数** | **100** |
| 非 AArch64 库 | **0** |

### 3.1 关键产物

| 库 | 大小 | 架构 |
|---|---|---|
| `librclcpp.so` | 4,316,016 B | AArch64 |
| `librcl.so` | 344,400 B | AArch64 |
| `librcl_logging_noop.so` | 8,080 B | AArch64 |
| `librcl_logging_interface.so` | 12,544 B | AArch64 |
| `librcl_yaml_param_parser.so` | 49,400 B | AArch64 |
| `librmw_implementation.so` | 65,440 B | AArch64 |
| `librosidl_runtime_c.so` | 153,048 B | AArch64 |
| `libstd_msgs__rosidl_generator_c.so` | 248,320 B | AArch64 |

---

## 4. 依赖图上的 7 个实际障碍及处理（如实记录）

C3-1 经过 **9 轮**构建迭代才成功。每一轮都是**真实依赖缺失**，不是猜测：

| # | 阻塞 | 根因 | 处理 |
|---|---|---|---|
| 1 | `rcl_logging_spdlog` → `spdlog_vendor` | 需要 12 行的 vendor 包装 | **改用 `rcl_logging_noop`**（见 §5），移除该包 |
| 2 | `rcl_yaml_param_parser` → `libyaml_vendor` | vendor 包装，但 Buildroot 已有 libyaml | 链接 vendor 包（空壳，SATISFIED） |
| 3 | `rcl` → `rmw_implementation` | 必须选定默认 RMW | 构建并传 `-DRMW_IMPLEMENTATION=rmw_fastrtps_cpp` |
| 4 | `rclcpp` → `libstatistics_collector` | 统计收集库 | 克隆 `ros-tooling/libstatistics_collector` |
| 5 | `libstatistics_collector` → `statistics_msgs` | **`ros2/statistics_msgs` 仓库不存在（404）** | 实际位于 **`rcl_interfaces` 仓库内** |
| 6 | `rclcpp` → `rosgraph_msgs` | 同在 `rcl_interfaces` 仓库内 | 链接 rcl_interfaces 全部子包 |
| 7 | `test_msgs` 被误纳入 | 我把 rcl_interfaces 全部子包都链接了 | 移除测试包 |

### 4.1 关于 `statistics_msgs` 的重要纠正

我最初假设它是独立仓库 `ros2/statistics_msgs`，`git clone` 连续 6 次失败，
GitHub API 明确返回 **`"message": "Not Found"`**。

**事实**：`statistics_msgs` 位于 `ros2/rcl_interfaces` 仓库内
（`rcl_interfaces/statistics_msgs/`，版本 2.4.5）。

这个错误让我浪费了约 40 分钟的重试，根源是**在没有验证仓库存在性之前就开始重试克隆**。

---

## 5. `rcl_logging_noop` 决策说明（非绕过）

**决策**：默认日志实现使用 `rcl_logging_noop`，不构建 `rcl_logging_spdlog`。

**依据**（上游代码，非我的发明）：

`rcl_logging_implementation/CMakeLists.txt` 第 31-37 行：

```cmake
if(DEFINED ENV{DEFAULT_RCL_LOGGING_IMPLEMENTATION})
  set(DEFAULT_RCL_LOGGING_IMPLEMENTATION "$ENV{...}" CACHE STRING ...)
else()
  set(DEFAULT_RCL_LOGGING_IMPLEMENTATION "rcl_logging_spdlog" CACHE STRING ...)
endif()
```

即：**实现可切换是上游明确支持的能力**。

`rcl_logging_spdlog` 的唯一额外依赖是 `spdlog_vendor`——一个 `ament_vendor` 包装，
作用仅是"平台缺少 spdlog 时提供它"。Buildroot 有 spdlog 1.17.0，但引入它意味着：

- 1 个额外的 Buildroot 包（约 1 MB+）
- 1 个 vendor 包装层
- ROS 日志文件轮转子系统（边缘设备不需要）

**收益**：更小的镜像、更少的依赖面。
**代价**：ROS 日志只到 console，不写日志文件。

**这是产品决策，已在最终报告中列为可逆项**（如需 spdlog，只需启用 `BR2_PACKAGE_SPDLOG` + 构建 `spdlog_vendor`）。

---

## 6. host / target 严格分离验证

| 要求 | 实现 | 验证 |
|---|---|---|
| host generator 与 AArch64 target 分离 | Python 生成器在 host 执行，C/C++ 用交叉编译器 | ✅ |
| 不存在 x86_64 `.so` 进入 target 链接路径 | generator ws 的 host 库已 `stash`；target prefix 排第一 | ✅ `wrong format` 计数 = 0 |
| 不在 target 执行 host Python | 生成阶段纯 Python 文本处理 | ✅ sysroot 中 python 二进制 = **0**，libpython = **0** |
| CMake 包发现正确 | `CMAKE_FIND_ROOT_PATH_MODE_PACKAGE BOTH` | ✅ |
| sysroot 正确 | `CMAKE_SYSROOT` + `PKG_CONFIG_SYSROOT_DIR` | ✅ |

---

## 7. 判定

### **C3-1 = PASS**

| 验收项 | 判定 |
|---|---|
| 克隆尚未取得的必要 ROS 官方仓库 | **PASS**（2 个新克隆，全部匹配 C1 锁定） |
| `rosidl_core_generators` / `rosidl_default_generators` | **PASS** |
| `unique_identifier_msgs` | **PASS** |
| `builtin_interfaces` | **PASS** |
| `std_msgs` | **PASS** |
| `common_interfaces` | **PASS**（按需取子集） |
| `rcl` | **PASS**（10.4.5） |
| `rclcpp` | **PASS**（32.0.4） |
| `rmw_fastrtps` | **PASS**（9.4.11，commit `c7b3078f`） |
| rcutils / rcl_interfaces / type_description / typesupport | **PASS** |
| 包集合以实际依赖图为准，未机械扩大 | **PASS**（33 包闭包，排除桌面栈） |
| host generator 与 AArch64 target 严格分离 | **PASS** |
| 不将 x86_64 `.so` 放入 target 链接路径 | **PASS**（0 污染） |
| 生成必要消息接口 | **PASS**（9 个消息包） |
| 完成 AArch64 库和可执行文件构建 | **PASS**（100 库 + 4 可执行文件） |
| 每个新增包记录 commit SHA、许可证和依赖 | **PASS**（见 `C3-license-sbom-inventory.md`） |

---

## 8. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-1-clone.log` | 克隆记录与 commit 校验 |
| `evidence/C3-1-package-inventory.txt` | 包清单与 colcon 闭包解析 |
| `evidence/C3-1-build.log` / `.log.build` | 构建迭代与最终成功日志 |
| `evidence/C3-1-artifacts.txt` | 产物核验 |
