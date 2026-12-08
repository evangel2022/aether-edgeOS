# AEOS-002 — 新旧系统体积对比

> 原始数据：[`logs/aeos-002/size-comparison.txt`](../../logs/aeos-002/size-comparison.txt)

---

## 1. 镜像文件对比

| 文件 | AEOS-001 | AEOS-002 | 变化 |
|---|---:|---:|---:|
| `Image`（内核） | 13,498,880 B | 13,498,880 B | **0** |
| `rootfs.ext2`（固定 128 MiB） | 134,217,728 B | 134,217,728 B | **0** |
| `rootfs.tar` | 14,714,880 B | 15,861,760 B | **+1,146,880 B (+1.09 MiB)** |

内核未变（仍为 6.18.66 同一份配置）。
RootFS 为固定大小 ext4，因此**文件大小不反映内容变化**，
需看"已用空间"。

## 2. 文件系统内容对比（有意义的口径）

| 指标 | AEOS-001 | AEOS-002 | 变化 |
|---|---:|---:|---:|
| 已用空间 | 13,275 KiB | 14,386 KiB | **+1,111 KiB (+8.4%)** |
| 文件数 | 179 | 183 | +4 |

**+1,111 KiB 就是整个 AEOS-002-B~E 的交付成本**，对应：

| 组件 | 大小 |
|---|---:|
| `/usr/bin/aether-tui` | 676,640 B (661 KiB) |
| `/usr/sbin/aetherd` | 484,032 B (473 KiB) |
| `/usr/bin/aether`（启动封装） | 226 B |
| `/etc/aether/aether.conf` | 1,350 B |
| `/etc/init.d/S45aetherd` | 1,445 B |
| `/etc/profile.d/aether-tui.sh` | 1,119 B |
| `/usr/bin/aether-info`（已存在，内容更新） | 924 B |

## 3. 目录级对比

| 路径 | AEOS-001 (KiB) | AEOS-002 (KiB) | 说明 |
|---|---:|---:|---|
| `/bin` | 1,813 | 1,792 | 略减（telnetd applet 移除） |
| `/sbin` | 2,932 | 2,932 | 不变 |
| `/usr/bin` | 334 | 995 | +661（aether-tui） |
| `/usr/sbin` | 751 | 1,220 | +469（aetherd） |
| `/lib` | 3,657 | 3,657 | 不变（无新增共享库） |
| `/etc` | 65 | 71 | +6（配置与 init 脚本） |

**关键结论：没有新增任何共享库依赖。**
两个 Rust 二进制仅需要镜像中既有的 `libc.so.6` 与 `libgcc_s.so.1`：

```
aetherd      NEEDED  libc.so.6, libgcc_s.so.1
aether-tui   NEEDED  libc.so.6, libgcc_s.so.1
```

## 4. 体积优化措施（已实施）

| 措施 | 效果 |
|---|---|
| release profile `opt-level="z"` | 以体积优先 |
| `lto="fat"` + `codegen-units=1` | 跨 crate 内联与死代码消除 |
| `panic="abort"` | 去掉 unwind 表与相关运行时 |
| `strip="symbols"` | 去除符号表 |
| 移除未使用的 serde/serde_json/toml | 避免 proc-macro 依赖链 |
| 不使用 async runtime | 避免 tokio 约 500 KiB+ |
| IPC 行式编码（非 JSON/protobuf） | 无序列化框架 |
| **telnetd applet 移除** | `/bin` 反而减小 |

## 5. 未做的裁剪及原因（诚实说明）

任务书要求"删除确认不需要的组件"，同时"不得删除必要的认证、诊断、
故障恢复和基础工具"。本轮**保留了**以下组件，理由如下：

| 组件 | 保留原因 |
|---|---|
| `iproute2` / `iputils` / `ethtool` | 网络诊断与 AEOS-001 回归测试依赖 |
| `procps-ng` | 进程诊断；TUI 也依赖其数据口径 |
| `e2fsprogs` | 虚拟磁盘测试与故障恢复需要 `mke2fs`/`e2fsck` |
| `less` | 日志与配置查看，诊断必需 |
| `bash` 相关基础工具 | 系统基本可用性 |
| `aether-info` | 无 TUI 时的诊断入口 |

**未删除**任何认证、诊断或故障恢复组件。镜像已按"按需启动"组织：
`aetherd` 仅一个守护进程，TUI 按需启动（不自动运行）。

## 6. 与"体积精简"目标的评估

- 整个 Rust 系统核心的**净成本为 1.09 MiB**（占 RootFS 已用空间的 7.7%）。
- 相对于它带来的能力（安全守护进程 + IPC + 设备/监控/服务管理 + 完整 TUI），
  这个成本是合理的。
- 若后续需要进一步压缩，可选路径（本轮未做，因会牺牲诊断能力）：
  1. 用 `--target aarch64-unknown-linux-musl` 静态链接，去掉 glibc 依赖（但需另配 musl 工具链）；
  2. 编译期功能裁剪（去除 Processes/Storage 页）——**不建议**，违反功能完整性；
  3. 升级到 `opt-level="s"` 并开启 `-Z build-std` 的 panic_immediate_abort（需 nightly）。

---

*生成时间：2026-12-02 20:00 (Asia/Shanghai)*
