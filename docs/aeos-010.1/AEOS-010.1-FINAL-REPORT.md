# AEOS-010.1 — README 视觉完善 · 最终报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-010.1** — README Visual Polish |
| 日期 | 2026-12-09 |
| 引擎 | DeepSeek Harness（未使用 Codex） |
| 基线版本 | `v0.1.0` |
| **最终提交** | **`70ca880ef2bcbe9dddcea6e5f81ad7d97661f470`** |
| Push | `c9c69050..70ca880e  main -> main`，exit 0 |
| **最终判定** | **PASS_WITH_RESERVATIONS** |

---

## 1. 判定说明

### 为什么不是纯 PASS

三张图片全部完成，中英文 README 全部正常展示，所有保护项未变，**33/33 验收通过**。

唯一的保留项**不属于本任务范围**：在为本任务抓取真实启动截图时，**发现已发布的 0.1.0 镜像中存在两处身份信息缺陷**（见 §6）。这些缺陷是既有问题，本任务无权修复（冻结镜像禁止重建），但必须在报告中如实记录。

### 结论

| 领域 | 判定 |
|---|---|
| 主视觉图 | **PASS** |
| 架构图 | **PASS** |
| 真实运行截图 | **PASS**（真实抓取，非伪造）|
| 中文 README | **PASS** |
| 英文 README | **PASS** |
| 图片路径 | **PASS**（全部相对路径，GitHub HTTP 200）|
| Alt 文本 | **PASS** |
| 硬件声明 | **PASS**（中英文均完整保留）|
| R0–R8 | **PASS**（未改动）|
| `KNOWN-LIMITATIONS` | **PASS**（字节一致）|
| v0.1.0 Tag / Release | **PASS**（未变）|
| 正式资产 | **PASS**（115/115 未变）|
| **发现已发布镜像的既有缺陷** | **保留记录** |

---

## 2. 三张图片及来源

### 2.1 `docs/images/aether-edgeos-banner.png`

| 项 | 值 |
|---|---|
| 尺寸 | **1600 × 600** |
| 大小 | 53,609 字节 |
| 生成方式 | Pillow 程序化绘制（非外部素材） |
| SHA256 | `008da9e0026d116548f9ab542ac2b509da6b8ab08c981bb3953928e9e7c12c31` |

**内容**：项目名、`ARM64 Edge Operating System` 定位、Virtual-First 标签、
构建版本（Buildroot 2026.02.3 / Linux 6.18.66 / Apache-2.0）、
两个 Edition 的关键差异，底部醒目显示验证状态。

**合规性**：
- ❌ 无未验证的硬件型号
- ❌ 无性能数据
- ❌ 无第三方商标
- ✅ 硬件验证状态直接印在图面上

### 2.2 `docs/images/aether-edgeos-architecture.png`

| 项 | 值 |
|---|---|
| 尺寸 | **1600 × 1140** |
| 大小 | 139,786 字节 |
| SHA256 | `d5670d7d7170b09f8b30f3d427a2bd618e5a23a5093cda25f7066254029ea3f7` |

**架构图与实际系统的对应关系**（每一项都在 §7 有证据）：

| 图中元素 | 实际依据 |
|---|---|
| `BOOT` 层标注「no bootloader in the image」 | 镜像内无 u-boot/grub/ATF；QEMU `-kernel` 直接加载 |
| `Linux 6.18.66` | `BR2_LINUX_KERNEL_CUSTOM_VERSION_VALUE` + 启动日志 |
| `cgroup v2` | 启动日志 `cgroup: ...`；Robotics 有 `S46cgroupros` |
| `virtio + ext2` | QEMU virt 平台；`rootfs.ext2` |
| `BusyBox 1.37.0` / `glibc 2.42` / `ncurses 6.6` / `e2fsprogs` / `util-linux` | 镜像内 licence tree 逐项确认 |
| `SYSTEM SERVICES` 的 S00–S50 列表 | 从 rootfs 的 `/etc/init.d/` 逐条列出 |
| `S46cgroupros` 仅在 Robotics | Edge 镜像中不存在，Robotics 中存在 |
| `aetherd` / `aether-tui` | 两个镜像的 `/usr/sbin`、`/usr/bin` 中均存在 |
| `ros-runtime` / `ROS 2 nodes` / `uid 1000` | Robotics 独有 |
| IPC 边界：`uid == 0` 特权、`gid 1000` 只读 | `aether-ipc` 源码中的 `is_privileged()` |
| **`NOT INCLUDED`** 区块 | 容器运行时、GUI、LVM/RAID/btrfs、Cyclone DDS、非 virtio 驱动 —— 经检查**均不存在** |

**合规性**：不存在或未验证的组件一律标注 `NOT INCLUDED`，未画成已实现。

### 2.3 `docs/images/aether-edgeos-qemu-boot.png`

| 项 | 值 |
|---|---|
| 尺寸 | **852 × 714** |
| 大小 | 72,364 字节 |
| SHA256 | `e90a6c07e324a3a9cc296af010ee9267b16ac63cd956352d6820a4e67ede9774` |

**验证来源（可追溯）**：

| 项 | 值 |
|---|---|
| 启动对象 | `release/0.1.0/images/edge/Image` |
| Image SHA256 | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| 磁盘 | `release/0.1.0/images/edge/rootfs.ext2`（复制到临时盘，原件未改）|
| QEMU | **4.2.1**，`-M virt -cpu cortex-a53 -accel tcg,thread=multi` |
| 原始串口记录 | `work/aeos-010-1/evidence/qemu-console.raw`（2,155 字节）|
| 抓取脚本 | `work/aeos-010-1/capture-boot.py` |
| 渲染脚本 | `work/aeos-010-1/make-screenshot-v5.py` |

**真实性保证**：

1. **不是 AI 生成**——是 Pillow 把真实串口字节渲染成终端样式
2. **不是 Photoshop 伪造**——终端区域每一行都来自 `qemu-console.raw`
3. **不是实体硬件**——图中明确标注 `QEMU ARM64 TCG — Software Emulation`
4. **密码已剔除**——渲染前删除了 `Password:` 之后的内容

图中可见的真实证据：init 服务启动、`Starting aetherd: OK`、
`aetherd` PID 127、`/opt/ros` 不存在（Edge 正确）、`Linux version 6.18.66`、
`Buildroot 2026.02.3`、内存统计。

---

## 3. 中英文 README 修改摘要

### 3.1 新增的两个章节（两种语言结构一致）

| 位置 | 英文 | 中文 |
|---|---|---|
| 顶部 | banner 图 | banner 图 |
| 「What it is」之后 | `## System architecture` + 架构图 | `## 系统架构` + 架构图 |
| 「Documentation」之前 | `## Verified under QEMU (TCG)` + 截图 | `## QEMU（TCG）运行验证` + 截图 |

### 3.2 一并更正

| 项 | 前 | 后 |
|---|---|---|
| 版本行（英文） | `0.1.0`（Release Candidate 2 frozen; publication pending） | `0.1.0` — published (tag `v0.1.0`) |
| 版本行（中文） | `0.1.0`（候选版 rc2 已冻结，公开发布待授权） | `0.1.0` —— 已发布（tag `v0.1.0`） |

> v0.1.0 已于 AEOS-010 发布，原表述已过时。

### 3.3 图片顺序一致性

```
EN: banner → architecture → qemu-boot
ZH: banner → architecture → qemu-boot
```

**完全一致**。

### 3.4 Alt 文本

| 图片 | 英文 alt |
|---|---|
| banner | `Aether-EdgeOS banner — ARM64 edge operating system` |
| architecture | `Aether-EdgeOS system architecture: boot, kernel, root filesystem, system services and applications, shown side by side for the Edge and Robotics editions` |
| qemu-boot | `QEMU ARM64 TCG boot of the Aether-EdgeOS 0.1.0 Edge image: init services start, aetherd runs, Linux 6.18.66 is reported, and /opt/ros is absent as expected for the Edge edition` |

中文 alt 对应翻译。

---

## 4. 图片路径检查结果

| 检查 | 结果 |
|---|---|
| 相对路径 | ✅ 全部 `docs/images/…` |
| 本地 Windows 绝对路径 | ✅ 无 |
| 临时目录 | ✅ 无 |
| 外部图床 | ✅ 无 |
| 私有链接 | ✅ 无 |
| 引用文件存在 | ✅ 3/3 |
| GitHub 匿名访问 | ✅ **HTTP 200**，字节数与本地一致 |

---

## 5. `KNOWN-LIMITATIONS.md` SHA256 前后对比

| 时点 | SHA256 |
|---|---|
| 基线（Phase 0） | `89db3c966748953a651c2dc7db85e02d879a3b2ac842f13616efe920c398009a` |
| 完成后（Phase 3） | `89db3c966748953a651c2dc7db85e02d879a3b2ac842f13616efe920c398009a` |
| **结论** | **字节完全一致 ✅** |

R0–R8 八节全部存在，状态词保持原样（`Open` 6 处、`TO_VERIFY` 3 处），
**没有任何限制被改成 PASS**。

---

## 6. 发现已发布镜像的两处既有缺陷

抓取真实启动截图时，控制台打印出镜像自带的 `/etc/os-release`
（实为 `/usr/lib/os-release`），暴露两处问题：

### D1 — 版本标识与发布版本不符

```
NAME="Aether-EdgeOS"
VERSION="AEOS-002"
PRETTY_NAME="Aether-EdgeOS AEOS-002"
VERSION_ID="0.2.0"
```

发布版本是 **0.1.0**，但镜像自称 **AEOS-002 / 0.2.0**。

### D2 — HOME_URL 使用保留域名

```
HOME_URL="https://aether.invalid/edgeos"
```

`.invalid` 是 RFC 2606 保留顶级域，**永远无法解析**。

### 影响范围

- **两个 Edition 均受影响**（Edge 与 Robotics 共用同一 `post-build.sh`）
- 来源：`external/board/aether-edgeos/post-build.sh` 第 17、30、32 行，仍是 AEOS-002 时期的取值
- `KNOWN-LIMITATIONS.md` **未记录**此问题

### 为何本任务不修复

任务书 §5.3 明确禁止修改镜像、禁止重新构建、禁止改动 `KNOWN-LIMITATIONS.md`。
因此：

- **未修改**任何 `release/` 下文件
- **未重新构建**镜像
- 记录于 `work/aeos-010-1/evidence/P1-published-image-defects.txt`
- **截图刻意不展示**这段 os-release 输出，避免在首页宣传一个错误版本号；同时也不隐藏缺陷 —— 它记录在本报告中

**建议**：作为独立批次修复 `post-build.sh` 并发布 0.1.1（属于新版本，不是对 0.1.0 的补丁）。

---

## 7. 正式发布资产完整性对比

| 资产 | 基线 | 完成后 | 判定 |
|---|---|---|---|
| `release/0.1.0` 全包 | 115/115 | **115/115** | ✅ 未变 |
| Edge `Image` | `a044b4b9…` | `a044b4b9…` | ✅ |
| Edge `rootfs.ext2` | `02452514…` | `02452514…` | ✅ |
| Edge `rootfs.tar` | `6896e709…` | `6896e709…` | ✅ |
| Robotics `Image` | `c67c4f95…` | `c67c4f95…` | ✅ |
| Robotics `rootfs.ext2` | `21abc267…` | `21abc267…` | ✅ |
| Robotics `rootfs.tar` | `596c169d…` | `596c169d…` | ✅ |
| `LICENSE` | `c71d239d…` | `c71d239d…` | ✅ |
| `NOTICE` | `ee770b33…` | `ee770b33…` | ✅ |
| `SHA256SUMS` | `ce8bd26b…` | `ce8bd26b…` | ✅ |
| `rc1` | 113/113 | **113/113** | ✅ |
| `rc2` | 117/117 | **117/117** | ✅ |
| Tag `v0.1.0` 对象 | `8cc28f69…` | `8cc28f69…` | ✅ 未移动 |
| Tag 指向 | `a4e5ae1f…` | `a4e5ae1f…` | ✅ 未移动 |

---

## 8. Git 交付

| 项 | 值 |
|---|---|
| **Commit** | **`70ca880ef2bcbe9dddcea6e5f81ad7d97661f470`** |
| Message | `docs(aeos): add bilingual README visuals` |
| Push | `c9c69050..70ca880e  main -> main`，exit 0 |
| 本地 / 远程 | **MATCH** |
| 变更范围 | `README.md`、`README.zh-CN.md`、`docs/images/`（3 个 PNG）、`docs/aeos-010.1/` |
| force push | **未使用** |
| 修改历史提交 | **未发生** |
| 删除/重建 Tag | **未发生** |
| 修改正式 Release | **未发生** |
| 覆盖正式发布资产 | **未发生** |
| 修改无关代码/分支 | **未发生**（`aether-core/`、`external/`、`scripts/` 均未触碰）|

---

## 9. 页面链接

| 页面 | 链接 |
|---|---|
| 仓库首页（英文） | https://github.com/evangel2022/aether-edgeOS |
| 中文 README | https://github.com/evangel2022/aether-edgeOS/blob/main/README.zh-CN.md |
| 英文 README | https://github.com/evangel2022/aether-edgeOS/blob/main/README.md |
| v0.1.0 Release | https://github.com/evangel2022/aether-edgeOS/releases/tag/v0.1.0 |

匿名访问验证：两份 README 页面均返回 **HTTP 200**，
中文声明只在中文页出现、英文声明只在英文页出现。

---

## 10. 验收结果

| 验收项 | 标准 | 结果 |
|---|---|---|
| 主视觉图 | 文件存在，内容正确 | ✅ |
| 架构图 | 与实际系统一致 | ✅ 逐项可溯源 |
| 运行截图 | 有真实验证来源 | ✅ 真实启动 + 原始串口记录 |
| 中文 README | 图片正常显示 | ✅ |
| 英文 README | 图片正常显示 | ✅ |
| 图片路径 | 全部相对路径有效 | ✅ GitHub HTTP 200 |
| Alt 文本 | 准确且可读 | ✅ |
| 硬件声明 | 完整保留 | ✅ 中英文逐字比对 |
| R0–R8 | 全部状态未改变 | ✅ |
| `KNOWN-LIMITATIONS` | SHA256 与基线一致 | ✅ |
| v0.1.0 | Tag 与 Release 未变化 | ✅ |
| 正式资产 | SHA256 全部未变化 | ✅ |

**Phase 3 门禁：33/33 PASS**

---

## 11. 保留项

1. **已发布镜像的 D1/D2 缺陷**（版本标识错误、虚构 HOME_URL）——
   非本任务引入，本任务无权修复，已如实记录并建议以 0.1.1 修复。
2. **R0–R8 全部仍为 Open** —— 既有状态，本次未关闭任何一项。
