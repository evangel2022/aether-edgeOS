# AEOS-003-A — DDS / RMW 对比评估

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A |
| 模式 | READ-ONLY AUDIT（**无任何 DDS 实测数据**） |
| 证据日期 | 2026-12-02 |

> ⚠️ **本文件中所有性能相关内容（内存、CPU、延迟、吞吐）均标记为 TO_VERIFY。**
> 本轮未运行任何 DDS 实现，不得将下列任何数字性描述当作实测结论。

---

## 0. 架构原则（硬约束）

**Aether 系统架构不得绑定单一 DDS 实现。**
理由：

1. ROS 2 的 `rmw` 抽象层本身就是为此设计的；绑定单一实现会丧失可替换性。
2. Fast DDS 与 Cyclone DDS 在不同场景（大消息 / 多节点 / 内存受限）各有优势。
3. 未来可能引入 Zenoh（非 DDS）或 iceoryx（共享内存）作为补充。

**落地要求**：Aether 的管理层（Rust `aether-ros` 模块）**不得直接链接 DDS API**，
只通过 `ros2` CLI、launch 或 `rcl` 接口交互；DDS 选择由 `RMW_IMPLEMENTATION`
环境变量决定。

---

## 1. 基本信息对比（FACT）

| 项 | eProsima Fast DDS | Eclipse Cyclone DDS |
|---|---|---|
| ROS 2 Lyrical 版本要求 | **3.6.x** | **11.0.x** |
| 是否为 ROS 2 **默认** RMW | ✅ **是**（`rmw_fastrtps_cpp`） | ❌ 否 |
| RMW 实现 | `rmw_fastrtps_cpp` | `rmw_cyclonedds_cpp` |
| 支持层级（官方） | **Tier 1**（全架构） | **Tier 1**（全架构） |
| 许可证 | **Apache-2.0** | **EPL-2.0 或 BSD-3-Clause（双许可）** |
| 维护方 | eProsima（商业公司，同时提供付费版） | Eclipse Foundation |
| 实现语言 | C++ | C（核心）+ C++（绑定） |
| Buildroot 现有包 | ❌ 无 | ❌ 无 |

来源：
- [Lyrical supported-platforms §Middleware](https://docs.ros.org/en/lyrical/Releases/lyrical/supported-platforms.html)
- [eProsima Fast DDS 官网（Apache 2.0）](https://www.eprosima.com/middleware/fast-dds)
- [Cyclone DDS Debian copyright（EPL-2 or BSD-3）](https://metadata.ftp-master.debian.org/changelogs//main/c/cyclonedds/cyclonedds_0.10.5-1_copyright)

---

## 2. 逐项对比

### 2.1 ARM64 构建可行性

| 项 | Fast DDS | Cyclone DDS | 判定依据 |
|---|---|---|---|
| 上游是否支持 arm64 | ✅ 是（Tier 1 全架构） | ✅ 是（Tier 1 全架构） | FACT（官方表） |
| 是否用架构特定汇编 | 否 | **是**（部分原子操作用 GCC builtin） | ASSUMPTION |
| 交叉编译已知问题 | 需 Boost + asio + OpenSSL + TinyXML2 + Fast CDR | 依赖显著更少 | TO_VERIFY（未实测） |
| 预计打包工作量 | ★★★★（5+ 前置依赖） | ★★★（约 2 前置依赖） | ASSUMPTION |
| **结论** | ARM64 可行，工作量大 | ARM64 可行，工作量小 | — |

### 2.2 依赖数量

| Fast DDS 3.6 依赖链 | Cyclone DDS 11 依赖链 |
|---|---|
| Fast CDR 3.x | （无外部 DDS 依赖） |
| Boost（asio/thread/system 等） | OpenSSL（可选，TLS） |
| OpenSSL | libc（必需） |
| TinyXML2（XML 配置） | CMake（构建期） |
| asio | — |
| Threads | — |
| **约 6 项**（其中 Boost 在 Buildroot 中需启用且体积较大） | **约 1–2 项** |

**FACT**：Buildroot 已有 `boost`(1.83.0)、`openssl`(3.6.2)、`tinyxml2`(11.0.0)，
但 `fastcdr` 缺失。Cyclone DDS 只需 OpenSSL，几乎无新增依赖。

> **判断（ASSUMPTION）**：Cyclone DDS 的 Buildroot 集成成本**显著低于** Fast DDS，
> 主要因为避开了 Boost 的版本/子库裁剪问题。

### 2.3 运行内存占用

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 典型 RSS（单节点空闲） | TO_VERIFY | TO_VERIFY |
| 共享内存池占用 | TO_VERIFY | TO_VERIFY |
| 结论 | **未实测** | **未实测** |

> 社区普遍观点 Cyclone DDS 内存占用更小，但**本报告不采信未经验证的社区印象**。
> 必须在 QEMU 中用同一 talker/listener 场景实测。

### 2.4 CPU 开销

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 空闲 CPU（发现稳定后） | TO_VERIFY | TO_VERIFY |
| 高频小消息 CPU | TO_VERIFY | TO_VERIFY |
| 结论 | **未实测** | **未实测** |

### 2.5 发现机制（Discovery）

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 默认机制 | Simple Discovery Protocol（SPDP/SEDP，UDP 组播） | SPDP/SEDP（UDP 组播） |
| 可替代机制 | **Discovery Server**（client-server，减少组播） | 支持配置组播地址/端口 |
| 是否可限定网卡 | ✅ 可通过 XML / `FASTRTPS_DEFAULT_PROFILES_FILE` 绑定 | ✅ 可通过 `CYCLONEDDS_URI` 绑定 |
| 发现流量可控性 | 较好（有 Discovery Server） | 中等 |
| **结论** | Discovery Server 对"不得无控制暴露所有网卡"更友好 | 需配置 URI 限定 |

### 2.6 QoS 支持

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 基本 QoS（Reliability/Durability/History/Deadline） | ✅ | ✅ |
| Liveliness / Lifespan | ✅ | ✅ |
| 分区（Partitions） | ✅ | ✅ |
| 内容过滤（Content Filtered Topic） | ✅ | ✅ |
| **结论** | 两者均满足 ROS 2 要求 | 同 |

**FACT**：两者都是 ROS 2 Tier 1 中间件，QoS 一致性由 ROS 2 一致性测试保障。

### 2.7 大消息传输

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 分片（fragmentation） | ✅ 支持 | ✅ 支持 |
| 共享内存大消息 | ✅ 支持（内置 SHM transport） | ✅ 支持（iceoryx 可选） |
| 典型大消息场景表现 | TO_VERIFY | TO_VERIFY |
| **结论** | **未实测** | **未实测** |

### 2.8 多节点并发

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 单机多进程节点 | ✅ | ✅ |
| 多机网络节点 | ✅ | ✅ |
| 并发节点数上限 | TO_VERIFY | TO_VERIFY |
| **结论** | **未实测** | **未实测** |

### 2.9 网络接口绑定

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 限定网卡 | XML profile（`<interfaceWhiteList>`） | `CYCLONEDDS_URI` 中 `<NetworkInterface name="...">` |
| 禁用组播 | ✅ 可配置 | ✅ 可配置 |
| 多网卡选择 | ✅ | ✅ |
| **结论** | 两者均可实现，Fast DDS 的 XML 配置更成熟 | 配置更简洁 |

### 2.10 Domain 隔离（ROS_DOMAIN_ID）

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 支持 `ROS_DOMAIN_ID` | ✅ | ✅ |
| Domain 端口计算 | 标准公式（`7400 + 250*domain`） | 同标准 |
| 是否提供额外隔离 | Domain + 自定义端口 | Domain + 自定义端口 |
| **结论** | 一致 | 一致 |

**FACT**：`ROS_DOMAIN_ID` 范围 0–232（Linux 默认），端口范围为标准 DDS 约定。
**安全注意**：Domain 隔离**不是安全边界**，只是逻辑分组；不可信节点仍可加入同一 Domain。

### 2.11 共享内存传输条件

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 共享内存机制 | 内置 SHM transport（`/dev/shm`） | 通过 **iceoryx**（可选） |
| 前置条件 | `/dev/shm` 可写 | 需安装 iceoryx |
| 权限要求 | 同 UID 或同一组 | iceoryx 需 ROUDI 守护进程（root） |
| Aether 现状 | ✅ `/dev/shm` 已挂载为 `tmpfs mode=1777`（FACT） | ⚠️ iceoryx 引入 root 守护进程 |
| **结论** | **更适合非 root 运行** | iceoryx 会破坏"全非 root"目标 |

> **重要结论（推理）**：若采用 Cyclone DDS 且要共享内存，需运行 iceoryx 的
> RouDi 守护进程（通常要求 root 或特定 capability），这与 AEOS-003-B 的
> "ROS 完全非 root 运行"目标冲突。Cyclone DDS 在**无** iceoryx 时走网络栈，
> 共享内存优势不复存在。

### 2.12 故障恢复

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 节点崩溃后重新发现 | ✅ 自动 | ✅ 自动 |
| 网络断开重连 | ✅ | ✅ |
| 断网恢复时间 | TO_VERIFY | TO_VERIFY |
| 进程级隔离 | 同（RMW 在节点进程内） | 同 |

### 2.13 许可证与维护状态

| 项 | Fast DDS | Cyclone DDS |
|---|---|---|
| 许可证 | **Apache-2.0** | **EPL-2.0 or BSD-3-Clause** |
| 商业友好度 | ✅ 高（Apache） | ✅ 高（选 BSD-3） |
| 专利条款 | Apache 2.0 含明确专利授权 | EPL-2 含专利报复条款；BSD-3 无 |
| 维护方 | eProsima（有商业版，社区版持续维护） | Eclipse Foundation（基金会治理） |
| 活跃度 | TO_VERIFY（未查证提交频率） | TO_VERIFY |
| 最新稳定版 | 3.6.1（2026-06-28） | 11.0.x（随 Lyrical） |

---

## 3. 结论与建议

### 3.1 对比总结

| 维度 | 优势方 |
|---|---|
| ROS 2 默认集成 | **Fast DDS** |
| Buildroot 依赖简单度 | **Cyclone DDS** |
| 共享内存 + 非 root | **Fast DDS**（内置 SHM，无需 root 守护进程） |
| 发现机制可控性 | **Fast DDS**（Discovery Server） |
| 许可证简洁度 | **Fast DDS**（纯 Apache-2.0） |
| 集成工作量 | **Cyclone DDS** |
| 体积 | **Cyclone DDS**（ASSUMPTION） |

### 3.2 建议（分阶段）

**阶段 1（首个可用 RMW）：采用 Fast DDS 3.6.x**
理由：
1. 是 Lyrical 的**默认** RMW，`ros2.repos` 直接包含，少一层适配。
2. 内置共享内存 transport，**不需要** root 守护进程，符合"全非 root"目标。
3. 纯 Apache-2.0，法务最简。
4. Discovery Server 便于满足"不得无控制暴露所有网卡"。

**阶段 2（必须并行验证 Cyclone DDS 11.x）**
理由：
1. 架构要求 RMW 可替换——必须在**首个版本就证明可替换**，否则事实上被绑定。
2. Cyclone DDS 依赖少，若 Fast DDS 在资源受限时表现不佳，它是首选替代。

**阶段 3（共享内存优化）：评估 iceoryx**
但需解决其 root 守护进程与"全非 root"目标的冲突；
替代方案是使用 Fast DDS 内置 SHM。

### 3.3 后续实测清单（全部为 TO_VERIFY）

必须在 QEMU ARM64（后续真实硬件）中测量：

| # | 指标 | 方法 |
|---|---|---|
| M1 | 单节点空闲 RSS | `ps`/`/proc/<pid>/status` VmRSS |
| M2 | talker+listener RSS | 同上 |
| M3 | 节点发现时间（从启动到互相发现） | `ros2 node list` 轮询计时 |
| M4 | Topic 延迟（小消息 1 kB） | `ros2 topic delay` 或自定义 ping-pong 节点 |
| M5 | Topic 吞吐（大消息 1 MB） | `ros2 topic hz` |
| M6 | 多节点并发（10/50/100 节点） | 脚本批量启动 |
| M7 | 网络断开恢复时间 | `ip link set down/up` |
| M8 | 共享内存 vs 网络传输对比 | 分别启用/禁用 SHM |
| M9 | Domain 隔离验证 | 两个 Domain 互不可见 |
| M10 | 网卡绑定验证 | 配置后确认不监听其他网卡 |

**性能验收必须在两条路径上分别测量**：Fast DDS 与 Cyclone DDS。
只有两者数据齐备，才能证明"RMW 抽象未被绑定"。

---

## 4. 安全相关评估（对应 A6）

### 4.1 默认网络暴露（FACT + 风险）

- **FACT**：DDS 默认使用 **UDP 组播**在**所有可用网卡**上做发现。
- **风险**：若 Aether 设备接入不可信网络，所有 ROS 节点可被发现和加入。
- **要求（任务书 A6）**：**默认不得无控制地暴露所有网络接口**。
- **建议措施**：
  1. 默认通过 `FASTRTPS_DEFAULT_PROFILES_FILE` 将 `interfaceWhiteList` 限定为
     **单一指定网卡**（例如仅 `eth0` 或专用机器人网段）。
  2. 默认禁用组播，改用 **Discovery Server** 或静态 peer 列表。
  3. 每类应用使用不同 `ROS_DOMAIN_ID`。

### 4.2 ROS_DOMAIN_ID 隔离

- **FACT**：Domain ID 只是逻辑分组，**不提供安全隔离**。
- **结论**：不能作为安全边界使用；不可信节点可以加入同一 Domain。

### 4.3 节点发现范围与不可信节点

| 风险 | 说明 | 缓解 |
|---|---|---|
| 任意节点可加入 DDS 域 | DDS 无内置身份认证 | DDS Security（SROS2） |
| 节点可发布/订阅任意话题 | 无访问控制 | SROS2 访问控制策略 |
| 节点可伪造消息 | 无消息签名 | SROS2 + 证书 |

### 4.4 DDS Security（SROS2）可行性

| 项 | 评估 |
|---|---|
| 是否 ROS 2 标准方案 | ✅ 是（`ros2 security` 命令行） |
| 依赖 | OpenSSL（✅ 已有）、`fastdds`/`cyclonedds` 的 security plugin |
| 复杂度 | 🔴 高（需生成 CA、节点证书、权限策略 XML） |
| 与 Buildroot 集成 | TO_VERIFY |
| **建议** | **第一阶段不启用**；作为 Robotics Edition 的 P1 安全项 |
| **理由** | 先建立可用的非安全基线，再叠加安全，避免同时引入两类复杂度 |

### 4.5 共享内存的权限与隔离要求

| 项 | 要求 |
|---|---|
| `/dev/shm` 权限 | 当前 `tmpfs mode=1777`（FACT）；**所有用户可读写** |
| 风险 | 同机其他用户可读写 ROS 共享内存段 |
| 建议 | 改为 `mode=1770` + 专用组（如 `ros` 组），或为 ROS 单独挂载 |
| Fast DDS SHM | 段权限由创建进程 umask 决定；TO_VERIFY 具体行为 |
| **结论** | **当前 `/dev/shm` 配置对 ROS 共享内存场景偏宽松**，需在 B 阶段设计相应权限 |

---

## 5. 未验证事项汇总（TO_VERIFY）

1. Fast DDS 3.6 在 Buildroot glibc 2.42 + GCC 14.3 + Python 3.14 下的编译可行性
2. Cyclone DDS 11 同上
3. 两者的内存/CPU/延迟/吞吐全部数值
4. 多节点并发上限
5. 断网恢复时间
6. `/dev/shm` 上 Fast DDS 段的实际权限
7. iceoryx 在非 root 下的可行性
8. SROS2 与 Buildroot 的集成复杂度

---

*本报告未运行任何 DDS 实现；所有性能结论均为 TO_VERIFY，不得引用为实测数据。*
