# 凭据暴露排查报告

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-C1-SECURITY-REMEDIATION / **E3-2** |
| 执行日期 | 2026-12-03 |
| **判定** | **PASS（含明确 TO_VERIFY 限制）** |

---

## 0. 方法与约束

| 约束 | 遵守方式 |
|---|---|
| 不得在终端/报告打印凭据 | 凭据仅读入 shell 变量；输出仅含文件路径、计数、截断指纹 |
| 使用安全匹配方式 | `grep -F`（固定字符串，非正则）逐文件匹配；**绝不回显匹配内容** |
| 记录文件路径/数量/处置 | 见各 SCOPE 小节 |
| 不声称物理擦除 | 见 §6 TO_VERIFY |

**指纹（截断，用于报告）**

| 值 | 指纹 |
|---|---|
| 原始 C1 泄露值（已报废） | `20d565e818d2caa3...` |
| 整改后生效值 | `e7e41010c4c31de2...` |

---

## 1. 扫描结果总览

| 范围 | 扫描对象 | 命中 |
|---|---|---|
| A. 凭据存储本身 | `.credentials/` | 1（预期，即凭据自身） |
| B. 项目目录 | **586 个文件** | **0** |
| C. C1 构建日志与证据 | 全部 | **0** |
| D. WSL ext4 工作区 | 3 个根目录 | **0** |
| E. kconfig `.config` | 2 个 | **0** |
| F. Shell 历史 / 临时 | 全部可检查项 | **0** |

---

## 2. 逐范围详情

### SCOPE A：凭据存储（整改前）

| 项 | 值 |
|---|---|
| 路径 | `.credentials/root-password.txt` |
| POSIX 模式（9p 报告） | **777** |
| 目录 POSIX 模式 | **777** |
| **NTFS ACL（生效）** | `Authenticated Users`=**Modify**，`BUILTIN\Users`=**Read** |
| 目录内其他文件 | **无**（仅此一个） |
| 评估 | 🔴 **该文件对本机任一已认证账户可读** |

**处置**：见 `root-credential-rotation-report.md` §4（已收紧 NTFS ACL）。

### SCOPE B：项目目录（E: 9p）

| 项 | 值 |
|---|---|
| 扫描文件数 | **586** |
| 命中数 | **0** |
| 排除路径 | `linux/buildroot/`（上游源码）、`aether-core/vendor/`（第三方 crate）、`output/`（构建产物）、`.git` |
| 大小上限 | 100 MB |

**结论**：项目目录内**无任何文件**包含生效凭据明文。

### SCOPE C：C1 构建日志与证据

| 文件 | 命中 |
|---|---|
| `work/aeos-003-c1-batch1/evidence/C1-2-verification-build-full.log` | **0**（当前值）；含 **1** 个 `<REDACTED>` 标记 |
| `work/aeos-003-c1-batch1/evidence/*`（全部） | **0** |
| `work/aeos-003-c0-batch1/evidence/*`（全部） | **0** |

**说明**：C1 日志中的 `<REDACTED>` 标记即 C1 阶段事故处置的结果。
当前生效值与原始泄露值**均不在**该日志中。

### SCOPE D：WSL ext4 工作区

| 路径 | 含有匹配的文件数 |
|---|---|
| `/root/aeos-build`（AEOS-002 正式构建树） | **0** |
| `/root/aeos-c0-batch1`（C0 工作区） | **0** |
| `/root/aeos-c1-verify`（C1 独立验证构建） | **0** |

### SCOPE E：kconfig `.config` 展开检查

这是**最容易遗漏的副本来源**：`BR2_TARGET_GENERIC_ROOT_PASSWD` 可能被 kconfig 展开成明文。

| 文件 | 结果 |
|---|---|
| `/root/aeos-build/output/.config` | ✅ **SAFE**：内容为字面 `$(AEOS_ROOT_PASSWORD)`，**未展开** |
| `/root/aeos-c1-verify/output/.config` | ✅ **SAFE**：同上 |

**机制说明**：`scripts/build.sh` 有意让 kconfig 存储**字面 make 变量**，
由 make 在构建时从环境展开。这是正确设计——`.config` 因此不含明文。

### SCOPE F：Shell 历史与临时文件

| 位置 | 命中 |
|---|---|
| `/root/.bash_history` | 不存在 / 0 |
| `/root/.python_history` | 不存在 / 0 |
| `/root/.wget-hsts` | 0 |
| `/tmp` 下匹配文件 | **0** |

> **说明**：本次整改所有命令均通过**脚本文件**执行
> （`wsl ... bash /mnt/e/.../work/aeos-003-c1-security/*.sh`），
> 凭据从未出现在命令行参数或交互式 Shell 中。

---

## 3. 首次扫描发现并修正的自检缺陷

首次扫描脚本存在 3 个缺陷，已修正后重跑：

| # | 缺陷 | 影响 | 修正 |
|---|---|---|---|
| 1 | `grep -c` 在**无匹配**时同时打印 `0` 并返回 1，`$()` 捕获到 `"0\n0"` | 导致 `[: integer expression expected` 报错，**不影响判定** | 改用 `grep -cF ... \|\| true` 归一化 |
| 2 | `find` 遍历 6000+ 文件并对**每行**求 SHA256 | 极慢（>10 分钟未完成） | 改为 `grep -F` 固定串匹配 |
| 3 | `command -v awk` 在 source 后的环境下行为不同 | 测试误判 | 见 fail-closed 报告 T4 |

> **诚实记录**：首次扫描虽最终输出 0 命中，但脚本有噪声，不能作为干净证据。
> **本文所有数字均来自修正后的 v2 扫描**（`evidence/SCAN-PRE-ROTATION.txt` 与 `SCAN-POST-ROTATION.txt`）。

---

## 4. 轮换前后对比

| 检查项 | 轮换前（旧值） | 轮换后（新值） |
|---|---|---|
| 项目目录命中 | 0 | **0** |
| WSL 工作区命中 | 0 | **0** |
| C1 日志命中 | 0（已脱敏） | **0** |
| `.config` | 未展开（SAFE） | 未展开（SAFE） |
| 凭据文件长度 | 24 字节 | **24 字节** |
| **旧值是否仍生效** | — | **否（已报废）** |

---

## 5. 处置动作汇总

| # | 动作 | 对象 |
|---|---|---|
| 1 | 字面替换脱敏 | C1 构建日志（1 处，C1 阶段完成） |
| 2 | `shred` 删除泄漏备份 | C1 阶段完成 |
| 3 | **轮换凭据** | `.credentials/root-password.txt` |
| 4 | **收紧 NTFS ACL** | `.credentials/` 与凭据文件 |
| 5 | 全项目复扫 | 586 文件，0 命中 |

---

## 6. 无法检查的副本 —— 明确 TO_VERIFY

> **我不会声称以下位置是干净的，也无法声称已物理擦除。**

| # | 位置 | 为何无法检查 | 状态 |
|---|---|---|---|
| T1 | Windows NTFS `$LogFile` / USN 变更日志 | NTFS 元数据日志，需专用工具或卷卸载 | **TO_VERIFY** |
| T2 | Windows Volume Shadow Copies（VSS） | 卷影副本可能保留文件历史版本 | **TO_VERIFY** |
| T3 | WSL2 VHDX 未分配空间 | ext4 删除后数据仍在 VHDX 块中，不随文件删除消失 | **TO_VERIFY** |
| T4 | SSD 磨损均衡 / TRIM 残留 | 物理层，操作系统无法控制 | **TO_VERIFY** |
| T5 | 外部备份 / 云同步客户端 | 若 E:\OS\aether-edgeOS 被同步过，副本在系统之外 | **TO_VERIFY** |
| T6 | 本会话终端记录 | 本会话发生过 2 次自伤事件（见轮换报告），终端输出含一次性随机值 | **TO_VERIFY** |

### 关于 T6 的补充说明

- 事件 B 中出现在屏幕上的值是**一次性随机值**，**从未写入凭据文件**，
  **不是**（也从未是）生效凭据。
- 但按"Hermes 原则"，**任何曾出现在屏幕的值都应视作已暴露**。
  因此最终生效凭据是**此后重新生成的第三个值**。

### 建议的后续动作（需另立授权，本任务不执行）

| # | 建议 | 理由 |
|---|---|---|
| S1 | 对 E:\ 执行 Windows 磁盘清理（含 VSS） | 消除 T2 |
| S2 | 压缩/优化 WSL VHDX | 部分缓解 T3 |
| S3 | 确认无云同步覆盖该目录 | 消除 T5 |
| S4 | 由于旧值已在 C1 日志中暴露过一次，**旧值永不复用** | 已由轮换保证 |

---

## 7. 判定

### **E3-2 = PASS（含 TO_VERIFY 限制）**

| 验收项 | 判定 |
|---|---|
| 检查 C1 构建日志 | **PASS**（0 命中） |
| 检查构建日志备份 | **PASS**（无备份残留） |
| 检查临时构建目录 | **PASS**（0 命中） |
| 检查 WSL ext4 工作区 | **PASS**（3 个根，0 命中） |
| 检查项目报告/脚本/配置 | **PASS**（586 文件，0 命中） |
| 检查 Shell 历史 | **PASS**（0 命中） |
| 检查 `.credentials/` 与权限 | **PASS**（已审计并收紧 ACL） |
| 不在终端/报告打印凭据 | **PASS** |
| 不回显匹配内容 | **PASS**（仅路径+计数） |
| 对无法检查的存储层标注 TO_VERIFY | **PASS**（§6，6 项） |
| 不声称物理擦除 | **PASS**（明确声明） |

---

## 8. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/SCAN-PRE-ROTATION.txt` | 轮换前扫描（586 文件 / 0 命中） |
| `evidence/SCAN-POST-ROTATION.txt` | 轮换后扫描（586 文件 / 0 命中） |
| `evidence/E3-2-credential-store-state.txt` | 凭据存储最终状态 |
| `evidence/PRE-CHECK.txt` | `.credentials/` 初查（权限 777 + ACL） |
