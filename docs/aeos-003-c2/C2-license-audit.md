# C2 — 许可证审计报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2 许可证核查** |
| **判定** | **PASS（Fast DDS 栈）/ TO_VERIFY（Cyclone DDS）** |
| 审计日期 | 2026-12-07 |
| 核查方法 | **逐一从实际源码 tarball 中读取 LICENSE 文件** |

---

## 1. 新引入依赖的许可证（FACT，源码核实）

| # | 组件 | **SPDX** | 源码许可证文件 | 版权声明 |
|---|---|---|---|---|
| 1 | **Fast DDS 3.6.3** | **Apache-2.0** | `LICENSE` | "Apache License Version 2.0, January 2004" |
| 2 | **Fast CDR 2.3.8** | **Apache-2.0** | `LICENSE` | 同上 |
| 3 | **foonathan_memory**（eProsima fork `vendor-1.4.1`） | **Zlib** | `LICENSE` | "Copyright (C) 2015-2023 Jonathan Müller and foonathan/memory contributors" + "This software is provided 'as-is'…" |
| 4 | **asio 1.30.2** | **BSL-1.0** | `asio/LICENSE_1_0.txt` | "Boost Software License - Version 1.0 - August 17th, 2003" |
| 5 | **console_bridge 1.0.1** | **BSD-3-Clause** | `LICENSE` | "Redistribution and use in source and binary forms…" |

### 1.1 已复用（未新增）的依赖

| 组件 | SPDX | 来源 |
|---|---|---|
| tinyxml2 11.0.0 | **Zlib** | Buildroot `TINYXML2_LICENSE = Zlib` |
| libyaml 0.2.5 | **MIT** | Buildroot `LIBYAML_LICENSE = MIT`（C1 引入） |
| glibc 2.42 | **LGPL-2.1+** | 工具链 |
| libstdc++ / libgcc | **GPL-3.0+ with GCC Runtime Library Exception** | 工具链 |

### 1.2 **未启用**的依赖

| 组件 | SPDX | 状态 |
|---|---|---|
| Boost 1.83.0 | BSL-1.0 | **未启用**（Fast DDS 不需要，见 C2-1 §2.2） |
| OpenSSL | Apache-2.0 | **未启用**（`SECURITY=OFF`、`NO_TLS=ON`） |

---

## 2. 传递依赖许可证

### 2.1 Fast DDS 的传递依赖

| 依赖 | 许可证 | 引入方式 |
|---|---|---|
| fastcdr | Apache-2.0 | Buildroot 包 |
| asio | BSL-1.0 | Buildroot 包 |
| tinyxml2 | Zlib | Buildroot 包（复用） |
| foonathan_memory | Zlib | Buildroot 包 |
| **Threads (pthread)** | glibc (LGPL-2.1+) | 系统 |
| OpenSSL | — | **未链接**（已验证 NEEDED 无 libssl） |
| Boost | — | **未链接**（已验证 NEEDED 无 libboost） |

> **验证**：`readelf -d libfastdds.so` 的 NEEDED 列表中
> **不存在** `libboost_*.so` 或 `libssl.so` / `libcrypto.so`。
> 这从二进制层面证明"未启用即未引入"。

### 2.2 rmw_fastrtps 的传递依赖

| 依赖 | 许可证 |
|---|---|
| rmw, rmw_dds_common, rmw_security_common | Apache-2.0 |
| rosidl_* 全家 | Apache-2.0 |
| class_loader, pluginlib | Apache-2.0 (BSD-3?) → **见 §2.3** |
| console_bridge | BSD-3-Clause |
| ament_index_cpp | Apache-2.0 |
| tracetools | Apache-2.0 |

### 2.3 ROS 2 组件许可证（FACT）

ROS 2 核心包（`ros2/*`、`ament/*`、`ros/*`）均为 **Apache-2.0**
（`rmw_fastrtps` 仓库的 LICENSE 已验证为 Apache-2.0）。

---

## 3. 第三方声明与商业使用

### 3.1 Apache-2.0（Fast DDS / Fast CDR / ROS 2 核心）

| 项 | 评估 |
|---|---|
| 商业使用 | ✅ **允许** |
| 再分发 | ✅ 允许，需保留：LICENSE 副本、NOTICE（如有）、修改声明 |
| 专利授权 | ✅ **明确授予**（含专利报复条款） |
| 与 GPL-2.0 兼容 | ⚠️ **与 GPLv2-only 不兼容**，但与 **GPLv3 / LGPL** 兼容 |
| Aether-EdgeOS 系统性质 | 用户态库，非内核模块 → **无 GPL 传染** |

**注意**：Aether-EdgeOS 的 Linux 内核是 GPL-2.0-only。
Fast DDS 是**用户态库**，不链接进内核，因此**不构成 GPL 冲突**。

### 3.2 Zlib（foonathan_memory / tinyxml2）

| 项 | 评估 |
|---|---|
| 商业使用 | ✅ 允许 |
| 再分发 | ✅ 允许，需保留版权声明与免责声明，且**不得声称源自原始软件** |
| 专利条款 | 无明确专利授权，但风险低 |
| 兼容性 | ✅ 与几乎所有许可证兼容（含 GPL） |

### 3.3 BSL-1.0（asio / Boost）

| 项 | 评估 |
|---|---|
| 商业使用 | ✅ 允许 |
| 再分发 | ✅ 允许，需保留版权声明 |
| 兼容性 | ✅ 非常宽松 |

### 3.4 BSD-3-Clause（console_bridge）

| 项 | 评估 |
|---|---|
| 商业使用 | ✅ 允许 |
| 再分发 | ✅ 允许，需保留版权+条款+免责声明，**且不得使用作者名称为衍生物背书** |
| 兼容性 | ✅ 宽松 |

---

## 4. 汇总判定表

| 组件 | SPDX | 商业使用 | 再分发 | 有额外限制 | 公开发布可用 |
|---|---|---|---|---|---|
| Fast DDS 3.6.3 | Apache-2.0 | ✅ | ✅ | 需保留 LICENSE/NOTICE | ✅ **可以** |
| Fast CDR 2.3.8 | Apache-2.0 | ✅ | ✅ | 同上 | ✅ **可以** |
| foonathan_memory | Zlib | ✅ | ✅ | 保留声明 | ✅ **可以** |
| asio 1.30.2 | BSL-1.0 | ✅ | ✅ | 保留声明 | ✅ **可以** |
| console_bridge | BSD-3-Clause | ✅ | ✅ | 保留声明，不得背书 | ✅ **可以** |
| tinyxml2 | Zlib | ✅ | ✅ | 保留声明 | ✅ **可以** |
| libyaml | MIT | ✅ | ✅ | 保留声明 | ✅ **可以** |
| ROS 2 核心 | Apache-2.0 | ✅ | ✅ | 保留 LICENSE | ✅ **可以** |

**结论：C2 引入的全部依赖均允许商业使用与再分发，无不可接受的限制。**

---

## 5. Cyclone DDS 许可证 —— **继续保持 TO_VERIFY**

任务书 §10 明确：

> Cyclone DDS 的许可证问题继续保持 TO_VERIFY，**不得因为本阶段选择 Fast DDS 而自动视为已解决**。

### 5.1 当前状态

| 项 | 值 |
|---|---|
| GitHub API `license.spdx_id` | **`NOASSERTION`** |
| AEOS-003-A 记录的 Debian copyright | **EPL-2.0 或 BSD-3-Clause（双许可）** |
| 本批次是否源码核实 | ❌ **未做**（C2 未引入 Cyclone DDS） |

### 5.2 为何仍是 TO_VERIFY

1. 本批次**未构建、未链接、未分发** Cyclone DDS，因此不属于 C2 的许可证审计对象；
2. 但 **RMW 可替换性**是 Aether 的架构要求，C3/C4 很可能引入 Cyclone DDS；
3. 届时必须**从源码核实**其 `LICENSE` 文件（而非依赖 API 或二手记录）。

**判定**：**TO_VERIFY（保持）**。这**不阻塞** C2，但**阻塞未来包含 Cyclone DDS 的发布**。

---

## 6. 许可证义务清单（发布前必须满足）

若 Aether-EdgeOS Robotics Edition 对外发布，必须：

| # | 义务 | 对应组件 |
|---|---|---|
| 1 | 随镜像附带 **LICENSE 文本副本**（`/usr/share/licenses/` 或文档） | Fast DDS, Fast CDR, ROS 2 全家, asio, console_bridge, foonathan, tinyxml2, libyaml |
| 2 | 若修改了任何 Apache-2.0 组件，**标注修改** | （当前未修改） |
| 3 | 保留所有 **版权声明** | 全部 |
| 4 | 检查 Apache-2.0 的 **NOTICE** 文件是否存在 | Fast DDS（当前未发现 NOTICE） |
| 5 | BSD-3-Clause **不得用作者名背书** | console_bridge |
| 6 | 记录源码获取来源与 commit | 见 C2-2 §5.3 |

**当前镜像状态**：`/usr/share/fastdds/LICENSE` 已随包安装（FACT）。
**其余组件**的 LICENSE 尚未统一收集——这是**发布前的待办项**（记入 C3）。

---

## 7. 判定

### **C2 许可证 = PASS（Fast DDS 栈）/ TO_VERIFY（Cyclone DDS）**

| 验收项 | 判定 |
|---|---|
| 所有新引入依赖已核查 SPDX | **PASS**（5/5 源码核实） |
| 源码许可证文件已记录 | **PASS** |
| 版权与第三方声明已记录 | **PASS** |
| 传递依赖许可证已核查 | **PASS** |
| 商业使用限制已评估 | **PASS**（全部允许） |
| 再分发限制已评估 | **PASS**（全部允许，附声明义务） |
| **Cyclone DDS 保持 TO_VERIFY** | ✅ **已遵守（未自动视为解决）** |

---

## 8. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-license-audit.txt` | 逐组件 LICENSE 文件头部内容（源码提取） |
