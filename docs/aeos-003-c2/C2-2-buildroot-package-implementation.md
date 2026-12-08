# C2-2 — Buildroot 包实现报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2-2 Buildroot 包开发** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 新增包总览

| # | 包名 | 版本 | 许可证 | 来源固定方式 |
|---|---|---|---|---|
| 1 | **asio** | 1.30.2 | BSL-1.0 | upstream tag `asio-1-30-2` |
| 2 | **foonathan-memory** | 1.4.1 (vendor) | Zlib | **commit `1de8562a...`** |
| 3 | **fastcdr** | 2.3.8 | Apache-2.0 | **commit `77ab4b4f...`** |
| 4 | **fastdds** | 3.6.3 | Apache-2.0 | **commit `5fffb06c...`** |
| 5 | **console-bridge** | 1.0.1 | BSD-3-Clause | upstream tag `1.0.1` |

> 第 5 个包是**计划外新增**：在构建 `rmw_fastrtps` 时通过
> `class_loader → console_bridge_vendor` 链被发现（见 §5）。

---

## 2. 各包实现

### 2.1 asio

```makefile
ASIO_VERSION = 1.30.2
ASIO_SOURCE = asio-1.30.2.tar.gz
ASIO_SITE = https://github.com/chriskohlhoff/asio/archive/refs/tags
ASIO_LICENSE = BSL-1.0
ASIO_INSTALL_STAGING = YES
ASIO_DEPENDENCIES =
```

**为何用 `generic-package` 而非 `cmake-package`**：asio 是**纯头文件库**，
上游没有可用的 install 目标；只需把头文件复制到 staging。

**布局处理**：上游 tarball 顶层目录为 `asio-asio-1-30-2/`，Buildroot 的
`--strip-components=1` 后得到 `./asio/include/`，因此：

```makefile
define ASIO_INSTALL_STAGING_CMDS
	mkdir -p $(STAGING_DIR)/usr/include
	cp -r $(@D)/asio/include/* $(STAGING_DIR)/usr/include/
endef
```

**结果**：622 个 staging 文件，649 个 sysroot 路径。

### 2.2 foonathan-memory

```makefile
FOONATHAN_MEMORY_VERSION = 1.4.1
FOONATHAN_MEMORY_SOURCE = foonathan-memory-vendor-1.4.1.tar.gz
FOONATHAN_MEMORY_SITE = https://github.com/eProsima/memory/archive
FOONATHAN_MEMORY_LICENSE = Zlib
FOONATHAN_MEMORY_INSTALL_STAGING = YES
FOONATHAN_MEMORY_CONF_OPTS = \
	-DFOONATHAN_MEMORY_BUILD_EXAMPLES=OFF \
	-DFOONATHAN_MEMORY_BUILD_TESTS=OFF \
	-DFOONATHAN_MEMORY_BUILD_TOOLS=OFF \
	-DFOONATHAN_MEMORY_BUILD_POSIX_MALLOC=OFF \
	-DBUILD_SHARED_LIBS=ON
```

**关键点**：来源是 **eProsima fork**（`eProsima/memory`），不是 upstream
`foonathan/memory` —— 这是 ROS 的 `foonathan_memory_vendor` 明确要求的（见 C2-1 §3）。

**fork 的 CMakeLists 声明 `project(FOONATHAN_MEMORY)` 无 VERSION**，
因此普通的 `cmake-package` 即可处理（`--strip-components=1` 后即为源码根）。

**结果**：51 个 staging 文件，产出 `libfoonathan_memory-0.7.4.so`。

### 2.3 fastcdr

```makefile
FASTCDR_VERSION = 2.3.8
FASTCDR_SOURCE = fastcdr-2.3.8.tar.gz
FASTCDR_SITE = https://github.com/eProsima/Fast-CDR/archive
FASTCDR_LICENSE = Apache-2.0
FASTCDR_INSTALL_STAGING = YES
FASTCDR_CONF_OPTS = -DBUILD_SHARED_LIBS=ON -DBUILD_TESTING=OFF -DCOMPILE_EXAMPLES=OFF
```

**结果**：28 个 staging 文件，产出 `libfastcdr.so.2.3.8`。

### 2.4 fastdds

```makefile
FASTDDS_VERSION = 3.6.3
FASTDDS_SOURCE = fastdds-3.6.3.tar.gz
FASTDDS_SITE = https://github.com/eProsima/Fast-DDS/archive
FASTDDS_LICENSE = Apache-2.0
FASTDDS_INSTALL_STAGING = YES
FASTDDS_DEPENDENCIES = fastcdr foonathan-memory asio tinyxml2
FASTDDS_CONF_OPTS = \
	-DBUILD_SHARED_LIBS=ON -DBUILD_TESTING=OFF \
	-DCOMPILE_EXAMPLES=OFF -DINSTALL_EXAMPLES=OFF \
	-DCOMPILE_TOOLS=OFF -DINSTALL_TOOLS=OFF \
	-DBUILD_DOCUMENTATION=OFF \
	-DFASTDDS_STATISTICS=OFF -DSECURITY=OFF -DNO_TLS=ON
```

**结果**：**243 个 staging 文件**，产出：
- `libfastdds.so.3.6.3.0`
- `fastdds-config.cmake`（`/usr/share/fastdds/cmake/`）

**依赖顺序**（Buildroot 自动拓扑排序）：

```
tinyxml2 ─┐
asio ─────┼─> fastdds
foonathan ┤
fastcdr ──┘
```

### 2.5 console-bridge（计划外）

```makefile
CONSOLE_BRIDGE_VERSION = 1.0.1
CONSOLE_BRIDGE_SOURCE = console_bridge-1.0.1.tar.gz
CONSOLE_BRIDGE_LICENSE = BSD-3-Clause
CONSOLE_BRIDGE_CONF_OPTS = \
	-DBUILD_SHARED_LIBS=ON \
	-Dconsole_bridge_BUILD_TESTING=OFF \
	-DCMAKE_POLICY_VERSION_MINIMUM=3.5
```

**为何需要 `CMAKE_POLICY_VERSION_MINIMUM=3.5`**：
console_bridge 1.0.1 的 `cmake_minimum_required` 版本过旧，
CMake 4.2.3 已移除对 < 3.5 的兼容。这是**已知的上游老化问题**，
不是本项目的缺陷——用 CMake 官方提供的策略下限选项即可正确构建。

---

## 3. Config.in 接线

### 3.1 external/Config.in

```kconfig
menu "Aether-EdgeOS custom packages"
source "...package/aether-core/Config.in"

comment "ROS 2 DDS transport stack (AEOS-003-C2)"

source "...package/asio/Config.in"
source "...package/foonathan-memory/Config.in"
source "...package/fastcdr/Config.in"
source "...package/console-bridge/Config.in"
source "...package/fastdds/Config.in"
endmenu
```

### 3.2 external.mk（未修改，已自动包含）

```makefile
include $(sort $(wildcard $(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/package/*/*.mk))
```
→ 新包的 `.mk` 被 glob 自动纳入，**无需修改**。

### 3.3 依赖声明

```kconfig
config BR2_PACKAGE_FASTDDS
	bool "fastdds"
	depends on BR2_INSTALL_LIBSTDCPP
	depends on BR2_TOOLCHAIN_HAS_THREADS
	select BR2_PACKAGE_FASTCDR
	select BR2_PACKAGE_FOONATHAN_MEMORY
	select BR2_PACKAGE_ASIO
	select BR2_PACKAGE_TINYXML2
	help ...
```

---

## 4. 构建过程中被 Buildroot 完整性检查捕获的问题（如实记录）

### 4.1 `tinyxml2` 未在 Config.in 中声明

Buildroot 的 `_DEPENDENCIES` 完整性检查**直接拒绝构建**：

```
*** tinyxml2 is in the dependency chain of fastdds that has added it to its
    _DEPENDENCIES variable without selecting it or depending on it from
    Config.in.  Stop.
```

**修复**：在 `Config.in` 增加 `select BR2_PACKAGE_TINYXML2`。

> **这是 Buildroot 机制在保护我们**——如果没有这个检查，
> 会得到一个"能构建但依赖未声明"的包，后续重建时可能静默丢依赖。

### 4.2 其它构建期问题（非包定义缺陷）

| # | 现象 | 根因 | 处理 |
|---|---|---|---|
| 1 | asio tarball 解压 "unexpected end of file" | **下载被截断**（2721980 字节 vs 正确 2840595） | 重新下载 + `gzip -t` 完整性校验后更新 SHA256 |
| 2 | console_bridge 找不到下载文件 | `_SOURCE` 用下划线、目录用连字符 | 对齐文件名 `console_bridge-1.0.1.tar.gz` |
| 3 | console_bridge CMake 版本错误 | 上游 `cmake_minimum_required` < 3.5 | `-DCMAKE_POLICY_VERSION_MINIMUM=3.5` |
| 4 | 构建卡在 mpfr.org 下载 | 使用了 `$WS/buildroot/dl` 而非完整缓存 | `export BR2_DL_DIR=/root/aeos-build/buildroot/dl` |

> **关于第 1 项**：这是本批次**最重要的过程教训**——SHA256 只证明
> "文件未在传输后被篡改"，**不证明**"文件本身完整"。必须额外用
> `gzip -t` / `tar -tzf` 做格式完整性校验。此规则已应用到后续所有下载。

---

## 5. 交叉编译正确性

### 5.1 host/target 分离

| 要求 | 实现 |
|---|---|
| 使用 Buildroot 标准 infrastructure | ✅ `generic-package` / `cmake-package` |
| 支持 AArch64 交叉编译 | ✅ 使用 Buildroot 自动生成的 `toolchainfile.cmake` |
| 正确区分 host 与 target 依赖 | ✅ 无 host 依赖泄漏（asio 纯头文件；其余纯 target） |
| 明确依赖与构建顺序 | ✅ `_DEPENDENCIES` + `select` |
| 固定源码版本与 SHA256 | ✅ 全部有 `.hash` |
| 不将 x86_64 host 库链接到 AArch64 | ✅ **已验证，见 §5.2** |
| 不在 target 执行 host Python | ✅ 这些包不使用 Python |

### 5.2 host 污染检查

对全部产物执行 `readelf -h`：

| 检查 | 结果 |
|---|---|
| `libfastdds.so.3.6.3.0` | **AArch64** |
| `libfastcdr.so.2.3.8` | **AArch64** |
| `libfoonathan_memory-0.7.4.so` | **AArch64** |
| `libconsole_bridge.so.1.0` | **AArch64** |
| `libtinyxml2.so.11` | **AArch64** |
| **污染的库数量** | **0** |

### 5.3 产物 SHA256 记录

| tarball | SHA256 |
|---|---|
| `asio-1.30.2.tar.gz` | `755bd7f85a4b269c67ae0ea254907c078d408cce8e1a352ad2ed664d233780e8` |
| `foonathan-memory-vendor-1.4.1.tar.gz` | `6fb36181aa28e79fc18b3c095e084b941452352858dc0f2cdc14ec0b6260963b` |
| `fastcdr-2.3.8.tar.gz` | `b81e245d6f5ffd1073565f0053ad9f41fc5a88df4cbdebed8b187d9b6327ac1d` |
| `fastdds-3.6.3.tar.gz` | `bbc19bc9c67081957abe665b24f3ccefbd2d8d3e9c3476cdc7ea225a880c60ff` |
| `console_bridge-1.0.1.tar.gz` | `2ff175a9bb2b1849f12a6bf972ce7e4313d543a2bbc83b60fdae7db6e0ba353f` |

---

## 6. 判定

### **C2-2 = PASS**

| 验收项 | 判定 |
|---|---|
| 使用 Buildroot 标准 package infrastructure | **PASS** |
| 支持 AArch64 交叉编译 | **PASS** |
| 正确区分 host/target 依赖 | **PASS** |
| 明确依赖关系和构建顺序 | **PASS** |
| 固定源码版本及 SHA256 | **PASS**（5/5 有 `.hash`） |
| 不将 x86_64 host 库链接到 AArch64 | **PASS**（0 污染） |
| 不在 target 执行 host Python | **PASS** |
| 保留构建日志、配置和依赖清单 | **PASS** |
| 优先复用已有组件 | **PASS**（tinyxml2 复用） |

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-2-source-fetch.txt` | 源码获取与 SHA256 |
| `evidence/C2-2-tarball-layout.txt` | tarball 布局核实 |
| `evidence/C2-2-hashes.txt` | 哈希文件生成记录 |
| `artifacts/buildroot-pkgs/` | 5 个包的完整定义副本 |
