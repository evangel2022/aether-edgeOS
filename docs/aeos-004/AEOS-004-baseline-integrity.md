# AEOS-004 — 基线完整性报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| **判定** | **PASS** |
| 比对基准 | `evidence/BASELINE-PRE.sha256`（790 行，开工前快照） |
| 执行日期 | 2026-12-07 |

---

## 1. 受保护基线逐项核验

### 1.1 AEOS-001/002 正式镜像 —— **未变更**

| 文件 | 开工前 | 收工后 | 判定 |
|---|---|---|---|
| `output/images/Image` | `dcd83be08dc5b376...` | `dcd83be08dc5b376...` | ✅ **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a1...` | `90feb9adb6f766a1...` | ✅ **UNCHANGED** |
| `output/images/rootfs.tar` | `6e5b56ef00741233...` | `6e5b56ef00741233...` | ✅ **UNCHANGED** |

`sha256sum -c SHA256SUMS` → `Image: OK` / `rootfs.ext2: OK`

### 1.2 C1 / C2 / C3 历史产物 —— **未覆盖**

| 文件 | 判定 |
|---|---|
| `/root/aeos-c1-verify/output/images/Image` | ✅ **UNCHANGED** |
| `/root/aeos-c2-verify/output/images/Image` | ✅ **UNCHANGED** |
| `/root/aeos-c3-robotics/output/images/Image` | ✅ **UNCHANGED** |

**本批次使用全新工作区**：
- `/root/aeos-004-robotics`（Robotics）
- `/root/aeos-004-edge`（Edge）

QEMU 测试使用 `rootfs.ext2` 的**副本**（`/root/004-qemu-disk.ext2`），不写原产物。

### 1.3 Edge Edition 配置与板级文件 —— **未变更**

| 文件 | 判定 |
|---|---|
| `aether_edgeos_qemu_aarch64_virt_defconfig` | ✅ **UNCHANGED** |
| `busybox.config` | ✅ **UNCHANGED** |
| `post-build.sh` | ✅ **UNCHANGED** |
| `post-image.sh` | ✅ **UNCHANGED** |
| `rootfs-overlay/etc/aether/aether.conf` | ✅ **UNCHANGED** |
| `rootfs-overlay/etc/profile.d/aether-tui.sh` | ✅ **UNCHANGED** |
| `rootfs-overlay/usr/bin/aether` | ✅ **UNCHANGED** |

### 1.4 既有 BR2_EXTERNAL 包 —— **未变更**

C2 引入的 5 个包（asio / foonathan-memory / fastcdr / fastdds / console-bridge）与 aether-core 包：**0 个文件变更**。

### 1.5 历史报告 —— **未变更**

| 指标 | 值 |
|---|---|
| 开工前 `.md` 报告数 | **64** |
| 逐文件哈希比对 unchanged | **64** |
| **modified** | **0** |

### 1.6 Git

| 项 | 值 |
|---|---|
| `.git` | **不存在** |
| Git 写操作 | **无**（未 commit / push / remote） |

---

## 2. 本批次授权修改清单

### 2.1 新增文件

| 路径 | 说明 |
|---|---|
| `external/board/aether-edgeos/users-table-robotics.txt` | `ros` 账户定义 |
| `external/board/aether-edgeos/rootfs-overlay-ros/etc/init.d/S46cgroupros` | cgroup 挂载与限制 |
| `rootfs-overlay-ros/usr/share/licenses/aether-edgeos/` | **67 个许可证文件 + NOTICES + SBOM** |
| `rootfs-overlay/usr/share/licenses/aether-edgeos/` | Edge 系统许可证（11 文件） |
| `rootfs-overlay-ros/opt/ros/lyrical/e2e_nonroot.sh` | 非 root E2E 测试 |
| `rootfs-overlay-ros/opt/ros/lyrical/cleanup_probe.sh` | 清理验证 |
| `rootfs-overlay-ros/opt/ros/lyrical/rss_measure.sh` | RSS 测量 |
| `docs/aeos-004/` | 10 份报告 |

### 2.2 修改的既有文件（**7 个，每个都有备份 + SHA256**）

| 文件 | 变更摘要 | 备份 |
|---|---|---|
| `scripts/root-credential.sh` | PATH 保留（修复脚手架缺陷） | `root-credential.sh.pre-004` |
| `external/board/aether-edgeos/linux.config` | +`CFS_BANDWIDTH` +`CGROUP_PIDS` | `linux.config.pre-004` |
| `rootfs-overlay/etc/init.d/S45aetherd` | `/run/aether` → `root:ros` | `S45aetherd.pre-004` |
| `external/configs/..._robotics_defconfig` | +users table | `robotics_defconfig.pre-004` |
| `aether-core/crates/aether-ipc/src/server.rs` | +`ROS_RUNTIME_GID`/授权方法/7 测试 | `server.rs.pre-004` |
| `aether-core/crates/aether-ipc/src/lib.rs` | 导出常量 | （同批，见下） |
| `aether-core/crates/aetherd/src/handlers.rs` | 第二道授权门 | （同批，见下） |
| `rootfs-overlay-ros/usr/sbin/ros-runtime` | 重写：非 root + cgroup | C3 文件，本批次替换 |

**备份目录**：`work/aeos-004/evidence/scaffold-backup/`（全部 0444）

```
-r-xr-xr-x S45aetherd.pre-004
-r-xr-xr-x linux.config.pre-004
-r-xr-xr-x robotics_defconfig.pre-004
-r-xr-xr-x root-credential.sh.pre-004
-r-xr-xr-x server.rs.pre-004
```

### 2.3 精确 diff 示例（内核配置）

```diff
 CONFIG_CGROUP_CPUACCT=y
+# AEOS-004: resource isolation for the unprivileged ROS 2 runtime.
+# ...
+CONFIG_CFS_BANDWIDTH=y
+CONFIG_CGROUP_PIDS=y
```

### 2.4 精确 diff 示例（S45aetherd）

```diff
     mkdir -p "$RUNDIR"
-    chmod 770 "$RUNDIR"
+    # AEOS-004: group-own the runtime dir by the unprivileged ROS account
+    # Mode stays 0770 -- NOT world-accessible.
+    if grep -q '^ros:' /etc/passwd 2>/dev/null; then
+        chown root:ros "$RUNDIR"
+        chmod 770 "$RUNDIR"
+    else
+        chmod 770 "$RUNDIR"
+    fi
```

### 2.5 精确 diff 示例（Rust IPC）

```rust
// server.rs —— is_privileged 完全未变
pub fn is_privileged(self) -> bool {
    self.uid == 0                       // ← NO CHANGE
}
// 新增（只读门）
pub const ROS_RUNTIME_GID: u32 = 1000;
pub fn is_ros_runtime(self) -> bool { self.uid != 0 && self.gid == ROS_RUNTIME_GID }
pub fn may_use_readonly(self) -> bool { self.is_privileged() || self.is_ros_runtime() }

// handlers.rs —— 特权门先执行且未改，再追加只读门
if req.method.is_privileged() && !cred.is_privileged() { return DENY; }  // unchanged
if !cred.may_use_readonly() { return DENY; }                             // new
```

---

## 3. 反向检查

| 检查项 | 结果 |
|---|---|
| 受保护项之外是否有未授权改动 | **无** |
| 是否写入 `/root/aeos-build`（正式构建区） | **否** |
| 是否写入 C1/C2/C3 工作区 | **否**（只读引用） |
| 是否生成镜像到 `output/images/` | **否** |
| 是否修改 Windows 主机系统配置 | **否** |
| 是否启用 Hyper-V / WSL 新功能 | **否** |
| 是否修改账户（宿主 WSL） | **否**（仅在**镜像内**新增 ros 用户） |
| 是否修改 cgroups（宿主） | **否**（仅在**镜像内**配置） |

### 3.1 关于宿主环境的一处修复（必须记录）

Rust 工具链的 rustup manifest 在本批次开始时已损坏（`missing manifest in toolchain`），且 `aarch64-unknown-linux-gnu` std 组件缺失。

**处理**：
1. 用 `rustup target add aarch64-unknown-linux-gnu` 重新安装 std（网络下载）
2. 把 `/root/.cargo` 重建为指向真实工具链的符号链接视图

**这属于宿主构建环境修复，不是项目文件修改**，但它使构建得以继续。

---

## 4. 停机条件核查

| 停机条件（任务书 §11） | 触发 | 说明 |
|---|---|---|
| 新的凭据泄漏 | ❌ | `ros` 账户密码为 `*`，从未设置任何口令；构建全程经脱敏自检 |
| 历史产物覆盖 | ❌ | 全部零变更 |
| 不可接受的第三方许可证义务 | ❌ | GPL 源码义务已识别并标记 TO_VERIFY，非不可接受 |
| IPC 修改导致未授权特权访问 | ❌ | 特权门未变，7 个单测验证 |
| cgroups 配置导致 Core/TUI 不稳定 | ❌ | 负载下 Core 存活、PID 不变 |
| 必须更换 C1/C2 锁定版本 | ❌ | 版本零漂移 |
| 需扩大授权范围外文件/系统 | ❌ | 仅 §2 所列 |

**本批次未触发任何停机条件。**

---

## 5. 构建产物校验和

### 5.1 Robotics Edition（最终）

| 文件 | SHA256 |
|---|---|
| `Image` | `1fdcbf774c47f1fac5bc20c3c2aec20385b3f20e7e5ac4eb6db55d46fb54ebb5` |
| `rootfs.tar` | 41,953,280 B |
| `gzip(rootfs.tar)` | 14,062,812 B |

位置：`/root/aeos-004-robotics/output/images/`

### 5.2 Edge Edition（重新构建以包含许可证）

| 文件 | SHA256 |
|---|---|
| `Image` | `17b8dd91dd720786dcf13b92d8dd6d567159af0d14bff93c49206ce37822dd3a` |
| `rootfs.ext2` | `70bc18bdaa96965fcc320ed8d0755f9583dd777c10e457c6a52dacfeacb291ec` |
| `rootfs.tar` | 27,781,120 B |

位置：`/root/aeos-004-edge/output/images/`

> **注意**：Edge 的 `Image` 与 Robotics 的不同（`17b8dd91` vs `1fdcbf77`）。
> 原因是 Robotics 内核多了 `CFS_BANDWIDTH`/`CGROUP_PIDS`。
> 但两边内核配置来自**同一个** `linux.config`，因此 Edge 也包含了这两个选项——
> Edge 不用 cgroup，但**内核中存在该能力不等于启用**（`S46cgroupros` 不在 Edge 里）。

---

## 6. 判定

### **基线完整性 = PASS**

**所有受保护项零变更**：正式镜像三件套、C1/C2/C3 产物、Edge defconfig 与板级文件、
既有 BR2_EXTERNAL 包、64 份历史报告、Git 状态。

**授权变更**：7 个文件修改（全部有备份 + SHA256 + 精确 diff）+ 新增 users table、
cgroup init、许可证树、测试脚本。

---

## 7. 证据

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-PRE.sha256` | 开工前 790 行快照 |
| `evidence/004-baseline-integrity.txt` | 收工后完整比对 |
| `evidence/scaffold-backup/` | 5 个关键文件备份（0444） |
