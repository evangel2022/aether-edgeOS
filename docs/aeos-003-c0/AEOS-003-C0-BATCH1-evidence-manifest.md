# AEOS-003-C0-BATCH1 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 证据采集日期 | **2026-12-02** |
| 执行引擎 | DeepSeek Harness |
| 证据根目录（Windows） | `E:\OS\aether-edgeOS\work\aeos-003-c0-batch1\` |
| 构建工作区（WSL ext4） | `/root/aeos-c0-batch1/` |

---

## 0. 工作区映射

| 用途 | Windows | WSL |
|---|---|---|
| 证据/产物/报告 | `E:\OS\aether-edgeOS\work\aeos-003-c0-batch1\` | `/mnt/e/.../work/aeos-003-c0-batch1` |
| **大量构建** | （不使用） | **`/root/aeos-c0-batch1/`（ext4）** |
| 报告 | `E:\OS\aether-edgeOS\docs\aeos-003-c0\` | `/mnt/e/.../docs/aeos-003-c0` |

> 严格遵循任务书 §3：9p 挂载**仅**存放证据与小文件；所有大量小文件构建在 ext4。

---

## 1. 源码与版本清单

### 1.1 Python

| 项 | 值 |
|---|---|
| 版本 | **3.14.5** |
| 下载源 | `https://mirrors.tuna.tsinghua.edu.cn/python/3.14.5/Python-3.14.5.tar.xz` |
| 上游源 | `https://www.python.org/ftp/python/3.14.5/Python-3.14.5.tar.xz` |
| **SHA256** | `7e32597b99e5d9a39abed35de4693fa169df3e5850d4c334337ffd6a19a36db6` |
| 大小 | 23,903,332 bytes |
| 校验 | `xz -t` **OK**；版本经 python.org API 独立确认（2026-05-10 发布） |

> **网络事实**：`python.org` 从本网络不可达（http=000）。已改用镜像并记录。

### 1.2 ROS 2 源码

| 项 | 值 |
|---|---|
| `ros2.repos` 来源 | `https://api.github.com/repos/ros2/ros2/contents/ros2.repos?ref=lyrical` |
| **SHA256** | `863ac3a79dd77c5ed04f44fe93d963281f58127356a1759068083b862dac9d5d` |
| 仓库数 | **105** |
| 获取方式 | GitHub Contents API（`raw.githubusercontent.com` 不可达） |

**已克隆仓库与 commit**：

| 仓库 | 分支 | Commit |
|---|---|---|
| ament_package | lyrical | `98089783110f7606a90e8ef9786719c3d0cd32f9` |
| ament_cmake | lyrical | `8a6d7fd2442274940714227c3ee11a53c6f4bd64` |
| ament_index | lyrical | `fec7e400bb2a50f32e1683482bf93da0b480839d` |
| ament_cmake_ros | **lyrical** | `c8fac25b5d47888f21aa3ea6f81367862756c942` |
| rosidl | lyrical | `e20a6031e4776f9110b5798f10e4f1be7ad84dba` |
| rosidl_core | lyrical | `2e34a7cb22db268e2bfac06eb8b47615818051ad` |
| rosidl_typesupport | lyrical | `bcc21a8ad1394b0639d2a16d149d2be97e22c713` |
| rosidl_defaults | lyrical | `1c730458cbee50e2941f67e441e0fd5a3d3c7e6b` |
| rosidl_dynamic_typesupport | lyrical | `f9ee054` |
| rcutils | lyrical | `849f33c6ceeafb80899c931d761e7f7d2f4a5bdb` |
| rcpputils | lyrical | `b8775ec` |
| rcl_logging | lyrical | `904c097` |
| rcl | lyrical | `7141504` |
| rclcpp | lyrical | `0087b0d` |
| rmw | lyrical | `a63c727` |
| rmw_implementation | lyrical | `8562ff7` |
| rmw_dds_common | lyrical | `2f00e6e` |
| rcl_interfaces | lyrical | `b90e36e4adf5ed878efa2f365a84798f782618cd` |
| example_interfaces | lyrical | `e4f46c5762e433a72b2496bb23b0375ecfc06d1e` |
| spdlog_vendor / console_bridge_vendor / yaml_cpp_vendor / libyaml_vendor | lyrical | （见 manifest） |

### 1.3 Host Python 包（venv）

关键版本：
```
empy==4.2.1          catkin-pkg==1.1.1       colcon-core==0.21.3
colcon-common-extensions==0.3.0              setuptools==79.0.1
lark==1.3.1          numpy==2.5.5            PyYAML==6.0.4
packaging==26.4      argcomplete==3.8.0      vcstool==0.3.0
pytest==9.2.0        coverage==7.18.0
```
完整清单见 `evidence/C0-source-manifest.txt` §3。

### 1.4 工具链

| 工具 | 版本 | 路径 |
|---|---|---|
| AArch64 gcc | **14.3.0**（Buildroot 2026.02.3） | `output/host/bin/aarch64-buildroot-linux-gnu-gcc` |
| AArch64 g++ | **14.3.0** | 同上 |
| CMake | **4.2.3** | `output/host/bin/cmake` |
| Ninja | **1.13.2** | `output/host/bin/ninja` |
| sysroot | Buildroot glibc **2.42** | `output/host/aarch64-buildroot-linux-gnu/sysroot` |
| `-dumpmachine` | `aarch64-buildroot-linux-gnu` | 实测 |

---

## 2. 证据文件清单

### 2.1 基线（重点）

| 文件 | 内容 |
|---|---|
| `evidence/BASELINE-SNAPSHOT.sha256` | **开工前** 93 个文件的哈希快照 |
| `evidence/C0-baseline-verification.txt` | **收工后**的完整一致性校验 |

**基线校验结论**：
```
Image / rootfs.ext2           : 与开工前完全一致（sha256sum -c OK）
external/configs/*            : 完全一致
external/board/*              : 完全一致
Rust workspace (31 files)     : 完全一致
BR2_EXTERNAL package tree     : 完全一致
AEOS-002 报告 (8)             : 完全一致
AEOS-003-AB 报告 (10)         : 完全一致
AEOS-001 备份 (24 files)      : 完整
docs/ 或 external/ 中被修改的文件 : 无
```

### 2.2 C0-1 Python

| 文件 | 内容 |
|---|---|
| `evidence/C0-1-python-source.txt` | 版本、来源、SHA256、大小 |
| `evidence/C0-1-configure.log` | configure 输出 |
| `evidence/C0-1-make.log` | make 输出（18s） |
| `evidence/C0-1-install.log` | install 输出 |
| `evidence/C0-1-smoke.log` | T1–T8 冒烟测试 |
| `evidence/C0-1-empy-roscompat.log` | **empy 按 ROS 真实 API 复测** |

### 2.3 C0-2 ament/colcon

| 文件 | 内容 |
|---|---|
| `evidence/ros2.repos` | 官方 ros2.repos 副本 |
| `evidence/C0-2-ros2-repos-source.txt` | 来源与 SHA256 |
| `evidence/C0-ros2-repos-list.tsv` | **105 仓库及固定版本** |
| `evidence/C0-2-source-commits.txt` | 克隆仓库的精确 commit |
| `evidence/C0-2-ament-colcon.log` | 验证日志 |
| `evidence/C0-2-ament_cmake-build.log` | **23 包构建，0 失败** |
| `evidence/C0-2-clone-errors.log` | clone 失败记录 |
| `evidence/C0-3-ament-cmake-ros-build.log` | ament_cmake_ros 构建 |

### 2.4 C0-3 rosidl

| 文件 | 内容 |
|---|---|
| `evidence/C0-3-crosscompile.log` | **最终成功日志** |
| `evidence/C0-3-rosidl-cross.log` | 生成器构建日志 |
| `evidence/C0-3-rosidl-gen-build.log` | 13 个 rosidl 包构建 |
| `evidence/C0-3-target-runtime.log` | 目标运行时交叉构建 |
| `evidence/C0-3-target-runtime-build.log` | 5 包交叉构建 |
| `evidence/C0-3-gtd-build.log` | type_description 构建 |

### 2.5 C0-4 C++

| 文件 | 内容 |
|---|---|
| `evidence/C0-4-cpp.log` | C++ 工具链验证与迭代 |
| `evidence/C0-4-rcl-build.log` | rcl 链（失败于 libyaml） |
| `evidence/C0-4-rcl-rmw-build.log` | **rmw 构建成功** |
| `evidence/C0-4-target-build.log` | 目标构建尝试 |
| `evidence/C0-4-dependency-boundary.log` | 依赖边界分析 |
| `evidence/C0-4-ament_cmake_ros-meta.log` | meta 包构建 |
| `evidence/C0-4-rcpputils-build.log` | rcpputils 构建 |

### 2.6 总清单

| 文件 | 内容 |
|---|---|
| `evidence/C0-source-manifest.txt` | **完整源码/依赖/产物清单** |

---

## 3. 产物清单（AArch64，全部经 readelf 验证）

根目录：`work/aeos-003-c0-batch1/artifacts/`（**126 个文件，2.3 MB**）

### 3.1 可执行与目标文件

| 路径 | 架构 | 说明 |
|---|---|---|
| `cpp-probe/probe.elf` | **AArch64** | C++20 PIE 可执行 |
| `cpp-probe/probe.cpp` | 源码 | 测试源 |
| `objects/aether_status__description.o` | **AArch64** | rosidl 生成 |
| `objects/aether_status__functions.o` | **AArch64** | rosidl 生成 |
| `objects/aether_status__type_support.o` | **AArch64** | rosidl 生成 |
| `objects/libaether_demo.so` | **AArch64** | rosidl 生成共享库 |

### 3.2 交叉构建的 ROS 库

| 库 | 架构 |
|---|---|
| `rcl-libs/librmw.so` | **AArch64** |
| `rcl-libs/librcutils.so` | **AArch64** |
| `rcl-libs/librcpputils.so` | **AArch64** |
| `rcl-libs/librosidl_runtime_c.so` | **AArch64** |
| `rcl-libs/librosidl_buffer.so` | **AArch64** |
| `rcl-libs/librosidl_dynamic_typesupport.so` | **AArch64** |
| `rcl-libs/librcl_logging_interface.so` | **AArch64** |
| `rcl-libs/librcl_logging_noop.so` | **AArch64** |

### 3.3 rosidl 生成的源码（host 生成）

`artifacts/generated/aether_demo/msg/`：
```
aether_status.h
detail/aether_status__struct.h
detail/aether_status__functions.h
detail/aether_status__functions.c
detail/aether_status__description.c
detail/aether_status__type_support.h
detail/aether_status__type_support.c
rosidl_generator_c__visibility_control.h   (手工补齐)
```

### 3.4 IDL 与类型哈希

| 文件 | 内容 |
|---|---|
| `artifacts/idl/AetherStatus.msg` | 输入接口定义 |
| `artifacts/idl/AetherStatus.idl` | 生成的 IDL |
| `artifacts/idl/AetherStatus.json` | **RIHS01 类型哈希** |

### 3.5 可复用配置

| 文件 | 内容 |
|---|---|
| `artifacts/aarch64-aether-toolchain.cmake` | **可复用的交叉编译工具链文件** |
| `artifacts/target-runtime/` | 交叉构建的 AArch64 头文件与库 |

---

## 4. 复现命令

```bash
# 环境
wsl -d Ubuntu-20.04 -u root -- bash -lc '
  export PATH=/root/aeos-c0-batch1/venv-ros/bin:/root/aeos-build/output/host/bin:$PATH
  export PYTHONPATH=/root/aeos-c0-batch1/rosidl_gen_ws/install/lib/python3.14/site-packages
  export CMAKE_PREFIX_PATH=/root/aeos-c0-batch1/ament_ws/install:/root/aeos-c0-batch1/ament_ros_ws/install
'

# 验证 AArch64 产物
B=/root/aeos-build/output/host/bin
$B/aarch64-buildroot-linux-gnu-readelf -h \
   /mnt/e/OS/aether-edgeOS/work/aeos-003-c0-batch1/artifacts/rcl-libs/librmw.so | grep Machine

# 验证基线未变
sha256sum /mnt/e/OS/aether-edgeOS/output/images/{Image,rootfs.ext2}
```

**期望输出**：
```
Machine:  AArch64
dcd83be08dc5b3760e50a31ac91c06b3126892d7783327ae1fe97b6ba7c7c83d  Image
90feb9adb6f766a112b031c5476873bd5378a372c496962d9e4beca59a5ce2a7  rootfs.ext2
```

---

## 5. 未能获取的证据（明确说明）

| # | 缺失项 | 原因 | 影响 |
|---|---|---|---|
| M1 | `rosdistro` 权威版本 | 本批次未查询 | 🔴 导致 DDS 版本矛盾未解决（T1） |
| M2 | `rcl` / `rclcpp` 的 AArch64 产物 | 缺 target libyaml | C0-4 部分完成 |
| M3 | 任何 DDS 构建产物 | 任务书 §9 禁止 | C0-6 = NOT_TESTED |
| M4 | QEMU 运行验证 | 任务书未要求、本批次未做 | 产物**未经运行验证** |
| M5 | Fast DDS / Cyclone DDS 性能 | 未构建 | 全部 TO_VERIFY |
| M6 | 真实 ARM64 硬件验证 | 无硬件 | **不宣称任何硬件验证** |

---

## 6. 本轮文件变更清单

### 新增（白名单内）

| 路径 | 内容 |
|---|---|
| `E:\OS\aether-edgeOS\work\aeos-003-c0-batch1\` | 工作区（脚本、证据、产物） |
| `E:\OS\aether-edgeOS\docs\aeos-003-c0\` | 8 份报告 |

### **未修改**（已用 SHA256 证明）

| 类别 | 证明 |
|---|---|
| AEOS-001 历史交付物 | 24 文件完整，哈希快照比对通过 |
| AEOS-002 历史交付物 | 8 报告完全一致 |
| AEOS-003-A/B 报告 | 10 报告完全一致 |
| 正式 Buildroot 配置 | defconfig/linux.config/busybox.config/post-build.sh 一致 |
| 正式 BR2_EXTERNAL 配置 | 包树完全一致 |
| 正式 Linux 内核配置 | 完全一致 |
| 正式 RootFS / 镜像 | **SHA256 完全一致** |
| Rust 正式 workspace | 31 文件完全一致 |
| aetherd / TUI / IPC | 完全一致 |
| Git | 项目无 `.git`，无写操作 |

---

## 7. 隔离性证明

| 证明项 | 结果 |
|---|---|
| 系统 Python 未被修改 | 仍为 3.8.10 |
| 未全局安装任何包 | 全部在 `/root/aeos-c0-batch1/`（venv + 隔离前缀） |
| 未修改 Windows 配置 | 是 |
| 未启用 Windows 功能 | 是 |
| 构建在 ext4 而非 9p | 是（`/root/aeos-c0-batch1`） |
| 未覆盖现有工作区 | 是（全新目录） |
| WSL 原生工作区路径可复现 | `/root/aeos-c0-batch1/` |

---

*证据清单结束。所有 FACT 均可通过 §4 命令复现。*
