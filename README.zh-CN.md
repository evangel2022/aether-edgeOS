![Aether-EdgeOS 主视觉 —— ARM64 边缘操作系统](docs/images/aether-edgeos-banner.png)

# Aether-EdgeOS

> 面向边缘计算与机器人场景的 AArch64 操作系统
> 小体积、响应快、模块化

**版本：** `0.1.0` —— 已发布（tag `v0.1.0`）
**许可证：** Apache-2.0
**版权：** Lei Meng

[English](README.md)

---

## ⚠️ 验证状态 —— 请先读这一节

> **本版本仅完成 QEMU ARM64 TCG 软件模拟验证，尚未完成实体 ARM64 硬件验收，
> 不代表真实 SoC 的网络、存储、中断及硬件兼容性已经验证。**

本文档中引用的所有测试结果均来自 QEMU `virt` 虚拟机的 TCG（纯软件 CPU 模拟）。
QEMU 下的性能数据不代表真实硬件。详见 [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md)。

---

## 这是什么

Aether-EdgeOS 是用 Buildroot 构建的最小化 AArch64 Linux 系统。它自带系统守护进程
（**Aether Core**）与终端界面，在资源受限的目标上可在数秒内启动。

它有两个版本，**唯一区别是否包含 ROS 2 运行时**。

### Edge Edition（精简版）

最小可用系统。直接启动到 Aether Core，完全不含机器人技术栈。

包含：`aetherd`（Aether Core 守护进程）、`aether-tui`、BusyBox 1.37.0、
glibc 2.42、ncurses、e2fsprogs、util-linux、Linux 6.18.66。

**不包含** ROS 2、DDS 库，或任何机器人栈组件。
这一点在发布门禁中被实际验证，而不只是声明。

### Robotics Edition（机器人版）

在 Edge 版基础上增加完整的 ROS 2 运行时。

额外包含：ROS 2 **Lyrical Luth**（51 个包）、**Fast DDS 3.6.3**、
**Fast CDR 2.3.8**、`rmw_fastrtps_cpp`，以及一个带强制资源限制的非特权 ROS 运行时。

ROS 节点以非特权账户（`ros`，uid 1000）运行，并被限制在 cgroup v2 子树内，
受 CPU、内存和进程数上限约束。

---

### 📬 联系作者

**作者：** Lei Meng

**邮箱：** [evangel2022@163.com](mailto:evangel2022@163.com)

欢迎就项目合作、技术交流、问题反馈及其他相关事宜联系我。

---

## 系统架构

两个版本共享同一套基础：镜像内**没有引导加载器**（由 QEMU 直接加载内核）、Linux 6.18.66、相同的根文件系统库，以及相同的 Aether Core。Robotics 版在此基础上增加 ROS 2 技术栈与受资源限制的 cgroup。

![Aether-EdgeOS 系统架构图：引导、内核、根文件系统、系统服务与应用，Edge 与 Robotics 两个版本并排展示](docs/images/aether-edgeos-architecture.png)

图中未包含的组件已明确标注。`NOT INCLUDED` 表示**当前镜像中不存在**，而非「计划中」。

---

## Virtual-First（虚拟优先）产品定位

Aether-EdgeOS 采用**虚拟优先**开发方式：QEMU `virt` 机器是参考平台，
每个版本先在那里完成验证，之后才会提出任何硬件层面的主张。

为什么这样定位：

1. **可复现。** QEMU 目标对所有人完全一致。两位开发者构建同一个提交，会得到
   相同的启动行为，因此失败可以精确复现。
2. **可分离。** 缺陷与板卡特性被隔离开。如果在 `virt` 上失败，那是操作系统的
   问题，不是驱动的问题。
3. **适合 CI。** 整个测试矩阵可以在容器中无头运行。
4. **边界诚实。** 正因为参考平台是虚拟的，项目会明确说明虚拟验证能证明什么、
   不能证明什么，而不是暗示自己获得了尚未取得的硬件支持。

**虚拟优先并不主张：** 软件能在任何特定板卡上运行。
要支持真实的 SoC，仍需要驱动适配、性能测量、热特性分析和长时间测试。

---

## 快速开始

需要支持 AArch64 的 QEMU 以及已发布的镜像。

```bash
# 1. 启动前先校验镜像
cd release/0.1.0-rc2
sha256sum -c SHA256SUMS

# 2. 启动 Edge 版
qemu-system-aarch64 \
  -M virt -cpu cortex-a53 -accel tcg,thread=multi \
  -smp 2 -m 1024M \
  -kernel images/edge/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000" \
  -drive file=images/edge/rootfs.ext2,if=none,format=raw,id=hd0 \
  -device virtio-blk-device,drive=hd0 \
  -nographic
```

以 `root` 登录。退出 QEMU 按 `Ctrl-A` 再按 `X`。

Robotics 版请把路径换成 `images/robotics/Image` 与
`images/robotics/rootfs.ext2`，并建议提高内存（ROS 2 栈建议 `-m 2048M`）。

**启动前请先复制 rootfs**，以保留原始镜像 —— QEMU 会写入磁盘。

完整说明见 [INSTALL.md](INSTALL.md)。

---

## QEMU（TCG）运行验证

下图为已发布的 0.1.0 Edge 镜像在 QEMU ARM64 TCG 下**真实启动**的串口控制台截图。它是实拍记录而非示意图：每一行都是客户机实际输出的内容。

![Aether-EdgeOS 0.1.0 Edge 镜像在 QEMU ARM64 TCG 下的启动截图：init 服务启动、aetherd 运行、内核版本 6.18.66，且 Edge 版按预期不存在 /opt/ros](docs/images/aether-edgeos-qemu-boot.png)

QEMU ARM64 TCG —— 软件模拟。未使用任何实体 ARM64 硬件。

---

## 文档

| 文档 | 内容 |
|---|---|
| [INSTALL.md](INSTALL.md) | 启动镜像、校验、故障排查 |
| [BUILDING.md](BUILDING.md) | 从源码可复现构建 |
| [ARCHITECTURE.md](ARCHITECTURE.md) | 系统设计、版本划分、IPC 与隔离模型 |
| [RELEASE-NOTES.md](RELEASE-NOTES.md) | 本版本包含什么、改了什么 |
| [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md) | **所有尚未验证的事项** |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 如何贡献 |
| [SECURITY.md](SECURITY.md) | 漏洞报告方式 |

---

## 发布包内容

```
images/edge/            Image、rootfs.ext2、rootfs.tar
images/robotics/        Image、rootfs.ext2、rootfs.tar
licenses/               各版本第三方许可证文本
sbom/                   SPDX 2.3 SBOM，每版本一份
source/                 BusyBox + Linux 源码、补丁系列、构建配置
LICENSE                 Apache-2.0
NOTICE                  第三方归属声明
LICENSE-COMPLIANCE      各许可证义务的履行说明
SOURCE-OFFER            GPL-2.0 源码书面提供
SOURCE-MANIFEST         源码归档与补丁校验值
BUILD-MANIFEST          工具链与配置哈希
RELEASE-MANIFEST        **已冻结**的镜像清单与 SHA256
SHA256SUMS              以上所有文件的校验值
```

---

## 源码与 GPL 合规

BusyBox 与 Linux 内核以 GPL-2.0 分发，因此其完整对应源码随发布包一同提供。

| 项目 | 位置 |
|---|---|
| BusyBox 1.37.0 源码 | `source/busybox-1.37.0.tar.bz2` |
| 应用于 BusyBox 的 14 个 Buildroot 补丁 | `source/patches/` |
| Linux 6.18.66 源码 | `source/linux-6.18.66.tar.xz` |
| 构建配置 | `source/busybox.config`、`source/linux.config` |
| 校验值与重建步骤 | `SOURCE-MANIFEST.txt`、`SOURCE-OFFER.txt` |

Linux 内核未做任何项目修改。

交付的源码已通过重新构建与逐字节比对（771 个文件，0 处差异）验证其能精确重建
出被编译的源码树。该验证记录在发布文档中。

---

## 许可证

Aether-EdgeOS 以 **Apache License 2.0** 授权。未修改的许可证全文见 [LICENSE](LICENSE)。

第三方归属声明见 [NOTICE](NOTICE)。每个组件的许可证文本随镜像提供于
`/usr/share/licenses/aether-edgeos/`，并在发布包中同步镜像一份。

**版权持有人：** 个人（Lei Meng）。
`Copyright © 2026 Lei Meng. All rights reserved.`

---

## 项目状态

| | |
|---|---|
| 版本 | `0.1.0-rc2` 已冻结 |
| 成熟度 | 候选版；尚未达到生产就绪 |
| 硬件验证 | **未完成** —— 仅 QEMU TCG |
| 测试矩阵（Robotics） | 48 项 + 3 项复测 |
| 测试矩阵（Edge） | 25 项 |
| 已知限制 | 8 项未关闭，见 KNOWN-LIMITATIONS.md |

这是一个早期候选版本。公开的目的是让工作可被审查与复现，而非作为生产环境的
直接替代品。
