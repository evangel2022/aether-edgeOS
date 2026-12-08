# C2-1 — 依赖核查报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2-1 依赖核查（只读）** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 版本基线 | AEOS-003-C1 的 33 个固定 commit SHA 清单 |

---

## 1. Buildroot 2026.02.3 现有能力

### 1.1 Boost（FACT）

| 项 | 值 |
|---|---|
| 版本 | **1.83.0** |
| 源 | `https://archives.boost.io/release/1.83.0/source/boost_1_83_0.tar.bz2` |
| SHA256 | `6478edfe2f3305127cffe8caf73ea0176c53769f4bf1585be237eb30798c3b8e` |
| 许可证 | **BSL-1.0** |
| 可选组件数 | **33**（`BR2_PACKAGE_BOOST_*`） |
| 当前 defconfig 是否启用 | **否** |

### 1.2 缺失的包（FACT）

| 包 | Buildroot 状态 |
|---|---|
| `fastcdr` | ❌ **不存在** |
| `fastdds` / `fastrtps` | ❌ **不存在** |
| `foonathan_memory` | ❌ **不存在** |
| `asio` | ❌ **不存在** |
| `console-bridge` | ❌ **不存在** |

### 1.3 可复用的现有包（FACT）

| 包 | 版本 | 用途 |
|---|---|---|
| `tinyxml2` | 11.0.0 | Fast DDS XML 配置解析 |
| `openssl`/`libopenssl` | 3.6.2 | 可选 TLS/Security |
| `libyaml` | 0.2.5 | C1 已启用 |
| `spdlog`/`fmt` | 1.17.0 / 12.1.0 | 日志（本批次未用） |

### 1.4 目标 ABI 环境（FACT）

| 项 | 值 |
|---|---|
| 架构 | `aarch64` |
| glibc | **2.42** |
| GCC | **14.3.0** |
| libstdc++ 最高符号 | **GLIBCXX_3.4.33** |

---

## 2. Fast DDS 3.6.3 的实际依赖（FACT，源码核实）

**来源**：`eProsima/Fast-DDS` 分支 `3.6.x` @ `5fffb06c38252082b6ea49cdee7be64842850c7b`
的文件 `CMakeLists.txt` 第 258–264 行：

```cmake
eprosima_find_package(fastcdr 2 REQUIRED)
eprosima_find_thirdparty(Asio asio VERSION 1.13.0)
eprosima_find_thirdparty(TinyXML2 tinyxml2)
find_package(foonathan_memory REQUIRED)
find_package(ThirdpartyBoost REQUIRED)
```

### 2.1 逐项判定

| 依赖 | 要求 | 类型 | Buildroot 状态 | 本批次处理 |
|---|---|---|---|---|
| **fastcdr** | **>= 2** | **必需** | 缺失 | **新建包 2.3.8** |
| **asio** | **>= 1.13.0** | **必需** | 缺失 | **新建包 1.30.2** |
| **tinyxml2** | 任意 | 必需 | ✅ 11.0.0 | 复用，`select` 引入 |
| **foonathan_memory** | 必需 | 必需 | 缺失 | **新建包（eProsima fork）** |
| **Threads** | 必需 | 必需 | ✅ sysroot 有 pthread | 内建 |
| **OpenSSL** | 可选 | 可选（SECURITY） | ✅ 3.6.2 | **本批次 `SECURITY=OFF`, `NO_TLS=ON`** |
| **ThirdpartyBoost** | 见 §2.2 | **可选** | — | **不引入 Boost** |

### 2.2 关键发现：**Boost 不是 Fast DDS 的必需依赖**

`FindThirdpartyBoost.cmake`（1279 字节，全文核实）的实际行为：

```cmake
find_package(Threads REQUIRED)                      # <-- 真正的依赖

try_compile(IS_THIRDPARTY_BOOST_OK
    ${CMAKE_BINARY_DIR}
    ${THIRDPARTY_BOOST_INCLUDE_DIR}/../test/ThirdpartyBoostCompile_test.cpp   # 源码树内自带
    ...)

if(NOT IS_THIRDPARTY_BOOST_OK)
    message(STATUS "Couldn't compile thirdparty/boost.
                     SHM Transport feature will be disabled!!!")
endif()
```

**结论（FACT）**：
1. Fast DDS **在源码树内自带** `thirdparty/boost/` 头文件；
2. 该模块只做一次 `try_compile` 探测，**失败不致命**（仅关闭 SHM 传输）；
3. **Fast DDS 不链接任何 Boost 库**；
4. 因此 `BR2_PACKAGE_BOOST` **无需启用**。

> **这与任务书 §1 "仅启用 Fast DDS 实际需要的最小功能"完全一致**：
> 最小集合是**空集**。启用 Boost 反而会引入不必要的体积与许可证表面积。

### 2.3 Fast DDS 的可选特性开关（FACT）

| 选项 | 默认 | 本批次取值 | 理由 |
|---|---|---|---|
| `BUILD_SHARED_LIBS` | ON | ON | 需要 .so 供 rmw 插件加载 |
| `SHM_TRANSPORT_DEFAULT` | ON | 保持默认 | Boost 探测失败时会自动降级 |
| `SECURITY` | OFF | **OFF** | 最小化；不引 OpenSSL 依赖链 |
| `NO_TLS` | OFF | **ON** | 无 TLS 需求 |
| `SQLITE3_SUPPORT` | ON | 保持默认 | — |
| `FASTDDS_STATISTICS` | ON | **OFF** | 减小体积 |
| `COMPILE_TOOLS` / `EXAMPLES` | OFF | OFF | 运行时不需要 |
| `BUILD_DOCUMENTATION` | OFF | OFF | — |

---

## 3. foonathan_memory 的真实来源（FACT，重要）

这是一个**容易出错的地方**。ROS 的 `foonathan_memory_vendor` 包并**不**指向 upstream `foonathan/memory`，而是：

```cmake
# foonathan_memory_vendor/CMakeLists.txt:86-89
GIT_REPOSITORY https://github.com/eProsima/memory.git
GIT_TAG        vendor-1.4.1
```

### 3.1 解析结果（`git ls-remote --tags`，已 peel）

| 项 | 值 |
|---|---|
| annotated tag object | `fe698dbc956f8c728f90ce95cc18e02cb24633db` |
| **peeled commit** | **`1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94`** |
| vendor 仓库 head | `347cb67581e51273a612780eb256a3c134c10bae` ← **与 C1-1 锁定一致** |

### 3.2 与 C1-1 核对

| 项 | C1-1 锁定 | 本批次实测 | 一致？ |
|---|---|---|---|
| `foonathan_memory_vendor` head | `347cb675...` | `347cb67581e51273a612780eb256a3c134c10bae` | ✅ |
| 版本 | 1.4.1-1 | 1.4.1 | ✅ |
| 内部 pin 的 memory 源 | （C1 未展开） | `eProsima/memory` tag `vendor-1.4.1` | **本批次新增事实** |

**版本声明**（源码 `include/foonathan/memory/config.hpp`）：
`FOONATHAN_MEMORY_VERSION_MAJOR 1`，库名 `libfoonathan_memory-0.7.4.so`。

**许可证**：`LICENSE` 首行为 "Copyright (C) 2015-2023 Jonathan Müller and foonathan/memory contributors"，标准 **Zlib** 条款。

---

## 4. 版本对照 C1-1 锁定清单（零漂移）

| 包 | C1-1 锁定 | 本批次实际使用 | 一致 |
|---|---|---|---|
| Fast DDS | 3.6.3 / `5fffb06c...` | `project(fastdds VERSION "3.6.3.0")` @ `5fffb06c...` | ✅ |
| Fast CDR | 2.3.8 / `77ab4b4f...` | `project(fastcdr VERSION 2.3.8)` @ `77ab4b4f...` | ✅ |
| rmw_fastrtps | 9.4.11 / `c7b3078f...` | `<version>9.4.11</version>` @ `c7b3078f...` | ✅ |
| foonathan_memory_vendor | 1.4.1 / `347cb675...` | `347cb67581e51273a612780eb256a3c134c10bae` | ✅ |

**结论：无版本漂移，无需停机。**

---

## 5. 许可证概览（详见 C2-license-audit.md）

| 组件 | 许可证 |
|---|---|
| Fast DDS 3.6.3 | **Apache-2.0**（LICENSE 文件首行已核实） |
| Fast CDR 2.3.8 | **Apache-2.0**（同上） |
| foonathan_memory (eProsima fork) | **Zlib** |
| asio 1.30.2 | **BSL-1.0** |
| console_bridge 1.0.1 | **BSD-3-Clause** |
| tinyxml2 11.0.0 | **Zlib** |
| Boost（未启用） | BSL-1.0 |

---

## 6. 判定

### **C2-1 = PASS**

| 验收项 | 判定 |
|---|---|
| Boost 包版本与选项核查 | **PASS** |
| foonathan_memory 包存在性 | **PASS**（不存在 → 需新建） |
| Fast CDR 包存在性 | **PASS**（不存在 → 需新建） |
| Fast DDS CMake 依赖核实 | **PASS**（源码级） |
| SHM/TCP/UDP 对应依赖 | **PASS**（见 §2.2、§2.3） |
| 目标 AArch64 glibc 兼容性 | **PASS** |
| 第三方许可证 | **PASS**（详见许可证报告） |
| 优先复用 Buildroot 已有包 | **PASS**（复用 tinyxml2；其余必须新建） |

### 关键结论

1. **Boost 最小依赖 = 空集**（Fast DDS 不链接 Boost，仅用自带 headers 做可选 SHM 探测）
2. 必须新建 **4 个** Buildroot 包：asio、foonathan-memory、fastcdr、fastdds
3. 额外发现 **console-bridge** 需要（经 ROS plugin 链引入，见 C2-2）
4. 版本零漂移

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-1-dependency-audit.txt` | 只读审计全量输出 |
| `evidence/C2-1-fastdds-deps.txt` | Fast DDS 源码依赖核实（含 CMakeLists 引用） |
| `evidence/C2-1-CONCLUSION.txt` | 结论汇总 |
