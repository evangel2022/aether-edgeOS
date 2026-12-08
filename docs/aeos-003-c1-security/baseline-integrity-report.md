# 基线完整性报告

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-C1-SECURITY-REMEDIATION |
| 执行日期 | 2026-12-03 |
| **判定** | **PASS** |
| 比对基准 | `evidence/BASELINE-PRE.sha256`（整改前 139 项快照） |

---

## 1. 受保护基线逐项核对

### 1.1 正式镜像（AEOS-001 / AEOS-002）

| 文件 | 整改前 | 整改后 | 判定 |
|---|---|---|---|
| `output/images/Image` | `dcd83be08dc5b376...` | `dcd83be08dc5b376...` | **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a1...` | `90feb9adb6f766a1...` | **UNCHANGED** |
| `output/images/rootfs.tar` | `6e5b56ef00741233...` | `6e5b56ef00741233...` | **UNCHANGED** |

**包内校验**：`sha256sum -c SHA256SUMS` → `Image: OK` / `rootfs.ext2: OK`

---

### 1.2 AEOS-003-C1 的 libyaml 配置修改（必须保留）

| 检查 | 结果 |
|---|---|
| `BR2_PACKAGE_LIBYAML=y` 出现次数 | **1** |
| defconfig SHA256（C1 基线） | `b7c936c8aebb97af...` |
| defconfig SHA256（整改后） | `b7c936c8aebb97af...` |
| 判定 | **UNCHANGED** |

> **这是本轮最容易误伤的一项**：任何对 defconfig 的误改都会丢失 C1 的成果。
> 已确认保持原样。

---

### 1.3 内核与 BusyBox 配置

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/linux.config` | **UNCHANGED** |
| `external/board/aether-edgeos/busybox.config` | **UNCHANGED** |

---

### 1.4 其他板级文件（禁止修改）

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/post-build.sh` | **UNCHANGED** |
| `external/board/aether-edgeos/post-image.sh` | **UNCHANGED** |

---

### 1.5 BR2_EXTERNAL 包树

| 指标 | 值 |
|---|---|
| 文件数 | 2 |
| 判定 | **UNCHANGED** |

---

### 1.6 Rust workspace

| 指标 | 值 |
|---|---|
| 文件数 | **31**（`*.rs` + `Cargo.toml`） |
| 判定 | **UNCHANGED** |

---

### 1.7 ROS 版本锁定清单（C1-1 交付物）

| 文件 | 判定 |
|---|---|
| `docs/aeos-003-c1/C1-1-rosdistro-authoritative-version-lock.md` | **UNCHANGED** |
| `docs/aeos-003-c1/C1-1-dds-rmw-compatibility-matrix.md` | **UNCHANGED** |

---

### 1.8 所有历史阶段报告

| 指标 | 值 |
|---|---|
| 整改前 `.md` 报告数 | **44** |
| 逐文件比对后 **unchanged** | **44** |
| **modified** | **0** |
| **missing** | **0** |

**判定：全部 44 份历史报告未改动。**

---

### 1.9 AEOS-001 备份

| 指标 | 值 |
|---|---|
| 文件数 | **24** |
| 判定 | **UNCHANGED** |

---

### 1.10 Git

| 项 | 值 |
|---|---|
| `.git` 目录 | **不存在** |
| 结论 | **不可能执行 Git 写操作**；本轮也未执行任何 Git 命令 |

---

## 2. 本轮**授权修改**的内容

| 文件 | 变更性质 | 备份 |
|---|---|---|
| `scripts/root-credential.sh` | 加固脱敏函数 + 新增 2 个函数 | `evidence/scaffold-backup/root-credential.sh.orig`（0444） |
| `scripts/build.sh` | 强制前置条件 + 管道重构 + RC 91/92 | `evidence/scaffold-backup/build.sh.orig`（0444） |
| `.credentials/root-password.txt` | **轮换**（内容变更） | 旧值不可恢复（已报废） |
| `.credentials/` ACL | **收紧**（移除 Authenticated Users / Users） | 原 ACL 记录于 `PRE-CHECK.txt` |
| `work/aeos-003-c1-batch1/BUILD-WARNING.txt` | **新增**警告文件 | N/A |
| `docs/aeos-003-c1-security/*` | **新增** 8 份报告 | N/A |

---

## 3. 反向检查：是否有意外改动

| 检查 | 结果 |
|---|---|
| 除上述授权项外，是否有文件 mtime 变化 | 无（逐项哈希比对覆盖 139 个受保护项） |
| 构建输出目录是否被写入 | **否**（本轮未运行任何构建） |
| 是否有新的镜像产物 | **否** |
| 是否有账户被创建/修改 | **否** |
| 是否有内核/ROS/DDS 配置变更 | **否** |

---

## 4. 与任务书 §7 的逐条对照

| 必须保持不变 | 结果 |
|---|---|
| AEOS-001 Image 与 rootfs.ext2 | ✅ UNCHANGED |
| AEOS-002 正式镜像 | ✅ UNCHANGED |
| AEOS-003-C1 的 libyaml 配置修改 | ✅ **保留**（`BR2_PACKAGE_LIBYAML=y` 仍在） |
| Linux 内核配置 | ✅ UNCHANGED |
| BusyBox 配置 | ✅ UNCHANGED |
| BR2_EXTERNAL 包树 | ✅ UNCHANGED |
| Rust workspace | ✅ UNCHANGED（31 文件） |
| ROS 版本锁定清单 | ✅ UNCHANGED（2 文件） |
| 所有历史阶段报告 | ✅ UNCHANGED（44 文件，0 修改） |

| 允许修改 | 实际 |
|---|---|
| 泄漏相关日志与副本的安全处置 | ✅（C1 日志已于 C1 阶段脱敏并复核） |
| 经确认的 root 认证凭据 | ✅ 已轮换 |
| 本次构建脱敏脚手架 | ✅ 2 个脚本 + 1 警告文件 |
| 本阶段新增安全测试及报告 | ✅ 8 份报告 + 测试脚本 |

---

## 5. 判定

### **基线完整性 = PASS**

**139 项受保护基线全部未变；44 份历史报告 0 修改；正式镜像三件套 SHA256 完全一致。**

---

## 6. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 整改前 139 项快照 |
| `evidence/BASELINE-INTEGRITY.txt` | 整改后完整比对 |
| `evidence/scaffold-backup/build.sh.orig` | build.sh 原始版本（0444） |
| `evidence/scaffold-backup/root-credential.sh.orig` | root-credential.sh 原始版本（0444） |
