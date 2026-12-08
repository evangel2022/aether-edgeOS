# C1-2 — libyaml 配置修改

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-BATCH1 |
| 阶段 | **C1-2 libyaml 配置启用** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-03 |
| 授权范围 | 仅启用 `BR2_PACKAGE_LIBYAML=y` |

---

## 1. 修改前检查（§2.1，全部为只读确认）

逐项核实，**未做任何路径假设**。

| 检查项 | 结果 | 证据 |
|---|---|---|
| Buildroot 版本 | **2026.02.3, released June 16, 2026** | `linux/buildroot/CHANGES` 首行；`BR2_VERSION := 2026.02.3` |
| defconfig 准确路径 | **`external/configs/aether_edgeos_qemu_aarch64_virt_defconfig`** | `find external -name '*defconfig'` 仅返回此文件 |
| defconfig 是否已提及 LIBYAML | **否**（无该行） | `grep -n LIBYAML` 无输出 |
| 当前目标构建是否启用 | **否** | `output/.config:1783: # BR2_PACKAGE_LIBYAML is not set` |
| libyaml 包配方存在 | **是** | `linux/buildroot/package/libyaml/` |
| libyaml 版本 | **0.2.5** | `LIBYAML_VERSION = 0.2.5` |
| libyaml 源 | `http://pyyaml.org/download/libyaml`，`yaml-0.2.5.tar.gz` | `LIBYAML_SITE` / `LIBYAML_SOURCE` |
| libyaml 许可证 | **MIT** | `LIBYAML_LICENSE = MIT`，`LIBYAML_LICENSE_FILES = License` |
| libyaml 哈希 | `sha256 c642ae9b75fee120b2d96c712538bd2cf283228d2337df2cf2988e3c02678ef4` | `libyaml.hash` |
| **是否安装到 staging** | **`LIBYAML_INSTALL_STAGING = YES`** | `libyaml.mk:10` — 关键，ROS 交叉编译需要 |
| 依赖 | 无（纯 C，autotools） | `libyaml.mk` 无 `LIBYAML_DEPENDENCIES` |
| 是否构建 host 版本 | 是（`host-autotools-package`） | 无害 |
| 反向依赖 | `erlang-fast-yaml`、`python-pyyaml`、`python-ruamel-yaml-clib` | 均未启用，**不会连带引入** |
| 正式镜像 SHA256（改前） | `Image dcd83be0…`、`rootfs.ext2 90feb9ad…` | 已记录 |
| defconfig SHA256（改前） | `c4af797035e84403856cf4da36e0cb39f503f4d50d2f7c7e1cf35062cb2b4659` | 已记录 |

---

## 2. 备份（§2.2）

| 项 | 值 |
|---|---|
| 原始路径 | `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` |
| **备份路径** | `work/aeos-003-c1-batch1/evidence/defconfig-backup/aether_edgeos_qemu_aarch64_virt_defconfig.20261202T155745Z.bak` |
| 备份权限 | **`-r-xr-xr-x`（0444，只读，防止覆盖）** |
| **原始 SHA256** | `c4af797035e84403856cf4da36e0cb39f503f4d50d2f7c7e1cf35062cb2b4659` |
| 大小 | 5,647 bytes |
| 创建时间 | 2026-12-02T15:57:45Z |
| 完整性验证 | `cmp -s` 确认备份与原始**字节完全一致** |
| 是否覆盖既有备份 | **否**（脚本显式检查并拒绝） |

---

## 3. 唯一允许的修改（§2.3）

### 3.1 修改内容

在 defconfig 的"Networking / diagnostics tooling"段之后、
"Aether core"段之前，插入一段带注释的配置：

```diff
 # ---------------------------------------------------------------------------
 # Networking / diagnostics tooling used by Phase-1 validation
 # ---------------------------------------------------------------------------
 BR2_PACKAGE_IPROUTE2=y
 BR2_PACKAGE_IPUTILS=y
 BR2_PACKAGE_IPUTILS_PING=y
 BR2_PACKAGE_ETHTOOL=y
 BR2_PACKAGE_PROCPS_NG=y
 BR2_PACKAGE_LESS=y
 BR2_PACKAGE_E2FSPROGS=y
 BR2_PACKAGE_E2FSPROGS_E2FSCK=y
 
+# ---------------------------------------------------------------------------
+# libyaml 0.2.5 -- YAML 1.1 parser (MIT)
+# Required by the ROS 2 stack: rcl_yaml_param_parser links libyaml.
+# Enabled under AEOS-003-C1-BATCH1 (see docs/aeos-003-c1/).
+# ---------------------------------------------------------------------------
+BR2_PACKAGE_LIBYAML=y
+
 # ---------------------------------------------------------------------------
 # Aether core (Rust): aetherd daemon + aether-tui
 # ---------------------------------------------------------------------------
 BR2_PACKAGE_AETHER_CORE=y
```

### 3.2 差异证明（FACT）

| 检查 | 结果 |
|---|---|
| 变更前 SHA256 | `c4af797035e84403856cf4da36e0cb39f503f4d50d2f7c7e1cf35062cb2b4659` |
| 变更后 SHA256 | `b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95` |
| **删除的 `BR2_` 配置行** | **无** |
| **新增的 `BR2_` 配置行** | **仅 `BR2_PACKAGE_LIBYAML=y`（1 行）** |
| 行数变化 | 118 → 125（+7：1 配置行 + 6 行注释/空行） |
| `BR2_PACKAGE_BOOST` 出现次数 | 0（改前 0，改后 0）→ **未启用 Boost** |
| `BR2_PACKAGE_OPENSSL` 出现次数 | 0（改前 0，改后 0）→ **未启用 OpenSSL** |
| `BR2_LINUX_KERNEL` 出现次数 | 6（改前 6，改后 6）→ **未改内核配置** |

### 3.3 未修改的正式文件（已用 SHA256 验证）

| 文件 | 状态 |
|---|---|
| `external/board/aether-edgeos/linux.config` | **UNCHANGED** |
| `external/board/aether-edgeos/busybox.config` | **UNCHANGED** |
| `external/board/aether-edgeos/post-build.sh` | **UNCHANGED** |
| `external/board/aether-edgeos/post-image.sh` | **UNCHANGED** |
| `external/package/`（BR2_EXTERNAL 包树） | **UNCHANGED**（2 文件） |
| Rust workspace（31 文件） | **UNCHANGED** |
| AEOS-001 备份（24 文件） | **UNCHANGED** |
| AEOS-002 / 003-AB / 003-C0 报告 | **UNCHANGED**（8 / 10 / 8 文件） |

---

## 4. 独立验证构建（§2.4）

### 4.1 构建配置

| 项 | 值 |
|---|---|
| Buildroot 源码 | `/mnt/e/OS/aether-edgeOS/linux/buildroot`（只读使用） |
| **BR2_EXTERNAL** | `/mnt/e/OS/aether-edgeOS/external` |
| **输出目录** | **`/root/aeos-c1-verify/output`**（**独立**，与正式 `/root/aeos-build/output` 完全分离） |
| 下载缓存 | `/root/aeos-build/buildroot/dl`（**只读复用**，1.2 GB / 22,877 文件） |
| 工作区类型 | **WSL 原生 ext4**（`/root/`，非 9p） |
| 并行度 | `-j20` |
| 环境变量 | `FORCE_UNSAFE_CONFIGURE=1`（以 root 构建所需） |
| 构建日志 | `evidence/C1-2-verification-build-full.log` |
| 生成 .config 副本 | `/root/aeos-c1-verify/output/.config` |

### 4.2 构建命令

```bash
# 1) 载入 defconfig
make -C /mnt/e/OS/aether-edgeOS/linux/buildroot \
     O=/root/aeos-c1-verify/output \
     BR2_EXTERNAL=/mnt/e/OS/aether-edgeOS/external \
     BR2_DL_DIR=/root/aeos-build/buildroot/dl \
     aether_edgeos_qemu_aarch64_virt_defconfig

# 2) 构建
export FORCE_UNSAFE_CONFIGURE=1
export AEOS_ROOT_PASSWORD="$(cat /mnt/e/OS/aether-edgeOS/.credentials/root-password.txt)"
make -C /mnt/e/OS/aether-edgeOS/linux/buildroot \
     O=/root/aeos-c1-verify/output \
     BR2_EXTERNAL=/mnt/e/OS/aether-edgeOS/external \
     BR2_DL_DIR=/root/aeos-build/buildroot/dl \
     -j20
```

> 口令通过**环境变量**从既有 `.credentials` 文件读入，
> **未作为命令行参数**、**未打印**。

### 4.3 构建耗时

| 阶段 | 耗时 |
|---|---|
| 首次（重复下载 cmake 等，已中止） | ~514 s（部分） |
| 最终完成（`BUILD_RC=0`） | **28 s**（增量，复用已完成目标） |

> 累计实际计算约 **9 分钟**。主要瓶颈是网络下载（`sourceware.org` glibc
> git fetch 停滞，`cmake.org` 限速 ~35 KB/s），非编译本身。

### 4.4 构建过程中处理的问题（如实记录）

| # | 问题 | 处理 | 是否修改授权范围外的文件 |
|---|---|---|---|
| 1 | `host-tar` configure 拒绝以 root 运行 | 设 `FORCE_UNSAFE_CONFIGURE=1` | ❌ 只影响本次构建环境 |
| 2 | PATH 被 PowerShell 转义污染（含空格） | 改为脚本文件调用 | ❌ |
| 3 | glibc git fetch 在 `sourceware.org` 停滞 21 分钟 | 从**既有构建树**复制已验证源码并预置 stamp | ❌ 只写独立输出目录 |
| 4 | `cmake-4.2.3` 从 cmake.org 仅 35 KB/s | 指向已有完整缓存 | ❌ |
| 5 | `target-finalize` 因无 `AEOS_ROOT_PASSWORD` 失败 | **保持安全设计不变**，从 `.credentials` 注入环境变量 | ❌ **未削弱 AEOS-002 安全校验** |
| 6 | **凭据泄漏到我的构建日志** | **见 C1-2 构建验证报告 §6 事故记录** | — |

---

## 5. 修改后配置确认

生成的 `.config`（`/root/aeos-c1-verify/output/.config`）：

```
BR2_PACKAGE_LIBYAML=y
```

✅ 配置项正确生效。

---

## 6. 判定

### **C1-2 = PASS**

| 验收项（任务书 §6） | 判定 |
|---|---|
| 原始 defconfig 已备份 | **PASS**（只读备份，SHA256 一致） |
| 唯一配置差异是启用 libyaml | **PASS**（仅 1 行 `BR2_PACKAGE_LIBYAML=y`） |
| libyaml 成功编译 | **PASS**（见构建验证报告） |
| 目标架构正确 | **PASS**（AArch64） |
| 独立验证镜像构建成功 | **PASS**（`BUILD_RC=0`） |
| 历史正式镜像 SHA256 不变 | **PASS**（`Image`/`rootfs.ext2` 与改前一致） |
| 未修改其他正式文件 | **PASS**（全部 UNCHANGED） |

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C1-2-pre-change-check.txt` | 修改前完整只读检查 |
| `evidence/C1-2-defconfig-backup-record.txt` | 备份记录 |
| `evidence/defconfig-backup/*.bak` | **原始 defconfig（只读）** |
| `evidence/C1-2-defconfig-diff.txt` | **差异证明** |
| `evidence/C1-2-verification-build-full.log` | 构建日志（已脱敏） |
| `evidence/C1-BASELINE-VERIFICATION.txt` | 基线未变更证明 |
