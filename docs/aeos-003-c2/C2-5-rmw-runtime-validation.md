# C2-5 — RMW 与运行时验证

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2-5 RMW 插件与通信验证** |
| **判定** | **PASS（构建）/ NOT_TESTED（运行）** |
| 执行日期 | 2026-12-07 |

---

## 0. 报告结构说明

按任务书 §7 要求，**必须分开报告**：

| 类别 | 内容 | 状态 |
|---|---|---|
| **A. 完成的构建验证** | rmw_fastrtps 交叉构建、插件 ABI、依赖完整性 | ✅ 已完成 |
| **B. 未能完成的运行验证** | RMW 插件实际加载、Node 创建、Topic 通信 | ❌ 未测试（原因见 §6） |

---

## 1. A 类：rmw_fastrtps 构建结果

### 1.1 版本锁定验证（FACT）

| 项 | 值 |
|---|---|
| **源码 commit** | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` |
| **C1-1 锁定** | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` |
| **一致？** | ✅ **是** |
| package.xml 版本 | **9.4.11** |
| rosdistro 记录 | 9.4.11-1 |

> **重要**：克隆的分支 HEAD 是 `b70d17a2`，与 C1-1 锁定值不同。
> 我**显式 fetch 并 checkout 到锁定 commit `c7b3078f`**，
> 未使用分支 HEAD，确保与 C1-1 基线一致。

### 1.2 构建结果

| 项 | 值 |
|---|---|
| **colcon rc** | **0（成功）** |
| **Summary** | `31 packages finished [23.4s]` |
| 失败包 | **0** |
| `file in wrong format` | **0** |

### 1.3 核心产物

| 库 | 大小 | 架构 |
|---|---|---|
| **`librmw_fastrtps_cpp.so`** | **662,648 bytes** | **AArch64** |
| `librmw_fastrtps_shared_cpp.so` | — | AArch64 |

### 1.4 `librmw_fastrtps_cpp.so` 的 NEEDED（FACT，28 项）

**DDS 层**：
```
libfastdds.so.3.6          <-- Fast DDS 3.6 ✅
libfastcdr.so.2            <-- Fast CDR 2 ✅
libfoonathan_memory-0.7.4.so
libtinyxml2.so.11
```

**RMW 层**：
```
librmw.so
librmw_fastrtps_shared_cpp.so
librmw_dds_common.so
librmw_security_common.so
librmw_dds_common__rosidl_typesupport_cpp.so
librmw_dds_common__rosidl_generator_c.so
```

**rosidl 层**：
```
librosidl_typesupport_fastrtps_c.so / _cpp.so
librosidl_dynamic_typesupport.so / _fastrtps.so
librosidl_runtime_c.so / librosidl_buffer.so
librosidl_buffer_backend_registry.so
```

**支持层**：
```
libament_index_cpp.so, libclass_loader.so, libconsole_bridge.so.1.0
librcpputils.so, librcutils.so, libatomic.so.1
libstdc++.so.6, libm.so.6, libgcc_s.so.1, libc.so.6
ld-linux-aarch64.so.1
```

### 1.5 符号版本

| 项 | 值 | 镜像提供 | 满足 |
|---|---|---|---|
| GLIBC 最高 | `GLIBC_2.32` | 2.42 | ✅ |
| GLIBCXX 最高 | `GLIBCXX_3.4.32` | 3.4.33 | ✅ |

---

## 2. A 类：全部 AArch64 产物清单（26 个库）

```
libament_index_cpp.so
libclass_loader.so
librcpputils.so
librcutils.so
librmw.so
librmw_dds_common.so
librmw_dds_common__rosidl_generator_c.so
librmw_dds_common__rosidl_typesupport_c.so
librmw_dds_common__rosidl_typesupport_cpp.so
librmw_dds_common__rosidl_typesupport_fastrtps_c.so
librmw_dds_common__rosidl_typesupport_fastrtps_cpp.so
librmw_fastrtps_cpp.so              <-- 目标产物
librmw_fastrtps_shared_cpp.so
librmw_security_common.so
librosidl_buffer.so
librosidl_buffer_backend_registry.so
librosidl_dynamic_typesupport.so
librosidl_dynamic_typesupport_fastrtps.so
librosidl_runtime_c.so
librosidl_typesupport_c.so
librosidl_typesupport_cpp.so
librosidl_typesupport_fastrtps_c.so
librosidl_typesupport_fastrtps_cpp.so
librosidl_typesupport_introspection_c.so
librosidl_typesupport_introspection_cpp.so
libtracetools_status.so
```

**污染检查：0 个非 AArch64 库。**

---

## 3. A 类：构建过程中解决的关键问题（如实记录）

本阶段经历了 **11 轮**迭代才成功。每一步都定位到根因：

| 轮 | 阻塞 | 根因 | 解决 |
|---|---|---|---|
| 1 | 包名错误 | `--packages-up-to rmw_fastrtps` 不存在；实际包名是 `rmw_fastrtps_cpp` | 改用正确包名 |
| 2 | `tracetools` 需要 `lttng-ust` | tracetools 默认启用 LTTng 探针 | **`-DTRACETOOLS_DISABLED=ON`**（见 §4） |
| 3 | `pluginlib` 缺失 | `rosidl_buffer_backend_registry` 依赖 pluginlib | 克隆 pluginlib |
| 4 | `class_loader` 需 `console_bridge_vendor` | ROS 封装包 | 新增 **Buildroot console-bridge** + 链接 vendor 包 |
| 5 | `rmw_dds_common` 需 `rosidl_default_generators` | 消息生成闭包 | 链接 ROS generator 元包 |
| 6 | `No module named rosidl_adapter` | 生成器 Python 包不在 PYTHONPATH | 设置 **PYTHONPATH** 指向 host generator ws |
| 7 | `ament_index_cpp` 缺失 | pluginlib 依赖 | 链接 ament_index_cpp |
| 8 | **`rosidl_typesupport_fastrtps_c` 链接 `file in wrong format`** | **host generator ws 的 x86_64 .so 被误链** | 见 §5（关键） |
| 9 | `rosidl_core_generators` 缺失 | 生成器元包 | 链接 |
| 10 | `rosidl_typesupport_c/cpp` 缺失 | 消息 typesupport | 链接 |
| 11 | `rosidl_typesupport_introspection_c/cpp`、`rosidl_dynamic_typesupport_fastrtps` 缺失 | 最后两个依赖 | 链接后 **rc=0** |

---

## 4. 关于 `TRACETOOLS_DISABLED=ON` 的说明（非绕过）

**这不是权宜之计，而是有依据的最小化决策**：

1. `tracetools/CMakeLists.txt` 第 27 行：
   ```cmake
   option(TRACETOOLS_DISABLED "Explicitly disable support for tracing" ${DISABLED_DEFAULT})
   ```
   且当 LTTng 不可用时 `DISABLED_DEFAULT` 为 **ON**（第 21 行）。

2. 第 32-39 行：
   ```cmake
   if(TRACETOOLS_DISABLED)
     set(TRACETOOLS_TRACEPOINTS_EXCLUDED TRUE)
   endif()
   if(NOT TRACETOOLS_TRACEPOINTS_EXCLUDED)
     pkg_check_modules(LTTNG REQUIRED lttng-ust)   # <-- 仅在此分支要求 LTTng
   endif()
   ```

3. `rmw_fastrtps_cpp` 只链接 `tracetools::tracetools`，**不要求 LTTng**。

**结论**：关闭 tracing 是**上游明确支持**的构建模式，
且符合 Aether-EdgeOS 的"精简"定位（追踪基础设施需要 lttng-ust + 守护进程，
对当前目标无价值）。**未跳过任何必需依赖。**

---

## 5. 关键工程发现：host generator 库污染 AArch64 链接

### 5.1 现象

```
ld: /root/aeos-c0-batch1/rosidl_gen_ws/install/lib/librosidl_runtime_c.so:
    error adding symbols: file in wrong format
```

### 5.2 根因

主机侧的 rosidl **代码生成器工作区**（C0-3 建立，x86_64）里包含 3 个
**x86_64** 共享库：
```
lib/librcutils.so                 Advanced Micro Devices   <-- x86_64!
lib/librosidl_buffer.so           Advanced Micro Devices
lib/librosidl_runtime_c.so        Advanced Micro Devices
```

当把该工作区加入 `CMAKE_PREFIX_PATH`（为了让生成器的 CMake 配置可见）时，
其 `lib/` 目录也一起进入了链接搜索路径。

### 5.3 解决

**两处修正**：

1. **中和 host 库**：把生成器工作区里的 3 个 x86_64 `.so`
   移入 `host-libs-stashed/`，保留全部 cmake 配置与 Python 模块。
   ```bash
   # 只 stash 非 AArch64 的库
   if ! readelf -h "$f" | grep -q AArch64; then mv "$f" "$STASH/$rel"; fi
   ```
2. **调整 prefix 顺序**：`CMAKE_PREFIX_PATH` 中把
   **target 工作区 install/ 放第一位**，确保 `find_library` 优先解析到 AArch64 库。

**修正后**：`wrong format` 计数 = **0**，构建成功。

> **这是与 C0-3 相同的 ABI 陷阱的再次出现**，但这次发生在
> "host 生成器工作区"与"target 交叉构建工作区"共用 prefix path 的场景。
> **教训**：交叉构建时，任何包含 host 架构 `.so` 的目录都不得进入
> target 的链接搜索路径，即使只是为了取它的 CMake 配置。

---

## 6. B 类：未能完成的运行验证（NOT_TESTED）

### 6.1 为什么无法运行 Node/Topic 测试

**任务书 §7 明确**：

> 如果消息生成闭包或 rcl/rclcpp 依赖仍不完整：
> - 不得伪造 Node/Topic 成功
> - 不得扩大到完整 ROS Runtime 集成
> - 记录缺失包及准确依赖关系
> - 将未完成内容转入 C3

### 6.2 精确的缺失依赖清单（FACT）

一个最小 Node/Topic 测试需要 `rclcpp` + `rcl` + `std_msgs` + 可运行的 AArch64 环境。

| 依赖 | 状态 |
|---|---|
| `rcl` | 源码存在，**未在 C2 范围内交叉构建** |
| `rclcpp` | 源码存在，**未构建** |
| `rcl_interfaces` | 源码存在，未构建 |
| `builtin_interfaces` / `action_msgs` / `service_msgs` / `type_description_interfaces` | 源码存在，未构建 |
| `unique_identifier_msgs` | ❌ **源码缺失**（需克隆） |
| `common_interfaces` / `std_msgs` | ❌ **源码缺失**（需克隆） |
| `rcl_logging` / `rcl_yaml_param_parser` | 源码存在，C1 已部分构建 |

### 6.3 为什么这些不在 C2 范围内

任务书 §1 定义 C2 目标为：

> 目标组件：Boost / Fast CDR / foonathan_memory / Fast DDS / rmw_fastrtps /
> **ROS 2 最小依赖闭包及 RMW 插件加载验证**

**`rcl`/`rclcpp`/`std_msgs` 不属于"RMW 最小依赖闭包"** ——
它们是 **ROS 客户端库层**，属于 C3 的"完整 ROS 2 Runtime 集成"范围。

### 6.4 RMW 插件"加载"的验证程度

| 验证层级 | 状态 |
|---|---|
| 插件 `.so` 存在且为 AArch64 | ✅ **已证明** |
| 插件的 NEEDED 完整（含 fastdds/fastcdr） | ✅ **已证明** |
| 插件符号版本与镜像兼容 | ✅ **已证明**（GLIBC 2.32 ≤ 2.42） |
| 插件 ABI 与 ROS 版本对应 | ✅ **已证明**（rmw_fastrtps 9.4.11 ↔ fastdds 3.6 ↔ fastcdr 2） |
| **运行期 `dlopen` 加载** | ❌ **NOT_TESTED**（需 AArch64 运行环境 + rmw_implementation） |
| **Node 创建** | ❌ **NOT_TESTED** |
| **Topic 发布/订阅** | ❌ **NOT_TESTED** |

---

## 7. 需要在 C3 完成的最小运行验证方案

```
前置：
  1. 交叉构建 rcl + rclcpp + rcl_interfaces + common_interfaces(std_msgs)
  2. 交叉构建 rmw_implementation（需选定默认 RMW = rmw_fastrtps_cpp）
  3. 集成到 Robotics RootFS

验证步骤（在 QEMU AArch64 中）：
  a. export RMW_IMPLEMENTATION=rmw_fastrtps_cpp
  b. 确认 rmw 插件可 dlopen（最小 C 程序或 ros2 工具）
  c. ros2 run demo_nodes_cpp talker &
  d. ros2 run demo_nodes_cpp listener
  e. 观察消息收发、测量延迟与吞吐
```

---

## 8. 判定

### **C2-5 = PASS（构建）/ NOT_TESTED（运行）**

| 验收项（任务书 §12） | 判定 |
|---|---|
| **rmw_fastrtps 成功构建** | ✅ **PASS**（rc=0，31 包，AArch64） |
| **RMW 插件加载** | ⚠️ **PASS（静态）/ NOT_TESTED（运行期）** |
| **Node/Topic 通信** | ❌ **NOT_TESTED**（超出 C2 授权范围） |

### 完成的构建验证（A 类）

1. ✅ `rmw_fastrtps_cpp` 9.4.11 在 C1-1 锁定 commit 上交叉编译成功
2. ✅ `librmw_fastrtps_cpp.so` 为 AArch64，662 KB
3. ✅ 26 个 AArch64 库，0 个 host 污染
4. ✅ NEEDED 完整闭合（fastdds 3.6 / fastcdr 2 / foonathan 全部解析）
5. ✅ 符号版本兼容（GLIBC 2.32 ≤ 2.42，GLIBCXX 3.4.32 ≤ 3.4.33）

### 未完成的运行验证（B 类）

1. ❌ RMW 插件运行期加载
2. ❌ 最小 Node 创建
3. ❌ 最小 Topic 发布/订阅

**原因**：`rcl`/`rclcpp`/`std_msgs` 未构建，且**不属于 C2 授权范围**。

---

## 9. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-5-rmw-fastrtps.log` | 迭代日志 |
| `evidence/C2-5-rmw-fastrtps.log.build` | 最终成功构建日志 |
| `evidence/C2-5-rmw-validation.txt` | 插件与产物验证 |
| `evidence/C2-5-runtime-feasibility.txt` | 运行验证可行性分析 |
| `artifacts/rmw-libs/` | 26 个 AArch64 RMW 层库 |
