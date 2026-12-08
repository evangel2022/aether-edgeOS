# C2-3 — 配置变更报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2-3 配置与独立构建** |
| **判定** | **PASS_WITH_RESERVATION** |
| 执行日期 | 2026-12-07 |

---

## 1. 允许的配置修改

### 1.1 精确符号清单

| # | 符号 | 依赖原因 | 影响 |
|---|---|---|---|
| 1 | `BR2_PACKAGE_ASIO=y` | Fast DDS 调用 `eprosima_find_thirdparty(Asio asio VERSION 1.13.0)` | 仅 staging 头文件，**无 target 运行文件** |
| 2 | `BR2_PACKAGE_FOONATHAN_MEMORY=y` | Fast DDS 调用 `find_package(foonathan_memory REQUIRED)` | 新增 `libfoonathan_memory-0.7.4.so` |
| 3 | `BR2_PACKAGE_FASTCDR=y` | Fast DDS 调用 `eprosima_find_package(fastcdr 2 REQUIRED)` | 新增 `libfastcdr.so.2.3.8` |
| 4 | `BR2_PACKAGE_CONSOLE_BRIDGE=y` | ROS `class_loader` 需要（经 pluginlib 链） | 新增 `libconsole_bridge.so.1.0` |
| 5 | `BR2_PACKAGE_FASTDDS=y` | RMW 传输实现本体 | 新增 `libfastdds.so.3.6.3.0` + cmake/xsd 数据 |

### 1.2 **明确未启用**的符号

| 符号 | 状态 | 理由 |
|---|---|---|
| `BR2_PACKAGE_BOOST*` | **未启用** | Fast DDS 不链接 Boost（见 C2-1 §2.2） |
| `BR2_PACKAGE_OPENSSL` | **未启用** | `SECURITY=OFF`、`NO_TLS=ON` |
| `BR2_PACKAGE_LIBYAML` | 保持 C1 的 `=y` | 不动 |
| `BR2_PACKAGE_AETHER_CORE` | 保持 `=y` | 不动 |
| 内核/BusyBox/overlay | 完全不动 | — |

---

## 2. Diff 证明

### 2.1 defconfig 变更

**变更前（C1 结束时）**：`b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95`
**变更后**：`c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412`

**唯一新增的功能性行（5 行）**：

```diff
+BR2_PACKAGE_ASIO=y
+BR2_PACKAGE_FOONATHAN_MEMORY=y
+BR2_PACKAGE_FASTCDR=y
+BR2_PACKAGE_CONSOLE_BRIDGE=y
+BR2_PACKAGE_FASTDDS=y
```

其余新增内容为**注释**（说明 Boost 为何不启用、版本来源等）。

### 2.2 external/Config.in 变更

```diff
+source "$BR2_EXTERNAL_AETHER_EDGEOS_PATH/package/asio/Config.in"
+source "$BR2_EXTERNAL_AETHER_EDGEOS_PATH/package/foonathan-memory/Config.in"
+source "$BR2_EXTERNAL_AETHER_EDGEOS_PATH/package/fastcdr/Config.in"
+source "$BR2_EXTERNAL_AETHER_EDGEOS_PATH/package/console-bridge/Config.in"
+source "$BR2_EXTERNAL_AETHER_EDGEOS_PATH/package/fastdds/Config.in"
```

---

## 3. 备份

| 项 | 值 |
|---|---|
| 备份路径 | `work/aeos-003-c2-batch1/evidence/defconfig-backup/aether_edgeos_qemu_aarch64_virt_defconfig.pre-C2.bak` |
| 权限 | `0444`（只读） |
| **SHA256** | `b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95` |
| **校验** | 与 C1 结束时状态**逐字节一致** |
| C1 原始备份 | `work/aeos-003-c1-batch1/evidence/defconfig-backup/...bak` **未覆盖** |

### 3.1 关于备份顺序的失误（如实记录）

**我在编辑 defconfig 之后才建立备份**，违反了"修改前备份"的常规顺序。

**补救措施**：从当前（已修改）文件出发，用标记定界精确删除 C2 新增块，
重建出 pre-C2 版本，并用 SHA256 与 C1 结束状态比对——**完全一致**。

```
重建结果 : b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95
C1 结束   : b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95
=> EXACT MATCH
```

**评估**：备份内容正确且可验证，但**流程顺序不当**。
这是本批次的一处流程瑕疵，已记录，不影响最终产物正确性。

---

## 4. 独立验证构建

### 4.1 构建配置

| 项 | 值 |
|---|---|
| **构建入口** | **`scripts/build.sh`**（唯一正式入口，强制脱敏） |
| 工作区 | `/root/aeos-c2-verify`（**独立**，WSL ext4） |
| 输出目录 | `/root/aeos-c2-verify/output` |
| 下载缓存 | `/root/aeos-build/buildroot/dl`（`BR2_DL_DIR` 显式指定） |
| 并行度 | `-j20` |
| 脱敏自检 | **PASS**（构建前强制） |

### 4.2 遵守 §9 构建安全要求

| 要求 | 实现 |
|---|---|
| 使用 `scripts/build.sh` 与 `aeos_run_redacted` | ✅ **全程使用** |
| 禁止裸 `make` 入口 | ✅ 未直接调用 make |
| 脱敏自检失败必须 fail-closed | ✅ 每次构建前显式校验，失败即 `exit 90` |
| 禁止明文口令命令行参数 | ✅ 口令经 `.credentials` 文件 → 环境变量 |
| 禁止 `set -x` 处理敏感变量 | ✅ 全程未使用 |
| 禁止凭据写入日志/历史/临时文件 | ✅ 已复核（见 evidence-manifest） |

**验证方式**：每次构建脚本开头均执行

```bash
if ! bash "$P/scripts/root-credential.sh" --selftest >/dev/null 2>&1; then
  echo "ABORT: redaction self-test FAILED"; exit 90
fi
```

### 4.3 构建耗时（累计）

| 阶段 | 耗时 |
|---|---|
| 首次（工具链 + 基础包） | 17 min 2 s（失败于 asio） |
| 增量（修复 asio） | 1 min 19 s |
| 增量（console_bridge 迭代） | 11 s → 5 s → 7 s |
| 累计计算时间 | ≈ 25 min |

> 主要瓶颈是网络下载（mpfr.org、codeload.github.com 限速）。

### 4.4 构建结果

| 项 | 值 |
|---|---|
| **最终结果** | **`BUILD RESULT : SUCCESS`** |
| `rootfs.tar` | **27,637,760 bytes**（AEOS-002 基线 15,861,760） |
| 增量 | **+11,776,000 bytes ≈ +11.2 MiB** |
| `rootfs.ext2` | 134,217,728 bytes（固定大小） |

### 4.5 验证镜像校验和

| 文件 | SHA256 |
|---|---|
| `Image` | `7ce6326156b5d391bc1a5eebf98dc4c4ee5430faf062dee034309e2fd2f2a8b3` |
| `rootfs.ext2` | `6c9cd8ed64086d849bf73805634d7770eb2a07c7b1a0ada860244f714ec303ee` |
| `rootfs.tar` | `e25c7e22491cb2794177feea90fdfca76b76b750e0bd113f26b2e3b4bec5ece2` |

> 这些是**独立验证构建**的产物，位于 `/root/aeos-c2-verify/output/images/`，
> **未覆盖**任何正式或历史镜像。

---

## 5. 体积影响分析

| 组件 | 估算体积 |
|---|---|
| `libfastdds.so.3.6.3.0` | 主要增量 |
| `libfastcdr.so.2.3.8` | 小 |
| `libfoonathan_memory-0.7.4.so` | 小 |
| `libconsole_bridge.so.1.0` | 小 |
| `libtinyxml2.so.11` | 小（已在或新增） |
| asio 头文件 | **不进镜像**（仅 staging） |

**总计 rootfs.tar 增量 ≈ 11.2 MiB**（未压缩 tar，实际 ext4 占用略低）。

> 这对"小体积"目标是一个**需要关注的增量**。C3 应考虑：
> strip 符号、`--gc-sections`、是否真的需要全部 fastdds 特性。

---

## 6. 判定

### **C2-3 = PASS_WITH_RESERVATION**

| 验收项 | 判定 |
|---|---|
| 精确列出每个符号、原因、影响 | **PASS**（§1.1） |
| 唯一允许的配置修改（5 个符号） | **PASS** |
| 保留修改前备份及 diff | **PASS**（内容正确） |
| **备份顺序（先备份后修改）** | ⚠️ **RESERVATION**（先改后备份，已重建并校验一致） |
| 独立输出目录构建 | **PASS** |
| 不覆盖 AEOS-001/002 镜像 | **PASS** |
| 不覆盖 C1 验证产物 | **PASS** |
| 不覆盖原始 defconfig 备份 | **PASS** |
| 不覆盖历史报告/证据 | **PASS**（52 份报告 0 修改） |
| 未修改内核/BusyBox/Rust/aetherd/TUI/IPC/账户 | **PASS** |
| 构建经脱敏入口 | **PASS** |

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-3-config-diff.txt` | 符号清单与变更说明 |
| `evidence/defconfig-backup/*.pre-C2.bak` | pre-C2 备份（0444，已校验） |
| `evidence/C2-3-verification-build.log` | 脱敏后的构建日志 |
| `artifacts/verification-images/C2-VERIFICATION-SHA256SUMS.txt` | 验证镜像校验和 |
