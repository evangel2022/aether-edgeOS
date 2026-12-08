# Aether-EdgeOS — AEOS-001-VM 下一阶段建议

> 本文件仅给出建议，**未实施任何第二阶段内容**（遵循本轮「只执行 AEOS-001-VM，不提前开发其他阶段」的约束）。

---

## 1. 第一阶段完成度评估

| 目标 | 状态 | 说明 |
|---|---|---|
| AArch64 架构 | ✅ | `uname -m` = aarch64，CPU implementer 0x41，ARMv8-A |
| QEMU virt + TCG | ✅ | `-M virt -cpu cortex-a53 -accel tcg,thread=multi` |
| Buildroot BR2_EXTERNAL | ✅ | `external/` 外部树，与上游源码完全隔离 |
| Linux LTS | ✅ | 6.18.66（当前 LTS 分支，未 EOL） |
| BusyBox RootFS | ✅ | BusyBox 1.37.0 init + ash，ext4 128 MB |
| 系统镜像 + 启动脚本 | ✅ | `Image` / `rootfs.ext4` / `scripts/run-qemu.sh` |
| 六项虚拟机验证 | ✅ | 6/6 PASS，证据与串口记录留档 |

---

## 2. 技术债与技术风险

按优先级排序，前 3 项建议在第二阶段开工前处理。

### 🔴 高优先级

| # | 问题 | 影响 | 建议 |
|---|---|---|---|
| 1 | **控制台为免登录 root shell** | 任何能连上串口/控制台者即得 root | 见 §3.1：恢复认证登录，或至少限制控制台访问 |
| 2 | **构建目录在 WSL 原生 ext4，不在项目盘** | 新机器/清理 WSL 后需重新全量构建（~30 min） | 见 §3.2：缓存预热与可复现构建 |
| 3 | **构建工作区未纳入版本管理** | 无 Git，改动追溯依赖本清单与日志 | 建立 Git 仓库（本轮按约束未执行 commit/push） |

### 🟡 中优先级

| # | 问题 | 建议 |
|---|---|---|
| 4 | 未生成 `bblayers` 式工具链 SDK | 如需应用开发，用 `make sdk` 产出交叉工具链 SDK |
| 5 | 内核配置为手工精简集，未做 `olddefconfig` 基线对比 | 用 `linux-update-defconfig` 固化，并纳入配置漂移检查 |
| 6 | 仅 ext4 镜像，无 A/B 或只读根方案 | 视第二阶段目标引入 overlayfs 或双分区 |
| 7 | 日志 `build.log` 达 30 MB | 后续可加 `BR2_TERM_NO_COLOR` + 分级日志 |

### 🟢 低优先级

| # | 问题 |
|---|---|
| 8 | `scripts/validate.sh`（早期 shell 版）已被 `validate.py` 取代，可删除 |
| 9 | 未做启动耗时基准（当前 TCG 下约 5–8 s 到 shell） |
| 10 | 未启用 `BR2_INIT_SYSTEMD`（第一阶段刻意选择 BusyBox init） |

---

## 3. 建议的下一阶段方向

### 3.1 安全与登录加固（建议作为 AEOS-002 的首要项）

当前免登录控制台是第一阶段的有意取舍。建议 AEOS-002 解决：

1. **定位 BusyBox `login` 拒绝 SHA-256 口令的真实原因**
   - 已知事实：`su` 用同一口令可成功；`cryptpw -m sha256` 在 guest 内可正常生成校验值；host 侧 `crypt.crypt()` 验证该 hash 为真。
   - 待验证方向：`CONFIG_FEATURE_SUID_CONFIG`（`/etc/busybox.conf`）与 `FEATURE_SUID` 对 `login` 的交互；`USE_BB_CRYPT` 与 glibc `libcrypt` 的符号冲突；`/etc/login.defs` 缺失场景下 `login` 的降级路径。
   - 备选：改用 `dropbear` + 禁用以太网到控制台的映射，或引入 `shadow` 包提供的独立 `login`。
2. **恢复 `BR2_TARGET_GENERIC_ROOT_PASSWD`**，并验证串口与 SSH 双通道认证。
3. 关闭不必要的网络服务（当前镜像默认启动了 `telnetd`、`ifplugd`、`crond`）。
4. 引入只读根 + overlay，减少运行时受影响面。

### 3.2 可复现构建与工程化

1. **配置固化**：以 `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` 为唯一真源，配合 `linux.config.generated` / `busybox.config.generated` 做漂移检测。
2. **下载缓存预热**：将 `output/dl`（Buildroot 下载缓存）或 `.dl` 内的 tarball 保留并校验 SHA256，使重建不依赖网络。
3. **构建工作区策略化**：当前因 9p 性能（~98×）在原生 ext4 构建。建议固化 `scripts/build.sh` 的「原生构建 + 回同步」流程，并增加 `--clean` / `--resume` 参数。
4. **CI 化**：把 `scripts/validate.py` 接入流水线，以 `logs/validation-result.json` 作为门禁依据（已输出 `overall` 字段）。
5. **建立 Git 仓库**（本轮按约束未执行）。

### 3.3 平台能力演进（AEOS-003 及以后）

| 方向 | 说明 |
|---|---|
| 系统服务管理 | 视需求从 BusyBox init 迁移到 systemd 或 runit |
| 存储 | 增加第二分区、`/data` 持久化、A/B 升级槽位 |
| 网络 | 增加 `iptables`/`nftables`、静态 IP 配置、DNS 解析验证 |
| 可观测性 | 收集 `dmesg` 到文件、引入 `syslog-ng` 或远程日志 |
| 应用运行时 | 引入 C/C++ 应用 SDK（`make sdk`），或按需引入容器运行时 |
| 测试扩展 | 增加启动耗时基准、内存压力、文件系统一致性（`e2fsck -fn`）回归 |

---

## 4. 建议的 AEOS-002 验收清单（草案）

- [ ] root 登录认证在串口与网络两种通道下均可用，且口令不可为空
- [ ] 默认关闭 `telnetd`；SSH（如引入）使用密钥认证
- [ ] `reboot` / `poweroff` / `shutdown` 行为与 systemd-free init 一致且可脚本化
- [ ] 启动到可用 shell < 10 s（TCG，2 vCPU / 512 MB）
- [ ] 构建可从 GitHub/内网镜像离线复现（下载缓存命中率 100%）
- [ ] `scripts/validate.py` 扩展为 10 项以上检查并纳入回归门禁
- [ ] 文档化「native ext4 构建 + 回同步」流程，新人可按文档一次成功

---

## 5. 已知限制（供后续阶段参考）

1. **QEMU virt 的 virtio-mmio 逆序探测**：`-device virtio-blk-device` 按命令行**逆序**分配 `/dev/vdX`，根盘必须最后声明。脚本中已加注释，修改 QEMU 参数时务必保留该顺序。
2. **Ubuntu QEMU 4.2 缺 `efi-virtio.rom`**：`virtio-net-pci` 会直接启动失败；应始终使用 `virtio-net-device`（MMIO）+ `-display none`。
3. **BusyBox `ip` 遮蔽 iproute2**：`CONFIG_FEATURE_PREFER_APPLETS=y` 时，`ip -br` 等扩展语法不可用；可用 `ifconfig` / `/proc` / `/sys` 替代，或调整 BusyBox 配置。
4. **9p 性能**：任何在 `/mnt/e` 上直接执行的全量构建都会极其缓慢，且 `savedefconfig` 等原子写在 9p 上会静默失败。

---

*生成时间：2026-12-02 06:26 (Asia/Shanghai)*
