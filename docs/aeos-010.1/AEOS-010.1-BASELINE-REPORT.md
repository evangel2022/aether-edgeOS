# AEOS-010.1 — 基线审计报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-010.1** — README Visual Polish |
| 日期 | 2026-12-09 |
| 引擎 | DeepSeek Harness（未使用 Codex） |
| 基线版本 | `v0.1.0` |
| 仓库 | https://github.com/evangel2022/aether-edgeOS |

---

## 1. Git 工作区

| 检查 | 结果 |
|---|---|
| HEAD | `c9c69050efbe6616e8ac8c3037a2ae593af6ec1c` |
| 分支 | `main` |
| 未提交路径 | **0**（审计开始时干净）|

## 2. 本地与远程一致性

| | 值 |
|---|---|
| 本地 main | `c9c69050efbe6616e8ac8c3037a2ae593af6ec1c` |
| 远程 main | `c9c69050efbe6616e8ac8c3037a2ae593af6ec1c` |
| 判定 | **同步 ✅** |

## 3. v0.1.0 Tag 基线

| 项 | 值 |
|---|---|
| Tag 对象 | `8cc28f69fd722a27b0c499ef6af5b33a47610221` |
| 指向提交 | `a4e5ae1f691f256ce1d122bf315df0d28490d243` |
| 远程一致 | ✅ |

## 4. `KNOWN-LIMITATIONS.md` 基线 SHA256

| 项 | 值 |
|---|---|
| 路径 | `release/0.1.0/KNOWN-LIMITATIONS.md` |
| **SHA256** | **`89db3c966748953a651c2dc7db85e02d879a3b2ac842f13616efe920c398009a`** |
| 与历史基线一致 | ✅ |
| 仓库根目录是否存在副本 | **否**（唯一副本在 release 包内）|

## 5. 正式发布资产基线

### 5.1 六个镜像

| Edition | 文件 | SHA256 |
|---|---|---|
| Edge | `Image` | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| Edge | `rootfs.ext2` | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| Edge | `rootfs.tar` | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |
| Robotics | `Image` | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| Robotics | `rootfs.ext2` | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| Robotics | `rootfs.tar` | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

### 5.2 源码与文档

| 文件 | SHA256 |
|---|---|
| `source/busybox-1.37.0.tar.bz2` | `3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4` |
| `source/linux-6.18.66.tar.xz` | `ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9` |
| `SHA256SUMS` | `ce8bd26ba2da2085dc7f7fa1a90343355166af1ca2a751c9369d7dbe2b556d07` |
| `LICENSE`（Apache-2.0 正文） | `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4` |
| `NOTICE` | `ee770b33bd19d8ba4e6a372034f8cc3c82fa405fbbe6a06d7eecf042f3be5449` |
| `sbom/…-edge.spdx` | `8d1f1106ac39ce05ff8db1b7413b9dc95a430e8cd09b5f3f7f5a01ba0841dbb4` |
| `sbom/…-robotics.spdx` | `4dad103eff3345e440d12ce44ff7cb39aebfef153a7e8fed5537019500233457` |

### 5.3 包完整性

```
files : 115
ok    : 115
failed: 0
```

### 5.4 冻结历史产物

| 目录 | 文件数 | 校验失败 |
|---|---|---|
| `release/0.1.0-rc1` | 113 | **0** |
| `release/0.1.0-rc2` | 117 | **0** |

## 6. 现有图片目录审计

| 检查 | 结果 |
|---|---|
| `docs/` 下已有 `images` 目录 | **无** |
| `docs/` 下已有 PNG/JPG/SVG | **无** |
| 仓库中被跟踪的图片 | 仅 `linux/buildroot/docs/` 内 Buildroot 上游自带的图片 |
| 结论 | **需要新建 `docs/images/`**，与任务书建议的目录结构一致 |

## 7. 现有 README 结构

### 7.1 `README.md`（英文，200 行，6918 字节）

```
  1  # Aether-EdgeOS
 14  ## ⚠️ Verification status — read this first
 27  ## What it is
 36  ### Edge Edition
 47  ### Robotics Edition
 60  ## Virtual-First positioning
 84  ## Quick start
117  ## Documentation
131  ## Release contents
153  ## Source code and GPL compliance
174  ## Licence
188  ## Project status
```

### 7.2 `README.zh-CN.md`（中文，181 行，6553 字节）

```
  1  # Aether-EdgeOS
 14  ## ⚠️ 验证状态 —— 请先读这一节
 24  ## 这是什么
 31  ### Edge Edition（精简版）
 41  ### Robotics Edition（机器人版）
 53  ## Virtual-First（虚拟优先）产品定位
 73  ## 快速开始
104  ## 文档
118  ## 发布包内容
138  ## 源码与 GPL 合规
157  ## 许可证
169  ## 项目状态
```

### 7.3 发现的问题

| # | 问题 | 处置 |
|---|---|---|
| 1 | 两份 README 的版本行仍写「publication pending / 公开发布待授权」 | **v0.1.0 已发布，该表述过时**，本次一并更正 |
| 2 | 两份 README 结构名称不同但顺序一致 | 保持，插入图片后仍保持一致 |

## 8. 架构文档与运行证据

| 资源 | 状态 |
|---|---|
| `ARCHITECTURE.md` | ✅ 存在，含层模型、版本划分、IPC、AT_SECURE 修复、cgroup |
| 现有截图 | **无** |
| 现有启动日志 | `work/manual-test/boot-smoke.log`（3068 字节）|
| `qemu-system-aarch64` | ✅ **4.2.1** 可用 |
| 结论 | **可以真实启动并抓取截图**，无需伪造 |

## 9. 本次准备修改的文件

| 文件 | 操作 |
|---|---|
| `README.md` | 插入 3 张图 + 2 个新章节 + 更正版本行 |
| `README.zh-CN.md` | 同上（中文）|
| `docs/images/aether-edgeos-banner.png` | **新建** |
| `docs/images/aether-edgeos-architecture.png` | **新建** |
| `docs/images/aether-edgeos-qemu-boot.png` | **新建** |
| `docs/aeos-010.1/*.md` | **新建**（报告）|

**不修改**：`KNOWN-LIMITATIONS.md`、`release/` 下任何文件、`v0.1.0` tag、GitHub Release。
