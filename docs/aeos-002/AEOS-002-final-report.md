# Aether-EdgeOS AEOS-002 — 最终交付报告

| 项 | 值 |
|---|---|
| 任务 | AEOS-002 Secure Foundation + Aether System Core + TUI |
| 执行日期 | 2026-12-02 |
| 项目目录 | `E:\OS\aether-edgeOS` |
| 执行引擎 | DeepSeek Harness（全程未切换） |
| 验证环境 | QEMU 4.2.1 / virt / Cortex-A53 / **TCG 软件模拟** / 2 vCPU / 512 MiB |
| **最终判定** | **PASS_WITH_RESERVATIONS** |

---

## 0. 判定说明

**PASS_WITH_RESERVATIONS** —— 全部关键功能、安全与回归测试通过；
仍存在**明确、非阻塞**的限制，已在 §5 逐条列出（主要为"仅在 TCG 模拟环境验证"、
"SSH 未启用"、"Robotics 为占位"、"真实硬件性能未验证"）。

未给出 PASS 的原因：任务书的最终验收以真实 ARM64 硬件为目标平台，
而本轮全部结果来自 QEMU TCG 模拟，不能等同于真实硬件验收。

---

## 1. 阶段结果总览

| 阶段 | 内容 | 结果 |
|---|---|---|
| A | Secure Foundation（认证修复） | ✅ PASS — 安全 6/6 |
| B | Rust Workspace + Aether Core | ✅ PASS — 96 项单测全绿 |
| C | Device Manager + System Monitor | ✅ PASS |
| D | Runtime + IPC | ✅ PASS |
| E | Aether TUI（8 页） | ✅ PASS |
| F | 性能 + 集成 + 回归 | ✅ PASS — 全部指标达标 |

### 验收矩阵（最终镜像，一次连续运行）

| 套件 | 结果 | 证据 |
|---|---|---|
| 安全验收 | **6/6 PASS** | `logs/aeos-002/security-result.json` |
| AEOS-001 回归 | **6/6 PASS** | `logs/aeos-002/regression-result.json` |
| 集成验收 | **13/13 PASS** | `logs/aeos-002/integration-result.json` |
| 性能基线 | **7/7 达标** | `logs/aeos-002/performance-result.json` |
| Rust 单元测试 | **96 PASS** | `cargo test` |

---

## 2. AEOS-002-A：安全修复（最高优先级）

### 2.1 根因（FACT）

AEOS-001 的 "login 拒绝口令" 由**两个独立缺陷**叠加：

1. **`/etc/securetty` 缺失**（主因）。BusyBox `login` 中：
   `if (pw->pw_uid == 0 && !is_tty_secure(short_tty)) goto auth_failed;`
   而 `is_tty_secure()` 在文件不存在时视为空列表 → root 在 `ttyAMA0` 上
   **在校验口令之前**即被拒绝。
2. **串口输入时序丢字符**（测试驱动问题）。终端回显 `Password: w`
   证明只有最后一个字符被 login 读到。

**证据**：镜像内 `/etc/securetty` 不存在；guest 内 `cryptpw` 用同一 salt
算出的 hash 与 `/etc/shadow` **逐字节相同**；guest 内 `su` 用同一口令**成功**。
补上 securetty 后 login 立即正常。

> **更正**：AEOS-001 报告中"BusyBox login 不接受 SHA-256 hash"的推断是错误的。

### 2.2 修复内容（FACT）

| # | 修复 | 状态 |
|---|---|---|
| 1 | 移除 `getty -n -l /bin/sh`（免登录 root shell） | ✅ |
| 2 | 恢复标准 `getty -L ttyAMA0 115200 vt100` | ✅ |
| 3 | 新增 `/etc/securetty`，**仅** `ttyAMA0` 允许 root 登录 | ✅ |
| 4 | 恢复 `BR2_TARGET_GENERIC_ROOT_PASSWD`（SHA-256） | ✅ |
| 5 | `CONFIG_TELNETD=n` + 删除 `/etc/init.d/S50telnet` + 移除悬空 applet 链接 | ✅ |
| 6 | `FTPD/TFTPD/INETD=n`；post-build 移除相关 init 脚本 | ✅ |
| 7 | SSH 未安装（按"未完成安全验证则保持关闭"） | ✅ |
| 8 | `/etc/shadow` `0600 root:root`、`/root` `0700` | ✅ |
| 9 | 补充 `shadow` 组 | ✅ |
| 10 | 构建期若 root hash 为空/锁定则**构建失败** | ✅ |
| 11 | 构建日志**实时脱敏**（见 §6 缺陷） | ✅ |

### 2.3 安全验收（FACT）

| 检查 | 结果 |
|---|---|
| S1 未认证访问不能获得 shell | PASS |
| S2 合法认证成功（root shell） | PASS |
| S3 错误凭据被拒绝 | PASS |
| S4 telnetd 未运行、23 端口未监听 | PASS |
| S5 认证后为 uid 0 | PASS |
| S6 文件系统无明文凭据 | PASS |

**未通过降低安全性使测试通过**：安全基线从"免登录 root shell"提升为
"必须通过 shadow 认证"，属于安全性**提升**。

---

## 3. AEOS-002-B~E：Rust 核心与 TUI

### 3.1 组件（FACT）

| crate | 职责 | 单测 |
|---|---|---:|
| `aether-common` | 错误模型/ID/时间/协议常量 | 11 |
| `aether-config` | 配置解析·校验·默认值 | 8 |
| `aether-logging` | 结构化日志 | 7 |
| `aether-ipc` | 帧协议 + Unix socket 客户端/服务端 | 14 |
| `aether-device` | sysfs/procfs 设备枚举 | 8 |
| `aether-monitor` | 低频系统采样 | 7 |
| `aether-runtime` | 进程查询 + 服务监督 | 11 |
| `aether-tui` | 8 页 TUI + 事件循环 | 25 |
| `aetherd` | 守护进程 | 5 |
| **合计** | | **96** |

依赖极简：运行期仅 `libc`（+ TUI 的 `ratatui`/`crossterm`）。
**已移除**未使用的 serde/serde_json/toml；**不使用** async runtime。

### 3.2 TUI 八页（FACT，实测均正常渲染）

Dashboard · Devices · Processes · Services · Network · Storage · Settings · Robotics

- 机器人页**明确声明无硬件、列出未实现项**，不虚构设备能力。
- 空数据时显示 `[ no measurement yet ]`，**不伪造 0**。

### 3.3 关键安全设计（FACT）

- 授权在 **`aetherd` 服务端**通过 `SO_PEERCRED` 校验 uid；
  变更类请求非 root 一律拒绝。UI 隐藏不构成授权。
- `handlers.rs` 中**二次断言**，防止未来重构误删服务端检查。
- TUI 是纯客户端，不直接读 `/proc`。

---

## 4. AEOS-002-F：性能与体积（FACT）

### 4.1 性能（QEMU TCG）

| 指标 | 目标 | 实测 | 判定 |
|---|---:|---:|---|
| 登录后 TUI 首次可交互 | ≤1000 ms | **20.24 ms** | ✅ |
| TUI 页面切换 p95 | ≤50 ms | **3.547 ms** | ✅ |
| TUI 按键响应 p95 | ≤50 ms | **3.352 ms** | ✅ |
| 本地 IPC p95 | ≤5 ms | **0.442 ms** | ✅ |
| 空闲 TUI CPU | ≤1% | **0.00%** | ✅ |
| TUI 内存 | ≤20 MB | **2.45 MiB** | ✅ |
| QEMU 启动 | ≤5 s | **2.28 s** | ✅ |

**全部达标，无一伪造。** 统计口径与三轮原始数据见
[`F-performance-baseline.md`](F-performance-baseline.md)。

### 4.2 体积

| 项 | AEOS-001 | AEOS-002 | 变化 |
|---|---:|---:|---:|
| 内核 Image | 13,498,880 | 13,498,880 | 0 |
| RootFS 已用 | 13,275 KiB | 14,423 KiB | **+1,148 KiB** |

整个 Rust 系统核心净成本约 **1.1 MiB**，无新增共享库依赖。

---

## 5. 限制与风险（非阻塞，逐条明确）

| # | 限制 | 影响 | 处置建议 |
|---|---|---|---|
| L1 | **所有结果来自 QEMU TCG 模拟**，非真实 ARM64 硬件 | 绝对值不代表硬件性能 | 在物理板卡复跑 `aether-tui --bench` |
| L2 | **SSH 未启用** | 无远程管理能力 | AEOS-003 引入 dropbear 并补认证测试后再开 |
| L3 | **Robotics 为占位页** | 无机器人功能 | 任务书允许本阶段占位；后续接 CAN/serial |
| L4 | 控制台仅 `ttyAMA0` 允许 root 登录 | 无本地其他 tty | 按需追加 securetty |
| L5 | 单一 root 账户，无普通用户 | 无最小权限分离 | AEOS-003 引入普通用户 + sudo/su 策略 |
| L6 | 服务监督仅 1 个示范单元（`aether-heartbeat`） | 未接入真实系统服务集 | 后续为网络/日志等建立正式单元 |
| L7 | TUI 未做长时间（>1h）内存稳定性测试 | 未知 | 建议 24h soak test |
| L8 | vendor 中 crates 的 package 校验和为空（镜像下载） | 未与 crates.io 官方哈希比对 | 可改用官方 registry 重新 vendor |
| L9 | IPC 未做并发多客户端压力测试 | 未验证 >4 客户端下 p95 | 建议补并发压测 |
| L10 | 未接入 systemd/watchdog 硬件看门狗 | 守护进程崩溃依赖 init 重启 | AEOS-003 加硬件 WDT |

---

## 6. 执行中发现并修复的问题（完整性记录）

| # | 问题 | 性质 | 处置 |
|---|---|---|---|
| 1 | `rustup` 下载在 `static.rust-lang.org` 上 33 KB/s 卡死 | 环境 | 改用国内镜像（39–51 MB/s） |
| 2 | `cargo vendor` 不走 source replacement，直连 crates.io 403 | 工具链 | 从本地 registry 缓存手工构建 vendor |
| 3 | 裁剪 vendor 的 `.md` 导致 `compact_str` 编译失败（`include_str!`） | 构建 | 重新 vendor，不裁剪 |
| 4 | Buildroot `local` site 不检测源码变化 → 陈旧二进制入镜像 | 构建 | 在 `.mk` 中加 `PRE_BUILD_HOOK` 强制重新 rsync |
| 5 | **构建日志泄漏明文 root 口令**（Buildroot 回显 `mkpasswd` 命令行） | **安全** | ① 清理已有日志 ② 轮换凭据 ③ 构建输出实时脱敏 ④ 构建末尾二次校验 |
| 6 | 尝试改为"传 hash"以免泄漏，但 Buildroot 的 `$$5$$%` 是 make 语法，**必然重新 hash** | 设计 | 回退该方案，改用脱敏（已验证 hash 与口令匹配） |
| 7 | TUI 自动启动干扰登录验证 | 设计 | 默认不自动启动，`aether` 手动启动；shell 始终可用 |
| 8 | `/sys/class/tty` 581 个虚拟控制台使设备列表膨胀到 589 条 | 功能 | 加过滤 + 单测 |
| 9 | 集成测试用 `grep telnetd` 匹配到回显的命令行（假阳性） | 测试 | 改为读 `/proc/net/tcp` 与进程表 |
| 10 | 删除 `target/` 后包 stamp 残留导致文件缺失 | 构建 | 清理 `stamp_installed` 后重建 |

> 第 5 项是**真实发生的凭据泄漏**，已按"清理 + 轮换 + 根治 + 验证"完整处置；
> 最终 `leakcheck` 在 docs/logs/output/scripts/external 与镜像内均未发现明文口令。

---

## 7. FACT / ASSUMPTION / UNVERIFIED

### 7.1 FACT（已验证事实）

1. AEOS-001 登录失败的根因是 `/etc/securetty` 缺失 + 输入时序，**不是** crypt 故障。
   证据：hash 逐字节匹配、`su` 成功、补 securetty 后 login 成功。
2. 免登录 root shell 已移除；串口需认证；`/etc/securetty` 仅含 `ttyAMA0`。
3. telnetd 在镜像中不存在（applet 未编译、无 init 脚本、无监听、无进程）。
4. SSH 未安装。
5. 安全验收 6/6、AEOS-001 回归 6/6、集成 13/13 全部通过。
6. Rust workspace 96 项单元测试全部通过。
7. 镜像内 `/etc/shadow` 仅含 `$5$` hash，明文口令在全盘 grep 中不存在。
8. 8 个 TUI 页面均可渲染并显示真实数据。
9. 性能：TUI 冷启动 20.24 ms、页面切换 p95 3.547 ms、按键 p95 3.352 ms、
   IPC p95 0.442 ms、空闲 CPU 0.00%、TUI RSS 2.45 MiB、启动 2.28 s。
10. 镜像体积相对 AEOS-001 增加 1,148 KiB，无新增共享库。
11. AEOS-001 全部交付物已备份至 `backup/aeos-001-baseline/`。
12. 未修改 Windows 系统配置、未启用虚拟化、未操作 Git。

### 7.2 ASSUMPTION（合理假设，未直接验证）

1. 真实 ARM64 硬件上性能优于 TCG 实测值（依据 TCG 为解释执行）。
2. `SO_PEERCRED` 在目标内核上行为与测试主机一致（同一 Linux UAPI）。
3. Buildroot 2026.02.3 的 `mkpasswd` 对任意 24 字符口令生成 `$5$` hash 的行为稳定。
4. QEMU `virt` 的 virtio-mmio 逆序探测行为在 QEMU 4.2 各版本一致（已在 4.2.1 验证）。
5. 镜像中 128 MiB 固定 ext4 在真实硬件上可直接使用（未在物理块设备验证）。

### 7.3 UNVERIFIED（未验证，明确列出）

1. 真实 ARM64 硬件上的所有性能绝对值。
2. SSH 认证（未启用，故未测试）。
3. 机器人功能（占位）。
4. TUI 长时间运行的内存稳定性（仅测短窗口）。
5. IPC 多客户端并发下的 p95（仅单客户端）。
6. vendor crates 与 crates.io 官方校验和的一致性（改用镜像下载）。
7. 真实人工键盘输入下"登录→TUI 可交互"的端到端体验时长
   （测的是系统侧冷启动 20.24 ms）。
8. 硬件看门狗与断电恢复未被测试。

---

## 8. AEOS-003 路线建议

| 优先级 | 方向 | 理由 |
|---|---|---|
| P0 | **真实硬件移植**（Raspberry Pi 4/5 或 RK3399） | 解除 L1，取得真实性能与稳定性数据 |
| P0 | **硬件看门狗**（WDT）+ 守护进程崩溃自恢复 | 消除 L10 |
| P1 | **用户与权限模型**：普通用户、`su`/`sudo` 策略、服务专用账户 | 消除 L5，落实最小权限 |
| P1 | 正式服务单元集（网络、日志、时间同步）+ 健康检查 | 消除 L6 |
| P1 | SSH（dropbear）+ 密钥认证 + 完整认证测试后再启用 | 消除 L2 |
| P2 | 机器人扩展：CAN/serial 设备发现、遥测 IPC 事件流 | 落地 L3 |
| P2 | 长时稳定性测试（24h soak）+ IPC 并发压测 | 消除 L7、L9 |
| P2 | 镜像精简：musl 静态链接或 `build-std` 裁剪 | 进一步压缩体积 |
| P3 | A/B 升级、只读根 + overlay | 生产可用性 |

---

## 9. 交付物索引

| 交付物 | 位置 |
|---|---|
| 安全修复报告 | [`A-security-fix-report.md`](A-security-fix-report.md) |
| 根因分析 | [`A-root-cause-analysis.md`](A-root-cause-analysis.md) |
| Rust Workspace 源码 | `aether-core/`（9 crates，含 vendor） |
| Aether Core / Device / Runtime / IPC / TUI 报告 | [`C-D-E-implementation-report.md`](C-D-E-implementation-report.md) |
| Buildroot 配置变更 | `external/`（package、overlay、defconfig） |
| 新镜像产物 | `output/images/`（Image / rootfs.ext2 / rootfs.tar） |
| 自动化测试 | `scripts/test-{security,regression,integration,performance}.py` |
| 性能基线报告 | [`F-performance-baseline.md`](F-performance-baseline.md) |
| 体积对比 | [`size-comparison.md`](size-comparison.md) |
| 文件变更清单 | [`file-manifest.md`](file-manifest.md) |
| AEOS-001 基线备份 | `backup/aeos-001-baseline/` |
| 全部运行证据 | `logs/aeos-002/` |

---

*报告生成时间：2026-12-02 20:10 (Asia/Shanghai)*
