# AEOS-003-C3-BATCH1 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 采集日期 | **2026-12-07** |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-003-c3-batch1\` |
| Robotics 构建区 | `/root/aeos-c3-robotics`（WSL ext4） |
| ROS 交叉构建区 | `/root/aeos-c0-batch1/c3_ws` |
| 报告目录 | `E:\OS\aether-edgeOS\docs\aeos-003-c3\` |

---

## 1. 工作区映射

| 用途 | Windows | WSL |
|---|---|---|
| 证据/源码/脚本 | `E:\OS\aether-edgeOS\work\aeos-003-c3-batch1\` | `/mnt/e/.../work/aeos-003-c3-batch1` |
| **Robotics 构建** | （不使用） | **`/root/aeos-c3-robotics`** |
| ROS 交叉构建 | （不使用） | `/root/aeos-c0-batch1/c3_ws` |
| 下载缓存 | — | `/root/aeos-build/buildroot/dl` |
| QEMU 测试磁盘 | — | `/root/c3-qemu-disk.ext2`（副本） |

---

## 2. 版本固定

### 2.1 新增克隆（全部匹配 C1-1 锁定）

| 仓库 | commit |
|---|---|
| `ros2/common_interfaces` | **`ea081d8a282f08f4df5f93527c3248674aed954b`** |
| `ros2/unique_identifier_msgs` | **`b4779af6b3d3c45e710802a0e7f86113da281ae8`** |
| `ros-tooling/libstatistics_collector` | `7ce1d52494c5` |

### 2.2 复用（C1-1 锁定，未变）

| 仓库 | commit |
|---|---|
| `ros2/rclcpp` | `0087b0db057cdb35ff97c1fc994bae660921c8e1` |
| `ros2/rcl` | `714150423b6d3ad61ea3d857638b80679c56bdea` |
| `ros2/rcl_interfaces` | `b90e36e4adf5ed878efa2f365a84798f782618cd` |
| `ros2/rosidl_defaults` | `1c730458cbee50e2941f67e441e0fd5a3d3c7e6b` |
| `ros2/rmw_fastrtps` | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` |

**版本零漂移。**

---

## 3. 证据文件清单

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 开工前 181 行快照 |
| `evidence/C3-preflight.txt` | 只读环境盘点 |
| `evidence/C3-1-clone.log` | 克隆记录与 commit 校验 |
| `evidence/C3-1-package-inventory.txt` | 包清单 |
| `evidence/C3-1-build.log` | 9 轮迭代日志 |
| `evidence/C3-1-build.log.build` | **最终成功构建日志（48 包 rc=0）** |
| `evidence/C3-1-artifacts.txt` | 100 个库架构核验 |
| `evidence/C3-2-ros-staging.txt` | ROS 暂存树构建 |
| `evidence/C3-2-demo-build.log` | 演示节点交叉编译 |
| `evidence/C3-3-config-change.txt` | 配置变更与 diff |
| `evidence/C3-3-ros-overlay.txt` | overlay 内容 |
| `evidence/C3-3-strip.txt` | strip 前后对比 |
| `evidence/C3-3-robotics-build.log` | Robotics 全量构建 |
| `evidence/C3-3-robotics-rootfs-rebuild.log` | rootfs 重打包 |
| `evidence/C3-3-image-verify.txt` | 镜像内容验证 |
| `evidence/C3-3-size-report.txt` | 体积明细 |
| **`evidence/C3-4-qemu-serial.log`** | **QEMU 完整串口日志（TX/RX 全部记录）** |
| **`evidence/C3-4-qemu-console.log`** | **12 项断言日志** |
| `evidence/C3-4-edge-serial.log` | Edge Edition 验证 |
| `evidence/C3-license-sbom.txt` | 55 包许可证清单 |
| `evidence/C3-baseline-integrity.txt` | 基线比对 |
| `evidence/defconfig-backup/*.pre-C3.bak` | Edge defconfig 备份（0444） |
| `evidence/scaffold-backup/build.sh.pre-C3` | build.sh 备份（0444） |

---

## 4. 产物

### 4.1 Robotics 镜像

| 文件 | SHA256 |
|---|---|
| `Image` | `4caf9ca3101ab103cadad06edf7f6a760f6e11d71c918ed0e4d97edfbd69571c` |
| `rootfs.ext2`（最新） | `dfed9f168c58b3fd5b4f682e72d7cadcc3dcf305d68a2ec8af708948777cf589` |
| `rootfs.tar` | 41,000,960 B |

位置：`/root/aeos-c3-robotics/output/images/`（**独立目录，未覆盖任何历史产物**）

### 4.2 ROS 运行时（100 个 AArch64 库）

位于 `external/board/aether-edgeos/rootfs-overlay-ros/opt/ros/lyrical/`：

```
lib/     100 个 AArch64 .so（10.4 MiB，已 strip）
share/   55 个包元数据 + msg 定义 + ament index
bin/     aether_talker, aether_listener, rcl_probe, rmw_probe
setup.bash
```

### 4.3 演示节点源码

| 文件 | 作用 |
|---|---|
| `src/aether_talker.cpp` | 最小 rclcpp 发布者 |
| `src/aether_listener.cpp` | 最小 rclcpp 订阅者 |
| `src/rcl_probe.c` | rcl C API 探针（node 创建） |
| `src/rmw_probe.cpp` | RMW 插件 `dlopen` 探针 |
| `src/e2e_test.sh` | guest 内 E2E 测试 |
| `src/stability_test.sh` | guest 内稳定性测试 |
| `qemu_driver.py` | QEMU 测试驱动 |
| `qemu_edge.py` | Edge Edition 验证驱动 |

---

## 5. 关键证据摘录

### 5.1 RMW 插件加载（来自 `C3-4-qemu-serial.log`）

```
AETHER_RMW_DLOPEN_OK librmw_fastrtps_cpp.so
AETHER_RMW_SYMBOL rmw_init                           OK
AETHER_RMW_SYMBOL rmw_create_node                    OK
AETHER_RMW_SYMBOL rmw_create_publisher               OK
AETHER_RMW_SYMBOL rmw_create_subscription            OK
AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp
AETHER_RMW_PROBE_OK missing=0
```

### 5.2 Node 创建

```
AETHER_RCL_INIT rc=0
AETHER_RCL_INIT_OK
AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp
AETHER_RCL_NODE_INIT rc=0
AETHER_RCL_NODE_OK name=aether_c_node
AETHER_RCL_SHUTDOWN rc=0
```

### 5.3 Node/Topic 通信

```
E2E_TX_COUNT=10
E2E_RX_COUNT=10
E2E_RESULT=PASS
```

Talker 输出 `AETHER_TX 1 aether-payload-1` … `AETHER_TX 10 aether-payload-10`
Listener 输出 `AETHER_RX 1 aether-payload-1` … `AETHER_RX 10 aether-payload-10`

### 5.4 稳定性（ROS 故障隔离）

```
STAB_AETHERD_BEFORE=127
STAB_AETHERD_AFTER=127
STAB_SIGKILL_ISOLATION=PASS
STAB_ROUNDS_OK=5
STAB_REPEATED=PASS
STAB_AETHERD_FINAL=127
STAB_AETHERD_HEALTHY=PASS
STAB_IPC_SOCKET=aetherd.sock,
STAB_RESULT=PASS
```

### 5.5 Edge Edition 边界

```
NO_OPT_ROS
0
0
NO_ROSRUNTIME
```

---

## 6. 基线保护证明

| 类别 | 结果 |
|---|---|
| `output/images/Image` | **UNCHANGED** |
| `output/images/rootfs.ext2` | **UNCHANGED** |
| `output/images/rootfs.tar` | **UNCHANGED** |
| `sha256sum -c SHA256SUMS` | **OK / OK** |
| C1 验证镜像 | **UNCHANGED** |
| C2 验证镜像（Image + rootfs.tar） | **UNCHANGED** |
| linux.config / busybox.config | **UNCHANGED** |
| post-build.sh / post-image.sh | **UNCHANGED** |
| **Edge defconfig** | **UNCHANGED** |
| Rust workspace（31 文件） | **UNCHANGED** |
| 既有 BR2_EXTERNAL 包 | **0 变更** |
| **历史报告（59 份）** | **0 修改** |
| Git | 无 `.git`，**无写操作** |

---

## 7. 本轮授权变更

| 路径 | 变更 |
|---|---|
| `external/configs/aether_edgeos_qemu_aarch64_virt_robotics_defconfig` | **新增** |
| `external/board/aether-edgeos/rootfs-overlay-ros/` | **新增**（617 文件） |
| `scripts/build.sh` | **修改**（+`AEOS_DEFCONFIG`，默认行为不变，已备份） |
| `docs/aeos-003-c3/` | **新增** 10 份报告 |
| `work/aeos-003-c3-batch1/` | **新增** 工作区 |

---

## 8. 复现命令

```bash
# 1) 脱敏自检（必须通过）
bash /mnt/e/OS/aether-edgeOS/scripts/root-credential.sh --selftest

# 2) 构建 Robotics Edition（经唯一正式入口）
export AETHER_CARGO_HOME=/home/user/.cargo
export AETHER_RUSTUP_HOME=/home/user/.rustup
export AEOS_WS=/root/aeos-c3-robotics
export BR2_DL_DIR=/root/aeos-build/buildroot/dl
export AEOS_DEFCONFIG=aether_edgeos_qemu_aarch64_virt_robotics_defconfig
bash /mnt/e/OS/aether-edgeOS/scripts/build.sh --reconfigure

# 3) QEMU 端到端测试（12 项）
cp -f /root/aeos-c3-robotics/output/images/rootfs.ext2 /root/c3-qemu-disk.ext2
python3 /mnt/e/OS/aether-edgeOS/work/aeos-003-c3-batch1/qemu_driver.py /tmp/c3.log
# 期望: PASS 12 / 12

# 4) Edge Edition 边界验证
cp -f /root/aeos-c2-verify/output/images/rootfs.ext2 /root/c3-edge-disk.ext2
python3 /mnt/e/OS/aether-edgeOS/work/aeos-003-c3-batch1/qemu_edge.py /tmp/edge.log
# 期望: PASS 4 / 4

# 5) 正式镜像未变
cd /mnt/e/OS/aether-edgeOS/output/images && sha256sum -c SHA256SUMS
```

---

## 9. 未能提供的证据（明确说明）

| # | 缺失项 | 原因 | 状态 |
|---|---|---|---|
| M1 | **非 root 运行的 ROS 验证** | 镜像仅 root 账户；修改账户需单独授权 | **NOT_TESTED** |
| M2 | 真实 ARM64 硬件验证 | 无硬件 | **未声称** |
| M3 | DDS 延迟 / 吞吐 / soak | 不在本批次范围 | **未测** |
| M4 | cgroups 资源隔离 | 任务书禁止修改 | **未解决** |
| M5 | 跨设备网络通信 | 本批次为单机 loopback | **未测** |
| M6 | Cyclone DDS 源码级许可证 | 未引入本批次 | **TO_VERIFY** |
| M7 | 标准格式 SBOM（SPDX/CycloneDX） | 仅人工可读清单 | **待办** |

---

## 10. 隔离性与合规

| 要求 | 遵守 |
|---|---|
| 独立构建输出不覆盖历史产物 | ✅ |
| 使用 WSL 原生 ext4 | ✅ |
| 使用 `scripts/build.sh` | ✅ |
| 使用 `aeos_run_redacted` | ✅ |
| fail-closed 构建机制 | ✅ |
| 禁止裸 make 绕过脱敏 | ✅ |
| 禁止 Git commit/push/remote/Release | ✅ |
| 未修改账户 / UID / GID | ✅ |
| 未修改 `/run/aether` 权限 | ✅ |
| 未修改 IPC 服务端 | ✅ |
| 未修改 Aether Core | ✅ |
| 未修改内核 cgroups 配置 | ✅ |
| 未声称资源隔离已解决 | ✅ |
| 未以 root 成功替代非 root 验收 | ✅（已明确标注为构建验证路径） |

---

*证据清单结束。所有 FACT 可通过 §8 命令复现。
全部运行结果来自 QEMU ARM64 TCG，非真实硬件。*
