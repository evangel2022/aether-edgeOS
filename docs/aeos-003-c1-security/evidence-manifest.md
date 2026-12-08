# 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-SECURITY-REMEDIATION |
| 证据采集日期 | **2026-12-03** |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-003-c1-security\` |
| 报告目录 | `E:\OS\aether-edgeOS\docs\aeos-003-c1-security\` |

---

## 0. 重要声明

> **本清单及全部证据文件中不包含任何口令明文或口令哈希。**
> 敏感值仅以**截断的 SHA256 指纹**或**长度**形式出现。

| 值 | 指纹（截断） |
|---|---|
| 原始 C1 泄露值（已报废） | `20d565e818d2caa3...` |
| 整改后生效值 | `e7e41010c4c31de2...` |
| 事件 A 空文件状态 | `e3b0c442...`（空字符串的 SHA256） |

---

## 1. 证据文件清单

### 1.1 前置与基线

| 文件 | 内容 |
|---|---|
| `evidence/PRE-CHECK.txt` | 整改前只读检查：root 认证配置、凭据机制能力、TTY 可用性、`.credentials/` 清单与权限、泄漏风险 |
| `evidence/BASELINE-PRE.sha256` | **整改前 139 项基线快照** |
| `evidence/E3-3-build-entrypoints.txt` | 构建入口清点 + 脱敏函数原始实现 |

### 1.2 E3-1 轮换

| 文件 | 内容 |
|---|---|
| `evidence/E3-1-rotation-record.txt` | **轮换最终记录**（方法、门禁、前后指纹） |
| `evidence/E3-1-authentication-verification.txt` | **认证验证**（形状 / 哈希往返 / 负向测试 / 盐随机化） |
| `evidence/E3-1-ROTATION-INCIDENT.txt` | **自伤事件 A**：noclobber + mktemp 冲突清空文件 |
| `evidence/E3-1-TRACE-INCIDENT-2.txt` | **自伤事件 B**：`set -x` 回显随机值 |

### 1.3 E3-2 排查

| 文件 | 内容 |
|---|---|
| `evidence/SCAN-PRE-ROTATION.txt` | 轮换前扫描（586 文件 / 0 命中） |
| `evidence/SCAN-POST-ROTATION.txt` | 轮换后扫描（586 文件 / 0 命中） |
| `evidence/E3-2-credential-store-state.txt` | 凭据存储最终状态（含 ACL 变更说明） |

### 1.4 E3-3 / E3-4 脱敏与回归

| 文件 | 内容 |
|---|---|
| `evidence/E3-4-redaction-tests.txt` | **T0–T10 共 11 项测试** |
| `evidence/E3-4-failclosed-entrypoint.txt` | **E1–E4 构建入口 fail-closed 验证** |

### 1.5 基线完整性

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-INTEGRITY.txt` | 整改后 139 项逐项比对 |
| `evidence/scaffold-backup/build.sh.orig` | **build.sh 原始版本**（0444 只读） |
| `evidence/scaffold-backup/root-credential.sh.orig` | **root-credential.sh 原始版本**（0444 只读） |

---

## 2. 受保护基线（全部未变）

| 类别 | 数量 | 结果 |
|---|---:|---|
| 正式镜像（Image / rootfs.ext2 / rootfs.tar） | 3 | **UNCHANGED** |
| AEOS-003-C1 defconfig（含 libyaml） | 1 | **UNCHANGED** |
| linux.config / busybox.config | 2 | **UNCHANGED** |
| post-build.sh / post-image.sh | 2 | **UNCHANGED** |
| BR2_EXTERNAL 包树 | 2 | **UNCHANGED** |
| Rust workspace | 31 | **UNCHANGED** |
| ROS 版本锁定（C1-1） | 2 | **UNCHANGED** |
| **历史 `.md` 报告** | **44** | **0 修改** |
| AEOS-001 备份 | 24 | **UNCHANGED** |
| Git | — | 无 `.git`，无写操作 |

---

## 3. 本轮授权修改清单

| 文件 | 变更 | 备份 |
|---|---|---|
| `scripts/root-credential.sh` | 加固 `aeos_redact_stream`；新增 `aeos_run_redacted`、`aeos_redact_selftest`、`--selftest` | ✅ `.orig`（0444） |
| `scripts/build.sh` | 4a 强制前置条件；改 `aeos_run_redacted`；`PIPESTATUS` 双检查；`RC=91/92` | ✅ `.orig`（0444） |
| `.credentials/root-password.txt` | **轮换**（24 字节新值） | 旧值已报废，不可恢复 |
| `.credentials/` NTFS ACL | 移除 `Authenticated Users`(M)、`Users`(RX)；保留 Administrators/SYSTEM/所有者 | 原 ACL 见 `PRE-CHECK.txt` |
| `work/aeos-003-c1-batch1/BUILD-WARNING.txt` | **新增**（标注临时脚本非正式入口） | N/A |
| `docs/aeos-003-c1-security/*` | **新增** 8 份报告 | N/A |

---

## 4. 关键验证数据

### 4.1 轮换

| 项 | 值 |
|---|---|
| 生成算法 | `tr -dc 'A-Za-z0-9' </dev/urandom \| head -c 24` |
| 长度 | 24 字符 |
| 熵 | ≈ 143 bit |
| 新指纹 | `e7e41010c4c31de2...` |
| 旧指纹（报废） | `20d565e818d2caa3...` |
| 认证验证 | 哈希往返 PASS / 负向 PASS / 盐随机 PASS |

### 4.2 扫描

| 范围 | 扫描量 | 命中 |
|---|---:|---:|
| 项目目录 | 586 文件 | **0** |
| WSL ext4 工作区 | 3 根目录 | **0** |
| C1 日志与证据 | 全部 | **0** |
| `.config` | 2 | **0** |

### 4.3 回归测试

| 类别 | 通过/总数 |
|---|---|
| 脱敏功能测试（T0–T10） | **11/11** |
| 构建入口 fail-closed（E1–E4） | **4/4** |
| **合计** | **15/15** |

### 4.4 凭据存储权限

| 项 | 整改前 | 整改后 |
|---|---|---|
| NTFS: Authenticated Users | **Modify** | **已移除** |
| NTFS: BUILTIN\Users | **Read** | **已移除** |
| NTFS: Administrators / SYSTEM / 所有者 | — | **Full** |
| WSL root 可读（构建必需） | 是 | **是（已验证）** |
| POSIX mode（9p 报告） | 777 | 777（**9p 不映射**，TO_VERIFY） |

---

## 5. 复现命令

```bash
# 1) 语法检查
bash -n /mnt/e/OS/aether-edgeOS/scripts/root-credential.sh
bash -n /mnt/e/OS/aether-edgeOS/scripts/build.sh

# 2) 脱敏自检（使用合成探针，不涉及真实凭据）
bash /mnt/e/OS/aether-edgeOS/scripts/root-credential.sh --selftest
# 期望: redaction selftest: PASS

# 3) 凭据存储元数据（不显示内容）
stat -c '%s bytes  mode=%a' /mnt/e/OS/aether-edgeOS/.credentials/root-password.txt
# 期望: 24 bytes

# 4) 正式镜像未变
cd /mnt/e/OS/aether-edgeOS/output/images && sha256sum -c SHA256SUMS
# 期望: Image: OK / rootfs.ext2: OK

# 5) 构建入口无裸 make 旁路
grep -n 'aeos_run_redacted\|exit 90' /mnt/e/OS/aether-edgeOS/scripts/build.sh
```

---

## 6. 无法提供的证据（明确 TO_VERIFY）

| # | 项 | 原因 | 状态 |
|---|---|---|---|
| T1 | NTFS USN 日志内容 | 需专用工具/卷卸载 | **TO_VERIFY** |
| T2 | VSS 卷影副本 | 可能保留文件历史版本 | **TO_VERIFY** |
| T3 | WSL2 VHDX 未分配空间 | ext4 删除不回收 VHDX 块 | **TO_VERIFY** |
| T4 | SSD 物理残留 | 操作系统不可控 | **TO_VERIFY** |
| T5 | 外部备份 / 云同步副本 | 系统之外 | **TO_VERIFY** |
| T6 | 本会话终端记录 | 含 2 次自伤事件的一次性随机值 | **TO_VERIFY** |
| T7 | 操作系统级 root 登录验证 | 需构建新镜像并启动，本轮禁止 | **TO_VERIFY** |
| T8 | 真实 Buildroot 构建的端到端脱敏验证 | 同上（禁止重跑生产构建） | **TO_VERIFY** |

> **不声称上述任何一项已物理擦除或已验证。**

---

## 7. 隔离性与合规

| 要求 | 遵守 |
|---|---|
| 未将新口令写入任务书/命令行/历史/日志 | ✅ |
| 未输出旧/新口令或哈希 | ✅（仅截断指纹与长度） |
| 未修改 ROS/DDS/Buildroot 功能配置 | ✅ |
| 未修改内核/RootFS/Rust/aetherd/TUI/IPC | ✅ |
| 未创建或修改其他用户账户 | ✅ |
| 未修改 Windows 系统设置 | ⚠️ **修改了凭据文件的 NTFS ACL**（用户明确授权） |
| 未执行 Git 写操作 | ✅（无 `.git`） |
| 未删除整个 `.credentials/` | ✅（文件保留，仅轮换内容） |
| 未以 `shred` 成功作为物理清除证明 | ✅（明确 §6 TO_VERIFY） |
| 所有命令经脚本文件执行（不进 Shell 历史） | ✅ |

---

*证据清单结束。*
