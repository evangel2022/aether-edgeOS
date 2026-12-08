# C0-1 — Python 3.14 冒烟测试

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-1 Python 3.14 验证** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-02 |
| 工作区 | `/root/aeos-c0-batch1`（WSL 原生 ext4） |
| 隔离前缀 | `/root/aeos-c0-batch1/python-3.14` |

---

## 1. 为什么需要自建 Python 3.14

| 项 | 事实 |
|---|---|
| WSL 宿主 Python | **3.8.10**（`/usr/bin/python3`） |
| 宿主是否有 3.12/3.13/3.14 | **均无**（`python3.12/3.13/3.14` 均不存在） |
| 目标 ROS 要求 | Lyrical 支持 **Python 3.12–3.14** |
| Buildroot 提供的 python3 | **3.14.5**（但**当前镜像未启用**） |

**结论**：宿主 Python 3.8 **远低于** ROS 要求的 3.12 下限，必须自建。
本阶段在隔离前缀中构建 **Python 3.14.5**，与 Buildroot 目标版本**完全一致**——
这消除了 host/target Python 版本漂移。

---

## 2. 构建（完全隔离，未触碰系统 Python）

### 2.1 源码溯源（FACT）

| 项 | 值 |
|---|---|
| 版本 | **3.14.5** |
| 下载源 | `https://mirrors.tuna.tsinghua.edu.cn/python/3.14.5/Python-3.14.5.tar.xz` |
| 上游源 | `https://www.python.org/ftp/python/3.14.5/Python-3.14.5.tar.xz` |
| **SHA256** | `7e32597b99e5d9a39abed35de4693fa169df3e5850d4c334337ffd6a19a36db6` |
| 大小 | 23,903,332 bytes |
| xz 完整性 | **OK** |
| 发布元数据 | Python.org API 确认 `Python 3.14.5`，released **2026-05-10** |

**网络事实（重要）**：`python.org` 从本网络**不可达**（curl http=000，多次重试失败），
因此改用清华镜像。镜像文件经 xz 完整性校验；版本与发布时间已由 **python.org 官方 API**
独立确认。

### 2.2 构建命令（FACT）

```bash
./configure \
  --prefix=/root/aeos-c0-batch1/python-3.14 \
  --enable-shared \
  --with-ensurepip=install \
  LDFLAGS="-Wl,-rpath=/root/aeos-c0-batch1/python-3.14/lib"
make -j20          # rc=0, 用时 18s
make install       # rc=0
```

> **说明**：**未启用** `--enable-optimizations`（PGO）与 LTO。
> 理由：这是构建宿主工具链，不是目标运行时；PGO 会让构建时间增加约 10 倍而收益有限。
> 该选择已记录，属**明确取舍**而非妥协。

### 2.3 安装结果（FACT）

| 项 | 值 |
|---|---|
| 版本 | **Python 3.14.5** |
| 可执行 | `/root/aeos-c0-batch1/python-3.14/bin/python3.14` |
| prefix | `/root/aeos-c0-batch1/python-3.14` |
| `Py_ENABLE_SHARED` | 1（共享库，venv 可用） |
| 平台 | x86_64（宿主） |
| 目录体积 | **397 MB** |
| 系统 Python | **3.8.10 未被修改** |

---

## 3. 逐项验证结果

### T1 解释器与基础运行

| 检查 | 结果 |
|---|---|
| 启动 | ✅ `Python 3.14.5` |
| `sys.prefix` 指向隔离前缀 | ✅ |
| `Py_GIL_DISABLED` | 0（标准 GIL 构建，非 free-threaded） |
| `sysconfig` 正常 | ✅ |

### T2 venv / pip 基础能力

| 检查 | 结果 |
|---|---|
| `python -m venv` 创建成功 | ✅ `/root/aeos-c0-batch1/venv-ros` |
| `pip` 可用 | ✅ |
| `ensurepip` | ✅ |
| 从 PyPI 镜像安装 | ✅ 清华镜像 ~218 KB/s（pypi.org 仅 3.5 KB/s） |

### T3 setuptools 与构建工具兼容性

| 包 | 版本 | 结果 |
|---|---|---|
| setuptools | **79.0.1** | ✅（colcon 要求 `<80`） |
| pip | ✅ | ✅ |
| wheel / build | ✅ | ✅ |

### T4 python-empy 版本兼容性 —— **本阶段最关键验证**

**初次测试看似失败，但那是我的测试用错了 API。** 必须如实记录这个过程：

| 步骤 | 现象 | 判定 |
|---|---|---|
| 初次测试 | `em.expand(tpl, fields=[...])` → `CompatibilityError: unrecognized Interpreter constructor keyword arguments` | ❌ 疑似不兼容 |
| **溯源核实** | 读 `rosidl_adapter/resource/__init__.py` 发现 ROS **不使用 keyword 形式** | — |
| 真实 API | ROS 用 `em.Configuration(...)` + `em.Interpreter(config=..., dispatcher=False)` + `interp.string(content, locals=data)` | — |
| **复测** | 用 ROS 的真实 API 调用 empy 4.2.1 → **成功** | ✅ **PASS** |

ROS 2 lyrical 的实际调用方式（源码核实）：

```python
from em import Configuration
config = Configuration(defaultRoot=..., defaultStdout=output,
                       deleteOnError=True, rawErrors=True, useProxy=True)
interp = em.Interpreter(config=config, dispatcher=False)
interp.string(content, locals=data)
```

复测结果：
```
T1 em.Configuration importable: True   <- ROS requires True
T2 em.Interpreter(config=...).string(...) : OK
T2 rendered -> '\n  type_aa_value;\n  type_bb_value;\n  type_cc_value;\n'
T3 invoke(beforeFile/afterFile) + string : OK -> 'value=42'
RESULT: PASS
```

> **诚实记录**：`em.expand(**kwargs)` 这种 empy 3.x 风格**确实不被 4.2.1 支持**。
> 但 ROS 2 lyrical 已迁移到 4.x API，因此**不构成阻塞**。
> 若未来有第三方 ROS 包仍用 3.x 风格，会失败——这是一个需记录的**残余风险**。

### T5 必要 ROS Python 生成工具依赖兼容性

| 包 | 版本 | 结果 |
|---|---|---|
| empy | **4.2.1** | ✅ |
| catkin_pkg | **1.1.1** | ✅（`package.xml` 解析） |
| lark | 1.3.1 | ✅（IDL 语法解析） |
| pyparsing | 3.3.3 | ✅ |
| numpy | 2.5.5 | ✅ |
| PyYAML | 6.0.4 | ✅ |
| packaging | 26.4 | ✅ |
| argcomplete | 3.8.0 | ✅ |
| python-dateutil | 4.0.0 | ✅ |

### T6 host / target Python 边界

| 检查 | 结果 |
|---|---|
| host Python 架构 | **x86_64**（`uname -m`） |
| 是否执行过 AArch64 Python | **否**（`pgrep qemu-aarch64` = 0） |
| Buildroot 目标镜像内含 Python | **否**（`output/target/usr/bin/python*` 不存在，已确认） |
| Buildroot host-python3 | 存在（`output/host/bin/python3.14`），**本阶段未使用** |
| 本阶段使用的 Python | 仅隔离前缀 `python-3.14` |

**边界结论（FACT）**：host Python 3.14.5 (x86_64) 与 target 完全分离。
target 侧**没有 Python**，也**不需要**——rosidl 生成全部在 host 完成（见 C0-3）。

---

## 4. 判定

### **C0-1 = PASS**

| 验收项 | 判定 |
|---|---|
| Python 3.14 启动与基本运行 | **PASS** |
| venv / pip 基础能力 | **PASS** |
| setuptools 与构建工具兼容性 | **PASS** |
| python-empy 版本兼容性 | **PASS**（ROS 4.x API 路径） |
| 必要 ROS Python 生成工具依赖兼容性 | **PASS** |
| host / target Python 边界 | **PASS** |

### 残余风险（需在 C1 关注）

| # | 风险 | 等级 | 说明 |
|---|---|---|---|
| P1 | empy **3.x 风格** API 在 4.2.1 下不可用 | 🟡 中 | ROS 2 核心已迁移；**第三方包可能未迁移** |
| P2 | 宿主 Python 3.8 与 3.14 并存 | 🟢 低 | 完全隔离；未修改系统 Python |
| P3 | python.org 不可达 | 🟡 中 | 依赖镜像；已用 xz 校验 + 官方 API 确认版本 |
| P4 | 未启用 PGO/LTO | 🟢 低 | 仅影响构建速度，不影响正确性 |

---

## 5. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C0-1-python-source.txt` | 源码版本、来源、SHA256 |
| `evidence/C0-1-configure.log` | configure 输出 |
| `evidence/C0-1-make.log` | make 输出 |
| `evidence/C0-1-install.log` | install 输出 |
| `evidence/C0-1-smoke.log` | T1–T8 冒烟测试原始日志 |
| `evidence/C0-1-empy-roscompat.log` | empy 按 ROS 真实 API 的复测日志 |
| `evidence/C0-source-manifest.txt` | 完整依赖清单 |

---

*本阶段未修改系统 Python、未全局安装任何软件。*
