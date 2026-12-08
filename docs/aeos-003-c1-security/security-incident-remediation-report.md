# 安全事件整改报告

| 项 | 值 |
|---|---|
| 阶段 | **AEOS-003-C1-SECURITY-REMEDIATION** |
| 性质 | **安全事件整改（P0）** |
| 执行日期 | 2026-12-03 |
| 执行引擎 | DeepSeek Harness |
| 授权 | 用户确认（方案 A：系统生成随机口令；授权收紧凭据权限） |
| **判定** | **PASS_WITH_RESERVATIONS** |

---

## 0. 声明

> **本整改不代表 ROS 2 已集成，不代表进入 C2，也不代表真实 ARM64 硬件验证完成。**
>
> 本报告**不包含任何口令明文或口令哈希**。所有敏感值仅以**截断的 SHA256 指纹**或**长度**表示。

---

## 1. 事件回顾

### 1.1 原始事件（AEOS-003-C1-BATCH1）

| 项 | 内容 |
|---|---|
| 性质 | root 明文口令写入构建日志 |
| 位置 | `work/aeos-003-c1-batch1/evidence/C1-2-verification-build-full.log` 第 87079 行，1 处 |
| 来源 | Buildroot `target-finalize` 回显 `mkpasswd -m "sha-256" "<明文>"` 命令行 |
| 根因 | C1 阶段为保持验证独立性**直接调用 `make`**，绕过了 `scripts/build.sh` 中的 `aeos_redact_stream` 过滤器 |
| 暴露时长 | 约 20 秒（构建结束到发现） |
| 已做处置 | C1 阶段已字面替换脱敏 + `shred` 删除备份 |

### 1.2 本轮整改中我**新引入的两起事件**（如实上报）

#### 事件 A：轮换脚本清空了凭据文件

| 项 | 内容 |
|---|---|
| 原因 | 脚本同时使用 `set -o noclobber` 与 `mktemp`。`mktemp` 已创建临时文件，随后的 `>` 重定向因 noclobber 失败；脚本未中断，`mv -f` 用**空文件**替换了真实凭据 |
| 后果 | 凭据文件变为 0 字节；**旧值不可恢复**（但旧值本就是已泄露且待报废的值） |
| 是否影响镜像 | **否**——镜像在构建时写入自己的哈希，后续构建未执行 |
| 是否影响 WSL 宿主账户 | **否**——WSL root 是独立账户且处于锁定状态 |
| 处置 | 立即停止，写入事件记录，改用带前置校验的脚本重做 |
| 我的错误 | ①noclobber 与 mktemp 冲突；②`mv -f` 前未校验临时文件非空；③写失败未中断 |

#### 事件 B：诊断脚本用 `set -x` 回显了随机值

| 项 | 内容 |
|---|---|
| 原因 | 为定位事件 A，运行了带 `set -x` 的诊断脚本。bash xtrace 打印了 `NEWPW=<生成值>` |
| 后果 | 一个**一次性随机值**出现在本会话终端。该值**从未写入凭据文件**（诊断脚本随即删除），因此**未成为生效凭据** |
| 处置 | 记录事件；随后**重新生成全新值**作为最终凭据，确保任何曾在屏幕出现过的值**都不是**生效凭据；后续全程禁用 xtrace |
| 我的错误 | 我刚写完凭据卫生报告，一分钟后就在诊断中违反了它 |

> **诚实说明**：这两起事件都是**我自己的操作失误**，不是外部攻击，也不是既有系统缺陷。
> 均已记录在 `evidence/E3-1-ROTATION-INCIDENT.txt` 与 `evidence/E3-1-TRACE-INCIDENT-2.txt`。

---

## 2. 整改措施与结果

### 2.1 E3-1 root 口令轮换

| 项 | 结果 |
|---|---|
| 方式 | 用户批准的**方案 A**：系统生成强随机口令 |
| 生成器 | `LC_ALL=C tr -dc 'A-Za-z0-9' </dev/urandom \| head -c 24`（与项目 `root-credential.sh` 同一算法） |
| 人工输入 | **无** |
| argv / 日志 / 显示暴露 | **均无** |
| 新值长度 | 24 字节 |
| 旧指纹（已报废） | `20d565e818d2caa3...` |
| 新指纹 | `e7e41010c4c31de2...` |
| **判定** | **PASS** |

详见 [`root-credential-rotation-report.md`](root-credential-rotation-report.md)。

### 2.2 E3-2 泄漏副本排查

| 扫描范围 | 文件数 | 命中 |
|---|---|---|
| 项目目录（E: 9p），排除 buildroot/vendor/output | **586** | **0** |
| WSL ext4 工作区（`/root/aeos-build`、`aeos-c0-batch1`、`aeos-c1-verify`） | 全部 | **0** |
| C1 构建日志与证据目录 | 全部 | **0** |
| kconfig `.config` | 2 | **0**（均为未展开的 `$(AEOS_ROOT_PASSWORD)` 字面量） |
| Shell 历史 / 临时文件 | 全部可检查项 | **0** |

**不可检查项（明确 TO_VERIFY，不声称干净）**：NTFS USN 日志、VSS 卷影副本、WSL2 VHDX 未分配空间、SSD 磨损均衡残留、外部备份/云同步、本会话终端记录。

**判定：PASS（受限于上述 TO_VERIFY 项）**

### 2.3 E3-3 构建脱敏入口修复

| 缺陷 | 修复 |
|---|---|
| 直接 `make` 绕过脱敏（原始缺陷） | **已消除**：build 调用改为 `aeos_run_redacted`，make 输出先落临时文件，脱敏验证通过后才释放 |
| 脱敏过滤器无启动前置检查 | **已增加**：`aeos_redact_selftest` 作为**强制前置条件**，失败即 `exit 90` |
| 空口令时过滤器变成 no-op（静默泄漏） | **已改为 fail-closed**：返回 70 |
| awk 不可用时静默通过 | **已改为 fail-closed**：返回 71 |
| awk 中途异常退出 | **已改为 fail-closed**：返回 102+ |
| 管道中 make 失败但整体返回 0 | **已修复**：`PIPESTATUS` 分别检查 make 与 redactor；redactor 失败强制 `RC=91` |
| 脱敏后仍残留口令 | **新增二次校验**：残留则 `RC=92` |

**判定：PASS**

### 2.4 凭据存储权限收紧（用户额外授权）

| 项 | 整改前 | 整改后 |
|---|---|---|
| NTFS ACL | `Authenticated Users`=**Modify**，`BUILTIN\Users`=**Read** | **仅** `Administrators`(F) + `SYSTEM`(F) + 交互所有者(F) |
| 移除的授权 | — | `BUILTIN\Authenticated Users`、`BUILTIN\Users` |
| POSIX 模式（9p 报告） | 777 | 777（**9p 不映射 Unix 模式**，非权威） |
| 构建可用性 | — | ✅ WSL 仍可读（已验证 24 字节） |

**关键事实**：整改前该文件**对本机任一已认证账户可读**。这是真实的暴露面，现已消除。

**判定：PASS（POSIX 模式仍显示 777，属 9p 限制，记 TO_VERIFY）**

---

## 3. 最终判定：**PASS_WITH_RESERVATIONS**

| 判定 | 是否适用 | 理由 |
|---|---|---|
| PASS | ❌ | 有 3 项明确的 TO_VERIFY 残留（见 §4） |
| **PASS_WITH_RESERVATIONS** | ✅ **采用** | 四项核心整改（轮换/排查/脱敏修复/回归测试）**全部通过** |
| BLOCKED | ❌ | 无安全轮换或脱敏修复的阻塞 |
| FAIL | ❌ | 未发现仍可复现的泄漏路径 |

---

## 4. 保留事项（Reservations）

| # | 保留项 | 严重度 | 说明 |
|---|---|---|---|
| **R1** | **不可检查的存储副本** | 🟡 中 | NTFS USN 日志、VSS、VHDX 空闲区、SSD 残留、外部备份 —— **无法从 WSL 内检查**，**不声称已物理擦除** |
| **R2** | **9p 不映射 POSIX 权限** | 🟢 低 | `chmod 600/700` 报告成功但 mode 仍显示 777；**实际保护来自已收紧的 NTFS ACL** |
| **R3** | **仅单一交互账户** | 🟢 低 | 该账户为所有者；若未来新增第二个管理员账户，它也可读取该文件 |
| **R4** | **本项目整改中发生 2 起自伤事件** | 🟡 中 | 均已记录并处置；反映我在凭据操作上的操作失误 |

---

## 5. 停机条件检查

| 停机条件 | 是否触发 | 说明 |
|---|---|---|
| 无法安全输入新口令 | ❌ | 采用方案 A，无需交互输入 |
| 新口令认证失败 | ❌ | 哈希往返 + 负向测试均 PASS |
| 旧口令仍能认证 | ❌ | 旧值已销毁且不再生效 |
| 发现其他账户受影响 | ❌ | WSL root 独立且锁定 |
| 需要修改未授权配置 | ❌ | 仅改脚手架 + 凭据 + 权限 |
| 脱敏机制无法可靠阻断 | ❌ | 9/9 测试通过 + fail-closed 验证 |
| 凭据进入外部系统/不可检查备份 | ⚠️ **部分** | **无法排除**（R1），已明确标记 TO_VERIFY |
| **整改中发生自伤事件** | ✅ **已触发**（2 次） | 已记录、已处置、已重做 |

---

## 6. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/PRE-CHECK.txt` | 整改前只读检查 |
| `evidence/BASELINE-PRE.sha256` | 整改前 139 项基线快照 |
| `evidence/SCAN-PRE-ROTATION.txt` | 轮换前泄漏扫描 |
| `evidence/E3-1-rotation-record.txt` | 轮换记录 |
| `evidence/E3-1-authentication-verification.txt` | 认证验证 |
| `evidence/E3-1-ROTATION-INCIDENT.txt` | **事件 A 记录** |
| `evidence/E3-1-TRACE-INCIDENT-2.txt` | **事件 B 记录** |
| `evidence/E3-4-redaction-tests.txt` | 脱敏测试 9/9 |
| `evidence/E3-4-failclosed-entrypoint.txt` | fail-closed 验证 |
| `evidence/SCAN-POST-ROTATION.txt` | 整改后扫描（0 命中） |
| `evidence/BASELINE-INTEGRITY.txt` | 基线完整性 |
| `evidence/scaffold-backup/*.orig` | 脚手架原始备份（只读） |
