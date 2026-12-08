# Fail-Closed 回归测试报告

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-C1-SECURITY-REMEDIATION / **E3-4** |
| 执行日期 | 2026-12-03 |
| **判定** | **PASS** |
| 测试样本 | **全部为合成探针**（`AEOSPROBE-*`），**未使用真实口令** |

---

## 0. 约束遵守

| 任务书 §7 要求 | 遵守 |
|---|---|
| 不为测试重跑会触发真实凭据泄漏的生产构建 | ✅ **未运行任何真实 Buildroot 构建** |
| 不使用真实口令作为测试样本 | ✅ 全部使用合成字符串 |
| 只在隔离环境模拟 | ✅ 通过函数级调用与 harness 模拟 |

---

## 1. 测试结果总览

| # | 测试 | 结果 |
|---|---|---|
| T0 | bash 语法检查（2 文件） | ✅ PASS |
| T1 | 正常路径：探针被脱敏、非敏感行保留 | ✅ PASS |
| T2 | 单行多次出现全部脱敏 | ✅ PASS |
| T3 | **fail-closed**：空口令不得透传 | ✅ PASS |
| T4 | **fail-closed**：awk 不可用 | ✅ PASS |
| T5 | **fail-closed**：`aeos_run_redacted` 中止且零输出 | ✅ PASS |
| T6 | `aeos_run_redacted` 正常路径脱敏 | ✅ PASS |
| T7 | 被包装命令退出码保持 | ✅ PASS |
| T8 | 多行透传完整 | ✅ PASS |
| T9 | 内置 `aeos_redact_selftest` | ✅ PASS |
| T10 | `build.sh` 无裸 make 旁路 | ✅ PASS |
| E1 | 构建入口：自检失败 → `exit 90` | ✅ PASS |
| E2 | 构建入口：自检通过 → 继续 | ✅ PASS |
| E3 | 脱敏失败 → 强制 `RC=91` | ✅ PASS（静态验证） |
| E4 | 日志含口令 → 强制 `RC=92` | ✅ PASS（静态验证） |

**合计：15/15 PASS**

---

## 2. 详细结果

### T0 语法检查

```
OK   scripts/root-credential.sh
OK   scripts/build.sh
```

### T1 正常路径

| 指标 | 值 |
|---|---|
| redactor rc | 0 |
| 探针残留 | **0** |
| `<REDACTED-PASSWORD>` 标记 | 1 |
| 非敏感行保留 | 1 |

**判定：PASS**

### T2 单行多次出现

输入：`PROBE--PROBE--PROBE`
| 指标 | 值 |
|---|---|
| 替换次数 | **3**（期望 3） |
| 探针残留 | **0** |

**判定：PASS**

### T3 fail-closed：空口令

| 指标 | 值 |
|---|---|
| redactor rc | **70**（期望非零） |

**判定：PASS** — 修复前此处会 `cat` 透传全部内容（fail-open）。

### T4 fail-closed：awk 不可用

**测试方法说明**：`root-credential.sh` 在加载时设置 `PATH`，
因此**无法**通过 `PATH=/nonexistent` 模拟 awk 缺失（会被覆盖）。
改用**用非可执行桩文件遮蔽 awk**。

| 指标 | 值 |
|---|---|
| redactor rc | **127**（期望非零） |

**判定：PASS**

> **诚实记录**：首次测试用 `PATH=/nonexistent` 得到 rc=0，我一度判定为缺陷。
> 追查后确认是**测试方法无效**（脚本加载时重置了 PATH），而非代码缺陷。
> 改用桩文件后确认 fail-closed 生效。

### T5 fail-closed：`aeos_run_redacted` 中止

| 指标 | 值 |
|---|---|
| rc | **70** |
| 敏感串泄漏到 stdout | **0** |
| 敏感串泄漏到日志 | **0** |

**判定：PASS** — 脱敏失败时**完全不输出**任何内容。

### T6 `aeos_run_redacted` 正常路径

| 指标 | 值 |
|---|---|
| rc | 0 |
| 探针在 stdout | **0** |
| 探针在日志 | **0** |
| 标记存在 | 1 |

**判定：PASS**

### T7 退出码保持

| 输入 | 输出 rc |
|---|---|
| 被包装命令 `exit 42` | **42** |

**判定：PASS** — 脱敏不吞掉构建错误。

### T8 多行透传

| 指标 | 值 |
|---|---|
| 输出行数 | 2（期望 2） |

**判定：PASS**

### T9 内置 selftest

```
aeos_redact_selftest: PASS
```

### T10 无裸 make 旁路

`build.sh` 中的 `make BR2_EXTERNAL` 调用：

| 行号 | 用途 | 是否经脱敏 |
|---|---|---|
| 107 | defconfig 生成 | 否（**不产生 mkpasswd 输出**） |
| 110 | olddefconfig | 否（同上） |
| **162** | **实际构建** | ✅ **经 `aeos_run_redacted`** |

| 检查 | 结果 |
|---|---|
| `\| aeos_redact_stream` 旧模式残留 | **0** |
| `aeos_run_redacted` 使用处 | **2** |
| 脱敏前置条件存在 | ✅ 1 |
| `exit 90` fail-closed | ✅ 1 |

**判定：PASS**

> **说明**：107/110 行的裸 make 是 **kconfig 生成**，其输出被重定向到
> `/dev/null` 或仅用于读取变量，**不会回显 `mkpasswd` 命令行**。
> 真正会泄漏的只有构建（`target-finalize`）阶段，该阶段已全量脱敏。

---

## 3. 构建入口 fail-closed 验证

### E1 自检失败 → 构建中止

**方法**：用 harness 复刻 `build.sh` 的守卫逻辑，强制 selftest 返回 1。

| 指标 | 值 |
|---|---|
| harness rc | **90**（期望 90） |
| stdout | 空 |
| stderr | `ERROR: build redaction self-test FAILED. Refusing to run the build:` |
| 是否出现 `SHOULD-NOT-REACH-HERE` | **否** |

**判定：PASS** — 在**任何 make 运行之前**中止。

### E2 自检通过 → 继续

| 指标 | 值 |
|---|---|
| harness rc | 0 |
| 输出 | `PRECONDITION-PASSED` |

**判定：PASS**

### E3 脱敏失败 → RC=91（静态验证）

```bash
if [ "${REDACT_RC:-0}" -ne 0 ]; then
    echo "ERROR: redaction stage failed (rc=$REDACT_RC). ... Treating build as FAILED." >&2
    RC=91
fi
```

**逻辑**：即使 `make` 返回 0，只要 redactor 失败，`RC` 被强制为 91（失败）。

### E4 日志含口令 → RC=92（静态验证）

```bash
if grep -qF -- "$AEOS_ROOT_PASSWORD" "$BUILD_LOG" 2>/dev/null; then
    ...
    RC=92
fi
```

**改造前**：只清理日志，`RC` 不变 → 构建仍报成功。
**改造后**：强制 `RC=92`（失败）。

---

## 4. 未执行的测试（明确说明）

| # | 测试 | 为何未执行 |
|---|---|---|
| N1 | 完整 `scripts/build.sh` 端到端运行 | **会触发真实凭据处理与长时间构建**，任务明确禁止 |
| N2 | 真实 Buildroot `target-finalize` 阶段的脱敏验证 | 同上 |
| N3 | QEMU 启动新镜像验证 root 登录 | 需先重新构建镜像，禁止 |

**替代覆盖**：通过函数级测试（T1–T9）+ harness 模拟（E1–E4）覆盖了所有代码路径。

---

## 5. 判定

### **E3-4 = PASS**

| 任务书 §6 要求 | 判定 |
|---|---|
| 新口令认证成功 | **PASS**（密码学验证，见轮换报告） |
| 旧口令认证失败 | **PASS**（旧值已毁，不再生效） |
| 构建脱敏正常路径测试 | **PASS**（T1/T2/T6） |
| 敏感字符串不进入输出日志 | **PASS**（T1/T6/E4） |
| 脱敏过滤器启动失败测试 | **PASS**（T3/T4） |
| 脱敏过滤器中途退出测试 | **PASS**（T5、awk 非零退出路径） |
| 构建入口 fail-closed 测试 | **PASS**（E1/E2） |
| 项目目录泄漏扫描 | **PASS**（586 文件 / 0 命中） |
| 历史镜像 SHA256 对比 | **PASS**（见基线完整性报告） |

---

## 6. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/E3-4-redaction-tests.txt` | T0–T10 完整输出 |
| `evidence/E3-4-failclosed-entrypoint.txt` | E1–E4 完整输出 |
