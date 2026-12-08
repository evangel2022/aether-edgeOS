# Aether-EdgeOS

> AArch64 边缘计算 / 机器人专用操作系统
> **最新阶段：AEOS-002（Secure Foundation + Aether System Core + TUI）— 判定 PASS_WITH_RESERVATIONS**

---

## 概览

| 项 | 值 |
|---|---|
| 架构 | AArch64（ARMv8-A，Cortex-A53） |
| 平台 | QEMU `virt`，**TCG 软件模拟**（不使用硬件虚拟化） |
| 构建系统 | Buildroot **2026.02.3** + BR2_EXTERNAL |
| 内核 | Linux LTS **6.18.66** |
| 根文件系统 | BusyBox 1.37.0 + glibc 2.42，ext4 128 MiB |
| 系统核心 | Rust 1.100.1：`aetherd`（守护进程）+ `aether-tui`（终端界面） |
| 安全 | 串口需认证（`/etc/securetty` 仅 `ttyAMA0`）；telnetd 已移除；无明文凭据入镜像 |
| 验收 | 安全 6/6 · 回归 6/6 · 集成 13/13 · 性能 7/7 · 单测 96 |

---

## 快速开始

### 1. 构建

```bash
# 需要 WSL2 + 宿主机 Rust 工具链（cargo，含 aarch64-unknown-linux-gnu target）
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/build.sh --reconfigure
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/sync-artifacts.sh
```

首次构建会自动生成随机 root 口令，存放于 `.credentials/root-password.txt`（权限 0600）。
**该文件是凭据的唯一存放位置，不属于交付文档。**

### 2. 启动虚拟机

```bash
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/run-qemu.sh
```

登录：用户名 `root`，口令取自 `.credentials/root-password.txt`。
登录后运行 `aether` 打开 TUI。

### 3. 运行验收套件

```bash
for t in security regression integration performance; do
  wsl -d Ubuntu-20.04 -u root -- bash -c \
    "export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin; \
     python3 /mnt/e/OS/aether-edgeOS/scripts/test-$t.py"
done
```

结果写入 `logs/aeos-002/`。

---

## TUI

启动：登录后执行 `aether`（或 `aether-tui`）。

| 键 | 功能 |
|---|---|
| `Tab` / `←` `→` | 切换页面 |
| `1`–`8` | 直接跳转页面 |
| `↑` `↓` | 移动选择 |
| `Enter` | 重启选中服务（Services 页） |
| `s` / `x` | 启动 / 停止选中服务 |
| `r` | 刷新当前页 |
| `q` / `Esc` / `Ctrl-C` | 退出 |

页面：Dashboard · Devices · Processes · Services · Network · Storage · Settings · Robotics

非交互模式：`aether-tui --dump-pages`（渲染全部页面到 stdout）、`aether-tui --bench N`（性能测量）。

---

## 目录结构

```
aether-edgeOS/
├── aether-core/          Rust workspace（9 crates + vendored 依赖）
├── external/             BR2_EXTERNAL：配置、板级文件、Rust 包、rootfs overlay
├── linux/buildroot/      Buildroot 2026.02.3 源码
├── output/images/        产物：Image / rootfs.ext2 / rootfs.tar
├── scripts/              构建、同步、启动、4 个验收套件、凭据管理
├── logs/                 构建日志与全部验收证据
├── backup/aeos-001-baseline/  AEOS-001 完整基线备份
├── docs/                 各阶段报告
│   └── aeos-002/         AEOS-002 全部交付文档
└── .credentials/         root 口令（0600，非交付物）
```

---

## 文档

| 文档 | 内容 |
|---|---|
| [AEOS-002 最终报告](docs/aeos-002/AEOS-002-final-report.md) | 判定、FACT/ASSUMPTION/UNVERIFIED、限制与路线 |
| [安全修复报告](docs/aeos-002/A-security-fix-report.md) | AEOS-002-A |
| [根因分析](docs/aeos-002/A-root-cause-analysis.md) | 登录失败真实原因 |
| [Rust Workspace](docs/aeos-002/B-rust-workspace.md) | AEOS-002-B |
| [实现报告](docs/aeos-002/C-D-E-implementation-report.md) | Device/Monitor/Runtime/IPC/TUI |
| [性能基线](docs/aeos-002/F-performance-baseline.md) | 实测数据与口径 |
| [体积对比](docs/aeos-002/size-comparison.md) | AEOS-001 vs AEOS-002 |
| [文件变更清单](docs/aeos-002/file-manifest.md) | 新增/修改/备份 |
| AEOS-001 文档 | `docs/01..05` |

---

## 已知限制

1. 全部验证在 **QEMU TCG 模拟**环境完成，非真实 ARM64 硬件。
2. SSH 未启用；Robotics 为占位页；仅有 root 账户。
3. 详细限制（L1–L10）见最终报告 §5。

---

## 安全说明

- 镜像内**不含任何明文凭据**；`/etc/shadow` 仅存 `$5$` hash。
- 构建日志实时脱敏，构建结束二次校验。
- telnetd 已从镜像中移除；SSH 未安装。
- 变更类 IPC 请求由 `aetherd` 通过 `SO_PEERCRED` 校验 uid，非 root 拒绝。
