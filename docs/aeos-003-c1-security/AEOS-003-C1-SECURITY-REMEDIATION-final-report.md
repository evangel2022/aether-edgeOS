# AEOS-003-C1-SECURITY-REMEDIATION — 最终报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-003-C1-SECURITY-REMEDIATION** |
| 性质 | 安全事件整改（**P0**） |
| 执行引擎 | DeepSeek Harness（唯一引擎） |
| 执行日期 | 2026-12-03 |
| 授权 | 用户确认：方案 A（系统生成随机口令）+ 授权收紧凭据权限 |
| **最终判定** | **PASS_WITH_RESERVATIONS** |

---

## 0. 声明

> **本任务未授权、也未进入 C2。**
>
> 本报告**不含任何口令明文或哈希**。所有敏感值仅以截断 SHA256 指纹或长度表示。
>
> 本整改**不代表** ROS 2 已集成，**不代表**真实 ARM64 硬件验证完成。

---

## 1. 最终判定：**PASS_WITH_RESERVATIONS**

| 判定 | 是否适用 | 理由 |
|---|---|---|
| PASS | ❌ | 存在 4 项明确保留（不可检查存储副本、9p 权限语义、单一账户、2 起自伤事件） |
| **PASS_WITH_RESERVATIONS** | ✅ **采用** | 四项核心整改（轮换 / 排查 / 脱敏修复 / 回归测试）**全部通过** |
| BLOCKED | ❌ | 轮换与脱敏修复均未受阻 |
| FAIL | ❌ | 未发现仍可复现的泄漏路径 |

---

## 2. 逐阶段判定

| 阶段 | 判定 | 关键结果 |
|---|---|---|
| **E3-1** root 口令轮换 | **PASS** | 24 字符 CSPRNG 生成；指纹 `e7e41010...`；密码学验证通过 |
| **E3-2** 泄漏副本排查 | **PASS**（含 TO_VERIFY） | 586 文件 / **0 命中**；6 项不可检查存储层已标注 |
| **E3-3** 脱敏入口修复 | **PASS** | 强制前置条件 + fail-closed + `RC=91/92` |
| **E3-4** 回归验证 | **PASS** | **15/15** 测试通过 |
| 基线完整性 | **PASS** | 139 项受保护基线全未变；44 份报告 0 修改 |

---

## 3. 直接回答任务书 §10 的 8 个问题

### Q1：root 口令是否成功轮换？

**答：是。**

| 项 | 值 |
|---|---|
| 方式 | **方案 A**：`LC_ALL=C tr -dc 'A-Za-z0-9' </dev/urandom \| head -c 24` |
| 熵 | ≈ **143 bit** |
| 人工输入 | 无 |
| argv / 日志 / 屏幕暴露 | 无 |
| 最终长度 | **24 字节** |
| 最终指纹 | `e7e41010c4c31de2...` |
| 旧（C1 泄露值）指纹 | `20d565e818d2caa3...` → **已报废** |
| 写入方式 | 临时文件 → 校验 24 字节 → 原子 `mv` |

**重要澄清**：该凭据是**镜像产物凭据**（写入构建镜像的 root 口令），
**不是** WSL 宿主 root 口令（后者独立且处于锁定状态）。

---

### Q2：新旧口令认证验证是否通过？

**答：通过（密码学验证）。**

| 测试 | 结果 |
|---|---|
| 形状（24 字符、`[A-Za-z0-9]`、无空白） | ✅ PASS |
| SHA-256 crypt 往返（`$5$`，长度 63） | ✅ PASS |
| **负向：不同口令被拒绝** | ✅ PASS |
| 盐随机化 | ✅ PASS |

**限制**：这是**密码学可用性验证**，**不是**操作系统级登录验证。
后者需启动用新口令构建的镜像，而任务**禁止重跑生产构建** → 记为 `TO_VERIFY`。

---

### Q3：是否发现其他泄漏副本？

**答：未发现（在可检查范围内）。**

| 范围 | 扫描量 | 命中 |
|---|---|---|
| 项目目录（586 文件） | 586 | **0** |
| C1 构建日志与全部证据 | 全部 | **0** |
| WSL ext4 工作区（3 根） | 全部 | **0** |
| kconfig `.config`（2 个） | 2 | **0**（均为未展开的字面量） |
| Shell 历史 / `/tmp` | 全部 | **0** |

**但**有 **6 项无法从 WSL 内检查**（见 Q3 补充）：

| # | 位置 | 状态 |
|---|---|---|
| T1 | NTFS USN 变更日志 | **TO_VERIFY** |
| T2 | Windows VSS 卷影副本 | **TO_VERIFY** |
| T3 | WSL2 VHDX 未分配空间 | **TO_VERIFY** |
| T4 | SSD 磨损均衡残留 | **TO_VERIFY** |
| T5 | 外部备份 / 云同步 | **TO_VERIFY** |
| T6 | 本会话终端记录（含 2 次自伤事件的一次性值） | **TO_VERIFY** |

> **不声称上述位置已物理擦除。**

---

### Q4：`.credentials/` 是否经过检查？

**答：是，且发现了**真实的权限问题**并已修复。**

| 项 | 整改前 | 整改后 |
|---|---|---|
| 文件数 | 1（`root-password.txt`） | 1 |
| POSIX 模式（9p 报告） | **777** | **777**（9p 不映射，非权威） |
| **NTFS ACL（生效）** | `Authenticated Users`=**Modify**、`Users`=**Read** | **仅** `Administrators`(F) + `SYSTEM`(F) + 所有者(F) |
| 本机非管理员账户可读 | **是**（真实暴露面） | **否** |
| WSL root 可读（构建必需） | 是 | **是（已验证 24 字节）** |

**这是本轮的重要发现**：AEOS-002 文档声称"mode 0600"，
但在 9p 挂载上 POSIX 模式**不被强制执行**，真实权限由 NTFS ACL 决定，
而 ACL 允许 `Authenticated Users` 修改该文件。

**残留限制**：POSIX mode 仍报告 777，属 9p 架构限制 → `TO_VERIFY`。

---

### Q5：构建入口是否全部经过强制脱敏？

**答：是（正式入口唯一化为 `scripts/build.sh`）。**

| 要求 | 实现 |
|---|---|
| 脱敏设为强制前置条件 | `aeos_redact_selftest` 在任何 `make` 之前运行 |
| 所有构建输出统一处理 | 全部经 `aeos_run_redacted`（先落临时文件 → 脱敏 → 校验 → 才释放） |
| 不允许静默回退到直接 make | 代码中**不存在**裸 `make \| tail` 的构建路径 |
| 管道退出状态 | `PIPESTATUS` **分别**检查 make 与 redactor |

**关于 `work/` 下的历史临时脚本**：
C1 事故正是由其中一个（`finish-build.sh`）直接调用 make 造成的。
这些是阶段验证工件，**已保留**（属证据），并新增 `BUILD-WARNING.txt` 明确标注
它们**不是**正式入口、**不强制**脱敏。

---

### Q6：脱敏失效是否能够阻止构建？

**答：能，三层防护 + 15/15 测试验证。**

| 层 | 机制 | 触发时行为 |
|---|---|---|
| **L1 前置** | `aeos_redact_selftest` 失败 | **`exit 90`**，在任何 make 之前中止 |
| **L2 运行中** | redactor 返回非零 / awk 异常 / 空口令 | `aeos_run_redacted` **不输出任何内容**，`RC=91`（即使 make 成功） |
| **L3 后置** | 日志中仍检出密钥 | 清理并强制 **`RC=92`**（构建失败） |

**关键回归结果**：

| 测试 | 结果 |
|---|---|
| 空口令 → fail-closed | ✅ rc=70 |
| awk 不可用 → fail-closed | ✅ rc=127 |
| `aeos_run_redacted` 失败 → 零输出 | ✅ rc=70，泄漏 0 |
| 自检失败 → 构建中止 | ✅ rc=90 |
| 自检通过 → 继续 | ✅ rc=0 |
| 被包装命令退出码保持 | ✅ `exit 42` → 42 |

**本次还修复了原代码一个严重的 fail-open 缺陷**：
`aeos_redact_stream` 在空口令时执行 `cat`，即**完全不过滤地透传全部输出**。

---

### Q7：历史镜像是否保持不变？

**答：是，完全未变。**

| 文件 | SHA256 |
|---|---|
| `output/images/Image` | `dcd83be08dc5b376...` **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a1...` **UNCHANGED** |
| `output/images/rootfs.tar` | `6e5b56ef00741233...` **UNCHANGED** |

`sha256sum -c SHA256SUMS` → **Image: OK / rootfs.ext2: OK**

**其他基线**：
- AEOS-003-C1 的 `BR2_PACKAGE_LIBYAML=y` **保留**
- linux.config / busybox.config / post-build.sh / post-image.sh **UNCHANGED**
- BR2_EXTERNAL 包树 **UNCHANGED**（2 文件）
- Rust workspace **UNCHANGED**（31 文件）
- **44 份历史报告 0 修改**
- AEOS-001 备份 **UNCHANGED**（24 文件）

---

### Q8：是否具备安全进入 AEOS-003-C2 的条件？

**答：核心安全条件已满足，但有 3 项建议先行处理。**

| # | 条件 | 状态 |
|---|---|---|
| **C1** | root 凭据已轮换且旧值失效 | ✅ **满足** |
| **C2** | 构建脱敏强制且 fail-closed | ✅ **满足** |
| **C3** | 依赖 C2 的正式配置授权（Boost + 2 个新 Buildroot 包） | ❌ **仍需授权**（来自 C1 报告，非本轮范围） |
| **C4** | 不可检查存储副本的处置 | ⚠️ **建议先行**（见下） |
| **C5** | 真机/镜像级登录验证 | ⚠️ **TO_VERIFY**（需重新构建镜像） |

**建议在 C2 之前处理（需另立授权，本轮不执行）**：

| # | 建议 | 消除项 |
|---|---|---|
| S1 | 清理 Windows VSS 卷影副本 | T2 |
| S2 | 压缩/优化 WSL VHDX | 部分 T3 |
| S3 | 确认无云同步覆盖 `E:\OS\aether-edgeOS` | T5 |
| S4 | C2 首次构建后，用新镜像在 QEMU 中做一次**真实登录验证** | C5 |

---

## 4. 本轮我自己的两起失误（必须如实上报）

### 事件 A：轮换脚本清空了凭据文件

| 项 | 内容 |
|---|---|
| 原因 | `set -o noclobber` 与 `mktemp` 冲突 → 写临时文件失败 → 脚本未中断 → `mv -f` 用空文件覆盖真实凭据 |
| 影响 | 凭据变为 0 字节。**旧值本就待报废，不构成额外风险**；但过程不可接受 |
| 处置 | 停止 → 记录 → 修正（去 noclobber、mv 前校验 24 字节、每步失败即中断） |

### 事件 B：诊断脚本用 `set -x` 回显随机值

| 项 | 内容 |
|---|---|
| 原因 | 为定位事件 A 使用 `set -x`，bash xtrace 打印了生成值 |
| 影响 | 一次性随机值出现在屏幕；**从未写入凭据文件**，**未成为生效凭据** |
| 处置 | 记录 → **重新生成全新值**作为最终凭据（确保屏幕出现过的值都不是生效值）→ 全程禁用 xtrace |

> **自我评价**：我在刚写完凭据卫生相关内容后一分钟就违反了它。
> 这两起事件反映我在凭据操作上的操作纪律不足，已通过强制流程（每步校验、禁用 xtrace）弥补。

---

## 5. 停机关闭检查

| 停机条件 | 触发 | 说明 |
|---|---|---|
| 无法安全输入新口令 | ❌ | 采用方案 A |
| 新口令认证失败 | ❌ | 密码学验证通过 |
| 旧口令仍能认证 | ❌ | 旧值已销毁 |
| 发现其他账户受影响 | ❌ | WSL root 独立且锁定 |
| 需要修改未授权配置 | ❌ | 仅改脚手架/凭据/ACL |
| 脱敏机制无法可靠阻断 | ❌ | 15/15 测试通过 |
| 凭据进入外部系统/不可检查备份 | ⚠️ **无法排除** | 已标注 6 项 TO_VERIFY |
| **整改中发生自伤事件** | ✅ **触发 2 次** | 均已记录并处置 |

---

## 6. 交付物

| 文件 | 内容 |
|---|---|
| [`security-incident-remediation-report.md`](security-incident-remediation-report.md) | 事件整改总览 |
| [`root-credential-rotation-report.md`](root-credential-rotation-report.md) | 轮换与认证验证 |
| [`credential-exposure-scan-report.md`](credential-exposure-scan-report.md) | 泄漏排查（6 项 TO_VERIFY） |
| [`build-redaction-hardening-report.md`](build-redaction-hardening-report.md) | 脱敏加固设计 |
| [`fail-closed-regression-test-report.md`](fail-closed-regression-test-report.md) | 15/15 回归测试 |
| [`baseline-integrity-report.md`](baseline-integrity-report.md) | 139 项基线校验 |
| [`evidence-manifest.md`](evidence-manifest.md) | 证据清单 |

---

## 7. 一句话总结

**root 凭据已用 CSPRNG 安全轮换（旧值报废、新值 143 bit），586 个文件扫描零命中，
凭据存储的真实 NTFS ACL 已从"任何本机账户可读"收紧为仅管理员/SYSTEM/所有者，
构建入口现在以强制自检 + fail-closed + 三层防护阻断脱敏失效（15/15 测试通过），
全部 139 项受保护基线与 44 份历史报告零改动——但不可检查的存储层（VSS/USN/VHDX/SSD）
仍为 TO_VERIFY，且本轮我发生了 2 起操作自伤事件，故判定 PASS_WITH_RESERVATIONS。**

---

*本任务不授权进入 C2。ROS 2 未集成，无 DDS 构建，无真实硬件验证。*
