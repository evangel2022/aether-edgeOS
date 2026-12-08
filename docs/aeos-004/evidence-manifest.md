# AEOS-004-BATCH1 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 采集日期 | **2026-12-07** |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-004\` |
| Robotics 工作区 | `/root/aeos-004-robotics` |
| Edge 工作区 | `/root/aeos-004-edge` |
| 报告目录 | `E:\OS\aether-edgeOS\docs\aeos-004\` |

---

## 1. 构建产物

### 1.1 Robotics Edition

| 文件 | 值 |
|---|---|
| `Image` | `1fdcbf774c47f1fac5bc20c3c2aec20385b3f20e7e5ac4eb6db55d46fb54ebb5` |
| `rootfs.ext2` | 多次重建，最终见 `/root/aeos-004-robotics/output/images/` |
| `rootfs.tar` | 41,953,280 B |
| gzip | 14,062,812 B |

### 1.2 Edge Edition

| 文件 | 值 |
|---|---|
| `Image` | `17b8dd91dd720786dcf13b92d8dd6d567159af0d14bff93c49206ce37822dd3a` |
| `rootfs.ext2` | `70bc18bdaa96965fcc320ed8d0755f9583dd777c10e457c6a52dacfeacb291ec` |
| `rootfs.tar` | 27,781,120 B |
| gzip | 10,648,217 B |

> 两镜像均在**独立工作区**构建，未覆盖 AEOS-001/002、C1、C2、C3 产物。

---

## 2. 证据文件清单

### 2.1 基线

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 开工前 790 行快照（64 份报告 + 全部受保护文件） |
| `evidence/004-baseline-integrity.txt` | 收工后完整比对 |
| `evidence/004-survey.txt` | 只读能力核查（B2/B3 前置） |

### 2.2 A — 许可证与 SBOM

| 文件 | 内容 |
|---|---|
| `evidence/004A-component-inventory.txt` | 从镜像提取的 51 包 + 许可证声明 |
| `evidence/004A-license-sources.txt` | 许可证源文件定位（含缺口） |
| `evidence/004A-license-sources2.txt` | 缺口修复（std_msgs / libyaml / console_bridge） |
| `evidence/004A-license-final.txt` | **覆盖率 100% 验证** |
| `evidence/004A-final-tree.txt` | 最终许可证树（69 文件） |
| `evidence/C3-license-sbom.txt` | SPDX 归属映射 |

### 2.3 B — 非 root Runtime / IPC

| 文件 | 内容 |
|---|---|
| `evidence/004B-account-design.txt` | UID/GID 选型与理由 |
| `evidence/004B-ipc-design.txt` | 威胁分析与授权设计 |
| `evidence/004B-rust-build.log` | **Rust 构建 + 26 个单测结果** |
| `evidence/004-qemu-serial.log` | **QEMU 主回归完整日志（29/29）** |

### 2.4 C — cgroups

| 文件 | 内容 |
|---|---|
| `evidence/004-qemu-limits.log` | 资源限制测试（含 CPU 节流多轮） |
| `evidence/004-qemu-cleanup.log` | 清理与内存跟踪 |
| `evidence/004-qemu-mem2.log` | 内存测量 |

### 2.5 集成

| 文件 | 内容 |
|---|---|
| `evidence/004-edition-boundary.txt` | **Edge vs Robotics 静态比对** |
| `evidence/004-qemu-edge.log` | **Edge Edition 启动验证** |
| `evidence/004-qemu-rss.log` | 非 root 节点 RSS（26,284 kB） |
| `evidence/004-size-report.txt` | 体积明细 |
| `evidence/004-integrated-build.log` | Robotics 集成构建 |
| `evidence/004-edge-build.log` | Edge 构建 |
| `evidence/004-rootfs-rebuild.log` | rootfs 重打包 |

### 2.6 备份

| 文件 | 内容 |
|---|---|
| `evidence/scaffold-backup/root-credential.sh.pre-004` | 脚手架（0444） |
| `evidence/scaffold-backup/linux.config.pre-004` | 内核配置（0444） |
| `evidence/scaffold-backup/S45aetherd.pre-004` | 初始化脚本（0444） |
| `evidence/scaffold-backup/robotics_defconfig.pre-004` | Robotics defconfig（0444） |
| `evidence/scaffold-backup/server.rs.pre-004` | IPC 源文件（0444） |

---

## 3. 关键证据摘录

### 3.1 非 root 通信（QEMU 串口日志）

```
=== SECTION 5: ROS runs UNPRIVILEGED, plugin loads, node created ===
INFO ros_user_ids uid=1000 gid=1000
PASS ros_process_uid=1000
PASS ros_process_not_root
PASS rmw_plugin_dlopen_nonroot
PASS rmw_probe_ok_nonroot
PASS rcl_node_created_nonroot
=== SECTION 6: PUB/SUB communication as ros user ===
INFO e2e tx=8 rx=8
    E2E_WHOAMI uid=1000 gid=1000
    E2E_TX_COUNT=8
    E2E_RX_COUNT=8
PASS publisher_sent=8
PASS subscriber_received=8
```

### 3.2 权限边界

```
PASS run_aether_perm=drwxrwx--- root:ros
PASS run_aether_not_world
PASS wwwdata_cannot_reach_socket
PASS wwwdata_cannot_traverse
PASS nobody_cannot_traverse
PASS ros_uid_is_not_0_privileged_gate_denies
```

### 3.3 资源限制

```
PASS cgroup2_unified
INFO controllers=cpuset cpu io memory pids
PASS iface_cpu.max=20000 100000
PASS iface_memory.max=134217728
PASS iface_pids.max=256
INFO proc_cgroup=0::/aether-ros
PASS node_in_aether_ros_cgroup
PASS cpu_throttling_observed (nr_throttled 962 -> 1041)
PASS memory_accounting_tracks_allocation (659456 -> 61214720)
PASS core_survives_ros_sigkill pid=128
PASS cgroup_clean_after_natural_exit
PASS cgroup_clean_after_sigkill (left=0)
```

### 3.4 Rust 单测（26 通过）

```
test server::tests::ros_runtime_is_not_privileged_but_may_read ... ok
test server::tests::ros_runtime_with_wrong_gid_is_refused_entirely ... ok
test server::tests::foreign_uid_with_ros_gid_is_refused_privileged ... ok
test server::tests::nobody_and_wwwdata_are_refused ... ok
test server::tests::privileged_methods_remain_root_only ... ok
test server::tests::root_with_ros_gid_is_still_privileged ... ok
test server::tests::root_is_privileged_and_may_use_readonly ... ok
test result: ok. 21 passed; 0 failed
（aetherd: 5 passed）
```

### 3.5 Edition 边界

```
  /opt/ros/lyrical (any file)     edge=0     robotics=703
  ros in /etc/passwd              edge=0     robotics=1
  S46cgroupros init script        edge=0     robotics=1
  THIRD-PARTY-NOTICES.txt         edge=1     robotics=1
  system licenses                 edge=20    robotics=20
  aetherd                         edge=1     robotics=1
VERDICT: PASS
```

---

## 4. 基线保护证明

| 类别 | 结果 |
|---|---|
| `output/images/Image` / `rootfs.ext2` / `rootfs.tar` | **UNCHANGED** |
| `sha256sum -c SHA256SUMS` | **OK / OK** |
| C1 / C2 / C3 镜像 | **UNCHANGED** |
| Edge defconfig、busybox.config、板级脚本 | **UNCHANGED** |
| 既有 BR2_EXTERNAL 包 | **0 变更** |
| **历史报告（64 份）** | **0 修改** |
| Git | 无 `.git`，**无写操作** |

---

## 5. 复现命令

```bash
# ── 构建 ───────────────────────────────────────────────
export AETHER_CARGO_HOME=/root/.cargo
export AETHER_RUSTUP_HOME=/home/user/.rustup
export BR2_DL_DIR=/root/aeos-build/buildroot/dl

# Robotics
export AEOS_WS=/root/aeos-004-robotics
export AEOS_DEFCONFIG=aether_edgeos_qemu_aarch64_virt_robotics_defconfig
bash scripts/build.sh --reconfigure

# Edge（默认 defconfig）
export AEOS_WS=/root/aeos-004-edge
unset AEOS_DEFCONFIG
bash scripts/build.sh --reconfigure

# ── 回归测试 ───────────────────────────────────────────
cp -f /root/aeos-004-robotics/output/images/rootfs.ext2 /root/004-qemu-disk.ext2

# 主回归 29 项
python3 work/aeos-004/qemu_regression.py /tmp/reg.log
# 期望 REGRESSION_RESULT=PASS failures=0

# 资源限制 15 项
AEOS_SUITE=work/aeos-004/src/limits_test.sh \
  python3 work/aeos-004/qemu_regression.py /tmp/lim.log

# 清理与内存 3 项
AEOS_SUITE=external/board/aether-edgeos/rootfs-overlay-ros/opt/ros/lyrical/cleanup_probe.sh \
  python3 work/aeos-004/qemu_regression.py /tmp/cln.log

# Edge 边界
cp -f /root/aeos-004-edge/output/images/rootfs.ext2 /root/004-edge-disk.ext2
python3 work/aeos-004/qemu_edge2.py /tmp/edge.log
# 期望 EDGE_RESULT=PASS

# ── 静态校验 ───────────────────────────────────────────
bash work/aeos-004/edition-boundary2.sh    # VERDICT: PASS
bash work/aeos-004/integrity.sh            # 基线零变更
bash work/aeos-004/size-report2.sh         # 体积
```

---

## 6. 未能提供的证据

| # | 缺失项 | 原因 | 状态 |
|---|---|---|---|
| M1 | 真实 ARM64 硬件验证 | 无硬件 | **未声称** |
| M2 | pids.max 超限拒绝 | 峰值 71 < 256 | **未实测** |
| M3 | memory.max OOM kill | 60MB < 128MB | **未实测** |
| M4 | TUI 交互式按键 | 仅验证二进制可执行 | **未测** |
| M5 | 长时间 soak | 单次运行 | **未做** |
| M6 | DDS 延迟/吞吐数值 | 不在本批次范围 | **未测** |
| M7 | 项目自身许可证 | 项目方未声明 | **TO_VERIFY** |
| M8 | GPL 源码提供方案 | 需发布流程决策 | **TO_VERIFY** |

---

## 7. 隔离性与合规

| 要求 | 遵守 |
|---|---|
| WSL ext4 工作区构建 | ✅ |
| 使用 `scripts/build.sh` | ✅ |
| 使用 `aeos_run_redacted` | ✅ |
| fail-closed 脱敏机制 | ✅（每次构建前自检） |
| 凭据不在 argv/历史/日志/临时文件 | ✅（`ros` 账户密码为 `*`） |
| 不覆盖 AEOS-001/002/C1/C2/C3 产物 | ✅ |
| 同步回项目目录 | ✅（docs/、work/） |
| 不修改 Windows 主机配置 | ✅ |
| 不启用 Hyper-V / WSL 新功能 | ✅ |
| 不执行 Git commit/push/remote/Release | ✅ |
| Edge 与 Robotics 可区分 | ✅（配置、组件、镜像三重区分） |

---

*证据清单结束。全部运行结果为 QEMU ARM64 TCG 模拟。*
