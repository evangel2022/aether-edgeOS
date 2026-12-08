# C3 — 基线完整性报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| **判定** | **PASS** |
| 比对基准 | `evidence/BASELINE-PRE.sha256`（181 行，C3 开工前快照） |
| 执行日期 | 2026-12-07 |

---

## 1. 受保护基线逐项核验

### 1.1 AEOS-001 / AEOS-002 正式镜像 —— **未变更**

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `output/images/Image` | `dcd83be08dc5b376...` | `dcd83be08dc5b376...` | ✅ **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a1...` | `90feb9adb6f766a1...` | ✅ **UNCHANGED** |
| `output/images/rootfs.tar` | `6e5b56ef00741233...` | `6e5b56ef00741233...` | ✅ **UNCHANGED** |

**包内校验**：`sha256sum -c SHA256SUMS` → `Image: OK` / `rootfs.ext2: OK`

### 1.2 C1 验证产物 —— **未覆盖**

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `/root/aeos-c1-verify/output/images/Image` | `9f6262034177d035...` | `9f6262034177d035...` | ✅ **UNCHANGED** |

### 1.3 C2 验证产物 —— **未覆盖**

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `/root/aeos-c2-verify/output/images/Image` | `7ce6326156b5d391...` | `7ce6326156b5d391...` | ✅ **UNCHANGED** |
| `/root/aeos-c2-verify/output/images/rootfs.tar` | `e25c7e22491cb279...` | `e25c7e22491cb279...` | ✅ **UNCHANGED** |

> C3 的 Robotics 构建使用**全新独立目录** `/root/aeos-c3-robotics`，
> 与 C1、C2 的验证目录完全分离。

### 1.4 内核 / BusyBox 配置 —— **未变更**

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/linux.config` | ✅ **UNCHANGED** |
| `external/board/aether-edgeos/busybox.config` | ✅ **UNCHANGED** |

### 1.5 板级脚本 —— **未变更**

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/post-build.sh` | ✅ **UNCHANGED** |
| `external/board/aether-edgeos/post-image.sh` | ✅ **UNCHANGED** |

### 1.6 Rust 工作区 —— **未变更**

| 指标 | 值 |
|---|---|
| 文件数 | 31 |
| **判定** | ✅ **UNCHANGED** |

> 任务书 §7 禁止修改 Aether Core。**未触碰任何 Rust 源文件。**
> （构建过程需要 Rust 工具链，但只读取不修改源码。）

### 1.7 Edge Edition 正式配置 —— **本批次未修改**

| 项 | 值 |
|---|---|
| 开工前 SHA256 | `c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412` |
| 收工后 SHA256 | `c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412` |
| **判定** | ✅ **UNCHANGED** |

> Robotics Edition 是**新增的独立文件**，不是对 Edge 的修改。

### 1.8 既有 BR2_EXTERNAL 包 —— **未变更**

| 检查 | 结果 |
|---|---|
| C2 及更早的包定义文件逐字节比对 | **0 个变更** |

### 1.9 历史报告 —— **未变更**

| 指标 | 值 |
|---|---|
| 开工前 `.md` 报告数 | **59** |
| 逐文件哈希比对 unchanged | **59** |
| **modified** | **0** |

### 1.10 Git

| 项 | 值 |
|---|---|
| `.git` 目录 | **不存在** |
| 执行的 Git 写操作 | **无**（commit/push/remote 均未执行） |

---

## 2. 本批次授权变更清单

### 2.1 新增文件

| 路径 | 说明 |
|---|---|
| `external/configs/aether_edgeos_qemu_aarch64_virt_robotics_defconfig` | Robotics Edition defconfig |
| `external/board/aether-edgeos/rootfs-overlay-ros/` | **617 个文件**：`/opt/ros/lyrical` 运行时 + `ros-runtime` 控制脚本 + guest 测试脚本 |
| `docs/aeos-003-c3/` | 10 份报告 |
| `work/aeos-003-c3-batch1/` | 证据、源码、脚本、产物 |

### 2.2 修改的既有文件（仅 1 个，已备份）

| 文件 | 变更 | 备份 |
|---|---|---|
| `scripts/build.sh` | 增加 `AEOS_DEFCONFIG` 环境变量（**默认值 = 原行为**） | `evidence/scaffold-backup/build.sh.pre-C3`（0444） |

**SHA256**：
```
变更前: 8052d95c512440944b25e735284d4eac90094c181db1ed8693458b34707d5712
变更后: f280b76c05b968ce0918820a525fa21dedb84513eb290fe071245832145e19a9
备份  : 8052d95c512440944b25e735284d4eac90094c181db1ed8693458b34707d5712
```

**完整 diff**：
```diff
@@ -19,6 +19,11 @@
 PROJ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
 WS="${AEOS_WS:-/root/aeos-build}"
+
+# Edition selector (AEOS-003-C3). Defaults to the Edge defconfig, so every
+# existing invocation is unchanged. Robotics Edition sets
+#   AEOS_DEFCONFIG=aether_edgeos_qemu_aarch64_virt_robotics_defconfig
+AEOS_DEFCONFIG="${AEOS_DEFCONFIG:-aether_edgeos_qemu_aarch64_virt_defconfig}"
 LOG="$PROJ/logs"
 mkdir -p "$LOG"
@@ -93,7 +98,7 @@
     NEED_CFG=1
 else
     # Re-run configuration if the defconfig or board files changed.
-    if [ "$PROJ/external/configs/aether_edgeos_qemu_aarch64_virt_defconfig" -nt "$CFG" ] \
+    if [ "$PROJ/external/configs/$AEOS_DEFCONFIG" -nt "$CFG" ] \
@@ -105,7 +110,7 @@
     # AEOS_ROOT_PASSWORD is exported by root-credential.sh above; kconfig and
     # make both expand $(AEOS_ROOT_PASSWORD) from the environment.
     make BR2_EXTERNAL="$WS/external" O="$WS/output" \
-         aether_edgeos_qemu_aarch64_virt_defconfig >/dev/null 2>&1 || {
+         "$AEOS_DEFCONFIG" >/dev/null 2>&1 || {
```

**为何必须修改**：`scripts/build.sh` 是唯一允许的构建入口（任务书 §8 禁止裸 `make`），
但它把 Edge defconfig 名字**硬编码**。为了用同一入口构建 Robotics，
必须让 defconfig 名可配置。改动**默认值保持原行为**，Edge 构建完全不受影响。

**验证**：`bash -n` 语法检查通过；Edge 构建随后未受影响（Rust workspace 与正式镜像均未变）。

---

## 3. 反向检查：是否有意外改动

| 检查项 | 结果 |
|---|---|
| 受保护项之外的文件被改 | 有，但**全部在授权范围内**（§2） |
| 写入 `/root/aeos-build`（正式构建区） | **否** |
| 写入 `/root/aeos-c1-verify` 或 `/root/aeos-c2-verify` | **否**（仅读取） |
| 生成新镜像到 `output/images/` | **否** |
| 创建或修改用户账户 | **否** |
| 修改 `/run/aether` 权限 | **否**（镜像内仍为 `root:root 0770`，由 aetherd 自建） |
| 修改 IPC 服务端 | **否** |
| 修改内核 cgroups 配置 | **否** |
| 修改 Rust / aetherd / TUI 源码 | **否** |

---

## 4. 停机条件核查

| 停机条件（任务书 §12） | 触发？ | 说明 |
|---|---|---|
| 需修改未授权的账户/IPC/内核/资源隔离配置 | ❌ | 未触碰 |
| 出现新的凭据泄漏 | ❌ | 口令仅从受保护文件读取，从不打印；构建经 `aeos_run_redacted` |
| 历史产物覆盖或意外基线变化 | ❌ | 全部零变更 |
| 无法解释的 ABI 冲突 | ❌ | 出现 1 次 `wrong format`，**已定位并修复**（生成器 host 库） |
| 必须更换 C1 锁定版本 | ❌ | 版本零漂移 |
| 第三方许可证不可接受限制 | ❌ | 全部宽松许可证 |
| 需扩大未授权文件修改范围 | ❌ | 仅 1 个脚手架文件（用途明确、默认行为不变） |

**本批次未触发任何停机条件。**

---

## 5. 判定

### **基线完整性 = PASS**

**所有受保护项零变更**：正式镜像三件套 SHA256 一致、C1/C2 验证产物未覆盖、
59 份历史报告 0 修改、Rust workspace 31 文件未动、内核/BusyBox/板级脚本未动、
既有 BR2_EXTERNAL 包未动、Edge defconfig 未动。

**授权变更**：1 个新 defconfig + 1 个新 overlay（617 文件）+ 1 个脚手架文件的可配置化改动（已备份、默认行为不变）。

---

## 6. 证据

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 开工前 181 行快照 |
| `evidence/C3-baseline-integrity.txt` | 收工后完整比对 |
| `evidence/scaffold-backup/build.sh.pre-C3` | 脚手架备份（0444） |
