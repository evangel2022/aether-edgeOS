# AEOS-002 — 文件变更清单

> 生成时间：2026-12-02 20:05 (Asia/Shanghai)
> 全部文件位于 `E:\OS\aether-edgeOS` 内。

---

## 1. 新增：Rust Workspace（`aether-core/`）

| 路径 | 说明 |
|---|---|
| `aether-core/Cargo.toml` | workspace 定义、release profile（size/LTO/abort） |
| `aether-core/Cargo.lock` | 锁定依赖版本 |
| `aether-core/.cargo/config.toml` | `vendored-sources`，离线构建 |
| `aether-core/vendor/` | **73 个 vendored crates**（离线可复现） |
| `aether-core/crates/aether-common/{Cargo.toml,src/lib.rs,src/error.rs,src/ids.rs,src/time.rs}` | 错误模型/ID/时间 |
| `aether-core/crates/aether-config/{Cargo.toml,src/lib.rs}` | 配置解析与校验 |
| `aether-core/crates/aether-logging/{Cargo.toml,src/lib.rs}` | 结构化日志 |
| `aether-core/crates/aether-ipc/{Cargo.toml,src/lib.rs,src/protocol.rs,src/client.rs,src/server.rs}` | IPC 协议/客户端/服务端 |
| `aether-core/crates/aether-device/{Cargo.toml,src/lib.rs}` | 设备枚举 |
| `aether-core/crates/aether-monitor/{Cargo.toml,src/lib.rs}` | 系统采样 |
| `aether-core/crates/aether-runtime/{Cargo.toml,src/lib.rs}` | 进程/服务监督 |
| `aether-core/crates/aether-tui/{Cargo.toml,src/lib.rs,src/app.rs,src/ui.rs,src/ipc_worker.rs,src/main.rs}` | TUI |
| `aether-core/crates/aetherd/{Cargo.toml,src/main.rs,src/daemon.rs,src/handlers.rs,src/render.rs}` | 守护进程 |

## 2. 新增：Buildroot 外部树内容

| 路径 | 说明 |
|---|---|
| `external/package/aether-core/Config.in` | 包配置项 |
| `external/package/aether-core/aether-core.mk` | Rust 包构建规则（离线、交叉链接、源码重同步） |
| `external/board/aether-edgeos/rootfs-overlay/etc/init.d/S45aetherd` | 守护进程启动脚本 |
| `external/board/aether-edgeos/rootfs-overlay/etc/aether/aether.conf` | 系统配置（全部为文档化默认值） |
| `external/board/aether-edgeos/rootfs-overlay/etc/profile.d/aether-tui.sh` | 登录 shell 环境（TUI 不自动启动） |
| `external/board/aether-edgeos/rootfs-overlay/usr/bin/aether` | TUI 启动封装 |

## 3. 修改：既有文件

| 路径 | 变更 | 备份 |
|---|---|---|
| `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | 加入 `BR2_PACKAGE_AETHER_CORE=y`、`BR2_ROOTFS_OVERLAY`、root 口令改由环境变量注入 | `backup/aeos-001-baseline/configs/` |
| `external/Config.in` | 引入 aether-core 包 |
| `external/external.mk` | 自动包含 package/*/*.mk |
| `external/board/aether-edgeos/post-build.sh` | **移除免登录 root shell**；恢复认证 getty；新增 `/etc/securetty`；关闭 telnetd；权限加固；Aether 组件权限与校验 | `backup/aeos-001-baseline/configs/aether-edgeos/post-build.sh` |
| `external/board/aether-edgeos/post-image.sh` | 版本标识改为 AEOS-002 | `backup/.../post-image.sh` |
| `external/board/aether-edgeos/busybox.config` | `CONFIG_TELNETD=n`、`FTPD/TFTPD/INETD=n` | `backup/.../busybox.config` |
| `external/board/aether-edgeos/linux.config` | 未修改（内核基线 6.18.66 保持不变） | — |
| `scripts/build.sh` | 引入凭据机制、Rust 工具链检查、`AEOS_PROJECT_DIR` | `backup/.../scripts/build.sh` |
| `scripts/sync-artifacts.sh` | 口令脱敏、内容摘要、构建信息记录 | `backup/.../sync-artifacts.sh` |
| `output/images/*` | 新镜像（AEOS-002） | `backup/aeos-001-baseline/artifacts/*.bak` |

## 4. 新增：脚本与测试

| 路径 | 说明 |
|---|---|
| `scripts/root-credential.sh` | 随机凭据生成/读取（0600，绝不输出明文） |
| `scripts/test-security.py` | 安全验收 6 项（S1–S6） |
| `scripts/test-regression.py` | AEOS-001 六项回归 |
| `scripts/test-integration.py` | 集成验收 13 项 |
| `scripts/test-performance.py` | 性能基线测量 |

## 5. 新增：文档

| 路径 | 说明 |
|---|---|
| `docs/aeos-002/A-root-cause-analysis.md` | 登录失败根因分析 |
| `docs/aeos-002/A-security-fix-report.md` | 安全修复报告 |
| `docs/aeos-002/B-rust-workspace.md` | Rust Workspace 报告 |
| `docs/aeos-002/C-D-E-implementation-report.md` | Device/Monitor/Runtime/IPC/TUI 报告 |
| `docs/aeos-002/F-performance-baseline.md` | 性能基线报告 |
| `docs/aeos-002/size-comparison.md` | 体积对比 |
| `docs/aeos-002/file-manifest.md` | 本文件 |
| `docs/aeos-002/AEOS-002-final-report.md` | 最终交付报告与判定 |

## 6. 新增：备份与日志

| 路径 | 说明 |
|---|---|
| `backup/aeos-001-baseline/` | **AEOS-001 完整基线备份**（156 MB）：配置、镜像、文档、脚本 |
| `logs/aeos-002/security-result.json` / `security-transcript.log` | 安全验收证据 |
| `logs/aeos-002/regression-result.json` / `regression-transcript.log` | 回归证据 |
| `logs/aeos-002/integration-result.json` / `integration-transcript.log` | 集成证据 |
| `logs/aeos-002/tui-pages-dump.txt` | TUI 八页渲染快照 |
| `logs/aeos-002/performance-result.json` / `performance-transcript.log` | 性能原始数据 |
| `logs/aeos-002/size-comparison.txt` | 体积对比原始数据 |
| `logs/aeos-002-build.log` | AEOS-002 构建日志 |

## 7. 保护规则核查

| 规则 | 状态 | 说明 |
|---|---|---|
| 唯一项目目录 `E:\OS\aether-edgeOS` | ✅ | 全部文件在内 |
| 不覆盖 AEOS-001 原始交付物 | ✅ | 完整备份于 `backup/aeos-001-baseline/`（修改前完成） |
| 项目专属 WSL 原生 ext4 工作区 | ✅ | `/root/aeos-build`、`/root/aether-core-build` |
| 中间缓存可放原生盘，最终文件回同步 | ✅ | 已执行 `sync-artifacts.sh` |
| 不修改 Windows 系统配置 | ✅ | 未改注册表/功能/环境变量 |
| 不启用未授权虚拟化 | ✅ | 始终 `-accel tcg` |
| 不修改其他 Aether 项目 | ✅ | `E:\OS` 仅本项目 |
| 不执行 Git 操作 | ✅ | 未初始化/commit/push |
| 不写明文密码/密钥 | ✅ | 见 §8 |
| 不切换执行引擎 | ✅ | 全程 DSH |
| 不通过关闭认证/扩权绕过问题 | ✅ | 安全性提升（免登录 → 必须认证） |

## 8. 凭据处理核查

| 位置 | 是否含明文口令 |
|---|---|
| 镜像 `/etc/shadow` | ❌ 仅 `$5$` SHA-256 hash |
| 镜像其他任何文件 | ❌ 测试 S6 用 grep 全盘确认 |
| `defconfig` | ❌ 仅 `$(AEOS_ROOT_PASSWORD)` 引用 |
| `output/config/buildroot.config.redacted` | ❌ 已脱敏为 `<redacted>` |
| 构建日志 `logs/build-aeos002.log` | ❌ 仅记录长度 |
| 各测试 transcript / result JSON | ❌ 口令替换为 `<redacted>` |
| `docs/` 全部文档 | ❌ 未出现 |
| `.credentials/root-password.txt` | ✅ 明文，**唯一位置**，权限 0600，不属于交付文档 |

---

*文件清单生成完毕。*
