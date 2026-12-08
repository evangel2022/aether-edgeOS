# C0-6 — DDS 构建就绪度评估

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-6 DDS 构建就绪度（只核查，不构建）** |
| **判定** | **NOT_TESTED**（按任务书 §9：本批次不实施 Fast DDS / Cyclone DDS 完整构建） |
| 核查日期 | 2026-12-02 |

> **任务书 §9 明确**：本批次**不实施** Fast DDS 或 Cyclone DDS 完整构建。
> 只允许核查构建依赖、检查 ABI 风险、确认 RMW 构建接口、提出下一阶段测试方案。
> **不得宣称任何一个 DDS 已经在 Aether-EdgeOS 上运行。**
> **本报告不包含任何 DDS 已构建或已运行的结论。**

---

## 1. 重要发现：`ros2.repos` 的 DDS 版本与官方文档不一致

这是本阶段一个**必须上报的矛盾**。

| 来源 | Fast DDS 版本 | Cyclone DDS 版本 |
|---|---|---|
| **`ros2.repos`（lyrical 分支，实测）** | **`2.3.x`** | **`master`** |
| AEOS-003-A 报告（官方 supported-platforms 页） | **`3.6.x`** | **`11.0.x`** |

**实测命令**：
```
$ awk '/^    version:/ { print repo, $2 }' ros2.repos | grep -iE 'fast-dds|cyclonedds'
eProsima/Fast-DDS         2.3.x
eclipse-cyclonedds/cyclonedds  master
```

### 判定

| 项 | 判定 |
|---|---|
| 这是否是事实 | **FACT**（直接读官方 `ros2.repos`） |
| 哪一个是"正确"的 | **TO_VERIFY**——需要 C1 阶段核实 |
| 影响 | 🔴 **高**：若按 `2.3.x` 构建，将得不到 Lyrical 期望的 RMW ABI |

### 可能解释（ASSUMPTION，未验证）

1. `ros2.repos` 的版本字段可能只对**开发/测试**有意义，正式发行使用 `rosdistro` 的
   版本锁定，而不是 `ros2.repos`。
2. `master` / `2.3.x` 可能是**遗留的占位**，实际构建由 `rosdistro` 的 release 分支决定。
3. 该 `ros2.repos` 内容可能对应 Rolling 而非 Lyrical（尽管取自 `lyrical` 分支）。

**C1 必须做的事**：从 `https://github.com/ros/rosdistro/blob/master/lyrical/distribution.yaml`
获取权威版本，而不是依赖 `ros2.repos`。

---

## 2. `ros2.repos` 中其它非 lyrical 分支固定（FACT）

| 仓库 | 固定版本 | 是否 normal |
|---|---|---|
| `ament/ament_cmake` | 空 | ⚠️ 版本字段为空 |
| `eProsima/Fast-DDS` | `2.3.x` | 🔴 与官方文档矛盾 |
| `eProsima/foonathan_memory_vendor` | `3.6.x` | 🟡 |
| `eclipse-cyclonedds/cyclonedds` | `master` | 🔴 不可重复 |
| `eclipse-iceoryx/iceoryx` | `releases/11.0.x` | 🟡 |
| `gazebo-release/gz_cmake_vendor` | `release_2.0` | 🟡 |
| `ros2/ament_cmake_ros` | `main` | 🔴 **该分支不存在**（实测证明） |

**共 7 个仓库的版本固定存在异常**，占 105 个的 6.7%。

---

## 3. Fast DDS 构建依赖核查（FACT，来自源码 package.xml）

### 3.1 已知依赖链

| 组件 | 依赖 | Buildroot 现状（AEOS-003-A 已核） |
|---|---|---|
| **Fast DDS** | Fast CDR、Boost、OpenSSL、TinyXML2、asio、Threads | ❌ fastcdr 无包；✅ boost/openssl/tinyxml2 有包 |
| **Fast CDR** | 仅 C++ 标准库 | ❌ **无包** |
| **`foonathan_memory_vendor`** | foonathan_memory | ❌ 无包（Lyrical 新增） |
| **rmw_fastrtps** | Fast DDS、rmw、rcl | ❌ 无包 |

### 3.2 ABI 风险（基于 C0-3 实测经验）

C0-3 已经**实证**了 host/target ABI 混用会导致 `file in wrong format` 硬失败。
Fast DDS 的依赖**比 rosidl 更多**（含 Boost），因此：

| 风险 | 等级 | 说明 |
|---|---|---|
| host Boost 被误链入 target | 🟡 中 | C0-3 已证明编译器会拒绝，不是静默错误 |
| foonathan_memory 的 ABI | 🟡 中 | 该库有特殊容器的 ABI 约定，需实测 |
| Fast CDR 版本与 Fast DDS 匹配 | 🟡 中 | `2.3.x` vs `3.6.x` 差异巨大 |
| Boost 1.83.0（Buildroot）兼容性 | 🟡 中 | Fast DDS 对 Boost 版本有要求 |

### 3.3 与当前工具链的兼容性

| 项 | 状态 |
|---|---|
| GCC 14.3.0（支持 C++20） | ✅ 满足 |
| glibc 2.42 | ✅ 满足（C0-3 实测 `GLIBC_2.17` 上限充足） |
| C++ 标准库 GLIBCXX_3.4.33 | ✅ 满足 |
| OpenSSL 3.6.2 | 🟡 较新，需实测 Fast DDS 是否兼容 |
| Boost 1.83.0 | 🟡 需确认 Fast DDS 要求的版本 |
| **是否实际构建过** | ❌ **否**（任务书 §9 禁止） |

---

## 4. Cyclone DDS 构建依赖核查（FACT）

| 组件 | 依赖 | 状态 |
|---|---|---|
| **Cyclone DDS** | 仅 C 标准库（可选 OpenSSL） | ❌ 无 Buildroot 包 |
| **rmw_cyclonedds** | Cyclone DDS、rmw、rcl | ❌ 无包 |
| **iceoryx**（共享内存，可选） | 需 **RouDi 守护进程（通常需 root）** | ❌ 无包 |

### 关键架构约束（与 AEOS-003-B 一致）

**Cyclone DDS 使用共享内存需 iceoryx，而 iceoryx 的 RouDi 需要 root。**
这与"ROS 完全非 root 运行"的目标**冲突**。
Fast DDS 的内置 SHM transport **无此问题**。

**这是选择 Fast DDS 作为首个 RMW 的决定性架构理由**（本阶段复核后结论不变）。

---

## 5. RMW 抽象构建接口（FACT）

### 5.1 RMW 的可替换性由环境变量决定

| 项 | 说明 |
|---|---|
| `RMW_IMPLEMENTATION` | 环境变量，选具体 RMW（如 `rmw_fastrtps_cpp`） |
| `rmw_implementation` | 运行时动态加载所选的 RMW 共享库 |
| `RMW_IMPLEMENTATION_FORCE_TESTS` | 测试用 |

### 5.2 架构约束复核

**Aether 管理层（Rust）不得直接链接 DDS API。**
本 C0 批次**未引入任何 DDS 依赖**，因此该约束**未被破坏**。
`aether-core` 的 31 个 Rust 文件 SHA256 **完全未变**（已验证）。

### 5.3 `rosidl` 侧与 DDS 的耦合点（本阶段新发现）

C0-3 中发现：

```
rosidl_buffer_backend      -> 依赖 rmw
rosidl_buffer_backend_registry -> 依赖 rmw + pluginlib + rosidl_runtime_cpp
```

| 含义 | 说明 |
|---|---|
| `rosidl_runtime_c` 只依赖 `rosidl_buffer`（无 DDS） | ✅ C0-3 已验证 |
| 但 `rosidl_buffer_backend*` 会把 **`rmw` 拉进构建** | 🟡 意味着纯消息层也可能牵出 RMW |

**C1 必须确认**：完整 `rclcpp` 链是否强制需要 `rosidl_buffer_backend_registry`。
若需要，则**无法在无 DDS 的情况下构建 rclcpp**——这会改变 C1 的依赖顺序。

---

## 6. 下一阶段（C1）最小构建测试方案建议

### 阶段 D1：Fast DDS 最小构建（不含 ROS）

```text
目标：仅构建 Fast-CDR + Fast DDS 为 AArch64，验证工具链兼容性
顺序：fastcdr -> foonathan_memory -> Fast DDS
不做：不接 ROS、不接 DDS Security、不跑通信
验收：每个库 ELF Machine = AArch64；GLIBC 符号版本 <= 2.42
```

### 阶段 D2：Cyclone DDS 最小构建（并行）

```text
目标：仅构建 Cyclone DDS 为 AArch64（依赖极少，应最快成功）
验收：同上
意义：证明 RMW 可替换性的第一块基石
```

### 阶段 D3：RMW 层

```text
目标：rmw + rmw_dds_common + rmw_fastrtps_cpp / rmw_cyclonedds_cpp
前置：D1/D2 成功 + rclcpp 链可用
```

### 阶段 D4：双 RMW 对比测试（进入 QEMU 后）

| # | 指标 | 方法 |
|---|---|---|
| M1 | 单节点 RSS | `/proc/<pid>/status VmRSS` |
| M2 | 节点发现时间 | `ros2 node list` 轮询计时 |
| M3 | 小消息延迟（1 kB） | ping-pong 节点 |
| M4 | 大消息吞吐（1 MB） | `ros2 topic hz` |
| M5 | 多节点并发（10/50） | 脚本批量启动 |
| M6 | 断网恢复 | `ip link down/up` |
| M7 | 共享内存 vs 网络 | SHM 开/关对比 |
| M8 | Domain 隔离 | 两个 Domain 互不可见 |
| M9 | 网卡绑定 | 确认不监听其他网卡 |

**必须两套 DDS 都测**，否则无法证明 RMW 抽象未被绑定。

---

## 7. 判定

### **C0-6 = NOT_TESTED**

按任务书 §9，本阶段**不构建任何 DDS**，因此不存在"通过/失败"，
只有**就绪度评估**。

### **明确声明**

> **Fast DDS 与 Cyclone DDS 均未在 Aether-EdgeOS 上构建，更未运行。**
> 本报告中的所有版本、依赖信息均为**源码与配置核查**结果，不是构建结果。

### 就绪度评估

| 项 | 就绪度 |
|---|---|
| 工具链能否构建 DDS | 🟡 **可能**——GCC 14/glibc 2.42 满足要求，但未实测 |
| 依赖是否齐全 | 🔴 **缺 fastcdr / foonathan_memory / cyclonedds**（全部需新打包） |
| 版本是否明确 | 🔴 **不明确**——`ros2.repos` 与官方文档矛盾 |
| ABI 风险是否可控 | 🟢 **可控**——C0-3 证明编译器会拒绝错误架构 |
| RMW 抽象是否保持 | ✅ **保持**——本批次未引入任何 DDS 依赖 |

---

## 8. 必须上报的阻塞

| # | 阻塞 | 等级 | C1 处理 |
|---|---|---|---|
| **X1** | `ros2.repos` 的 Fast-DDS=`2.3.x` / CycloneDDS=`master` 与官方文档矛盾 | 🔴 高 | 改用 `rosdistro/lyrical/distribution.yaml` |
| **X2** | `ros2.repos` 的 `ament_cmake_ros`=`main` 分支不存在 | 🔴 高 | 已实测，改用 `lyrical` |
| **X3** | `rosidl_buffer_backend*` 依赖 `rmw`，可能强制引入 DDS | 🟡 中 | C1 需确认是否必需 |
| **X4** | Fast CDR / foonathan_memory 需新打包 | 🟡 中 | C1 工作量 |

---

## 9. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/ros2.repos` | 官方 ros2.repos（SHA256 `863ac3a7...`） |
| `evidence/C0-ros2-repos-list.tsv` | 105 仓库及固定版本（含 7 个异常） |
| `evidence/C0-2-ros2-repos-source.txt` | 来源记录 |

*本阶段未构建任何 DDS 实现，未宣称任何 DDS 已在 Aether-EdgeOS 上运行。*
