# C0-3 — rosidl 交叉编译原型

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-3 rosidl host/target 分离**（本批次**最关键**验证） |
| **判定** | **PASS** |
| 执行日期 | 2026-12-02 |

---

## 0. 结论先行

**rosidl 的 host/target 分离在本项目上被实证成立。**

| 关键事实 | 证据 |
|---|---|
| 代码生成**完全在 host（x86_64）** 执行 | host Python 3.14.5，`pgrep qemu-aarch64` = 0 |
| 生成产物**是架构中立的源码** | 7 个 `.h`/`.c` 文件，纯文本 |
| 生成源码用 **AArch64 gcc** 编译成功 | 3/3 目标文件，`Machine: AArch64` |
| 链接为 AArch64 共享库成功 | `libaether_demo.so`，`Machine: AArch64` |
| **没有错误地执行 AArch64 Python** | 全程零 AArch64 解释器 |
| 动态依赖正确 | `librosidl_runtime_c.so`、`librcutils.so`、`librosidl_buffer.so`、`libc.so.6` |
| 符号版本安全 | **`GLIBC_2.17`**（远低于镜像 glibc 2.42） |

---

## 1. 核心架构：为什么能分离

```
┌─────────────────────── HOST (x86_64) ───────────────────────┐
│  Python 3.14.5                                              │
│    └─ rosidl_adapter    : .msg  -> .idl                     │
│    └─ rosidl_parser     : 解析 IDL AST                      │
│    └─ rosidl_generator_type_description : 类型哈希 RIHS01    │
│    └─ rosidl_generator_c: .idl  -> 7 个 .h/.c 源码          │
│                    │                                        │
│                    ▼  纯文本源码（架构中立）                 │
└─────────────────────────────────────────────────────────────┘
                     │
                     ▼
┌──────────────── TARGET (AArch64) ───────────────────────────┐
│  aarch64-buildroot-linux-gnu-gcc 14.3.0                     │
│  sysroot: Buildroot glibc 2.42                              │
│  headers: 交叉构建的 rosidl_runtime_c / rcutils (AArch64)    │
│                    │                                        │
│                    ▼                                        │
│  3 × .o (Machine: AArch64)  ->  libaether_demo.so           │
└─────────────────────────────────────────────────────────────┘
```

**关键洞察（FACT）**：rosidl 的代码生成器是**纯 Python 模板引擎**，
它读取 `.idl`（文本）、写入 `.c/.h`（文本）。**生成过程本身与目标架构无关**。
唯一"需要执行目标代码"的是最终编译，而那是交叉编译器的工作。

**因此本项目不存在"必须执行 AArch64 Python"的场景。**

---

## 2. 完整执行链路（全部实测）

### S1 `.msg` → `.idl`（host）

输入：
```
# AEOS-003-C0-3 minimal interface
uint32 seq
string node_name
float64[] samples
bool healthy
```

输出（`rosidl_adapter` 生成，host）：
```idl
module aether_demo {
  module msg {
    @verbatim (language="comment", text="AEOS-003-C0-3 minimal interface")
    struct AetherStatus {
      uint32 seq;
      string node_name;
      sequence<double> samples;
      boolean healthy;
    };
  };
};
```

### S2 类型哈希（host）

`rosidl_generator_type_description.generate_type_hash()` 生成：
```json
{
  "type_description_msg": {
    "type_description": {
      "type_name": "aether_demo/msg/AetherStatus",
      "fields": [ {"name":"seq","type":{"type_id":7,...}}, ... ]
    },
    "referenced_type_descriptions": ...
  },
  "type_hashes": [{"type_name":"aether_demo/msg/AetherStatus",
                   "hash_string":"RIHS01_6a5022c605..."}]
}
```

**RIHS01 类型哈希是 Lyrical 的新机制**，必须提供才能生成 `__description.c`。

### S3 代码生成（host）

`rosidl_generator_c.generate_c()` → **7 个文件**：

| 文件 | 作用 |
|---|---|
| `msg/aether_status.h` | 公共头（含 3 个 detail 头） |
| `msg/detail/aether_status__struct.h` | **结构体定义** |
| `msg/detail/aether_status__functions.h` | init/fini/array API |
| `msg/detail/aether_status__functions.c` | 实现 |
| `msg/detail/aether_status__description.c` | 类型描述 |
| `msg/detail/aether_status__type_support.c/.h` | 类型支持 |

生成的结构体（**真实 rosidl 输出**）：
```c
typedef struct aether_demo__msg__AetherStatus
{
  uint32_t seq;
  rosidl_runtime_c__String node_name;
  rosidl_runtime_c__double__Sequence samples;
  bool healthy;
} aether_demo__msg__AetherStatus;
```

### S4 目标侧运行时交叉构建（AArch64）

为让生成代码能编译，必须交叉构建目标侧运行时：

| 包 | 产物 | 架构 |
|---|---|---|
| `rosidl_typesupport_interface` | 头文件 | ✅ |
| `rosidl_buffer` | `librosidl_buffer.so` | ✅ **AArch64** |
| `rcutils` | `librcutils.so` | ✅ **AArch64** |
| `rosidl_runtime_c` | `librosidl_runtime_c.so` | ✅ **AArch64** |
| `rosidl_runtime_cpp` | 头文件 | ✅ |

`colcon build --merge-install` → **`Summary: 5 packages finished [2.07s]`, 0 失败**

### S5 生成代码交叉编译（AArch64）

```
  OK    aether_status__description.c
  OK    aether_status__functions.c
  OK    aether_status__type_support.c
RESULT: OK=3 FAILED=0
```

ELF 检查（**决定性证据**）：
```
--- aether_status__description.o ---
  Class:   ELF64
  Type:    REL (Relocatable file)
  Machine: AArch64
--- aether_status__functions.o ---
  Machine: AArch64
--- aether_status__type_support.o ---
  Machine: AArch64
```

### S6 链接与动态依赖

```
link OK -> libaether_demo.so
ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked
  Class:   ELF64
  Type:    DYN (Shared object file)
  Machine: AArch64

-- NEEDED --
  [librosidl_runtime_c.so]
  [librcutils.so]
  [librosidl_buffer.so]
  [libc.so.6]
  [ld-linux-aarch64.so.1]

-- GLIBC max version --
  GLIBC_2.17
-- GLIBCXX (pure C, expect none) --
  (none — correct)
```

**ABI 结论**：`GLIBC_2.17` 远低于镜像的 glibc 2.42，**无符号版本风险**。
纯 C 生成，**不引入 GLIBCXX 依赖**。

---

## 3. 本阶段发现的关键问题与解决（如实记录）

本阶段**不是一次成功**，共经历 8 轮失败。每次失败都定位到根因，记录如下。
**这些是 C1 阶段必须知道的真实门槛。**

| # | 现象 | 根因 | 解决 |
|---|---|---|---|
| 1 | `convert_msg_to_idl()` missing arg | 签名是 `(package_dir, package_name, input_file, output_dir)` | 按签名调用 |
| 2 | `AssertionError` on `input_file.is_absolute()` | `input_file` 必须**相对**于 `package_dir` | 传 `msg/AetherStatus.msg` |
| 3 | `Could not find template: idl.h.em` | `template_dir` 必须是**含 `.em` 的目录** | 指向 `.../rosidl_generator_c/resource` |
| 4 | `TypeError: 'NoneType' object is not subscriptable` | **`type_description_tuples`** 键名（不是 `_files`） | **改用正确键名** |
| 5 | `describe` 模板仍报 NoneType | 缺 RIHS 类型哈希 | 先跑 `generate_type_hash()` |
| 6 | `#include "aether_demo///root/..."` | IDL 路径必须是包内相对路径 | 用 `<pkg>/msg/<Name>.idl` 布局 |
| 7 | `rosidl_typesupport_interface/macros.h` 找不到 | 目标运行时未构建 | 交叉构建目标运行时 |
| 8 | `file in wrong format`（链接） | **误把 x86_64 的 librcutils 链入 AArch64** | 交叉构建 rcutils |

### 3.1 第 4 项：`type_description_tuples` —— 最隐蔽的一处

`rosidl_pycommon.generate_files()` 内部读的是：
```python
for description_tuple in args.get('type_description_tuples', []):
    tuple_parts = description_tuple.split(':', 1)
    type_description_files[tuple_parts[0]] = tuple_parts[1]
```
而 `generate_c()` 的公开参数叫 `disable_description_codegen`，
**文档没有说明参数文件里的键名**。最终通过读源码定位。

### 3.2 第 8 项：ABI 危险的真实暴露（**重要安全发现**）

首次交叉链接时，链接器报：
```
ld: /root/aeos-c0-batch1/rosidl_gen_ws/install/lib/librcutils.so:
    error adding symbols: file in wrong format
```

核查该文件：
```
librcutils.so: ELF 64-bit LSB shared object, x86-64, version 1 (SYSV)
  Machine: Advanced Micro Devices X86-64
```

**这是 host/target ABI 隔离失败的直接证据**：host 侧构建的 x86_64 库
被误加入了目标链接路径。

**关键结论（正面）**：`ld` **拒绝**了它，而不是静默产出一个坏二进制。
说明 **Buildroot 工具链本身提供了 ABI 安全网**——host/target 混淆会导致
**硬失败**，不会产生"看似成功但实际错误"的产物。

该问题通过**为目标交叉构建 rcutils** 彻底解决，之后 `wrong format` 错误数 = **0**。

### 3.3 第 6 项：生成代码的 `#include` 路径

初始布局 `gen_out/aether_status.h` 生成：
```c
#include "aether_demo///root/aeos-c0-batch1/.../detail/aether_status__functions.h"
```
——**绝对路径被嵌入 include**，完全不可用。

改用正确包布局 `<pkg>/msg/<Name>.idl` 后：
```c
#include "aether_demo/msg/detail/aether_status__struct.h"
```
——**干净、可移植**。

> **给 C1 的教训**：rosidl 生成的 include 路径**直接由 IDL 的相对路径决定**。
> 必须使用 `<pkg>/msg/<Name>.idl` 的标准布局，否则产物不可用。

### 3.4 第 7 项：`rosidl_generator_c__visibility_control.h`

生成代码引用 `aether_demo/msg/rosidl_generator_c__visibility_control.h`，
该文件**由 CMake 宏生成**，不在 `generate_c()` 输出里。
本阶段手工提供了标准 ROS 可见性样板（宏名必须是
`ROSIDL_GENERATOR_C_PUBLIC_<pkgname>`，此前误写为 `..._PUBLIC`，导致编译失败）。

> **给 C1 的教训**：走 CMake（`rosidl_generate_interfaces`）路径时该文件自动生成；
> **纯手工驱动生成器时必须自行补齐**。这进一步说明 **C1 应使用 CMake 宏路径**，
> 而非手工调用 Python 生成器。

---

## 4. 逐项验收

| 验收项（任务书 §6） | 判定 | 证据 |
|---|---|---|
| 1. 定义一个最小 `.msg` 接口 | **PASS** | `AetherStatus.msg`（4 字段） |
| 2. 使用 host 侧生成器生成代码 | **PASS** | 7 文件，host Python 3.14 |
| 3. 检查生成代码是否针对 AArch64 | **PASS** | **架构中立源码**（正确行为，见 §1） |
| 4. 使用 Buildroot 工具链编译生成代码 | **PASS** | 3/3 目标文件 |
| 5. 检查 ELF 架构 | **PASS** | `Machine: AArch64` ×4 |
| 6. 检查动态库依赖和符号版本 | **PASS** | 5 NEEDED，`GLIBC_2.17` |
| 7. 确认没有错误地执行 AArch64 target Python | **PASS** | `qemu-aarch64` = 0 |

### 任务书特别要求

> "如果 rosidl 必须执行目标架构程序，研究并验证可行的 host/target 分离方案。"

**答复**：**rosidl 不需要执行目标架构程序**。代码生成是纯 Python 文本处理，
与架构无关。已实证：生成全在 x86_64 完成，编译用 AArch64 gcc，全程零 AArch64 解释器。

> "不得通过伪造交叉编译成功结果来绕过该问题。"

**答复**：未伪造。所有 8 个失败轮次、根因与修复均在本报告 §3 记录；
最终 ELF 由 `aarch64-buildroot-linux-gnu-readelf` 直接读取，产物已同步至
`work/aeos-003-c0-batch1/artifacts/objects/` 可供独立复核。

---

## 5. 判定

### **C0-3 = PASS**

rosidl host/target 分离**实证成立**，AArch64 交叉编译产物**正确**。

### 但必须记录的门槛（C1 必读）

| # | 门槛 | 等级 | 对 C1 的影响 |
|---|---|---|---|
| G1 | 必须用 `<pkg>/msg/<Name>.idl` 标准布局 | 🔴 高 | 否则 include 路径损坏 |
| G2 | 必须提供 `type_description_tuples`（RIHS01） | 🔴 高 | 否则生成失败 |
| G3 | 必须**交叉构建**目标运行时（不能复用 host 库） | 🔴 高 | 否则 `file in wrong format` |
| G4 | 手工驱动生成器时需自行补 visibility header | 🟡 中 | 建议改用 CMake 宏 |
| G5 | `rosidl_runtime_c` 隐式依赖 `rosidl_buffer` | 🟡 中 | 依赖图比文档复杂 |
| G6 | `rosidl_buffer_backend*` 依赖 `rmw` → 会牵出 DDS | 🟡 中 | 需评估是否必需 |

**G6 是 C1 最大的未知数**：`rosidl_runtime_c` → `rosidl_buffer` 这条链可控，
但 `rosidl_buffer_backend_registry` 依赖 `rmw` + `pluginlib`。
C1 必须确认完整 `rclcpp` 链是否需要它。

---

## 6. 建议：C1 应改用 CMake 宏路径

本阶段为了**隔离验证**而手工调用 Python 生成器，暴露了 8 个手工步骤的坑。
**C1 应改用官方 CMake 宏**：

```cmake
find_package(rosidl_default_generators REQUIRED)
rosidl_generate_interfaces(${PROJECT_NAME}
  "msg/AetherStatus.msg")
```

理由：
1. `visibility_control.h` 等样板自动生成（G4 消失）
2. `type_description_tuples` 由宏自动填充（G2 消失）
3. include 路径由宏按标准布局处理（G1 消失）
4. 这才是 ROS 生态的**正规路径**，可维护性远高于手工驱动

本阶段的手工路径**仍有价值**：它证明了底层机制可行，并给出了精确的失败模式清单。

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C0-3-crosscompile.log` | 最终成功的完整日志 |
| `evidence/C0-3-rosidl-cross.log` | 生成器构建日志 |
| `evidence/C0-3-rosidl-gen-build.log` | 13 个 rosidl 生成器包的 colcon 构建 |
| `evidence/C0-3-target-runtime.log` | 目标运行时交叉构建 |
| `evidence/C0-3-target-runtime-build.log` | 5 包交叉构建完整日志 |
| `artifacts/generated/aether_demo/` | **7 个真实生成文件** |
| `artifacts/objects/` | **3 个 AArch64 .o + libaether_demo.so** |
| `artifacts/target-runtime/` | 交叉构建的 AArch64 运行时库与头文件 |
| `artifacts/aarch64-aether-toolchain.cmake` | 可复用的工具链文件 |
| `artifacts/idl/` | `.msg`、`.idl`、类型哈希 JSON |
