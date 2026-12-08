# AEOS-003-C2-BATCH1 — 最终报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-003-C2-BATCH1**（Fast DDS 最小构建与 Robotics Runtime 解锁） |
| 执行引擎 | DeepSeek Harness（唯一引擎） |
| 执行日期 | 2026-12-07 |
| 授权 | 用户明确同意继续 C2 |
| **最终判定** | **PASS_WITH_RESERVATIONS** |

---

## 0. 声明

> **本阶段只建立了最小通信基础。**
> **不宣称 ROS 2 已完整集成，不宣称真实 ARM64 硬件验证通过。**
> **未执行 Git commit / push / 远程仓库操作 / 公开发布。**
>
> **DDS 构建成功 ≠ 生产级 Robotics 安全隔离能力**：cgroups 资源隔离问题仍未解决（任务书 §8）。

---

## 1. 最终判定：**PASS_WITH_RESERVATIONS**

| 判定 | 适用 | 理由 |
|---|---|---|
| PASS | ❌ | Node/Topic 运行验证未完成（NOT_TESTED）；1 处流程瑕疵 |
| **PASS_WITH_RESERVATIONS** | ✅ **采用** | C2 定义的**全部构建目标**均已达成（Boost 判定、Fast CDR、foonathan、Fast DDS、rmw_fastrtps、插件 ABI） |
| BLOCKED | ❌ | 构建链完全打通 |
| FAIL | ❌ | 无失败项 |

### 保留事项

| # | 保留项 | 严重度 | 说明 |
|---|---|---|---|
| **R1** | Node/Topic 通信 **NOT_TESTED** | 🟡 中 | 需 `rcl`/`rclcpp`/`std_msgs`，属 C3 范围（任务书 §7 明确允许转 C3） |
| **R2** | RMW 插件**运行期加载**未验证 | 🟡 中 | 静态 ABI 已验证，但未在 AArch64 环境 `dlopen` |
| **R3** | 镜像体积 **+11.2 MiB** | 🟡 中 | 对小体积目标需评估裁剪 |
| **R4** | Cyclone DDS 许可证 **TO_VERIFY** | 🟡 中 | 按任务书 §10 保持未解决状态 |
| **R5** | defconfig **备份顺序不当**（先改后备份） | 🟢 低 | 已重建并 SHA256 校验一致 |
| **R6** | 新增 1 个计划外 Buildroot 包（console-bridge） | 🟢 低 | 属任务书 §4 "若构建集成确实需要" 授权范围 |

---

## 2. 逐阶段判定

| 阶段 | 判定 | 关键结果 |
|---|---|---|
| **C2-1** 依赖核查 | **PASS** | **Boost 最小依赖 = 空集**；版本零漂移 |
| **C2-2** Buildroot 包 | **PASS** | 5 个包，0 host 污染 |
| **C2-3** 配置与构建 | **PASS_WITH_RESERVATION** | 5 符号；独立构建 SUCCESS |
| **C2-4** Fast DDS 构建 | **PASS** | 12 个 AArch64 库 |
| **C2-5** RMW 验证 | **PASS（构建）/ NOT_TESTED（运行）** | `librmw_fastrtps_cpp.so` AArch64 |
| 许可证 | **PASS / TO_VERIFY** | 全部宽松许可证 |
| 基线完整性 | **PASS** | 52 份报告 0 修改 |

### 任务书 §12 分项验收

| 分项 | 判定 |
|---|---|
| **Boost 依赖** | **PASS**（判定为"不需要"，有源码依据） |
| **Fast CDR** | **PASS** |
| **foonathan_memory** | **PASS** |
| **Fast DDS** | **PASS** |
| **rmw_fastrtps** | **PASS** |
| **RMW 插件加载** | **PASS（静态 ABI）/ NOT_TESTED（运行）** |
| **Node/Topic 通信** | **NOT_TESTED** |
| **许可证** | **PASS / TO_VERIFY（Cyclone DDS）** |

---

## 3. 直接回答任务书 §14 的 10 个问题

### Q1：Boost 最小依赖是否确定？

**答：是。最小依赖为"空集"——Fast DDS 不需要 Boost。**

**源码依据**（`cmake/modules/FindThirdpartyBoost.cmake`，全文核实）：

```cmake
find_package(Threads REQUIRED)              # 真正的依赖只有 pthread

try_compile(IS_THIRDPARTY_BOOST_OK ... ${THIRDPARTY_BOOST_INCLUDE_DIR}/../test/...)
if(NOT IS_THIRDPARTY_BOOST_OK)
    message(STATUS "Couldn't compile thirdparty/boost.
                     SHM Transport feature will be disabled!!!")
endif()
```

| 事实 | 含义 |
|---|---|
| Fast DDS **自带** `thirdparty/boost/` 头文件 | 不依赖外部 Boost |
| 该模块只做 `try_compile` 探测 | **失败不致命**，仅关闭可选 SHM |
| **不链接任何 Boost 库** | `readelf -d libfastdds.so` **无** `libboost_*.so` |

**决策**：**不启用 `BR2_PACKAGE_BOOST`**。这完全符合任务书"仅启用 Fast DDS 实际需要的最小功能"。

---

### Q2：Fast CDR 是否成功交叉编译？

**答：是。**

| 项 | 值 |
|---|---|
| 版本 | **2.3.8** |
| commit | `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301`（= C1-1 锁定） |
| 产物 | `libfastcdr.so.2.3.8` |
| **架构** | **AArch64** |
| NEEDED | `libstdc++.so.6, libm.so.6, libgcc_s.so.1, libc.so.6` |
| GLIBC 最高 | `GLIBC_2.17` |
| 许可证 | Apache-2.0（源码 LICENSE 核实） |

---

### Q3：foonathan_memory 是否成功交叉编译？

**答：是。**

| 项 | 值 |
|---|---|
| 来源 | **`eProsima/memory` tag `vendor-1.4.1`**（**不是** upstream foonathan/memory） |
| commit | `1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94` |
| 产物 | `libfoonathan_memory-0.7.4.so` |
| **架构** | **AArch64** |
| 许可证 | **Zlib**（源码 LICENSE 核实） |

**重要发现**：ROS 的 `foonathan_memory_vendor` 指向的是 **eProsima fork**，
这在本批次首次被明确记录（C1 只锁定了 vendor 包本身，未展开其内部 pin）。

---

### Q4：Fast DDS 是否成功交叉编译？

**答：是。**

| 项 | 值 |
|---|---|
| 版本 | **3.6.3**（`project(fastdds VERSION "3.6.3.0")`） |
| commit | `5fffb06c38252082b6ea49cdee7be64842850c7b`（= C1-1 锁定） |
| 产物 | `libfastdds.so.3.6.3.0` |
| **架构** | **AArch64** |
| staging 文件 | **243 个** |
| `fastdds-config.cmake` | ✅ 已安装到 sysroot `/usr/share/fastdds/cmake/` |
| NEEDED | tinyxml2, fastcdr, foonathan, libstdc++, libm, libgcc, libc |
| GLIBC 最高 | `GLIBC_2.38`（镜像 2.42 ✅） |
| GLIBCXX 最高 | `GLIBCXX_3.4.32`（镜像 3.4.33 ✅） |
| 许可证 | Apache-2.0 |

**配置**：`SECURITY=OFF`、`NO_TLS=ON`、`FASTDDS_STATISTICS=OFF`、无 examples/tools。

---

### Q5：rmw_fastrtps 是否成功构建？

**答：是（rc=0，31 个包）。**

| 项 | 值 |
|---|---|
| 版本 | **9.4.11** |
| **commit** | **`c7b3078f8fc8347bb5d4743538dd8f63f8f22c84`**（显式 fetch+checkout，**非分支 HEAD**） |
| 与 C1-1 锁定 | ✅ **一致** |
| 产物 | `librmw_fastrtps_cpp.so`，**662,648 bytes** |
| **架构** | **AArch64** |
| NEEDED 数 | **28** |
| GLIBC 最高 | `GLIBC_2.32`（≤ 2.42 ✅） |
| GLIBCXX 最高 | `GLIBCXX_3.4.32`（≤ 3.4.33 ✅） |

**同时产出 26 个 AArch64 RMW 层库**（rmw、rmw_dds_common、rosidl_typesupport_*、class_loader、pluginlib、ament_index_cpp 等）。

---

### Q6：RMW 插件是否能加载？

**答：静态 ABI 已验证，运行期加载 NOT_TESTED。**

| 验证层级 | 状态 | 依据 |
|---|---|---|
| 插件 `.so` 存在 | ✅ | 662 KB 文件 |
| 架构正确 | ✅ | `Machine: AArch64` |
| 符号版本兼容 | ✅ | GLIBC 2.32 ≤ 2.42 |
| ABI 与 ROS 版本对应 | ✅ | `NEEDED: libfastdds.so.3.6` + `libfastcdr.so.2` |
| 依赖闭合 | ✅ | 28 个 NEEDED 全部可在 target/sysroot 解析 |
| **运行期 `dlopen`** | ❌ **NOT_TESTED** | 需 AArch64 执行环境 + `rmw_implementation` |

**为何未做运行期加载**：`rmw_implementation` 需要在构建时选定默认 RMW，
且运行需完整 AArch64 rootfs 启动 —— 属 C3 范围。

---

### Q7：Node/Topic 是否实际完成通信？

**答：没有。NOT_TESTED。按任务书 §7 转入 C3。**

**不能伪造，明确记录缺失依赖**：

| 缺失项 | 状态 |
|---|---|
| `rcl` | 源码有，未交叉构建 |
| `rclcpp` | 源码有，未构建 |
| `rcl_interfaces` / `builtin_interfaces` / `action_msgs` / `service_msgs` / `type_description_interfaces` | 源码有，未构建 |
| `unique_identifier_msgs` | ❌ **源码缺失** |
| `common_interfaces` / `std_msgs` | ❌ **源码缺失** |
| `rmw_implementation` | 未构建（需选默认 RMW） |

**为何不在 C2 范围**：任务书 §1 定义 C2 目标为"DDS + RMW 最小依赖闭包与插件加载验证"，
`rcl`/`rclcpp` 是 **ROS 客户端库层**，属 C3 "完整 ROS 2 Runtime 集成"。

---

### Q8：还有哪些依赖阻塞完整 ROS Runtime？

**答：完整清单如下（按层次）。**

#### 第一层：rcl / rclcpp 客户端库
- `rcl`、`rclcpp`
- `rcl_interfaces`、`builtin_interfaces`、`action_msgs`、`service_msgs`、`type_description_interfaces`
- `unique_identifier_msgs`（**需克隆**）
- `common_interfaces` / `std_msgs`（**需克隆**）
- `rcl_logging_spdlog` / `rcl_logging_noop`
- `rmw_implementation`

#### 第二层：Python 与工具
- `rclpy`（需 pybind11）
- `ros2cli`、`launch`、`launch_ros`

#### 第三层：功能包
- `common_interfaces` 全家族（geometry_msgs、sensor_msgs 等）
- `tf2` / `tf2_ros`、`lifecycle`

#### 第四层：可选但建议
- `rmw_cyclonedds_cpp`（RMW 可替换性验证，**注意许可证 TO_VERIFY**）
- DDS Security（SROS2）—— 需 OpenSSL

---

### Q9：第三方许可证是否满足开源发布要求？

**答：C2 引入的全部组件满足；Cyclone DDS 保持 TO_VERIFY。**

| 组件 | SPDX | 商业使用 | 再分发 | 发布可用 |
|---|---|---|---|---|
| Fast DDS 3.6.3 | Apache-2.0 | ✅ | ✅ | ✅ |
| Fast CDR 2.3.8 | Apache-2.0 | ✅ | ✅ | ✅ |
| foonathan_memory | Zlib | ✅ | ✅ | ✅ |
| asio 1.30.2 | BSL-1.0 | ✅ | ✅ | ✅ |
| console_bridge | BSD-3-Clause | ✅ | ✅ | ✅ |
| tinyxml2 | Zlib | ✅ | ✅ | ✅ |
| libyaml | MIT | ✅ | ✅ | ✅ |
| **Cyclone DDS** | EPL-2.0 or BSD-3 | — | — | **TO_VERIFY** |

**全部 5 个新引入组件的 LICENSE 均已从源码 tarball 直接读取核实**（非依赖二手记录）。

**发布前待办**：统一收集 LICENSE 到 `/usr/share/licenses/`（当前仅 fastdds 自带）。

**Cyclone DDS 按任务书 §10 保持 TO_VERIFY，未因选择 Fast DDS 而视为解决。**

---

### Q10：是否可以进入 C3？

**答：可以，但有 4 个前置条件。**

| # | 条件 | 状态 |
|---|---|---|
| **E1** | 授权交叉构建 `rcl` / `rclcpp` / `std_msgs` 闭包 | ❌ 待授权 |
| **E2** | 授权克隆缺失的 `unique_identifier_msgs`、`common_interfaces` | ❌ 待授权 |
| **E3** | 确定 `rmw_implementation` 的默认 RMW（建议 `rmw_fastrtps_cpp`） | ❌ 待决策 |
| **E4** | 决策是否将 C2 产物集成进 Robotics RootFS（+11.2 MiB） | ❌ 待决策 |

**建议进入 C3**，理由：
1. **DDS + RMW 层已完全打通**，这是最大的技术风险
2. 剩余的是"更多同构的 ROS 包"，方法论已验证（31 个包一次 rc=0）
3. 继续推迟不会降低风险

---

## 4. FACT / ASSUMPTION / TO_VERIFY 汇总

### 4.1 FACT（已验证）

| # | 事实 |
|---|---|
| F1 | Buildroot 2026.02.3 有 Boost 1.83.0（33 组件，BSL-1.0），**未启用** |
| F2 | Buildroot **无** fastcdr/fastdds/foonathan_memory/asio/console-bridge |
| F3 | Fast DDS 3.6.3 的 CMake 依赖：fastcdr 2、asio ≥1.13、tinyxml2、foonathan_memory、ThirdpartyBoost |
| F4 | **Fast DDS 不链接 Boost**；`FindThirdpartyBoost` 仅为可选 SHM 探测 |
| F5 | foonathan 来自 **`eProsima/memory` tag `vendor-1.4.1`** → commit `1de8562a...` |
| F6 | 所有 5 个新包均构建成功（8/8 stamp） |
| F7 | `libfastdds.so.3.6.3.0` / `libfastcdr.so.2.3.8` / `libfoonathan_memory-0.7.4.so` / `libconsole_bridge.so.1.0` **全部 AArch64** |
| F8 | **0 个 host(x86_64) 库污染** |
| F9 | `librmw_fastrtps_cpp.so` 构建成功，**662,648 B，AArch64**，28 个 NEEDED |
| F10 | rmw_fastrtps 位于 **C1-1 锁定 commit `c7b3078f`**（非分支 HEAD） |
| F11 | 26 个 AArch64 RMW 层库 |
| F12 | 独立验证构建 `BUILD RESULT : SUCCESS` |
| F13 | rootfs.tar 15,861,760 → 27,637,760（**+11.2 MiB**） |
| F14 | 5 个包的 LICENSE 全部源码核实 |
| F15 | 正式镜像/52 份历史报告/Rust workspace **零变更** |
| F16 | 构建全程经 `scripts/build.sh` + 脱敏自检 PASS |

### 4.2 ASSUMPTION

| # | 假设 |
|---|---|
| A1 | `TRACETOOLS_DISABLED=ON` 不影响 rmw_fastrtps 的 DDS 功能（仅去探针） |
| A2 | 关闭 SHM 传输不会阻碍最小通信验证 |
| A3 | 新增 console-bridge 在任务书 §4 授权范围内 |

### 4.3 TO_VERIFY

| # | 待验证 |
|---|---|
| T1 | RMW 插件在 AArch64 上的运行期 `dlopen` |
| T2 | Node/Topic 实际通信 |
| T3 | DDS 延迟/吞吐/RSS 实际数值 |
| T4 | Cyclone DDS 许可证（源码级） |
| T5 | +11.2 MiB 体积增量是否可在 C3 裁剪 |
| T6 | 集成进 Robotics RootFS 后的启动影响 |
| T7 | cgroups 资源隔离（C2 未解决，任务书 §8 明确） |

---

## 5. 重大工程发现

### 5.1 **Boost 不是 Fast DDS 依赖**（纠正了常见误解）

多数 ROS 部署指南会建议安装 Boost。**源码证明 Fast DDS 3.6.3 不需要它**。
节省：镜像体积、构建时间、许可证表面积。

### 5.2 **host generator 库污染 AArch64 链接**（ABI 陷阱重现）

把 x86_64 的 rosidl 生成器工作区加入 `CMAKE_PREFIX_PATH` 时，
其 `lib/` 中的 3 个 x86_64 `.so` 被误链入 AArch64 构建：

```
ld: librosidl_runtime_c.so: error adding symbols: file in wrong format
```

**解决**：① 把非 AArch64 的 `.so` 移入 `host-libs-stashed/`；② target 工作区置于 prefix 首位。

**教训**：交叉构建时，任何含 host 架构 `.so` 的目录都不得进入 target 链接搜索路径。

### 5.3 **下载完整性 ≠ SHA256 一致**

asio tarball 首次下载被截断（2,721,980 vs 正确 2,840,595 字节），
但 SHA256 仍"自洽"（因为我基于该不完整文件计算）。**必须额外用 `gzip -t` 校验**。

---

## 6. 环境与产物

| 项 | 值 |
|---|---|
| 构建工作区 | `/root/aeos-c2-verify`（WSL ext4） |
| 交叉构建工作区 | `/root/aeos-c0-batch1/c2_rmw_ws` |
| 下载缓存 | `/root/aeos-build/buildroot/dl` |
| 验证镜像 | `/root/aeos-c2-verify/output/images/` |
| 产物同步 | `work/aeos-003-c2-batch1/artifacts/`（54 文件，36 MB） |
| **AArch64 库总数** | **38**（12 DDS + 26 RMW） |

---

## 7. 交付物

| 文件 | 内容 |
|---|---|
| [`C2-1-dependency-audit.md`](C2-1-dependency-audit.md) | 依赖核查（Boost 空集结论） |
| [`C2-2-buildroot-package-implementation.md`](C2-2-buildroot-package-implementation.md) | 5 个包实现 |
| [`C2-3-config-change-report.md`](C2-3-config-change-report.md) | 配置变更 |
| [`C2-4-fastdds-build-report.md`](C2-4-fastdds-build-report.md) | Fast DDS 构建 |
| [`C2-5-rmw-runtime-validation.md`](C2-5-rmw-runtime-validation.md) | RMW 验证（构建/运行分离） |
| [`C2-license-audit.md`](C2-license-audit.md) | 许可证审计 |
| [`C2-baseline-integrity-report.md`](C2-baseline-integrity-report.md) | 基线完整性 |
| [`AEOS-003-C2-BATCH1-evidence-manifest.md`](AEOS-003-C2-BATCH1-evidence-manifest.md) | 证据清单 |

---

## 8. 一句话总结

**Fast DDS 3.6.3 与 rmw_fastrtps 9.4.11 已完整交叉编译为 AArch64（38 个库、零 host 污染、
ABI 与 C1-1 锁定完全一致），并证明 Boost 根本不需要（最小依赖为空集）；
但 Node/Topic 运行验证因 rcl/rclcpp 不在本批次授权范围而转入 C3，
且镜像体积增加 11.2 MiB、Cyclone DDS 许可证仍为 TO_VERIFY——故判定 PASS_WITH_RESERVATIONS。**

---

*本阶段只建立最小通信基础。ROS 2 未完整集成，无真实 ARM64 硬件验证，无 Git 操作。*
