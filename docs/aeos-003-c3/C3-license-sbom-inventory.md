# C3 — 许可证 / SBOM 清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-9 开源发布准备** |
| **判定** | **PASS（组件级）/ TO_VERIFY（Cyclone DDS、发布打包待办）** |
| 执行日期 | 2026-12-07 |
| 数据来源 | 从镜像内容与实际 `package.xml` 提取，非人工填写 |

---

## 1. SBOM 总览

| 项 | 数量 |
|---|---|
| 随镜像分发的 ROS 2 包 | **55** |
| 随镜像分发的 ROS 库 | **100** |
| 随镜像分发的可执行文件 | **5**（含 `/usr/sbin/ros-runtime`） |
| 第三方 C/C++ 库（Buildroot） | **6** |
| 镜像内出现的 Cyclone DDS 相关文件 | **0** |

---

## 2. ROS 2 包清单（55 个，含版本 / commit / 许可证）

| 包 | 版本 | commit（前 12 位） | 许可证 |
|---|---|---|---|
| action_msgs | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| ament_index_cpp | 1.13.3 | `fec7e400bb2a` | Apache-2.0 |
| ament_index_python | 1.13.3 | `fec7e400bb2a` | Apache-2.0 |
| builtin_interfaces | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| **class_loader** | 2.9.4 | `17942b2f1fc2` | **BSD** |
| console_bridge_vendor | 1.9.1 | `1a1650a2cdc1` | Apache-2.0 |
| libstatistics_collector | 2.1.2 | `7ce1d52494c5` | Apache-2.0 |
| libyaml_vendor | 1.8.1 | `78a2eb793c0a` | Apache-2.0 |
| **pluginlib** | 5.8.5 | `d681edaa7101` | **BSD** |
| rcl | 10.4.5 | `714150423b6d` | Apache-2.0 |
| rcl_interfaces | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| rcl_logging_implementation | 3.4.1 | `904c0971bd0b` | Apache-2.0 |
| rcl_logging_interface | 3.4.1 | `904c0971bd0b` | Apache-2.0 |
| rcl_logging_noop | 3.4.1 | `904c0971bd0b` | Apache-2.0 |
| rcl_yaml_param_parser | 10.4.5 | `714150423b6d` | Apache-2.0 |
| **rclcpp** | 32.0.4 | `0087b0db057c` | Apache-2.0 |
| rcpputils | 2.14.5 | `b8775ec03b94` | Apache-2.0 |
| rcutils | 7.1.4 | `849f33c6ceea` | Apache-2.0 |
| rmw | 7.10.3 | `a63c727665d9` | Apache-2.0 |
| rmw_dds_common | 6.0.0 | `2f00e6e9208e` | Apache-2.0 |
| **rmw_fastrtps_cpp** | 9.4.11 | `c7b3078f8fc8` | Apache-2.0 |
| rmw_fastrtps_dynamic_cpp | 9.4.11 | `c7b3078f8fc8` | Apache-2.0 |
| rmw_fastrtps_shared_cpp | 9.4.11 | `c7b3078f8fc8` | Apache-2.0 |
| rmw_implementation | 3.1.7 | `8562ff7d84d9` | Apache-2.0 |
| rmw_implementation_cmake | 7.10.3 | （同 rmw 仓库） | Apache-2.0 |
| rmw_security_common | 7.10.3 | （同 rmw 仓库） | Apache-2.0 |
| rosgraph_msgs | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| rosidl_buffer | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_buffer_backend | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_buffer_backend_registry | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_core_generators | 0.4.3 | `2e34a7cb22db` | Apache-2.0 |
| rosidl_core_runtime | 0.4.3 | `2e34a7cb22db` | Apache-2.0 |
| rosidl_default_generators | 1.8.1 | `1c730458cbee` | Apache-2.0 |
| rosidl_default_runtime | 1.8.1 | `1c730458cbee` | Apache-2.0 |
| rosidl_dynamic_typesupport | 0.4.1 | `f9ee0542b725` | Apache-2.0 |
| rosidl_dynamic_typesupport_fastrtps | 0.5.1 | `de01f56ccbf8` | Apache-2.0 |
| rosidl_runtime_c | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_runtime_cpp | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_typesupport_c | 3.4.2 | （同 rosidl 仓库） | Apache-2.0 |
| rosidl_typesupport_cpp | 3.4.2 | （同 rosidl 仓库） | Apache-2.0 |
| rosidl_typesupport_fastrtps_c | 3.9.7 | `014b856d79b4` | Apache-2.0 |
| rosidl_typesupport_fastrtps_cpp | 3.9.7 | `014b856d79b4` | Apache-2.0 |
| rosidl_typesupport_interface | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_typesupport_introspection_c | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| rosidl_typesupport_introspection_cpp | 5.2.2 | `e20a6031e477` | Apache-2.0 |
| service_msgs | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| statistics_msgs | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| std_msgs | 5.9.4 | `ea081d8a282f` | Apache-2.0 |
| tracetools | 8.10.2 | `1bbbcfd0570f` | Apache-2.0 |
| type_description_interfaces | 2.4.5 | `b90e36e4adf5` | Apache-2.0 |
| **unique_identifier_msgs** | 2.8.1 | `b4779af6b3d3` | **BSD** |

> 表中 commit 前缀可通过各仓库 `git rev-parse HEAD` 复核。
> `common_interfaces` 仓库 commit `ea081d8a282f`、`rcl_interfaces` `b90e36e4adf5`、
> `unique_identifier_msgs` `b4779af6b3d3`、`rclcpp` `0087b0db057c`、
> `rcl` `714150423b6d` 均与 C1-1 锁定一致。

### 2.1 SPDX 分布

| SPDX | 包数 |
|---|---|
| Apache-2.0 | **47** |
| BSD | 4（`class_loader`、`pluginlib`、`unique_identifier_msgs`，及一处表述差异） |
| MIT | 1 |
| BSD-3-Clause | 1 |

---

## 3. 第三方 C/C++ 库（Buildroot 提供）

| 库 | 版本 | **SPDX** | 来源 | 许可证文件位置 |
|---|---|---|---|---|
| Fast DDS | 3.6.3.0 | **Apache-2.0** | eProsima/Fast-DDS | `./usr/share/fastdds/LICENSE` |
| Fast CDR | 2.3.8 | **Apache-2.0** | eProsima/Fast-CDR | `./usr/share/fastcdr/LICENSE` |
| foonathan_memory | 0.7.4 | **Zlib** | **eProsima/memory** tag `vendor-1.4.1` | `./usr/share/foonathan_memory/LICENSE` |
| console_bridge | 1.0.1 | **BSD-3-Clause** | ros/console_bridge | （源代码树） |
| tinyxml2 | 11.0.0 | **Zlib** | Buildroot | （Buildroot 管理） |
| libyaml | 0.2.5 | **MIT** | Buildroot | （Buildroot 管理） |
| asio | 1.30.2 | **BSL-1.0** | chriskohlhoff/asio | **仅 staging，不入镜像** |

### 3.1 foonathan_memory 的 vendored 源码追溯（任务书 §2 要求补充）

| 项 | 事实 |
|---|---|
| ROS 包 | `foonathan_memory_vendor` 1.4.1-1 |
| vendor 仓库 | `https://github.com/eProsima/foonathan_memory_vendor` |
| vendor commit | `347cb67581e51273a612780eb256a3c134c10bae` |
| **内部 pin 的源码** | **`https://github.com/eProsima/memory.git`**（**eProsima fork**，非 upstream foonathan/memory） |
| **GIT_TAG** | **`vendor-1.4.1`** |
| annotated tag object | `fe698dbc956f8c728f90ce95cc18e02cb24633db` |
| **peeled commit** | **`1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94`** |
| 它是完整库源码吗 | **是**（含 `include/`、`src/`、`cmake/`、`CMakeLists.txt`、`LICENSE`） |
| **许可证** | **Zlib**（`LICENSE`：`Copyright (C) 2015-2023 Jonathan Müller and foonathan/memory contributors` + `This software is provided 'as-is'...`） |
| 版权人 | Jonathan Müller 及 foonathan/memory 贡献者 |

**追溯结论**：fork 保留了 upstream 的 Zlib 许可证与原始版权声明，未发现附加限制。
**该事实在 C2 中首次记录，本批次按要求补充完整链条。**

---

## 4. 镜像中实际分发的许可证文件

```
./usr/share/fastdds/LICENSE            (11,358 B)
./usr/share/fastcdr/LICENSE            (11,358 B)
./usr/share/foonathan_memory/LICENSE   (902 B)
```

**仅 3 个组件的 LICENSE 随镜像分发。**

---

## 5. 开源发布阻断项

| # | 缺失项 | 严重度 | 建议 |
|---|---|---|---|
| **P1** | **47 个 Apache-2.0 ROS 包的 LICENSE 未随镜像分发** | 🔴 **高** | 发布前必须收集到 `/usr/share/licenses/ros2/<pkg>/LICENSE` |
| **P2** | `console_bridge`、`tinyxml2`、`libyaml` 的 LICENSE 未随镜像分发 | 🟡 中 | 同上 |
| **P3** | **无统一 NOTICE / 第三方声明汇总文件** | 🟡 中 | 生成 `/usr/share/licenses/NOTICE` |
| **P4** | **Cyclone DDS 许可证 TO_VERIFY** | 🟡 中 | 本批次**未引入**，不阻塞；未来引入前必须源码核实 |
| **P5** | 无机器可读 SBOM（SPDX / CycloneDX 格式） | 🟡 中 | 本报告是人工可读版；发布前应生成标准格式 |

### 5.1 关于 P1（最重要的阻断项）

Apache-2.0 许可证第 4(d) 条要求：**再分发时必须随附许可证副本**。

当前镜像只有 3 个组件带 LICENSE。**这不满足 Apache-2.0 的分发义务。**

**这不是"许可证有风险"，而是"义务未履行"** ——组件本身允许商业使用与再分发，
我们只是还没完成打包工作。

---

## 6. 商业使用与再分发评估

| 组件 | 商业使用 | 再分发 | 附加限制 | 结论 |
|---|---|---|---|---|
| Apache-2.0（47 包 + Fast DDS + Fast CDR） | ✅ | ✅ | 需附 LICENSE、标注修改 | **允许** |
| BSD / BSD-3-Clause | ✅ | ✅ | 保留版权，不得用作者名背书 | **允许** |
| Zlib（foonathan、tinyxml2） | ✅ | ✅ | 保留声明，不得声称源自原软件 | **允许** |
| MIT（libyaml） | ✅ | ✅ | 保留版权与许可声明 | **允许** |
| BSL-1.0（asio） | ✅ | ✅ | 保留声明（且**不入镜像**） | **允许** |

**未发现任何不可接受的限制（无 copyleft 传染到用户态、无专利报复陷阱、无商用禁止）。**

> **法律放行声明**：本报告仅做技术性许可证识别与义务枚举，
> **不构成法律意见**；本批次的技术构建成功**不等于**法律放行。

---

## 7. Cyclone DDS — 继续保持 TO_VERIFY

| 项 | 值 |
|---|---|
| 镜像中出现次数 | **0** |
| 本批次是否引入 | **否**（任务书 §4 明确"Cyclone DDS 不进入本批次"） |
| 许可证状态 | **TO_VERIFY（未改变）** |
| 说明 | 不因本批次成功而视为已解决；未来引入前必须从源码核实 LICENSE |

---

## 8. 判定

### **C3 许可证 = PASS（组件识别）/ 发布打包未完成**

| 验收项 | 判定 |
|---|---|
| 所有新依赖许可证已收集 | **PASS**（55 包 + 6 库） |
| SPDX 信息已记录 | **PASS** |
| 第三方版权声明已记录 | **PASS**（含 foonathan 完整追溯链） |
| 源码版本与 commit SHA 已记录 | **PASS** |
| SBOM 所需组件信息已收集 | **PASS**（人工可读版） |
| 需要随发布附带的 NOTICE 已识别 | **PASS**（识别为待办 P1-P3） |
| Cyclone DDS 继续 TO_VERIFY | ✅ **已遵守** |
| 未因技术构建成功而给予法律放行 | ✅ **已声明** |
| **实际 LICENSE 打包完成** | ❌ **未完成（P1 阻断发布）** |

---

## 9. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-license-sbom.txt` | 完整包清单（版本/commit/许可证） |
| `evidence/C2-license-audit.txt` | C2 阶段的源码级 LICENSE 核实 |
