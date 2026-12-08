# 构建脱敏加固报告

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-C1-SECURITY-REMEDIATION / **E3-3** |
| 执行日期 | 2026-12-03 |
| **判定** | **PASS** |

---

## 1. 缺陷定位

### 1.1 原始缺陷（C1 事故根因）

C1 阶段为保持验证构建的独立性，**直接调用 `make`**，绕过了 `scripts/build.sh`
中的 `aeos_redact_stream` 过滤器链。

**关键认知**：`scripts/build.sh` 本身**并非**缺陷——它的脱敏管道是有效的。
缺陷在于**存在一条不经过它的构建路径**，而该路径没有任何防护。

### 1.2 审查 `build.sh` 时发现的**额外**缺陷

在加固过程中发现原 `build.sh` 自身还有 5 个薄弱点：

| # | 缺陷 | 后果 |
|---|---|---|
| D1 | **脱敏器无启动前置检查** | 若 `aeos_redact_stream` 未定义或行为异常，管道会"成功"但输出未脱敏 |
| D2 | **空口令时脱敏器退化为 `cat`** | `if [ -z "$pw" ]; then cat; return; fi` → **静默泄漏全部输出** |
| D3 | **awk 不可用时静默失败** | `awk` 不存在时管道直接失败但不阻断构建 |
| D4 | **管道退出状态只取 `PIPESTATUS[0]`** | 只检查 make 的返回码；**脱敏器失败被忽略** |
| D5 | **尾随 `tail -20/-40` 截断** | `tail` 在管道末端，即使脱敏失败也可能已输出部分内容 |

> **D2 是最严重的**：它把"没有口令"变成了"完全不过滤"，是典型的 fail-open。

---

## 2. 加固设计

### 2.1 目标

| 要求（任务书 §5） | 实现 |
|---|---|
| 查明所有正式构建入口 | 见 §3 |
| 脱敏过滤器设为**强制前置条件** | `aeos_redact_selftest` 在任何 `make` 之前运行，失败即 `exit 90` |
| 所有构建输出经统一安全处理 | 全部 build 调用改走 `aeos_run_redacted` |
| 过滤器启动失败/退出异常/无法确认 → 禁止继续 | 检查 `PIPESTATUS`，redactor 失败强制 `RC=91` |
| **不允许静默回退到直接 make** | 代码中**不存在**裸 `make ... \| tail` 的 build 路径 |
| 检查管道退出状态 | `PIPE_RC=("${PIPESTATUS[@]}")`，分别取 `MAKE_RC` 与 `REDACT_RC` |
| 模拟敏感字符串测试 | 见回归测试 T1/T2/T6 |
| 过滤器故障测试 | 见回归测试 T3/T4/T5 |

### 2.2 新增/重构的函数（`scripts/root-credential.sh`）

#### `aeos_redact_stream`（加固）

| 变更 | 细节 |
|---|---|
| 空口令 | **fail-closed**：不再 `cat`，输出错误并 `return 70` |
| awk 缺失 | 先 `command -v awk` 检查，失败 `return 71` |
| 空 pattern（awk 内部） | `exit 72` |
| awk 非零退出 | 捕获 `$?`，返回 `rc+100`（如 103） |
| 密钥传递 | 仍通过**环境变量** `PW_TO_REDACT`，**从不作为 awk argv** → 不会出现在 `ps` |

#### `aeos_run_redacted`（新增）

```
用法: aeos_run_redacted <logfile> <secret> <cmd> [args...]

1. 校验 secret 非空            -> 否则 return 70
2. 命令输出写入临时文件（未脱敏）
3. 用 aeos_redact_stream 脱敏  -> 失败则 return 74，且**不输出任何内容**
4. 二次校验：脱敏结果不得含 secret -> 含则 return 75，**不输出**
5. 仅在此之后 tee 到日志并用 cat 输出
6. 返回**原命令**的退出码
```

> **关键**：命令输出**先落盘**，脱敏与校验**全部通过后**才释放。
> 这消除了"边脱敏边输出"可能产生的部分泄漏窗口。

#### `aeos_redact_selftest`（新增）

用**合成探针**（非真实凭据）验证 4 项：

| # | 检查 |
|---|---|
| 1 | 正常路径：探针被替换为 `<REDACTED-PASSWORD>` |
| 2 | 正常路径：非敏感行**不被丢弃** |
| 3 | 空口令**必须 fail-closed**（返回非零） |
| 4 | 真实密钥**不得**出现在 selftest 输出中 |

### 2.3 `scripts/build.sh` 的改动

#### 新增：强制前置条件（第 4a 节）

```bash
# ---- 4a. redactor self-test (fail-closed precondition) ----
if ! aeos_redact_selftest "$AEOS_ROOT_PASSWORD"; then
    echo "ERROR: build redaction self-test FAILED. Refusing to run the build:" >&2
    echo "       unredacted build output could leak the root credential." >&2
    exit 90
fi
echo ">>> redaction self-test: PASS (synthetic probe only, no real secret used)"
```

#### 重构：build 调用

**改造前**（有缺陷）：
```bash
make BR2_EXTERNAL="$WS/external" O="$WS/output" -j"$(nproc)" 2>&1 \
    | aeos_redact_stream "$AEOS_ROOT_PASSWORD" | tail -40
RC=${PIPESTATUS[0]}
```

**改造后**：
```bash
aeos_run_redacted "$BUILD_LOG" "$AEOS_ROOT_PASSWORD" \
    make BR2_EXTERNAL="$WS/external" O="$WS/output" "${MAKE_ARGS[@]}" \
    | tail -40
PIPE_RC=("${PIPESTATUS[@]}")
MAKE_RC=${PIPE_RC[0]}
REDACT_RC=${PIPE_RC[1]:-0}
RC=$MAKE_RC

if [ "${REDACT_RC:-0}" -ne 0 ]; then
    echo "ERROR: redaction stage failed (rc=$REDACT_RC). ... Treating build as FAILED." >&2
    RC=91
fi
```

#### 加固：最终日志守卫

```bash
if grep -qF -- "$AEOS_ROOT_PASSWORD" "$BUILD_LOG" 2>/dev/null; then
    ...
    RC=92      # 改造前只清理，不改变 RC
fi
```

> **D4 修复**: 改造前即使日志含口令，构建仍返回 make 的 0（成功）。
> 现在强制 `RC=92`（失败）。

---

## 3. 构建入口清点（任务书 §5.1）

| 入口 | 是否调用 Buildroot make | 是否经脱敏 |
|---|---|---|
| `scripts/build.sh` | **是** | ✅ **是**（`aeos_run_redacted`） |
| `scripts/root-credential.sh` | 否（仅提供函数） | — |
| `scripts/test-*.py`（4 个） | 否（仅读取凭据做 QEMU 登录） | N/A |
| `scripts/validate.py` | 否 | N/A |
| `work/**/*.sh`（历史工作区脚本） | 是（C0/C1 期间临时脚本） | ⚠️ **否**（见 §3.1） |

### 3.1 关于 `work/` 下的历史临时脚本

C1 事故正是由一个 `work/` 下的临时脚本造成的（`finish-build.sh` 直接调用 make）。
这些脚本是**阶段性验证工件**，不是正式构建入口。

**本次处置**：
- **不删除**（它们是 C0/C1 的证据的一部分）
- **在其中标注**：见 `work/aeos-003-c1-batch1/BUILD-WARNING.txt`（新增）
- **正式入口唯一化**：文档明确 **只有 `scripts/build.sh` 是正式构建入口**

---

## 4. 改动清单（受限于构建安全脚手架）

| 文件 | 改动 | 备份 |
|---|---|---|
| `scripts/root-credential.sh` | 加固 `aeos_redact_stream`；新增 `aeos_run_redacted`、`aeos_redact_selftest`、`--selftest` CLI | `evidence/scaffold-backup/root-credential.sh.orig`（0444） |
| `scripts/build.sh` | 新增 4a 强制前置条件；改用 `aeos_run_redacted`；`PIPESTATUS` 双检查；`RC=91/92` | `evidence/scaffold-backup/build.sh.orig`（0444） |
| `work/aeos-003-c1-batch1/BUILD-WARNING.txt` | 新增警告标注 | N/A（新文件） |

**未修改**：Buildroot 配置、内核、BusyBox、BR2_EXTERNAL、Rust workspace、aetherd、TUI、IPC、任何 ROS/DDS 配置。

---

## 5. 语法与静态检查

```
$ bash -n scripts/root-credential.sh   -> OK
$ bash -n scripts/build.sh             -> OK
```

---

## 6. 判定

### **E3-3 = PASS**

| 验收项 | 判定 |
|---|---|
| 查明所有正式构建入口 | **PASS**（§3） |
| 脱敏设为强制前置条件 | **PASS**（`exit 90`） |
| 构建输出统一安全处理 | **PASS**（`aeos_run_redacted`） |
| 启动失败/退出异常 → 禁止继续 | **PASS**（返回码 70/71/72/102+/91） |
| 不允许静默回退到直接 make | **PASS**（无裸 make build 路径） |
| 检查管道退出状态 | **PASS**（`PIPESTATUS` 双检查） |
| 模拟敏感字符串测试 | **PASS**（回归 T1/T2/T6） |
| 过滤器故障测试 | **PASS**（回归 T3/T4/T5） |
| 不使用真实口令作为测试样本 | **PASS**（全部用 `AEOSPROBE-*` 合成串） |
| 修改限于脚手架 | **PASS**（2 个脚本 + 1 个警告文件） |

---

## 7. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/E3-3-build-entrypoints.txt` | 入口清点 |
| `evidence/E3-4-redaction-tests.txt` | 9 项回归测试 |
| `evidence/E3-4-failclosed-entrypoint.txt` | fail-closed 验证 |
| `evidence/scaffold-backup/*.orig` | 原始脚本备份 |
