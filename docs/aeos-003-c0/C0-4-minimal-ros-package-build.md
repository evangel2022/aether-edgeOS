# C0-4 — 最小 ROS C++ 包构建

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-4 最小 ROS C++ 示例包** |
| **判定** | **PASS（部分）** — C++ 工具链与 `rmw` 抽象层验证通过；`rcl`/`rclcpp` 未完成 |
| 执行日期 | 2026-12-02 |

---

## 0. 判定说明

C0-4 的验收目标是"构建最小 C++ ROS 示例包（优先验证 rclcpp 最小依赖链）"。
本阶段的**实际情况**：

| 目标 | 状态 |
|---|---|
| AArch64 C++20 编译与链接 | ✅ **PASS** |
| `rmw` 抽象层交叉编译 | ✅ **PASS**（`librmw.so` AArch64） |
| `rcl` 交叉编译 | ❌ **BLOCKED**（缺 target libyaml） |
| `rclcpp` 交叉编译 | ❌ **NOT_TESTED**（rcl 未完成） |
| 最小 C++ ROS 示例包（链接 rclcpp） | ❌ **BLOCKED** |

**判定**：**PASS（部分）**。已达成目标的**大部分关键技术验证**，
但在 `rcl` 层遇到一个**明确的、可修复的**依赖缺口。

> 任务书 §7 明确："如果前置失败，记录失败证据和根因，不要强行继续。"
> 本报告严格遵守：**在 `rcl_yaml_param_parser` 处停止**，记录根因，不强行绕过。

---

## 1. 已完成的验证（FACT）

### 1.1 AArch64 C++20 编译与链接

| 项 | 结果 |
|---|---|
| 编译 | ✅ `-std=c++20` 成功 |
| 链接 | ✅ 生成 PIE 可执行文件 |
| ELF 类型 | `DYN (Position-Independent Executable)` |
| **Machine** | **AArch64** |
| 测试内容 | `std::vector`、`std::map`、`std::make_unique`、lambda、泛型 |

`-- NEEDED` 动态依赖（**全部正确**）：
```
libstdc++.so.6
libm.so.6
libgcc_s.so.1
libc.so.6
ld-linux-aarch64.so.1
```

`GLIBCXX` 符号版本要求：**`GLIBCXX_3.4`**（镜像提供至 `GLIBCXX_3.4.33`，**余量充足**）

### 1.2 AArch64 库交叉构建成果（8 个）

| 库 | 架构 | 说明 |
|---|---|---|
| `librcutils.so` | **AArch64** | 基础 C 工具库 |
| `librcpputils.so` | **AArch64** | C++ 工具库 |
| `librosidl_buffer.so` | **AArch64** | 消息缓冲区 |
| `librosidl_runtime_c.so` | **AArch64** | 消息运行时（C） |
| `librosidl_dynamic_typesupport.so` | **AArch64** | 动态类型支持 |
| `librcl_logging_interface.so` | **AArch64** | 日志接口 |
| `librcl_logging_noop.so` | **AArch64** | 日志空实现 |
| **`librmw.so`** | **AArch64** | **RMW 抽象接口层** |

**其中 `librmw.so` 的交叉编译成功具有关键架构意义**，见 §3。

---

## 2. 阻塞点：`rcl_yaml_param_parser` 缺 target libyaml

### 2.1 失败证据

```
Failed   <<< rcl_yaml_param_parser [0.21s, exited with code 1]

CMake Error at .../FindPackageHandleStandardArgs.cmake:290 (message):
  Could NOT find yaml (missing: YAML_PKG_CONFIG_FOUND)
```

### 2.2 根因（FACT，逐项核实）

| 检查 | 结果 |
|---|---|
| `$SYSROOT/usr/lib/libyaml*` | ❌ **不存在** |
| `$SYSROOT/usr/include/yaml.h` | ❌ **不存在** |
| `$SYSROOT/usr/lib/pkgconfig/yaml-0.1.pc` | ❌ **不存在** |
| Buildroot 是否提供 `libyaml` 包 | ✅ **存在**，版本 **0.2.5** |
| `BR2_PACKAGE_LIBYAML` 是否启用 | ❌ **未设置** |

**根因**：Buildroot **有** `libyaml` 包，但当前目标镜像**未启用**它。
`rcl_yaml_param_parser` 是 ROS 2 参数解析的必需组件，硬依赖 libyaml。

### 2.3 这是**配置缺口**，不是**架构阻塞**

| 判断 | 依据 |
|---|---|
| 是否可在 Buildroot 中修复 | ✅ **可以**——只需 `BR2_PACKAGE_LIBYAML=y` |
| 是否需要修改正式配置 | ❌ **是**（超出本批次授权） |
| 是否是 ROS 或工具链的架构性问题 | ❌ **不是** |
| 修复成本 | 🟢 **低**（启用一个已有包 + 重建镜像） |

**结论**：这是一个**明确、可修复**的配置项，**不构成 NO_GO 理由**。
但本批次**无授权修改正式 defconfig**，因此在此**如实停止**。

---

## 3. 关键架构发现：`rmw` 是 DDS 无关的

这是本阶段**最有价值的架构结论**。

### 3.1 事实

`librmw.so` **交叉编译成功为 AArch64**，且**未引入任何 DDS 依赖**。

| 项 | 结果 |
|---|---|
| `rmw` 是否依赖 Fast DDS / Cyclone DDS | ❌ **否**（`package.xml` 无 DDS 依赖） |
| `rmw` 是否依赖 `rmw_fastrtps` / `rmw_cyclonedds` | ❌ **否** |
| `librmw.so` 架构 | ✅ AArch64 |

### 3.2 含义

```
rmw  = RMW 抽象接口（纯 C，无 DDS）
  ↑
  ├── rmw_fastrtps_cpp   （实现，依赖 Fast DDS）
  └── rmw_cyclonedds_cpp （实现，依赖 Cyclone DDS）
```

**这证明 AEOS-003-A 中"RMW 抽象不绑定单一 DDS"的架构要求是可达成的**——
`rmw` 接口层可以独立于任何 DDS 构建。

### 3.3 但对 `rclcpp` 的实际影响（重要限制）

| 层 | 是否 DDS 无关 |
|---|---|
| `rmw`（接口） | ✅ 是（已实证） |
| `rmw_implementation` | ⚠️ 需要一个默认 RMW 才能完成 |
| `rclcpp` | ⚠️ 运行期需要具体 RMW 实现 |

**实测**：`rmw_implementation` 报错
```
Could not find ROS middleware implementation 'NOTFOUND'.
Choose one of the following:
```
——即**构建 `rmw_implementation` 必须指定一个具体的 RMW 实现**。

**结论**：`rclcpp` 的**运行期**必须有一个 DDS 实现。
这印证了 AEOS-003-C0-6 的判断：**C1 阶段无法完全避开 DDS**。

---

## 4. 完整失败链记录（如实记录）

本阶段共经历 **7 轮**迭代才到达边界：

| 轮 | 现象 | 根因 | 处理 |
|---|---|---|---|
| 1 | `rcpputils` / `rcl_logging` / `rmw` clone 失败 | 网络瞬时故障 | 重试 3–4 次后成功 |
| 2 | `rcl_yaml_param_parser` 缺 `ament_cmake_ros` | `ament_cmake_ros` 未被构建 | 构建它 |
| 3 | `ament_cmake_ros` 构建失败 | meta 包依赖 `rmw_test_fixture` → 需 `rmw` | 加 `COLCON_IGNORE` 排除测试夹具 |
| 4 | `rmw_test_fixture` 需 `rmw` | 循环依赖 | 同上 |
| 5 | `rmw` 缺 `rosidl_dynamic_typesupport` | 未克隆该仓 | 克隆并构建 |
| 6 | `rcl_logging_spdlog` 缺 `spdlog_vendor` | vendor 包未克隆 | 克隆 4 个 vendor 包 |
| 7 | `spdlog_vendor` 缺 `vcs` 工具 | `ament_vendor` 需要 vcstool | 在 venv 安装 `vcstool 0.3.0` |
| **8** | **`rcl_yaml_param_parser` 缺 target libyaml** | **Buildroot 未启用 `BR2_PACKAGE_LIBYAML`** | **超出授权，停止** |

**每一轮都是真实阻塞，逐一定位根因后推进。** 最终停在**需要改正式配置**的位置，
这正是任务书 §13 规定的**停机条件**（"需要修改正式系统配置"）。

---

## 5. 逐项验收

| 验收项（任务书 §7） | 判定 | 说明 |
|---|---|---|
| rclcpp 最小依赖链 | **BLOCKED** | 到 `rcl_yaml_param_parser` 为止，缺 target libyaml |
| rosidl 生成接口 | **PASS** | C0-3 已完成（7 文件 → AArch64） |
| AArch64 交叉编译 | **PASS** | 8 个库 + 1 个可执行文件 |
| 链接正确性 | **PASS** | PIE 链接成功，NEEDED 正确 |
| ELF 架构 | **PASS** | 全部 `Machine: AArch64` |
| ABI 和动态库依赖 | **PASS** | `GLIBCXX_3.4` / `GLIBC_2.17`，余量充足 |

### 本批次**未**要求的内容（已遵守）

| 任务书要求 | 遵守 |
|---|---|
| 不要求完整 ROS Runtime | ✅ 未构建 |
| 不要求运行 DDS | ✅ 未构建、未运行任何 DDS |
| 不要求集成正式 RootFS | ✅ 未集成 |

---

## 6. 判定

### **C0-4 = PASS（部分）**

**已证明**：
1. Buildroot 的 AArch64 g++ 14.3.0 **能完整编译并链接 C++20**，ABI 安全
2. `rmw` 抽象层**可以独立于 DDS 交叉编译**
3. rosidl 全链 + rcutils + rcpputils + rcl_logging **均能交叉构建为 AArch64**

**未达成**：
- `rcl` / `rclcpp` 的交叉构建
- 最小 C++ ROS 示例包

**阻塞原因**：`BR2_PACKAGE_LIBYAML` 未启用（**配置缺口，非架构阻塞**）

### 恢复所需（C1）

| # | 需要 | 授权类型 |
|---|---|---|
| **V1** | 在 defconfig 启用 `BR2_PACKAGE_LIBYAML=y` 并重建镜像 | **修改正式配置** |
| **V2** | 确定一个 DDS 实现（`rmw_implementation` 强制要求） | 设计决策 + 构建 |
| **V3** | 在 Buildroot 中启用 Boost/OpenSSL 等 DDS 依赖 | 修改正式配置 |

> **V1 与 V2 是 C1 的两个入口条件**。V1 是简单的配置项；V2 是架构决策。

---

## 7. 对 C1 的建议

1. **先做 V1**（启用 libyaml）——成本最低，可立刻解锁 `rcl` 构建
2. **再补 `rcl`**，确认 `librmw.so` 之上能否构建成功
3. **然后决策 RMW**（V2）——建议先做 Fast DDS 最小构建（见 C0-6）
4. **最后做 `rclcpp` + 示例包**

**不要**跳过 V1 直接尝试 DDS：`rclcpp` 需要 `rcl`，`rcl` 需要 `rcl_yaml_param_parser`，
后者需要 libyaml。**这是硬依赖顺序。**

---

## 8. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C0-4-cpp.log` | C++ 工具链验证与历次迭代日志 |
| `evidence/C0-4-rcl-build.log` | `rcl` 链交叉构建（最终失败于 libyaml） |
| `evidence/C0-4-rcl-rmw-build.log` | `rmw` 构建成功记录 |
| `evidence/C0-4-target-build.log` | 早期目标构建尝试 |
| `evidence/C0-4-dependency-boundary.log` | 依赖边界分析 |
| `evidence/C0-4-rcl-rmw-build.log` | 含 `librmw.so` AArch64 的证据 |
