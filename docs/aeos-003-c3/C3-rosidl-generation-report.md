# C3 — rosidl 消息生成报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-1 rosidl 消息生成** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 核心结论

**消息接口生成在 AArch64 交叉构建中完全成功，且目标侧不需要 Python 运行时。**

这是 C0-3 已论证的 host/target 分离方案在真实构建中的再次验证。

---

## 2. 生成的 9 个消息包

| 包 | 版本 | 消息数量 | 生成的库 |
|---|---|---|---|
| `builtin_interfaces` | 2.4.5 | 2（Time、Duration） | 4 |
| `std_msgs` | 5.9.4 | 30+ | 4 |
| `rcl_interfaces` | 2.4.5 | 10+ | 4 |
| `rosgraph_msgs` | 2.4.5 | 1（Clock） | 4 |
| `action_msgs` | 2.4.5 | 3 | 4 |
| `service_msgs` | 2.4.5 | 1 | 4 |
| `statistics_msgs` | 2.4.5 | 2 | 4 |
| `type_description_interfaces` | 2.4.5 | 5 | 4 |
| `unique_identifier_msgs` | 2.8.1 | 1（UUID） | 4 |

**每个消息包生成 4 个类型支持库**：

```
lib<pkg>__rosidl_generator_c.so        # C 结构体 + 序列化
lib<pkg>__rosidl_generator_cpp.so      # C++ 类型
lib<pkg>__rosidl_typesupport_c.so      # C 类型支持分派
lib<pkg>__rosidl_typesupport_cpp.so    # C++ 类型支持分派
```

---

## 3. 生成流程（FACT）

```
  .msg / .idl 源文件
        |
        v
  [HOST x86_64]  rosidl_adapter    (Python)  --  .msg -> .idl
                 rosidl_parser     (Python)  --  解析
                 rosidl_generator_c/cpp (Python) --  生成 C/C++ 源码
        |
        v
  生成的 .c / .cpp 源码
        |
        v
  [TARGET AArch64]  aarch64-buildroot-linux-gnu-gcc/g++  --  编译
        |
        v
  lib<pkg>__rosidl_*.so (AArch64)
```

**关键点**：所有 Python 代码生成步骤在 **host** 执行；只有最终的 C/C++ 编译走交叉编译器。

---

## 4. host/target 分离的证明

| 检查 | 结果 | 含义 |
|---|---|---|
| sysroot 中的 python 可执行文件 | **0 个** | 目标系统没有 Python |
| sysroot 中的 libpython | **0 个** | 不需要目标 Python 运行时 |
| 目标库中出现 python 依赖 | **无** | 生成的库不链接 Python |
| 生成器工作区的 x86_64 `.so` | 已 `stash` 到 `host-libs-stashed/` | 不会污染 target 链接 |
| 构建日志 `file in wrong format` | **0** | 无 ABI 冲突 |

### 4.1 遇到的 ABI 陷阱（与 C2 同类，已修复）

第一次链接失败：

```
ld: .../rosidl_gen_ws/install/lib/librosidl_runtime_c.so:
    error adding symbols: file in wrong format
```

**根因**：host 生成器工作区里有 3 个 **x86_64** 共享库
（`librcutils.so`、`librosidl_buffer.so`、`librosidl_runtime_c.so`）。
当把该工作区加入 `CMAKE_PREFIX_PATH` 时，其 `lib/` 也进入了 target 的链接搜索路径。

**修复**：
1. 把生成器工作区里所有**非 AArch64** 的 `.so` 移入 `host-libs-stashed/`（保留 cmake 配置和 Python 模块）；
2. `CMAKE_PREFIX_PATH` 中把 **target install 放第一位**。

**修复后**：`wrong format` = 0。

---

## 5. 验证：生成的头文件与库

| 检查 | 结果 |
|---|---|
| `std_msgs/msg/string.hpp` 等 C++ 头文件 | ✅ 存在（211 个 `.hpp`） |
| 头文件安装布局 | `include/std_msgs/std_msgs/msg/*.hpp`（ROS 标准布局） |
| 生成的库为 AArch64 | ✅ 全部 |
| 消息定义随镜像分发（运行时 introspection 需要） | ✅ `share/<pkg>/msg/` |

---

## 6. 判定

### **C3-1 消息生成 = PASS**

| 验收项 | 判定 |
|---|---|
| 必要消息接口已生成 | **PASS**（9 个包） |
| C 与 C++ 两种类型支持均生成 | **PASS**（每包 4 个库） |
| 生成的代码编译为 AArch64 | **PASS** |
| 目标侧不需要 Python | **PASS**（0 个 python 文件） |
| 无 host/target ABI 污染 | **PASS**（0 次 wrong format） |
| 消息定义随镜像分发 | **PASS** |

---

## 7. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-1-build.log.build` | colcon 构建日志（含生成步骤） |
| `evidence/C3-1-artifacts.txt` | 产物清单与头文件验证 |
