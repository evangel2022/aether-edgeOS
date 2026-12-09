# AEOS-007-ERRATA-001 — 最终验收与交付报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-007-ERRATA-001**（Copyright Finalization） |
| 日期 | 2026-12-09 |
| 执行引擎 | DeepSeek Harness（未使用 Codex） |
| 版权持有人 | **Lei Meng**（个人，由项目所有者确认） |
| 统一声明 | `Copyright © 2026 Lei Meng. All rights reserved.` |
| **最终 commit** | **`4e29741fedaf3fe12a10c00007f6c68a16a8da2f`** |
| Push | `84c61dba..4e29741f  main -> main`，exit 0 |
| **判定** | **PASS** |

---

## 1. 三种状态的明确区分

### 1.1 私有发布准备 — **完成** ✅

Private 仓库包含构建、验证和描述本版本所需的全部内容。全部门禁通过。

### 1.2 公开发布准备 — **完成** ✅

将要公开的每一件产物都已定稿并通过验证：

- 版权归属已确认并全量替换
- 全部公开文档完成且符合免责声明要求
- 发布包一致，校验和完整通过
- 无占位符、无虚构值、无未验证许可证被写成 PASS

### 1.3 公开发布 — **尚未获授权** ⛔

公开发布意味着以下之一：将仓库改为 Public、创建 GitHub Release、或向任何平台上传发布包。**这三件事都没有做，也没有获得授权。**

「材料已就绪」不等于「项目已发布」。从 1.2 到 1.3 只能由所有者决定。

---

## 2. 占位符扫描与替换

### 2.1 修正上一份报告的计数

AEOS-007 声称「7 个文件带占位符」。**那是错的。**

| 指标 | 之前报告 | 实际 |
|---|---|---|
| 文件数 | 7 | **12** |
| 出现次数 | 未说明 | **22** |

### 2.2 精确清单（12 文件 / 22 处）

| # | 文件 | 处数 |
|---|---|---|
| 1 | `NOTICE` | 2 |
| 2 | `README.md` | 2 |
| 3 | `aether-core/Cargo.toml` | 1 |
| 4 | `docs/aeos-006/AEOS-006-FINAL-DECISION.md` | 1 |
| 5 | `docs/aeos-007/AEOS-007-FINAL-REPORT.md` | 2 |
| 6 | `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` | 3 |
| 7 | `docs/aeos-007/RELEASE-READINESS.md` | 3 |
| 8 | `release/0.1.0/NOTICE` | 2 |
| 9 | `release/0.1.0/README.md` | 1 |
| 10 | `release/0.1.0/RELEASE-NOTES.md` | 1 |
| 11 | `release/0.1.0/sbom/…-edge.spdx` | 2 |
| 12 | `release/0.1.0/sbom/…-robotics.spdx` | 2 |

### 2.3 任务书列出但实际不需要英文替换的文件

`README.zh-CN.md` **不含英文占位符**——它用的是中文形式
（意为「版权持有人姓名 — 等待用户确认」），英文模式扫描不会匹配。

该中文占位符**也已替换**。因此扫描跑了两遍：一遍匹配英文模式，一遍匹配中文模式。

### 2.4 替换后状态

| 模式 | 剩余文件 |
|---|---|
| 英文占位符 | **0** |
| 中文占位符 | **0** |
| 过时的「待确认」措辞（中英） | **0** |

---

## 3. 统一声明的覆盖位置（8 处交付物）

| 文件 | 出现次数 |
|---|---|
| `NOTICE` | 2（文档头 + Aether Core 组件段） |
| `README.md` | 1 |
| `README.zh-CN.md` | 1 |
| `release/0.1.0/NOTICE` | 2 |
| `release/0.1.0/README.md` | 1 |
| `release/0.1.0/RELEASE-NOTES.md` | 1 |
| `release/0.1.0/sbom/…-edge.spdx` | 1 |
| `release/0.1.0/sbom/…-robotics.spdx` | 1 |

---

## 4. 修改约束逐条核验

| # | 约束 | 结果 |
|---|---|---|
| 1 | 占位符替换为 Lei Meng | ✅ 22/22 处，12 个文件 |
| 2 | 不修改 Apache-2.0 标准许可证正文 | ✅ `LICENSE` SHA256 仍是 `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4` |
| 3 | 不覆盖第三方版权声明 | ✅ 13 个组件的声明逐字保留 |
| 4 | 不把第三方版权归给 Lei Meng | ✅ 仅 Aether Core 带项目声明 |
| 5 | Cargo.toml 保持 Apache-2.0 metadata | ✅ `license = "Apache-2.0"` |
| 6 | NOTICE 与实际分发组件一致 | ✅ 14/14 组件点名 |
| 7 | 两份 0.1.0 SBOM 版权信息一致 | ✅ `Person: Lei Meng` |

### 4.1 第三方归属审计

| 组件 | NOTICE 中的版权持有人 |
|---|---|
| **Aether Core** | **Copyright © 2026 Lei Meng. All rights reserved.** ← 项目自身作品 |
| BusyBox 1.37.0 | Copyright Erik Andersen and others |
| Linux kernel 6.18.66 | Copyright Linus Torvalds and contributors |
| glibc 2.42 | Copyright Free Software Foundation, Inc. and contributors |
| libstdc++ / libgcc 14.3.0 | Copyright Free Software Foundation, Inc. |
| ncurses 6.6 | Copyright Free Software Foundation, Inc. and contributors |
| e2fsprogs 1.47.3 | Copyright Theodore Ts'o and contributors |
| util-linux 2.41.4 | Copyright util-linux contributors |
| ROS 2（51 包） | Copyright Open Robotics and the ROS 2 contributors |
| Fast DDS 3.6.3 | Copyright eProsima |
| Fast CDR 2.3.8 | Copyright eProsima |
| foonathan_memory 1.4.1 | Copyright 2015-2023 Jonathan Muller and foonathan/memory contributors |
| console_bridge 1.0.1 | Copyright the Open Source Robotics Foundation |
| tinyxml2 11.0.0 | Copyright Lee Thomason |
| libyaml 0.2.5 | Copyright Kirill Simonov |

**15 个条目中，14 个保留第三方持有人；只有 Aether Core 带 Lei Meng。**

---

## 5. 冻结边界核验

| 产物 | 变更前 | 变更后 |
|---|---|---|
| `release/0.1.0-rc1` 自身 `SHA256SUMS` | 113 OK | **113 OK** |
| `release/0.1.0-rc2` 自身 `SHA256SUMS` | 117 OK | **117 OK** |
| 232 个冻结文件哈希多重集 | 快照 | **完全一致** |

**rc2 的两份 SBOM 仍然带旧的集体字符串** `Copyright 2026 The Aether-EdgeOS Project`。
这是**冻结的历史状态，刻意未改**——rc2 是必须持续可校验的冻结产物，且不对外发布。
`0.1.0` 才是将被发布的产物，它带 Lei Meng。

> **过程记录**：中途有一次报告「FROZEN FILES CHANGED」，那是**我比较脚本的缺陷**——
> 两次快照用了不同的路径前缀（`release/…` vs `/mnt/e/…/release/…`），导致每行都不同。
> 只比较哈希列，232 个文件完全一致，且两个版本都能通过各自的 `SHA256SUMS`。

---

## 6. 重新验收结果

### 6.1 占位符归零

```
英文占位符: 0 文件
中文占位符: 0 文件
过时措辞  : 0 文件
```

### 6.2 版权声明一致性

8 个交付位置全部包含统一声明（见 §3）。

### 6.3 `release/0.1.0/SHA256SUMS` 重算

| 项 | 值 |
|---|---|
| 条目数 | **115** |
| 磁盘文件数 | **115** |
| 校验通过 | **115** |
| 失败 | **0** |
| **SHA256SUMS 自身哈希** | **`0739b7bd98b90fd87f80220797d88116d0969679d3d33a62a8e6069ed3e42fff`** |

### 6.4 门禁重跑

| 门禁 | 结果 |
|---|---|
| 公开发布门禁（扩展至 96 项，C12 改为断言持有人已确认） | **96/96 PASS** |
| Pre-commit 检查 | **48/48 PASS** |
| Git 历史凭据扫描（5 提交 / 19,969 对象） | **0 泄露** |

### 6.5 GPL 源码与 14 个补丁未变

| 项 | 值 |
|---|---|
| BusyBox 归档 | `3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4` |
| Linux 归档 | `ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9` |
| BusyBox 补丁 | **14 个** |
| 771 文件重建比对证据 | 保留（`compared: 771` / `differing: 0`） |

### 6.6 R0–R8 与 TCG 免责声明完整保留

R0、R1、R2、R3、R5、R6、R7、R8 八节逐字保留；「QEMU ARM64 TCG 软件模拟、
未完成实体 ARM64 硬件验收」声明在所有硬件相关文档中保持。

### 6.7 rc2 冻结产物完全未变

rc1 113/113、rc2 117/117，哈希快照一致。

---

## 7. 本轮发现并修正的问题

| # | 问题 | 性质 | 处理 |
|---|---|---|---|
| 1 | 上轮报告的占位符计数（7）错误 | 我的报告缺陷 | 实测 12 文件 / 22 处并更正 |
| 2 | `README.zh-CN.md` 的中文占位符被英文扫描漏掉 | 扫描覆盖不足 | 增加中文模式扫描并替换 |
| 3 | `release/0.1.0/README.md` 只有表格单元格，无完整声明 | 真实不一致 | 增加 Licence 章节 |
| 4 | 报告正文引用占位符字面量，导致扫描命中自身 | 方法缺陷 | 改为描述性表述，扫描结果才有意义 |
| 5 | `docs/aeos-007/RELEASE-READINESS.md` 残留一处占位符 | 替换遗漏 | 重写该段落 |
| 6 | 凭据扫描报 113 处「泄露」 | **脚本 bug**：`$SECRET` 为空导致 `grep -F ""` 匹配一切 | 增加空值校验后重跑，0 泄露 |
| 7 | 「FROZEN FILES CHANGED」误报 | 脚本路径格式缺陷 | 改用哈希多重集比对，确认未变 |
| 8 | 免责声明检查失败 | 脚本未处理 Markdown 换行与 `>` 引用符 | 规范化后匹配 |

---

## 8. Git 交付

| 项 | 值 |
|---|---|
| **最终 commit** | **`4e29741fedaf3fe12a10c00007f6c68a16a8da2f`** |
| 本轮提交 | `84c61dba`（主替换）、`4e29741f`（声明补全 + 校验和） |
| Push | `84c61dba..4e29741f  main -> main`，exit 0 |
| 本地 / 远程 | **MATCH** |
| 提交总数 | 7 |
| 工作树（WSL git，权威） | **clean（0）** |
| 仓库可见性 | **Private 未改**（未认证 API 返回 404） |
| force push / 重写历史 / 删标签 | **均未执行** |
| GitHub Release | **未创建** |
| 公开上传 | **无** |

> **关于 `git status` 显示 212 个路径**：那是 **Windows Git 的视角误差**。
> Buildroot 树含 212 个符号链接（索引中为 `mode 120000`），Windows 将其显示为普通文件，
> 因而误判为「已修改」。**WSL Git 报告 0 个未提交变更**，这才是权威结果。

---

## 9. 最终判定

| 领域 | 判定 |
|---|---|
| 交付物完整性 | **PASS** |
| 许可证合规 | **PASS** |
| 安全扫描 | **PASS** |
| 版本冻结 | **PASS** |
| 版权归属 | **PASS** — Lei Meng 已确认并应用 |
| Git 交付 | **PASS** |
| 公开发布授权 | **待所有者决定** |

### 私有发布准备：**完成**
### 公开发布准备：**完成**
### 公开发布：**尚未获授权**

---

## 10. 待所有者执行

公开发布只需一步授权。授权后需要执行：

1. 将仓库可见性改为 Public
2. 创建 GitHub Release 并附上 `release/0.1.0/` 的镜像与源码归档
3. 向任何其他平台分发

以上三项**本批次均未执行，也未获授权**。

---

*本批次未进行仓库可见性变更、未创建 GitHub Release、未公开上传、未 force push、未重写历史。*
*所有运行时结果均来自 QEMU ARM64 TCG 软件模拟。*
