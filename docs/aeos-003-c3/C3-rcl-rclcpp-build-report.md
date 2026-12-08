# C3 — rcl / rclcpp 构建报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-1 rcl/rclcpp 构建** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 构建结果

| 项 | 值 |
|---|---|
| **colcon rc** | **0（成功）** |
| Summary | `48 packages finished [34.7s]` |
| 失败包 | **0** |
| **AArch64 库总数** | **100** |
| 非 AArch64 库 | **0** |
| `file in wrong format` | **0** |

---

## 2. 核心库与版本

| 库 | 版本 | 大小 | 架构 |
|---|---|---|---|
| **`librclcpp.so`** | **32.0.4** | 4,316,016 B | AArch64 |
| **`librcl.so`** | **10.4.5** | 344,400 B | AArch64 |
| `librcl_logging_noop.so` | 3.4.1 | 8,080 B | AArch64 |
| `librcl_logging_interface.so` | 3.4.1 | 12,544 B | AArch64 |
| `librcl_yaml_param_parser.so` | 10.4.5 | 49,400 B | AArch64 |
| `librmw_implementation.so` | 3.1.7 | 65,440 B | AArch64 |
| `librmw.so` | 7.10.3 | — | AArch64 |
| `librcutils.so` | 7.1.4 | — | AArch64 |
| `librcpputils.so` | 2.14.5 | — | AArch64 |

**所有版本与 C1-1 锁定清单一致。**

---

## 3. 构建配置（可复现）

```
工具链    : /root/aeos-c2-verify/output/host/bin/aarch64-buildroot-linux-gnu-gcc
sysroot   : .../aarch64-buildroot-linux-gnu/sysroot
CMake     : CMAKE_TOOLCHAIN_FILE=<aarch64-c3-toolchain.cmake>
            CMAKE_SYSROOT=<sysroot>
            CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER
            CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY
            CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY
            CMAKE_FIND_ROOT_PATH_MODE_PACKAGE BOTH
            PKG_CONFIG_SYSROOT_DIR / PKG_CONFIG_LIBDIR 指向 sysroot
前缀顺序  : <target install> : <ament_ws> : <ament_ros_ws> : <generator ws(已去lib)>
生成器    : PYTHONPATH=<generator ws>/lib/python3.14/site-packages
关键选项  : -DBUILD_TESTING=OFF -DCMAKE_BUILD_TYPE=Release
            -DDEFAULT_RCL_LOGGING_IMPLEMENTATION=rcl_logging_noop
            -DRMW_IMPLEMENTATION=rmw_fastrtps_cpp
            -DTRACETOOLS_DISABLED=ON -DTRACETOOLS_TRACEPOINTS_EXCLUDED=ON
```

### 3.1 为何 seed C2 的 install 前缀

`rmw_fastrtps_cpp` 在 C2 已构建。C3 的 target 工作区**复制** C2 的 `install/`
作为起始前缀，避免重复构建（也保证两者一次性一致）。

---

## 4. 构建迭代历史（9 轮，如实记录）

| 轮 | 阻塞 | 处理 |
|---|---|---|
| 1 | `spdlog_vendor` 缺失 | 改用 `rcl_logging_noop` |
| 2 | `libyaml_vendor` 缺失 | 链接 vendor 包 |
| 3 | `rmw_implementation` 缺失 | 构建并选定默认 RMW |
| 4 | `libstatistics_collector` 缺失 | 克隆 ros-tooling 仓库 |
| 5 | `statistics_msgs` 克隆失败 ×6 | **发现它在 rcl_interfaces 仓库内** |
| 6 | `rosgraph_msgs` 缺失 | 同上，链接 rcl_interfaces 全部子包 |
| 7 | `test_msgs` 被误纳入，需要 `test_interface_files` | 移除所有测试包 |
| 8 | `tracetools` 需要 lttng-ust | `TRACETOOLS_DISABLED=ON`（C2 已论证） |
| 9 | ✅ **rc=0** | — |

---

## 5. ABI 兼容性验证

| 库 | GLIBC 最高 | GLIBCXX 最高 | 镜像提供 | 兼容 |
|---|---|---|---|---|
| `librmw_fastrtps_cpp.so`（C2） | `GLIBC_2.32` | `GLIBCXX_3.4.32` | 2.42 / 3.4.33 | ✅ |
| `libfastdds.so.3.6.3.0`（C2） | `GLIBC_2.38` | `GLIBCXX_3.4.32` | ✅ | ✅ |

---

## 6. 运行时依赖闭合

`librmw_fastrtps_cpp.so` 的 28 个 NEEDED 全部可在镜像中解析：

| 类别 | 库 | 位置 |
|---|---|---|
| DDS | `libfastdds.so.3.6`、`libfastcdr.so.2`、`libfoonathan_memory-0.7.4.so`、`libtinyxml2.so.11` | `/usr/lib`（Buildroot） |
| RMW | `librmw.so`、`librmw_dds_common.so`、`librmw_fastrtps_shared_cpp.so` 等 | `/opt/ros/lyrical/lib` |
| rosidl | `librosidl_*` | `/opt/ros/lyrical/lib` |
| 支持 | `libclass_loader.so`、`libconsole_bridge.so.1.0`、`libament_index_cpp.so` 等 | 同目录（`/usr/lib` 亦有 console_bridge） |
| 系统 | `libstdc++.so.6`、`libm`、`libgcc_s`、`libc`、`ld-linux-aarch64.so.1` | `/usr/lib` |

**QEMU 实测确认全部可解析**（见 `C3-node-topic-e2e-report.md`）。

---

## 7. 判定

### **C3-1 rcl/rclcpp = PASS**

| 验收项 | 判定 |
|---|---|
| `rcl` 构建成功 | **PASS**（10.4.5） |
| `rclcpp` 构建成功 | **PASS**（32.0.4） |
| 所有消息包类型支持构建成功 | **PASS** |
| 全部为 AArch64 | **PASS**（100/100） |
| 无 host 污染 | **PASS**（0） |
| 符号版本与镜像兼容 | **PASS** |
| 运行时依赖闭合 | **PASS**（QEMU 实测） |
| 版本与 C1-1 一致 | **PASS** |
| 记录了每个包 commit/许可证/依赖 | **PASS** |

---

## 8. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-1-build.log` | 迭代与最终日志 |
| `evidence/C3-1-build.log.build` | 成功构建全量日志 |
| `evidence/C3-1-artifacts.txt` | 100 个库的架构核验 |
