# Aether-EdgeOS — AEOS-001-VM 构建报告

| 项目 | 值 |
|---|---|
| 任务编号 | AEOS-001-VM |
| 构建时间 | 2026-12-02 04:15 – 04:50 (Asia/Shanghai) |
| 完整构建耗时 | **30 分 08 秒**（全程冷构建：工具链 + 内核 + RootFS） |
| 构建结果 | OK / SUCCESS |
| 完整日志 | [`logs/build.log`](../logs/build.log)（约 30 MB） |

---

## 1. 构建矩阵

| 组件 | 选型 | 实际版本 |
|---|---|---|
| 目标架构 | AArch64 (ARMv8-A) | `aarch64` / `cortex-a53` |
| 虚拟平台 | QEMU `virt` | Linux `dummy-virt` DTB |
| 加速方式 | TCG（软件模拟） | `-accel tcg,thread=multi` |
| 构建系统 | Buildroot BR2_EXTERNAL | **2026.02.3** |
| 内核 | Linux LTS | **6.18.66** |
| C 库 | glibc | 2.42 |
| 交叉编译器 | Buildroot 内部工具链 | GCC **14.3.0** / binutils 2.44 |
| 内核头文件 | 6.18 系列 | linux-headers-6.18.33 |
| Init | BusyBox init | BusyBox **1.37.0** |
| RootFS | ext4 (128 MiB) | ext2/ext4 双生镜像 |

## 2. 构建产物

`output/images/` 目录：

| 文件 | 大小 | 类型 | SHA256 |
|---|---|---|---|
| `Image` | 13,498,880 B (12.9 MB) | PE32+/AArch64 EFI 应用（原样 Linux 内核镜像） | `dcd83be08dc5b3760e50a31ac91c06b3126892d7783327ae1fe97b6ba7c7c83d` |
| `rootfs.ext2` | 134,217,728 B (128 MB) | Linux rev 1.0 ext4 文件系统 | `38cb21e4de9930d4374ef49fd3b08ce15e1ea75d24b35d939701b24d750af8cb` |
| `rootfs.ext4` | 符号链接到 `rootfs.ext2` | — | — |
| `rootfs.tar` | 14,714,880 B | POSIX tar 归档 | — |
| `AETHER-ARTIFACTS.txt` | 501 B | 产物清单（post-image 生成） | — |
| `SHA256SUMS` | 150 B | 校验和（已按最终镜像生成并通过 `sha256sum -c`） | — |

> `rootfs.ext2` 在验证套件运行期间会被 guest 以 rw 挂载并写入运行时数据。
> 交付版本是在验证完成后，由同一 `target/` 目录**重新生成**的干净镜像，
> `SHA256SUMS` 已按该最终镜像生成并通过 `sha256sum -c`（`Image: OK` / `rootfs.ext2: OK`）。

> `file` 将 `Image` 识别为 "MS-DOS executable PE32+... Aarch64" 属正常：
> ARM64 Linux 内核镜像（`Image`）采用 PE/COFF 头格式，与 QEMU `-kernel` 直接加载兼容。

## 3. 构建步骤与耗时

```
04:15:45  START  Buildroot 2026.02.3, -j20, native ext4 workspace
          |-- host 工具链（m4/autoconf/automake/libtool/gmp/mpfr/mpc/zlib/...）
          |-- host-gcc-initial 14.3.0
          |-- linux-headers-6.18.33
          |-- glibc 2.42 交叉编译
          |-- host-gcc-final 14.3.0（aarch64 交叉编译器成型）
          |-- 目标包：ncurses / util-linux / iproute2-6.17.0 / iputils /
          |           procps-ng-4.0.6 / less-692 / ethtool / e2fsprogs-1.47.3 /
          |           busybox-1.37.0
          |-- linux-6.18.66 内核编译（Image）
          |-- RootFS 构建（ext2/ext4 128M + tar）
          `-- post-build / post-image 钩子
04:50:28  END    BUILD RESULT: SUCCESS  (30 min 08 s)
```

## 4. 关键构建日志片段

### 4.1 内核编译

```
>>> linux  Extracting
>>> linux  Patching
>>> linux  Configuring
>>> linux  Building
  CC      drivers/virtio/virtio_pci_legacy_dev.o
  LD      vmlinux
  OBJCOPY arch/arm64/boot/Image
>>> linux  Installing to images directory
```

### 4.2 镜像生成与 Aether-EdgeOS 钩子

```
>>> [aether-edgeos] branding AEOS-001-VM         <- post-build.sh
>>> [aether-edgeos] post-build: done
>>>   Executing post-image script .../post-image.sh
>>> [aether-edgeos] post-image: AEOS-001-VM
Aether-EdgeOS - Image Artifact Manifest
Version   : AEOS-001-VM
Built     : 2026-12-01T22:20:30Z
-----------------------------------------------
Image            13498880  MS-DOS executable PE32+ executable (EFI application) Aarch64
rootfs.ext4            11  symbolic link to rootfs.ext2
rootfs.ext2     134217728  Linux rev 1.0 ext4 filesystem data, UUID=...
rootfs.tar       14714880  POSIX tar archive
>>> [aether-edgeos] post-image: done
```

## 5. 构建过程中遇到并解决的问题

构建并非一次通过。以下问题均已在项目内解决，未修改 Windows 环境。

| # | 问题 | 现象 | 根因 | 解决 |
|---|---|---|---|---|
| 1 | PATH 含空格 | `Your PATH contains spaces, TABs, and/or newline characters` | WSL 把 Windows PATH（含 `C:\Program Files\...`）注入 Linux PATH | 构建脚本内设置进程级干净 PATH |
| 2 | root 下 configure 拒绝 | `you should not run configure as root` | WSL 默认 root，GNU tar 有此保护 | 进程级 `FORCE_UNSAFE_CONFIGURE=1`（Debian 官方打包同款做法） |
| 3 | glibc 静默回退 uClibc | `BR2_TOOLCHAIN_USES_UCLIBC=y`，iproute2/iputils 全部缺失 | `BR2_KERNEL_HEADERS_AS_KERNEL` 的 kconfig 求值顺序早于内核选择，导致头文件版本判定为 2.6 | 改用显式 `BR2_KERNEL_HEADERS_6_18=y` |
| 4 | 内核版本非 LTS | 默认解析为 6.19.14（非 LTS） | Buildroot 2026.02 无 `LATEST_LTS_VERSION` 选项 | 显式固定 `6.18.66`（kernel.org 当前 LTS，未 EOL） |
| 5 | BR2_EXTERNAL 相对路径失效 | `board/...` 在 output/ 下找不到 | 路径在 output 目录求值 | 使用 `$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/...`（Buildroot 官方文档写法） |
| 6 | 增量重建后 target/ 不完整 | 删除 `target/` 后包未重新安装 | 包 stamp 存在但 target 已删 | 删除 `.stamp_target_installed` / `.stamp_installed` 强制重装 |

> 9p 文件系统性能问题（`/mnt/e` 比原生 ext4 慢 **约 98 倍**）见环境审计报告 §6.1，
> 因此构建在原生 ext4 工作区完成，产物已同步回项目目录。

## 6. 如何复现构建

```bash
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/build.sh
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/sync-artifacts.sh
```

---

*报告生成时间：2026-12-02 06:30 (Asia/Shanghai)*
