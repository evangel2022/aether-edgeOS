# C0-2 — ament / colcon 最小构建链验证

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C0-BATCH1 |
| 阶段 | **C0-2 ament / colcon 最小构建链** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-02 |

---

## 1. 环境

| 项 | 值 |
|---|---|
| Python | **3.14.5**（隔离，见 C0-1） |
| venv | `/root/aeos-c0-batch1/venv-ros` |
| CMake | **4.2.3**（`/root/aeos-build/output/host/bin/cmake`，**Buildroot 自己的 host cmake**） |
| Ninja | **1.13.2**（同上，Buildroot host ninja） |
| colcon | **colcon-core 0.21.3** + `colcon-common-extensions 0.3.0` |

> **关键设计选择（FACT）**：本阶段**没有**另装一份 cmake/ninja，而是直接使用
> **Buildroot 构建系统自己产出的 host cmake 4.2.3 / ninja 1.13.2**。
> 这保证"ROS 构建用的 CMake 与 Buildroot 构建用的 CMake 是同一份"，
> 从而消除工具链漂移——这正是方案 2 的核心优势。

---

## 2. 源码获取（FACT）

### 2.1 官方 ros2.repos

| 项 | 值 |
|---|---|
| 来源 | `https://api.github.com/repos/ros2/ros2/contents/ros2.repos?ref=lyrical` |
| SHA256 | `863ac3a79dd77c5ed04f44fe93d963281f58127356a1759068083b862dac9d5d` |
| 仓库数 | **105** |

> **网络事实**：`raw.githubusercontent.com` 从本网络**不可达**（连接被重置），
> 因此改用 GitHub Contents API（`Accept: application/vnd.github.raw`）获取。
> `git clone` 与 `codeload.github.com` 可用，但速度约 2 KB/s ~ 常规速度。

### 2.2 已克隆的源码（10 + 1 个仓库）

| 仓库 | 分支 | Commit |
|---|---|---|
| ament_package | lyrical | `98089783110f7606a90e8ef9786719c3d0cd32f9` |
| ament_cmake | lyrical | `8a6d7fd2442274940714227c3ee11a53c6f4bd64` |
| ament_index | lyrical | `fec7e400bb2a50f32e1683482bf93da0b480839d` |
| **ament_cmake_ros** | **lyrical** | `c8fac25b5d47888f21aa3ea6f81367862756c942` |
| rosidl | lyrical | `e20a6031e4776f9110b5798f10e4f1be7ad84dba` |
| rosidl_core | lyrical | `2e34a7cb22db268e2bfac06eb8b47615818051ad` |
| rosidl_typesupport | lyrical | `bcc21a8ad1394b0639d2a16d149d2be97e22c713` |
| rosidl_defaults | lyrical | `1c730458cbee50e2941f67e441e0fd5a3d3c7e6b` |
| rcutils | lyrical | `849f33c6ceeafb80899c931d761e7f7d2f4a5bdb` |
| rcl_interfaces | lyrical | `b90e36e4adf5ed878efa2f365a84798f782618cd` |
| example_interfaces | lyrical | `e4f46c5762e433a72b2496bb23b0375ecfc06d1e` |

---

## 3. 验证结果

### T1 colcon 识别工作空间

| 检查 | 结果 |
|---|---|
| `colcon extensions` 数量 | **112** |
| `colcon list` 识别包 | ✅ `mini_pkg  src/mini_pkg  (ros.ament_cmake)` |
| `colcon version-check` | ✅ 全部 up-to-date |
| colcon-ros 扩展加载 | ✅（`colcon_ros 0.5.0`） |

### T2 ament 正常执行配置与构建

`ament_package`（pip editable 安装）→ **`ament_package 0.18.3` 安装并导入成功**。

> **重要纠正（FACT）**：`ament_package` **0.18.3（lyrical）只包含 shell 模板**，
> 不含 `package.xml` 解析器。解析器已迁移到 **`catkin_pkg`**。
> 本阶段的初始测试假设"`ament_package.parser` 存在"是**错误的**，已纠正。

### T3 package.xml 依赖解析

使用 `catkin_pkg 1.1.1` 解析 format 3 的 package.xml：

```
T1.3 name            : demo_pkg 0.1.0
T1.4 buildtool_deps  : ['ament_cmake']
T1.5 build_depends   : ['rclcpp', 'std_msgs']
T1.6 run_depends     : ['ros2launch', 'rclcpp', 'std_msgs']
T1.7 build_type      : ament_cmake
T1 RESULT: PASS
```

✅ 传递依赖正确展开（`run_depends` 含由 `<depend>` 推导的 build 依赖）。

> **踩坑记录（如实记录）**：首次测试使用 `a@b.c` 作为 maintainer email，
> `catkin_pkg` 报 `InvalidPackage: Invalid email "a@b.c"`。
> 说明 `catkin_pkg` 的校验比旧版更严格——这是**行为差异**，不是缺陷。

### T4 最小 CMake 包可以构建 —— **23 个 ament 包全部构建成功**

```
colcon build --merge-install  (ament_cmake workspace)
Summary: 23 packages finished [3.82s]
packages finished: 23
packages failed  : 0
```

| 指标 | 值 |
|---|---|
| 包数 | **23** |
| 用时 | **3.82 s** |
| 失败 | **0** |
| 安装 CMake 配置文件 | **88** 个 |
| `ament_cmake_core` 目录 | ✅ 存在 |
| `ament_package` 模板 | **35** 个文件 |
| 环境 hook 脚本 | **52** 个 |

### T5 构建过程不依赖正式 RootFS 中未提供的工具

| 依赖 | 来源 | 是否在正式 RootFS 中 |
|---|---|---|
| Python 3.14 | 隔离前缀（自建） | ❌ 不在（但**也无需**在） |
| CMake 4.2.3 | Buildroot host 工具 | ❌ 不在 target |
| Ninja 1.13.2 | Buildroot host 工具 | ❌ 不在 target |
| ament_cmake | 源码构建 | ❌ 不在 target |
| catkin_pkg / empy | venv | ❌ 不在 target |

**结论**：全部是 **host 侧构建时依赖**，**不需要**进入正式 RootFS。
这正是 host/target 分离的意义。

### T6 所有 host 侧依赖可追溯

见 `evidence/C0-source-manifest.txt` 与 `evidence/C0-2-source-commits.txt`：
每个仓库有精确 commit，每个 pip 包有精确版本，`ros2.repos` 有 SHA256。

---

## 4. 重要发现

### F1 `ros2.repos` 中 `ament_cmake_ros` 的分支名错误

| 项 | 值 |
|---|---|
| `ros2.repos` 声明 | `ros2/ament_cmake_ros` → **`main`** |
| 实际分支 | `lyrical`, `kilted`, `jazzy`, `humble`, `rolling`, `master`, **无 `main`** |
| 影响 | 若严格按 `ros2.repos` 的 `vcs import`，**该仓库会拉取失败** |
| 实际处理 | 使用 `lyrical` 分支（`c8fac25b`），并确认提供 `ament_cmake_ros_core` |
| 性质 | **FACT**（`git ls-remote` 实测） |

**这是 C0 阶段一个有价值的发现**：官方 ros2.repos 存在分支名不一致。
在 C1 建立可重复构建时必须显式覆盖该仓库的分支。

### F2 `ament_cmake_ros_core` 是 rosidl 的隐藏依赖

| 项 | 说明 |
|---|---|
| `rosidl_runtime_c` 的 `package.xml` 声明 | `<buildtool_depend>ament_cmake_ros_core</buildtool_depend>` |
| 提供者 | **`ros2/ament_cmake_ros`**（不是 `ament/ament_cmake`） |
| 若缺失 | 构建直接失败（`Could not find ament_cmake_ros_core`） |

### F3 colcon 的 `--merge-install` 与 prefix 环境

colcon 的隔离构建**不继承**外部 `AMENT_PREFIX_PATH`，必须显式传
`-DCMAKE_PREFIX_PATH=...`。这是 C1 集成时必须记住的操作要点。

---

## 5. 判定

### **C0-2 = PASS**

| 验收项 | 判定 |
|---|---|
| colcon 能识别工作空间 | **PASS** |
| ament 能正常执行配置与构建 | **PASS**（23 包，0 失败） |
| package.xml 依赖解析正常 | **PASS**（catkin_pkg 1.1.1） |
| 最小 CMake 包可以构建 | **PASS** |
| 构建不依赖正式 RootFS 未提供的工具 | **PASS**（全为 host 侧） |
| 所有 host 侧依赖可追溯 | **PASS** |

### 遗留问题

| # | 问题 | 影响 | C1 处理 |
|---|---|---|---|
| L1 | `ros2.repos` 分支名 `main` 不存在 | 无法直接 `vcs import` | 显式指定 `lyrical` |
| L2 | `ros2.repos` 中 `Fast-DDS` 固定为 **`2.3.x`** | 与 C0-6 中「Fast DDS 3.6」认知不一致 | **C1 必须重新核实** |
| L3 | `cyclonedds` 固定在 **`master`**（非 `11.0.x`） | 版本不可重复 | **C1 必须改正** |

> **L2/L3 是重要发现**：`ros2.repos`（lyrical 分支）把 Fast-DDS 指向 `2.3.x`、
> CycloneDDS 指向 `master`。这与 AEOS-003-A 报告引用的官方 supported-platforms
> 页面（Fast-DDS 3.6.x / Cyclone DDS 11.0.x）**不一致**。
> 详见 [`C0-6-dds-build-readiness.md`](C0-6-dds-build-readiness.md)。

---

## 6. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C0-2-ros2-repos-source.txt` | ros2.repos 来源与 SHA256 |
| `evidence/ros2.repos` | 官方 ros2.repos 副本（105 仓库） |
| `evidence/C0-ros2-repos-list.tsv` | 105 个仓库及固定版本 |
| `evidence/C0-2-source-commits.txt` | 已克隆仓库的精确 commit |
| `evidence/C0-2-ament-colcon.log` | T1–T5 验证日志 |
| `evidence/C0-2-ament_cmake-build.log` | 23 包 colcon 构建完整日志 |
| `evidence/C0-3-ament-cmake-ros-build.log` | ament_cmake_ros 构建日志 |
