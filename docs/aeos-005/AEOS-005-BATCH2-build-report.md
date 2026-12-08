# AEOS-005-BATCH2 — 双 Edition 构建报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-005-BATCH2 |
| 构建日期 | 2026-12-08 |
| 构建主机 | WSL2 Ubuntu-20.04（原生 ext4 工作区） |
| Buildroot | 2026.02.3 |
| 交叉工具链 | aarch64-buildroot-linux-gnu-gcc 14.3.0 |
| 构建入口 | `scripts/build.sh --reconfigure` |
| 脱敏 | `aeos_run_redacted` 自检 PASS |

---

## 1. 构建结果总览

| Edition | 工作区 | 耗时 | 结果 |
|---|---|---|---|
| Edge | `/root/aeos-005-rc-edge` | 17 min 43 s | **SUCCESS** |
| Robotics | `/root/aeos-005-rc-robotics` | 17 min 27 s | **SUCCESS** |

两次构建均使用**独立的新工作区**，未触碰任何历史构建目录。

---

## 2. 产物

### 2.1 Edge Edition

| 文件 | 大小 | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `3fb7a38098228c108d087b98cf3b08f36c5ab7a39c09cd4989d6ed783cc316cc` |
| `rootfs.ext2` | 134,217,728 | `4f0786eb9006f1fe2bf04983062a0e31f6f0c288bf055995a5f32cc6261fa2ce` |
| `rootfs.tar` | 27,781,120 | `c0f07ca3879adf9caca22959262dba88d6031c72e781d96573373e6d816fb9f3` |

### 2.2 Robotics Edition

| 文件 | 大小 | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

---

## 3. 版本固定

| 组件 | 版本 | 来源 |
|---|---|---|
| Buildroot | 2026.02.3 | `linux/buildroot/Makefile` |
| Linux | 6.18.66 | `BR2_LINUX_KERNEL_CUSTOM_VERSION_VALUE` |
| BusyBox | 1.37.0 | `package/busybox/busybox.mk` |
| glibc | 2.42 | Buildroot toolchain |
| GCC | 14.3.0 | 交叉工具链 |
| Binutils | 2.44 | 交叉工具链 |
| Rust | 1.100.1 | host，编译 aether-core |
| Cargo | 1.100.1 | host |
| ROS 2 | Lyrical Luth | 51 个包 |
| Fast DDS | 3.6.3 | eProsima |
| Fast CDR | 2.3.8 | eProsima |
| foonathan_memory | vendor-1.4.1 | eProsima memory fork |
| RMW | rmw_fastrtps_cpp | 默认实现 |

内核启动验证（Robotics 复测日志）：
```
Linux version 6.18.66 (root@DESKTOP-93AG06F)
  (aarch64-buildroot-linux-gnu-gcc.br_real (Buildroot 2026.02.3) 14.3.0,
   GNU ld (GNU Binutils) 2.44) #1 SMP Tue Dec 8 14:03:34 CST 2026
```

---

## 4. 配置 SHA256

| 文件 | SHA256 |
|---|---|
| `external/configs/..._robotics_defconfig` | `fd8a9708a8d0f4ff21b01a6e69443f80c5a9405d9fefc4c356eb6b8c799b3135` |
| `external/board/aether-edgeos/linux.config` | `57def0af54fca8662105c53d3b998cc0fd19cbe46273889415069a9873eb24f2` |
| `external/board/aether-edgeos/busybox.config` | `2df88ee0d23473d50c4636e6432aa1c075c45f77fcca58fbce314a2b5e2b6a40` |
| `external/board/aether-edgeos/rootfs-overlay-ros/usr/sbin/ros-runtime` | `2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b` |
| `external/board/aether-edgeos/post-build-ros-shell.sh` | `fc2b7b58362b712f709819fdca9fc9c933445390ceb4b1fc96d8f3747c8f8a3a` |

Edge defconfig 与 `scripts/build.sh` / `scripts/root-credential.sh` 的
SHA256 见 `release/0.1.0-rc1/BUILD-MANIFEST.txt`（构建时自动生成）。

---

## 5. Edition 边界核验

| 检查 | Edge | Robotics |
|---|---|---|
| `/opt/ros/lyrical/` 条目 | **0** | 706 |
| ROS 动态库 `*.so` | **0** | 100 |
| `usr/sbin/ros-runtime` | **0** | 1 |
| `etc/init.d/S46cgroupros` | **0** | 1 |
| ros2 许可证目录 | **0** | 103 |
| `/etc/passwd` 中 `ros` | **0** | 1 |
| `THIRD-PARTY-NOTICES.txt` | 1 | 1 |
| SPDX SBOM | 1 | 1 |
| system 许可证树 | 20 | 20 |
| `usr/sbin/aetherd` | 1 | 1 |
| `usr/bin/aether-tui` | 1 | 1 |
| `etc/init.d/S45aetherd` | 1 | 1 |

**结论**：Edge 完全不含 ROS 运行时；Robotics 在其基础上叠加 ROS。

---

## 6. Robotics 专有核验

### 6.1 ros-runtime（ERRATA-001 修复）

```
镜像内 sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
源码   sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
判定        : IDENTICAL ✅
```

子命令：
- `run` ✅
- `script` ✅

### 6.2 双 BusyBox 布局

| 路径 | 权限 | setuid | 用途 |
|---|---|---|---|
| `/bin/busybox` | `-rwsr-xr-x` | **有**（未改动） | 系统标准 shell/工具 |
| `/opt/ros/lyrical/busybox` | `-rwxr-xr-x` | **无** | ROS 脚本解释器 |
| `/opt/ros/lyrical/sh` | `-rwxr-xr-x` | **无** | 同上（别名） |

**设计意图**：ROS 以 uid=1000 运行时，SUID busybox 会触发 `AT_SECURE`，
动态链接器据此清除 `LD_LIBRARY_PATH`。非 SUID 副本避开了这个信任边界，
使脚本及其子进程能继承库搜索路径。副本字节与 busybox 相同，权限 0755，
**不授予任何特权**。

### 6.3 ros 账户

```
ros:x:1000:1000:"ROS 2 runtime (unprivileged)":/var/lib/ros:/bin/false
```

---

## 7. 构建过程中未发生的事

| 项 | 状态 |
|---|---|
| 覆盖 `output/images/` | **未发生**（`sha256sum -c` 仍 OK） |
| 修改 AEOS-004 或其他历史工作区 | **未发生** |
| 使用裸 `make` | **未发生**（统一走 `scripts/build.sh`） |
| 网络拉取源代码 | **未发生**（仅用预置下载缓存） |
| 明文口令进入日志 | **未发生**（脱敏自检 PASS） |

---

## 8. 历史镜像完整性

| 集合 | 校验 |
|---|---|
| `output/images/` 正式镜像 | ✅ `Image: OK` / `rootfs.ext2: OK` |
| C1 基线 `/root/aeos-c1-verify` | ✅ Image SHA256 未变 |
| C3 基线 `/root/aeos-c3-robotics` | ✅ Image SHA256 未变 |
| AEOS-004 工作区 | ✅ 未修改 |

---

*全部构建在 WSL2 原生 ext4 环境下完成，产物为 QEMU `virt` 虚拟机的
AArch64 镜像；未做实体硬件构建验证。*
