# C2 — 基线完整性报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| **判定** | **PASS** |
| 比对基准 | `evidence/BASELINE-PRE.sha256`（147 行，C2 开工前快照） |
| 执行日期 | 2026-12-07 |

---

## 1. 受保护基线（任务书 §5）

### 1.1 AEOS-001 / AEOS-002 正式镜像

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `output/images/Image` | `dcd83be08dc5b376...` | `dcd83be08dc5b376...` | **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a1...` | `90feb9adb6f766a1...` | **UNCHANGED** |
| `output/images/rootfs.tar` | `6e5b56ef00741233...` | `6e5b56ef00741233...` | **UNCHANGED** |

**包内校验**：`sha256sum -c SHA256SUMS` → `Image: OK` / `rootfs.ext2: OK`

### 1.2 C1 独立验证产物

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `/root/aeos-c1-verify/output/images/Image` | `9f6262034177d035...` | `9f6262034177d035...` | **UNCHANGED** |

> C2 使用**全新的独立目录** `/root/aeos-c2-verify`，与 C1 的验证目录完全分离。

### 1.3 原始 defconfig 备份

| 备份 | 状态 |
|---|---|
| C1 原始备份（`work/aeos-003-c1-batch1/evidence/defconfig-backup/*.20261202T155745Z.bak`） | **未被覆盖**（0444，5647 字节） |
| C2 新增备份（`work/aeos-003-c2-batch1/evidence/defconfig-backup/*.pre-C2.bak`） | 新增，0444，5995 字节 |

### 1.4 内核 / BusyBox 配置

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/linux.config` | **UNCHANGED** |
| `external/board/aether-edgeos/busybox.config` | **UNCHANGED** |

### 1.5 板级脚本

| 文件 | 判定 |
|---|---|
| `external/board/aether-edgeos/post-build.sh` | **UNCHANGED** |
| `external/board/aether-edgeos/post-image.sh` | **UNCHANGED** |

### 1.6 Rust workspace

| 指标 | 值 |
|---|---|
| 文件数 | **31** |
| 判定 | **UNCHANGED** |

### 1.7 C1 ROS 版本锁定清单

| 文件 | 判定 |
|---|---|
| `docs/aeos-003-c1/C1-1-rosdistro-authoritative-version-lock.md` | **UNCHANGED** |
| `docs/aeos-003-c1/C1-1-dds-rmw-compatibility-matrix.md` | **UNCHANGED** |

### 1.8 历史报告

| 指标 | 值 |
|---|---|
| 开工前 `.md` 报告数 | **52** |
| 逐文件哈希比对 **unchanged** | **52** |
| **modified** | **0** |

### 1.9 构建脚手架（SECURITY 批次已加固）

| 文件 | 判定 |
|---|---|
| `scripts/build.sh` | **UNCHANGED** |
| `scripts/root-credential.sh` | **UNCHANGED** |

> C2 **未修改**任何构建脚手架——直接复用 SECURITY 批次加固后的版本。

### 1.10 Git

| 项 | 值 |
|---|---|
| `.git` 目录 | **不存在** |
| Git 写操作 | **未执行任何** |

---

## 2. 本批次**授权修改**的内容（任务书 §4、§5）

### 2.1 新增 BR2_EXTERNAL 包（5 个）

| 包 | 新增文件 |
|---|---|
| `external/package/asio/` | `Config.in`, `asio.mk`, `asio.hash` |
| `external/package/foonathan-memory/` | `Config.in`, `foonathan-memory.mk`, `foonathan-memory.hash` |
| `external/package/fastcdr/` | `Config.in`, `fastcdr.mk`, `fastcdr.hash` |
| `external/package/fastdds/` | `Config.in`, `fastdds.mk`, `fastdds.hash` |
| `external/package/console-bridge/` | `Config.in`, `console-bridge.mk`, `console-bridge.hash` |

### 2.2 修改的现有文件

| 文件 | 变更 |
|---|---|
| `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | **+5 行功能性**（`BR2_PACKAGE_ASIO/FOONATHAN_MEMORY/FASTCDR/CONSOLE_BRIDGE/FASTDDS`）+ 注释 |
| `external/Config.in` | **+5 行** `source` 指令 |

### 2.3 新增报告与证据

| 路径 | 内容 |
|---|---|
| `docs/aeos-003-c2/` | **9 份报告** |
| `work/aeos-003-c2-batch1/` | 证据、产物、脚本 |

---

## 3. 反向检查：是否有意外改动

| 检查 | 结果 |
|---|---|
| 受保护项之外是否有文件被改 | 有，但**全部在授权范围内**（§2） |
| 是否写入正式构建输出目录 `/root/aeos-build` | **否**（C2 用 `/root/aeos-c2-verify`） |
| 是否生成新镜像到 `output/images/` | **否** |
| 是否创建/修改账户 | **否** |
| 是否修改内核/IPC/Rust/aetherd/TUI | **否** |
| 是否修改 cgroups 或内核配置 | **否**（任务书 §8 明确禁止，未触碰） |

---

## 4. 停机关闭检查

| 停机条件（任务书 §13） | 触发 | 说明 |
|---|---|---|
| 需要修改未经授权的内核/IPC/账户/Rust 文件 | ❌ | 未触碰 |
| 需要改变 C1 已锁定的 ROS 版本 | ❌ | 版本零漂移（见 C2-1 §4） |
| 出现无法解释的 ABI 冲突 | ⚠️ **出现过 1 次**（host generator .so 污染），**已定位并解决** | 见 C2-5 §5 |
| 需要覆盖历史镜像 | ❌ | 未覆盖 |
| 构建脱敏失效 | ❌ | 每次构建前自检 PASS |
| **出现新的凭据泄漏** | ❌ | 未出现（构建经 `aeos_run_redacted`） |
| 第三方许可证存在不可接受限制 | ❌ | 全部宽松许可证 |
| 需要扩大文件修改范围到未授权模块 | ❌ | 仅 5 个新包 + 2 个配置文件 |

---

## 5. 判定

### **基线完整性 = PASS**

**所有受保护项零变更：正式镜像三件套 SHA256 一致、52 份历史报告 0 修改、
Rust workspace 31 文件未动、内核/BusyBox/板级脚本未动、构建脚手架未动。**

**授权修改**：5 个新 Buildroot 包 + defconfig/Config.in 各 5 行。

---

## 6. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 开工前 147 行快照 |
| `evidence/C2-baseline-integrity.txt` | 收工后完整比对 |
