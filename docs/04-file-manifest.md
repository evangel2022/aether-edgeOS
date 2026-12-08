# Aether-EdgeOS — AEOS-001-VM 修改文件清单

> 生成时间：2026-12-02 06:25 (Asia/Shanghai)
> 全部文件均位于 `E:\OS\aether-edgeOS` 之内（WSL 原生 ext4 构建工作区为中间缓存，产物已全部回同步到项目目录）。

---

## 1. 新建文件（按功能分组）

### 1.1 BR2_EXTERNAL 外部树 — `external/`

| 文件 | 说明 |
|---|---|
| `external/external.desc` | 外部树描述：`name: AETHER_EDGEOS` |
| `external/external.mk` | 外部树 Makefile 片段（后续阶段的包入口） |
| `external/Config.in` | 外部树 kconfig 入口（第一阶段无自定义包） |
| `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | **主配置**：aarch64 / QEMU virt / TCG / Linux LTS 6.18.66 / BusyBox / glibc / ext4 |
| `external/board/aether-edgeos/linux.config` | 内核配置源（基于 Buildroot `qemu/aarch64-virt` 并补充 VirtIO/诊断选项） |
| `external/board/aether-edgeos/linux.config.generated` | 实际生效的完整内核 `.config`（构建后回存，供审计） |
| `external/board/aether-edgeos/busybox.config` | BusyBox 配置源 |
| `external/board/aether-edgeos/busybox.config.generated` | 实际生效的完整 BusyBox `.config`（构建后回存） |
| `external/board/aether-edgeos/post-build.sh` | RootFS 后处理：OS 身份文件、MOTD、`aether-info`、横幅 init 脚本、控制台 inittab |
| `external/board/aether-edgeos/post-image.sh` | 镜像后处理：产物清单 `AETHER-ARTIFACTS.txt` + `SHA256SUMS` |

### 1.2 构建与运行脚本 — `scripts/`

| 文件 | 说明 |
|---|---|
| `scripts/build.sh` | 全量构建入口（设置干净 PATH / `FORCE_UNSAFE_CONFIGURE`，写 `logs/build.log`） |
| `scripts/sync-artifacts.sh` | 将原生 ext4 工作区产物回同步到 `output/`，并存档 config 快照 |
| `scripts/run-qemu.sh` | **QEMU 启动脚本**（TCG、`virt`、VirtIO 网络/磁盘/RNG，`--disk` / `--selftest` 选项） |
| `scripts/validate.py` | **自动化验证工具**（PTY 驱动串口，6 项检查 + 全量记录 + JSON 结果） |
| `scripts/validate.sh` | 早期 shell 版验证脚本（已被 `validate.py` 取代，作历史参考） |

### 1.3 Buildroot 源码 — `linux/buildroot/`

| 条目 | 说明 |
|---|---|
| `linux/buildroot/` | Buildroot **2026.02.3** 官方源码树（解压自 `buildroot-2026.02.3.tar.xz`） |

### 1.4 构建产物 — `output/`

| 文件 | 说明 |
|---|---|
| `output/images/Image` | **ARM64 Linux 内核镜像**（13.5 MB） |
| `output/images/rootfs.ext2` | **RootFS ext4 镜像**（128 MB） |
| `output/images/rootfs.ext4` | → 符号链接到 `rootfs.ext2` |
| `output/images/rootfs.tar` | RootFS tar 归档（14.7 MB） |
| `output/images/AETHER-ARTIFACTS.txt` | 产物清单（SHA256 + `file` 识别） |
| `output/images/SHA256SUMS` | 镜像校验和 |
| `output/.config` | 构建实际使用的 Buildroot `.config`（469 个 `BR2_` 符号） |
| `output/host-info/aarch64-gcc-version.txt` | 交叉编译器版本记录（GCC 14.3.0） |
| `output/host-info/artifact-file-types.txt` | 产物文件类型记录 |

### 1.5 日志 — `logs/`

| 文件 | 说明 |
|---|---|
| `logs/build.log` | **完整构建日志**（≈30 MB，含内核与工具链全量输出） |
| `logs/qemu-serial-transcript.log` | **QEMU 串口全量启动/验证记录**（25 KB） |
| `logs/boot-full-stdio.log` | 完整内核启动日志（175 行，含 VirtIO/EXT4/DHCP） |
| `logs/validation-result.json` | 机器可读验证结果（`overall: PASS`） |
| `logs/checks/01boot.txt` | 证据：启动与 OS 身份 |
| `logs/checks/02arch.txt` | 证据：ARM64 架构 |
| `logs/checks/03shell.txt` | 证据：Shell 功能 |
| `logs/checks/04net.txt` | 证据：VirtIO 网络 |
| `logs/checks/05disk.txt` | 证据：虚拟磁盘 |
| `logs/checks/06dmesg.txt` | 证据：virtio 驱动识别 |
| `logs/checks/07reboot.txt` | 证据：重启 |
| `logs/checks/08info.txt` | 证据：`aether-info` 系统汇总 |
| `logs/checks/09uname_m.txt` | 证据：最终 `uname -m` / 网络 / 分区 |

### 1.6 文档 — `docs/`

| 文件 | 说明 |
|---|---|
| `docs/01-environment-audit-report.md` | 环境审计报告 |
| `docs/02-build-report.md` | 构建报告 |
| `docs/03-test-report.md` | 测试报告 |
| `docs/04-file-manifest.md` | 本文件清单 |
| `docs/05-next-phase-recommendations.md` | 下一阶段建议 |

### 1.7 下载缓存 — `.dl/`

| 条目 | 说明 |
|---|---|
| `.dl/buildroot-2026.02.3.tar.xz` | Buildroot 源码包（5.8 MB，SHA256 已校验） |

---

## 2. 修改（修改而非新建）的文件

**无。** 项目目录在审计开始时为空，不存在任何被覆盖或修改的既有用户文件。

---

## 3. 未修改项确认

| 保护规则 | 状态 | 说明 |
|---|---|---|
| 所有项目文件限定在 `E:\OS\aether-edgeOS` | ✅ | 源码、配置、脚本、产物、日志、文档全部在内 |
| 不覆盖任何已有用户文件 | ✅ | 起始为空目录；解压前有存在性检查 |
| 不修改 Windows 系统配置 | ✅ | 未改注册表/功能开关/系统环境变量 |
| 不启用虚拟化功能 | ✅ | 强制 `-accel tcg`；未安装/启用 KVM/Hyper-V/nested virt |
| 不修改其他 Aether 项目 | ✅ | `E:\OS` 下仅本项目 |
| 不执行 Git commit / push | ✅ | 未初始化或操作任何 Git 仓库 |
| 不自动安装未经授权软件 | ✅ | 安装前请求授权，用户批准后执行；仅影响 WSL 发行版内部 |

### 3.1 WSL 内的环境变更（经授权的依赖安装）

以下仅为构建所需的宿主依赖，安装在 **WSL Ubuntu-20.04 发行版内部**，不属于 Windows 系统配置：

```
build-essential gcc g++ make libc6-dev libncurses5-dev libncursesw5-dev
libssl-dev bc flex bison libelf-dev unzip rsync file cpio
qemu-system-arm qemu-utils device-tree-compiler socat
```

> `qemu-system-arm` 提供 `qemu-system-aarch64`（QEMU 4.2.1）。安装 `qemu-system-common` 时 apt 自动生成了 `qemu-kvm.service` 的 systemd 软链接（发行版包行为，WSL 未运行 systemd，未启用任何虚拟化功能）。

### 3.2 WSL 原生 ext4 构建工作区

`/root/aeos-build/`（约 5 GB）为构建中间缓存，**不属于项目文件**，可随时删除：
- 原因：`E:\` 经 9p 挂载，小文件创建比原生 ext4 **慢约 98 倍**（实测 13.9 s vs 0.142 s / 10k 文件）。
- 构建全流程可由 `scripts/build.sh` 从项目目录内的源码与配置**完整重建**。

---

## 4. 目录结构总览

```
E:\OS\aether-edgeOS\
├── .dl\
│   └── buildroot-2026.02.3.tar.xz
├── docs\
│   ├── 01-environment-audit-report.md
│   ├── 02-build-report.md
│   ├── 03-test-report.md
│   ├── 04-file-manifest.md
│   └── 05-next-phase-recommendations.md
├── external\                          <- BR2_EXTERNAL 外部树
│   ├── Config.in
│   ├── external.desc
│   ├── external.mk
│   ├── configs\
│   │   └── aether_edgeos_qemu_aarch64_virt_defconfig
│   └── board\aether-edgeos\
│       ├── linux.config / linux.config.generated
│       ├── busybox.config / busybox.config.generated
│       ├── post-build.sh
│       └── post-image.sh
├── linux\
│   └── buildroot\                     <- Buildroot 2026.02.3 源码
├── logs\
│   ├── build.log
│   ├── boot-full-stdio.log
│   ├── qemu-serial-transcript.log
│   ├── validation-result.json
│   └── checks\  (01..09)
├── output\
│   ├── .config
│   ├── host-info\
│   └── images\
│       ├── Image
│       ├── rootfs.ext2 / rootfs.ext4 / rootfs.tar
│       ├── AETHER-ARTIFACTS.txt
│       └── SHA256SUMS
└── scripts\
    ├── build.sh
    ├── sync-artifacts.sh
    ├── run-qemu.sh
    ├── validate.py
    └── validate.sh
```
