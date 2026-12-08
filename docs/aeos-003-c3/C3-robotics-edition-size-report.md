# C3 — Robotics Edition 体积报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-3 Robotics Edition 配置与体积** |
| **判定** | **PASS_WITH_RESERVATION** |
| 执行日期 | 2026-12-07 |

---

## 1. 双配置边界

| 项 | **Edge Edition**（正式） | **Robotics Edition**（本批次新增） |
|---|---|---|
| defconfig | `aether_edgeos_qemu_aarch64_virt_defconfig` | `aether_edgeos_qemu_aarch64_virt_robotics_defconfig` |
| SHA256 | `c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412` | `513ddb26596846c3f1749b5b9c40a9460cf9766276072c77923b1491d9551930` |
| ROS 2 运行时 | **不安装** | **安装** |
| `/opt/ros/lyrical` | 不存在 | 存在（100 个库） |
| `ros-runtime` 脚本 | 不存在 | 存在 |
| aetherd / TUI | 相同 | 相同 |

### 1.1 Edge 配置**完全未修改**

```
Edge defconfig now : c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412
Edge defconfig pre : c80bdeb9e2d5107ed53c49795d25d5360f75e897867594eea55979595cc4c412
=> UNCHANGED
```

Robotics 是**独立的第二个文件**，从 Edge 派生。

### 1.2 两配置的精确差异（完整 diff）

```diff
--- aether_edgeos_qemu_aarch64_virt_defconfig
+++ aether_edgeos_qemu_aarch64_virt_robotics_defconfig
@@ -137,7 +137,9 @@
 # ---------------------------------------------------------------------------
 # Root filesystem overlay: init scripts, TUI profile, daemon config
 # ---------------------------------------------------------------------------
-BR2_ROOTFS_OVERLAY="$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/rootfs-overlay"
+# Robotics adds a second overlay layer that installs /opt/ros/lyrical and the
+# ros-runtime control script. Edge keeps the single base overlay.
+BR2_ROOTFS_OVERLAY="$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/rootfs-overlay $(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/rootfs-overlay-ros"
```

**唯一的功能性差异：追加一个 overlay 层。**
没有新增 Buildroot 包，没有改内核配置，没有改 BusyBox。

---

## 2. 体积实测

### 2.1 压缩镜像体积

| 版本 | `rootfs.tar` | **gzip -6 压缩** |
|---|---|---|
| Edge | 27,637,760 B | **10,636,198 B（10.1 MiB）** |
| Robotics | 41,000,960 B | **14,019,592 B（13.4 MiB）** |
| **增量** | **+13,363,200 B（12.7 MiB）** | **+3,383,394 B（3.2 MiB）** |

> **压缩后仅增加 3.2 MiB** —— 因为 ROS 库有大量重复符号，
> gzip 压缩率远高于其它内容。这是实际分发时的体积开销。

### 2.2 解压 RootFS 体积

| 版本 | 解压后 |
|---|---|
| Edge | 27,637,760 B（26.4 MiB） |
| Robotics | 41,000,960 B（39.1 MiB） |
| **增量** | **+13,363,200 B（12.7 MiB）** |

任务书预估约 11.2 MiB，实测 **12.7 MiB**，略高但同一量级。
差异来自：C3 额外加入了 `std_msgs`/`rcl_interfaces` 等消息包
（C2 只到 RMW 层）。

### 2.3 ext2 镜像大小

| 版本 | `rootfs.ext2` |
|---|---|
| 两者均 | 134,217,728 B（128 MiB，固定大小） |

ext2 镜像大小由 Buildroot 配置固定，不随内容变化。

---

## 3. ROS 载荷明细

| 目录 | 大小 | 说明 |
|---|---|---|
| `/opt/ros/lyrical/lib` | **10,925,960 B（10.4 MiB）** | 100 个 AArch64 库 |
| `/opt/ros/lyrical/share` | 1,066,469 B（1.0 MiB） | package.xml + msg 定义 + ament index |
| `/opt/ros/lyrical/bin` | 467,176 B（456 KiB） | 4 个可执行文件 |
| **合计 `/opt/ros`** | **12,468,296 B（11.9 MiB）** | |

### 3.1 可执行文件

| 文件 | 大小 |
|---|---|
| `aether_listener` | 302.2 KiB |
| `aether_talker` | 126.1 KiB |
| `rcl_probe` | 13.9 KiB |
| `rmw_probe` | 10.0 KiB |

### 3.2 Fast DDS / 系统库（Buildroot 提供，共享）

| 库 | 大小 |
|---|---|
| `libfastdds.so.3.6.3.0` | **11,000,192 B（10.5 MiB）** |
| `libfoonathan_memory-0.7.4.so` | 251,800 B |
| `libtinyxml2.so.11.0.0` | 96,208 B |
| `libfastcdr.so.2.3.8` | 96,120 B |
| `libconsole_bridge.so.1.0` | 18,216 B |

**注意**：`libfastdds.so` 单库 10.5 MiB，是最大的单体贡献者。
它虽由 Buildroot 提供，但是 C2 引入的，Runtime 必需。

---

## 4. 运行时内存开销（QEMU TCG 实测）

| 状态 | MemFree | MemAvailable |
|---|---|---|
| 基线（无 ROS 进程） | 991,504 kB | 960,412 kB |
| 运行 1 个 `aether_listener` | 956,968 kB | 938,124 kB |

单个最小 ROS 2 节点的内存占用：

| 指标 | 值 |
|---|---|
| **VmRSS** | **26,280 kB（25.7 MiB）** |
| VmSize | 278,808 kB |
| Threads | 15 |

> **一个最简 ROS 2 订阅节点约需 26 MiB 常驻内存。**
> 发布者+订阅者同时运行约需 50-60 MiB。
> 这对 1 GB 内存的边缘设备是可接受的，但对 256 MB 级别设备需要关注。

> **注意**：上述 RSS 为 QEMU TCG 模拟环境下测得，
> 在真实 ARM64 硬件上数值可能不同（TCG 不影响 guest 内的计数值，
> 但实际硬件的内存映射/页表行为可能有细微差异）。

---

## 5. 已做的裁剪

| 措施 | 效果 |
|---|---|
| **strip `--strip-unneeded`**（100 个库 + 4 个可执行文件） | **节省 4,292,656 B（4.1 MiB）** |
| 不安装头文件（只在 staging） | 节省约 3-4 MiB |
| 不安装静态库 `.a` | 节省约 1-2 MiB |
| 不安装 cmake 配置到目标 | 节省约 0.5 MiB |
| 排除测试包（`test_msgs` 等） | 节省约 2 MiB |
| `TRACETOOLS_DISABLED=ON`（不引 LTTng） | 避免约 3-5 MiB |
| `rcl_logging_noop` 替代 `rcl_logging_spdlog` | 避免 spdlog + vendor 包装 |
| Fast DDS `SECURITY=OFF` / `NO_TLS=ON` | 避免 OpenSSL 依赖链（约 5+ MiB） |
| Fast DDS `FASTDDS_STATISTICS=OFF` | — |

### 5.1 未裁剪的内容（运行必需，不得删除）

| 内容 | 理由 |
|---|---|
| 100 个 `.so` | rmw_fastrtps 的 28 个直接依赖 + 传递依赖 |
| `share/<pkg>/msg/` | 运行时类型 introspection 需要 |
| `share/ament_index/` | 包发现机制 |
| `setup.bash` | 环境配置 |
| 消息类型支持库 | 序列化必需 |

---

## 6. 保留事项

| # | 保留项 | 严重度 |
|---|---|---|
| **R1** | 实测增量 12.7 MiB，略高于预估 11.2 MiB | 🟢 低（同一量级，已解释） |
| **R2** | `libfastdds.so` 单库 10.5 MiB 占比最大 | 🟡 中（可选：自定义编译裁剪 Fast DDS 特性） |
| **R3** | 单节点 RSS 约 26 MiB | 🟡 中（对 256 MB 级设备需评估） |
| **R4** | ext2 固定 128 MiB，未按实际用量调整 | 🟢 低（可后续调整 `BR2_TARGET_ROOTFS_EXT2_SIZE`） |
| **R5** | 内存数据来自 QEMU TCG，非真实硬件 | 🟡 中（需真机复核） |

---

## 7. 判定

### **C3-3 = PASS_WITH_RESERVATION**

| 验收项 | 判定 |
|---|---|
| Robotics Edition 启用 ROS Runtime | **PASS** |
| Edge Edition 不安装 ROS 2 | **PASS**（QEMU 实测 `/opt/ros` 不存在） |
| 双配置边界有效 | **PASS**（仅差一个 overlay 层） |
| Edge 配置未被修改 | **PASS**（SHA256 未变） |
| 新增压缩镜像体积已报告 | **PASS**（+3.2 MiB） |
| 新增解压 RootFS 体积已报告 | **PASS**（+12.7 MiB） |
| 运行时内存开销已报告 | **PASS**（单节点 25.7 MiB RSS） |
| 实际可执行文件及动态库体积已报告 | **PASS**（见 §3） |
| 优先移除不必要开发文件/静态库/构建缓存 | **PASS**（strip 省 4.1 MiB，头文件/静态库/cmake 不入镜像） |
| 未删除运行必需依赖 | **PASS** |

---

## 8. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-3-config-change.txt` | 配置变更与 diff |
| `evidence/C3-3-size-report.txt` | 体积明细 |
| `evidence/C3-3-strip.txt` | strip 前后对比 |
| `evidence/C3-3-robotics-build.log` | 构建日志 |
