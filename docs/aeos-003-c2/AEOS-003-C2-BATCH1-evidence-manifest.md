# AEOS-003-C2-BATCH1 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 证据采集日期 | **2026-12-07** |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-003-c2-batch1\` |
| 构建工作区 | `/root/aeos-c2-verify`（WSL ext4，独立） |
| 交叉构建工作区 | `/root/aeos-c0-batch1/c2_rmw_ws` |

---

## 0. 工作区映射

| 用途 | Windows | WSL |
|---|---|---|
| 证据/产物/报告 | `E:\OS\aether-edgeOS\work\aeos-003-c2-batch1\` | `/mnt/e/.../work/aeos-003-c2-batch1` |
| **独立验证构建** | （不使用） | **`/root/aeos-c2-verify/output`** |
| RMW 交叉构建 | （不使用） | `/root/aeos-c0-batch1/c2_rmw_ws` |
| 下载缓存 | — | `/root/aeos-build/buildroot/dl` |
| 报告 | `E:\OS\aether-edgeOS\docs\aeos-003-c2\` | — |

---

## 1. 源码与版本固定

### 1.1 新增 Buildroot 包源码

| 包 | 来源 | 固定方式 | **SHA256** |
|---|---|---|---|
| asio 1.30.2 | github.com/chriskohlhoff/asio | tag `asio-1-30-2` | `755bd7f85a4b269c67ae0ea254907c078d408cce8e1a352ad2ed664d233780e8` |
| foonathan-memory 1.4.1 | **eProsima/memory** | **commit `1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94`** | `6fb36181aa28e79fc18b3c095e084b941452352858dc0f2cdc14ec0b6260963b` |
| fastcdr 2.3.8 | github.com/eProsima/Fast-CDR | **commit `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301`** | `b81e245d6f5ffd1073565f0053ad9f41fc5a88df4cbdebed8b187d9b6327ac1d` |
| fastdds 3.6.3 | github.com/eProsima/Fast-DDS | **commit `5fffb06c38252082b6ea49cdee7be64842850c7b`** | `bbc19bc9c67081957abe665b24f3ccefbd2d8d3e9c3476cdc7ea225a880c60ff` |
| console-bridge 1.0.1 | github.com/ros/console_bridge | tag `1.0.1` | `2ff175a9bb2b1849f12a6bf972ce7e4313d543a2bbc83b60fdae7db6e0ba353f` |

### 1.2 ROS 交叉构建源码（C1-1 锁定 commit）

| 仓库 | commit |
|---|---|
| **rmw_fastrtps** | **`c7b3078f8fc8347bb5d4743538dd8f63f8f22c84`** |
| rmw | `a63c727...` |
| rmw_dds_common | `2f00e6e...` |
| rcutils | `849f33c...` |
| rcpputils | `b8775ec...` |
| rosidl (runtime/typesupport) | `e20a603...` |
| rosidl_typesupport_fastrtps | `014b856...` |
| rosidl_dynamic_typesupport_fastrtps | `de01f56...` |
| pluginlib | `d681eda` |
| class_loader | `17942b2` |
| ros2_tracing | `1bbbcfd` |
| ament_index | `fec7e40...` |
| rosidl_core | `2e34a7c...` |

> **rmw_fastrtps 特别注意**：克隆后的分支 HEAD 是 `b70d17a2`，
> 与 C1-1 锁定值不同。已**显式 `git fetch <sha>` + `git checkout <sha>`**
> 并验证 `git rev-parse HEAD == c7b3078f...`。

---

## 2. 证据文件清单

### 2.1 C2-1 依赖核查

| 文件 | 内容 |
|---|---|
| `evidence/C2-1-dependency-audit.txt` | Buildroot 现有能力只读审计 |
| `evidence/C2-1-fastdds-deps.txt` | Fast DDS 源码依赖核实（CMakeLists 逐行） |
| `evidence/C2-1-CONCLUSION.txt` | 结论汇总（Boost 空集判定） |

### 2.2 C2-2 包实现

| 文件 | 内容 |
|---|---|
| `evidence/C2-2-source-fetch.txt` | 源码获取 + SHA256 |
| `evidence/C2-2-tarball-layout.txt` | tarball 顶层布局核实 |
| `evidence/C2-2-hashes.txt` | 哈希文件生成记录 |
| `artifacts/buildroot-pkgs/{asio,foonathan-memory,fastcdr,fastdds,console-bridge}/` | **5 个包的完整定义副本** |

### 2.3 C2-3 配置与构建

| 文件 | 内容 |
|---|---|
| `evidence/C2-3-config-diff.txt` | 符号清单与变更说明 |
| `evidence/defconfig-backup/*.pre-C2.bak` | **pre-C2 备份（0444，SHA256 已校验）** |
| `evidence/C2-3-verification-build.log` | **脱敏后的构建日志** |
| `artifacts/verification-images/C2-VERIFICATION-SHA256SUMS.txt` | 验证镜像校验和 |

### 2.4 C2-4 Fast DDS 构建

| 文件 | 内容 |
|---|---|
| `evidence/C2-4-fastdds-artifacts.txt` | 产物核验（readelf 输出、NEEDED、GLIBC/GLIBCXX） |
| `artifacts/dds-libs/` | **12 个 AArch64 DDS 栈库** |

### 2.5 C2-5 RMW 验证

| 文件 | 内容 |
|---|---|
| `evidence/C2-5-rmw-fastrtps.log` | 11 轮迭代日志 |
| `evidence/C2-5-rmw-fastrtps.log.build` | **最终成功构建日志（31 包 rc=0）** |
| `evidence/C2-5-rmw-validation.txt` | 插件与产物验证 |
| `evidence/C2-5-runtime-feasibility.txt` | Node/Topic 可行性分析 |
| `artifacts/rmw-libs/` | **26 个 AArch64 RMW 层库** |

### 2.6 许可证与基线

| 文件 | 内容 |
|---|---|
| `evidence/C2-license-audit.txt` | 5 个组件 LICENSE 源码头部 |
| `evidence/BASELINE-PRE.sha256` | 开工前 147 行快照 |
| `evidence/C2-baseline-integrity.txt` | 收工后完整比对 |

---

## 3. 产物清单（38 个 AArch64 库）

### 3.1 DDS 栈（Buildroot 构建，12 个）

```
libconsole_bridge.so / .so.1.0
libfastcdr.so / .so.2 / .so.2.3.8
libfastdds.so / .so.3.6 / .so.3.6.3.0
libfoonathan_memory-0.7.4.so
libtinyxml2.so / .so.11 / .so.11.0.0
```

### 3.2 RMW 层（colcon 交叉构建，26 个）

```
libament_index_cpp.so
libclass_loader.so
librcpputils.so
librcutils.so
librmw.so
librmw_dds_common.so
librmw_dds_common__rosidl_generator_c.so
librmw_dds_common__rosidl_typesupport_c.so
librmw_dds_common__rosidl_typesupport_cpp.so
librmw_dds_common__rosidl_typesupport_fastrtps_c.so
librmw_dds_common__rosidl_typesupport_fastrtps_cpp.so
librmw_fastrtps_cpp.so          <-- 核心产物
librmw_fastrtps_shared_cpp.so
librmw_security_common.so
librosidl_buffer.so
librosidl_buffer_backend_registry.so
librosidl_dynamic_typesupport.so
librosidl_dynamic_typesupport_fastrtps.so
librosidl_runtime_c.so
librosidl_typesupport_c.so
librosidl_typesupport_cpp.so
librosidl_typesupport_fastrtps_c.so
librosidl_typesupport_fastrtps_cpp.so
librosidl_typesupport_introspection_c.so
librosidl_typesupport_introspection_cpp.so
libtracetools_status.so
```

**全部经 `readelf -h` 验证 `Machine: AArch64`，0 个 host 污染。**

---

## 4. 验证镜像

| 文件 | SHA256 |
|---|---|
| `Image` | `7ce6326156b5d391bc1a5eebf98dc4c4ee5430faf062dee034309e2fd2f2a8b3` |
| `rootfs.ext2` | `6c9cd8ed64086d849bf73805634d7770eb2a07c7b1a0ada860244f714ec303ee` |
| `rootfs.tar` | `e25c7e22491cb2794177feea90fdfca76b76b750e0bd113f26b2e3b4bec5ece2` |
| 大小 | Image 13,498,880 / rootfs.ext2 134,217,728 / rootfs.tar **27,637,760** |

位置：`/root/aeos-c2-verify/output/images/`（**独立**，未覆盖正式镜像）

---

## 5. 基线保护证明

| 类别 | 结果 |
|---|---|
| `output/images/Image` | **UNCHANGED** `dcd83be08dc5b376...` |
| `output/images/rootfs.ext2` | **UNCHANGED** `90feb9adb6f766a1...` |
| `output/images/rootfs.tar` | **UNCHANGED** `6e5b56ef00741233...` |
| C1 验证镜像 | **UNCHANGED** `9f626203...` |
| C1 defconfig 原始备份 | **未覆盖**（0444） |
| linux.config / busybox.config | **UNCHANGED** |
| post-build.sh / post-image.sh | **UNCHANGED** |
| Rust workspace（31 文件） | **UNCHANGED** |
| C1-1 ROS 版本锁定（2 文件） | **UNCHANGED** |
| **历史报告（52 份）** | **0 修改** |
| 构建脚手架（build.sh / root-credential.sh） | **UNCHANGED** |
| Git | 无 `.git`，**无写操作** |

---

## 6. 本轮授权修改清单

| 路径 | 变更 |
|---|---|
| `external/package/asio/` | 新增（3 文件） |
| `external/package/foonathan-memory/` | 新增（3 文件） |
| `external/package/fastcdr/` | 新增（3 文件） |
| `external/package/fastdds/` | 新增（3 文件） |
| `external/package/console-bridge/` | 新增（3 文件） |
| `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | **+5 行功能性配置** + 注释 |
| `external/Config.in` | **+5 行 source** |
| `docs/aeos-003-c2/` | 新增 9 份报告 |
| `work/aeos-003-c2-batch1/` | 工作区（证据+产物） |

---

## 7. 复现命令

```bash
# 1) 脱敏自检（必须通过才允许构建）
bash /mnt/e/OS/aether-edgeOS/scripts/root-credential.sh --selftest
# 期望: redaction selftest: PASS

# 2) 独立验证构建（经唯一正式入口）
export AEOS_WS=/root/aeos-c2-verify
export BR2_DL_DIR=/root/aeos-build/buildroot/dl
bash /mnt/e/OS/aether-edgeOS/scripts/build.sh --reconfigure

# 3) 验证 AArch64 架构
V=/root/aeos-c2-verify/output
$V/host/bin/aarch64-buildroot-linux-gnu-readelf -h \
   $V/target/usr/lib/libfastdds.so.3.6.3.0 | grep Machine
# 期望: Machine: AArch64

# 4) 验证 rmw_fastrtps 的 DDS 绑定
$V/host/bin/aarch64-buildroot-linux-gnu-readelf -d \
   /root/aeos-c0-batch1/c2_rmw_ws/install/lib/librmw_fastrtps_cpp.so | grep -E 'fastdds|fastcdr'
# 期望: libfastdds.so.3.6 与 libfastcdr.so.2

# 5) 正式镜像未变
cd /mnt/e/OS/aether-edgeOS/output/images && sha256sum -c SHA256SUMS
```

---

## 8. 未能提供的证据（明确说明）

| # | 缺失项 | 原因 | 状态 |
|---|---|---|---|
| M1 | RMW 插件运行期 `dlopen` 结果 | 需 AArch64 运行环境 + rmw_implementation | **NOT_TESTED** |
| M2 | Node/Topic 通信数据 | rcl/rclcpp 未构建（超 C2 范围） | **NOT_TESTED** |
| M3 | DDS 延迟/吞吐/RSS | 无运行环境 | **TO_VERIFY** |
| M4 | Cyclone DDS 源码级许可证 | C2 未引入 Cyclone DDS | **TO_VERIFY**（保持） |
| M5 | 真实 ARM64 硬件验证 | 无硬件 | **未声称** |
| M6 | cgroups 资源隔离 | 任务书 §8 未授权 | **未解决** |

---

## 9. 隔离性与合规

| 要求 | 遵守 |
|---|---|
| 使用独立输出目录构建 | ✅ `/root/aeos-c2-verify` |
| 不覆盖 AEOS-001/002 镜像 | ✅ SHA256 未变 |
| 不覆盖 C1 验证产物 | ✅ SHA256 未变 |
| 不覆盖原始 defconfig 备份 | ✅ 0444 未被覆盖 |
| 不修改内核/BusyBox/Rust/aetherd/TUI/IPC/账户 | ✅ |
| 不修改 cgroups 或内核配置 | ✅ 未触碰 |
| 经 `scripts/build.sh` + 脱敏 | ✅ |
| 未使用 `set -x` 处理敏感变量 | ✅ |
| 无新凭据泄漏 | ✅ |
| 无 Git 写操作 | ✅ |
| 未声明 Git commit/push/公开发布 | ✅ |

---

*证据清单结束。所有 FACT 均可通过 §7 命令复现。*
