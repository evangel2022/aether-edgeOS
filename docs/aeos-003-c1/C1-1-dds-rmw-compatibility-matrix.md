# C1-1 — DDS / RMW 兼容性矩阵

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-BATCH1 |
| 阶段 | **C1-1 DDS 与 RMW 版本对应关系** |
| **判定** | **PASS** |
| 权威来源 | `ros/rosdistro` → `lyrical/distribution.yaml`（SHA256 `5ee9cc83…`） |
| 执行日期 | 2026-12-03 |

> 本批次**未构建**任何 DDS 实现。本矩阵为**版本关系核实**，不是运行验证。

---

## 1. 核心结论：C0 的"矛盾"已澄清

### 1.1 C0 提出的疑问

> "`ros2.repos` 说 Fast-DDS = `2.3.x`，官方文档说 `3.6.x` —— 矛盾。"

### 1.2 权威答案

权威 rosdistro 数据：

| 包名 | `source.version` | `release.version` |
|---|---|---|
| **`fastdds`** | **`3.6.x`** | **`3.6.3-1`** |
| **`fastcdr`** | **`2.3.x`** | **`2.3.8-1`** |

**这是两个不同的包**，不是同一个包的两种说法。

### 1.3 源码级证明

克隆 `eProsima/Fast-DDS` 分支 `3.6.x` @ `5fffb06c38252082b6ea49cdee7be64842850c7b`：

```cmake
project(fastdds VERSION "3.6.3.0" LANGUAGES C CXX)
...
eprosima_find_package(fastcdr 2 REQUIRED)     # <-- 硬要求 Fast CDR 主版本 2
```

`package.xml` 中：
```xml
<depend>fastcdr</depend>
```

**结论（FACT）**：
- **Fast DDS 3.6.x 要求 Fast CDR 主版本 = 2**
- **Fast CDR 2.3.x 与 Fast DDS 3.6.x 是正确配对**
- C0 的"矛盾"实为把 `ros2.repos` 中 `Fast-DDS → 2.3.x` 的错误标签
  误认为 Fast DDS 的真实版本

### 1.4 真正的问题在 `ros2.repos`

| 文件 | `Fast-DDS` 版本字段 |
|---|---|
| **`ros2.repos`** | **`2.3.x`** ← 错误 |
| **rosdistro（权威）** | **`3.6.x`** ← 正确 |

**`ros2.repos` 的版本字段不可信**，这在本批次得到双重确认（详见 C1-1 版本锁定报告 §2）。

---

## 2. 兼容性矩阵（权威）

### 2.1 DDS 实现层

| 组件 | ROS 分支 | 版本 | 固定 Commit | 许可证 | 来源 |
|---|---|---|---|---|---|
| **Fast DDS** | `3.6.x` | **3.6.3-1** | `5fffb06c38252082b6ea49cdee7be64842850c7b` | **Apache-2.0** | eProsima/Fast-DDS |
| **Fast CDR** | `2.3.x` | **2.3.8-1** | `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301` | **Apache-2.0** | eProsima/Fast-CDR |
| **foonathan_memory_vendor** | `master` | 1.4.1-1 | `347cb67581e51273a612780eb256a3c134c10bae` | Apache-2.0 | eProsima |
| **Cyclone DDS** | `releases/11.0.x` | **11.0.1-4** | `c6fbafb7d45fb3c32f65b8f1f858df1c980dfaaf` | EPL-2.0 or BSD-3-Clause | eclipse-cyclonedds |
| iceoryx（可选） | `releases/11.0.x` | — | （未锁） | Apache-2.0 | eclipse-iceoryx |

### 2.2 RMW 实现层

| 组件 | ROS 分支 | 版本 | 固定 Commit | 对应 DDS | 许可证 |
|---|---|---|---|---|---|
| **rmw_fastrtps** | `lyrical` | **9.4.11-1** | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` | **Fast DDS 3.6.x** | Apache-2.0 |
| **rmw_cyclonedds** | `lyrical` | **4.1.6-1** | `2a685a086d08659a2c7603b6d41afcf9df648dc6` | **Cyclone DDS 11.0.x** | Apache-2.0 |
| **rmw_implementation** | `lyrical` | **3.1.7-1** | `8562ff7d84d9d0abbf57586ab9354289c8b5747f` | （选择器） | Apache-2.0 |
| **rmw**（抽象） | `lyrical` | **7.10.3-1** | `a63c727665d92ff560ef30965a5f49b004067d4d` | **无 DDS 依赖** | Apache-2.0 |
| **rmw_dds_common** | `lyrical` | **6.0.0-3** | `2f00e6e9208e925d61330ea92f857b2e67d595ab` | 共享 DDS 类型 | Apache-2.0 |

### 2.3 rosidl 与 DDS 的桥接层

| 组件 | 版本 | 固定 Commit | 用途 |
|---|---|---|---|
| rosidl_typesupport_fastrtps | 3.9.7-1 | `014b856d79b46802c81dd244820198e1d846b486` | Fast DDS 类型支持 |
| rosidl_dynamic_typesupport | 0.4.1-3 | `f9ee0542b725244ba5633cb3c03d2f9cc0da0064` | 动态类型（DDS 无关） |
| rosidl_dynamic_typesupport_fastrtps | 0.5.1-3 | `de01f56ccbf80851b5460a3ca169b4ca71c58b48` | Fast DDS 动态类型 |

---

## 3. 版本对应关系图

```
┌─────────────────────────────────────────────────────────────┐
│  rclcpp 32.0.4  /  rcl 10.4.5                               │
└──────────────────┬──────────────────────────────────────────┘
                   │ 通过 rmw 抽象接口（编译期无 DDS 依赖）
                   ▼
┌─────────────────────────────────────────────────────────────┐
│  rmw 7.10.3   ← 抽象接口层，不依赖任何 DDS                    │
│  rmw_implementation 3.1.7  ← 运行时选择器                     │
└───────┬──────────────────────────────────┬──────────────────┘
        │                                  │
        ▼                                  ▼
┌───────────────────────┐      ┌───────────────────────────┐
│ rmw_fastrtps 9.4.11   │      │ rmw_cyclonedds 4.1.6      │
└───────────┬───────────┘      └─────────────┬─────────────┘
            │                                │
            ▼                                ▼
┌───────────────────────┐      ┌───────────────────────────┐
│ Fast DDS 3.6.3        │      │ Cyclone DDS 11.0.1        │
│   └─ Fast CDR 2.3.8   │      │   └─ (无外部 DDS 依赖)     │
│       (要求 fastcdr 2) │      │                           │
│   └─ foonathan_memory │      │                           │
│   └─ asio/tinyxml2/ssl│      │   └─ iceoryx（可选，需root）│
└───────────────────────┘      └───────────────────────────┘
```

---

## 4. ABI 对应关系核实结果

| # | 问题 | 答案 | 依据 |
|---|---|---|---|
| 1 | Fast DDS 3.6 与对应 RMW 版本是否一致？ | ✅ **一致** | `rmw_fastrtps` 9.4.11 ← rosdistro `lyrical`；Fast DDS 3.6.x |
| 2 | Fast CDR 2.3 与 Fast DDS 3.6 是否兼容？ | ✅ **兼容，且是必需组合** | Fast DDS CMake：`fastcdr 2 REQUIRED` |
| 3 | Cyclone DDS 11 与对应 RMW 是否一致？ | ✅ **一致** | `rmw_cyclonedds` 4.1.6 ← `releases/11.0.x` |
| 4 | `rmw` 抽象层是否绑定 DDS？ | ✅ **不绑定** | `package.xml` 无 DDS 依赖；C0-4 已实证可独立交叉编译 |
| 5 | 是否存在 ABI 冲突？ | ❌ **未发现** | 所有包同属 lyrical 发行版，版本由 rosdistro 统一管理 |
| 6 | 是否存在未说明的浮动版本？ | ⚠️ **仅 `foonathan_memory_vendor` 分支为 `master`** | 上游如此；已固定 SHA |

---

## 5. 依赖链与工具链适配性

### 5.1 Fast DDS 3.6 的构建依赖

| 依赖 | 要求 | Aether 现状 | 状态 |
|---|---|---|---|
| CMake | ≥ 3.22 | 4.2.3（Buildroot） | ✅ |
| C++ | C++14 或更高 | GCC 14.3 支持 C++20 | ✅ |
| **Fast CDR** | **主版本 2** | 需新打包（无 Buildroot 包） | ⚠️ 需新增 |
| foonathan_memory | 通过 vendor 包 | 需新打包 | ⚠️ 需新增 |
| **Boost / asio** | — | Buildroot 有 `boost 1.83.0`，**未启用** | ⚠️ **需授权启用** |
| tinyxml2 | — | Buildroot 有 `11.0.0` | ✅ |
| **OpenSSL** | — | Buildroot 有 `3.6.2` | ✅（未启用则用内置） |

### 5.2 Cyclone DDS 11 的构建依赖

| 依赖 | 要求 | Aether 现状 | 状态 |
|---|---|---|---|
| CMake | ≥ 3.16 | 4.2.3 | ✅ |
| C99 编译器 | — | GCC 14.3 | ✅ |
| OpenSSL | 可选 | 3.6.2 | ✅ |
| iceoryx | 仅共享内存时需要（**需 root 守护进程**） | 无 | ⚠️ 与"全非 root"冲突 |

### 5.3 与 Aether 工具链的潜在 ABI 风险

| # | 风险 | 等级 | 说明 |
|---|---|---|---|
| A1 | host Boost 误链入 target | 🟡 中 | C0-3 已证明 linker 会硬拒绝（`file in wrong format`） |
| A2 | foonathan_memory 的 custom allocator ABI | 🟡 中 | 该库有特殊容器 ABI，需实测 |
| A3 | Fast CDR 与 Fast DDS 版本错配 | 🟢 低 | CMake 硬检查 `fastcdr 2` |
| A4 | OpenSSL 3.6.2 较新 | 🟡 中 | Fast DDS 可能针对 3.x/1.1 编译，需实测 |
| A5 | iceoryx 需 root | 🔴 高 | **与"ROS 全非 root"目标直接冲突** |

---

## 6. 对 DDS 选型的建议（复核 C0 结论）

| 决策 | 建议 | 理由 |
|---|---|---|
| **首个 RMW** | **Fast DDS 3.6.x + rmw_fastrtps 9.4.11** | Lyrical 官方默认；内置 SHM 无需 root；纯 Apache-2.0 |
| **必须并行验证** | **Cyclone DDS 11.0.x + rmw_cyclonedds 4.1.6** | 证明 RMW 抽象未被绑定 |
| **共享内存** | 优先用 **Fast DDS 内置 SHM** | iceoryx 需 root 的 RouDi，破坏非 root 目标 |
| **Zenoh** | 本阶段不纳入 | 非 DDS，超出范围 |

**C0 的结论在 C1-1 复核后不变。**

---

## 7. 下一阶段（C2）最小 DDS 构建测试方案

### D1：Fast DDS 依赖链最小构建

```text
顺序：fastcdr(2.3.8) -> foonathan_memory(1.4.1) -> Fast DDS(3.6.3)
前置：需授权启用 BR2_PACKAGE_BOOST（asio）
验收：每个库 ELF Machine = AArch64；GLIBC <= 2.42
不做：不接 ROS、不接 Security、不跑通信
```

### D2：Cyclone DDS 最小构建（并行）

```text
顺序：cyclonedds(11.0.1)
前置：仅需 CMake + C99（最易成功）
验收：同上
意义：RMW 可替换性的第一块基石
```

### D3：RMW 层

```text
前置：D1/D2 + rclcpp 链可用（C2 需先解决消息生成闭包）
```

### D4：双 RMW 对比测量（进入 QEMU 后）

| # | 指标 | 方法 |
|---|---|---|
| M1 | 单节点空闲 RSS | `/proc/<pid>/status` VmRSS |
| M2 | 节点发现时间 | `ros2 node list` 轮询计时 |
| M3 | 小消息延迟（1 kB） | ping-pong 节点 |
| M4 | 大消息吞吐（1 MB） | `ros2 topic hz` |
| M5 | 多节点并发（10/50） | 批量启动 |
| M6 | 断网恢复 | `ip link down/up` |
| M7 | SHM vs 网络 | 开关对比 |
| M8 | Domain 隔离 | 两 Domain 互不可见 |
| M9 | 网卡绑定 | 确认不监听其他网卡 |

**必须两套 DDS 都测**，否则无法证明抽象未被绑定。

---

## 8. 明确声明

> **Fast DDS 与 Cyclone DDS 均未在 Aether-EdgeOS 上构建，更未运行。**
> 本矩阵中的所有版本和依赖信息均为**元数据核实**与**源码查阅**结果，
> 不含任何构建或运行结论。

---

## 9. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/lyrical-distribution.yaml` | 权威 rosdistro 元数据 |
| `evidence/c1-1-commit-lock.json` | 33 包固定 SHA（JSON） |
| `evidence/rosdistro-extract.txt` | 解析输出 |
