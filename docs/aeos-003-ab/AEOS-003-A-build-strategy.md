# AEOS-003-A — ROS 2 构建方案评估

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A |
| 模式 | READ-ONLY AUDIT（**未执行任何实际 ROS 构建**） |
| 证据日期 | 2026-12-02 |

---

## 0. 前置结论（决定方案可行性的硬约束）

| # | 约束 | 性质 |
|---|---|---|
| C1 | Buildroot 不在 ROS 官方支持平台表（连 Tier 3 都没有） | FACT |
| C2 | Buildroot 中 **ament/colcon/empy 全部缺失** | FACT |
| C3 | Buildroot 只有 Python **3.14.5**（ROS 支持上界） | FACT |
| C4 | `rosidl` 构建期需执行**目标架构的 Python 代码生成器** | FACT（ROS 构建机制） |
| C5 | Buildroot 的 `ninja`/`cmake` 主要面向 **host** | FACT |
| C6 | ROS 官方[交叉编译文档](https://docs.ros.org/en/lyrical/Developer-Tools/Build/About-Cross-Compilation.html)只给通用原则，**无 Buildroot 方案** | FACT |

---

## 1. 三个候选方案

### 方案 1：Buildroot 原生 package / BR2_EXTERNAL 集成

**做法**：在 `external/package/` 下为每个 ROS 2 包（含 ament、colcon 的 target 部分）
写 `Config.in` + `.mk`，全部由 Buildroot 交叉编译。

| 维度 | 评估 |
|---|---|
| 可重复构建 | 🟢 **最强**（Buildroot 机制保证） |
| 工具链一致性 | 🟢 **最强**（单一工具链、单一 sysroot） |
| 依赖管理 | 🔴 最难（需手写 29–60 个包的依赖图） |
| 维护成本 | 🔴 **极高**（每次 ROS 升级需同步数十个包） |
| 构建时间 | 🟡 中（增量构建友好） |
| 最终镜像体积 | 🟢 最小（可按需裁剪） |
| 升级难度 | 🔴 高 |
| **rosidl 交叉编译** | 🔴 **需解决"目标侧 Python 执行"问题**（可用 qemu-user 或 host python + target codegen 折中） |

**最大优点**：符合 Aether-EdgeOS 已有工程体系（与 `aether-core` 的集成方式一致）。
**最大风险**：工作量巨大，且 `rosidl` 生成器需要"在构建期运行目标代码"。

---

### 方案 2：Buildroot 工具链 + sysroot + ROS 2 colcon 工作空间

**做法**：用 Buildroot 产出的 `aarch64-buildroot-linux-gnu-` 工具链和
`output/host/aarch64-buildroot-linux-gnu/sysroot`，在 host 上跑 **colcon** 交叉编译 ROS 2，
产物安装到暂存目录后打包进 RootFS。

| 维度 | 评估 |
|---|---|
| 可重复构建 | 🟡 中（colcon 工作空间状态易漂移） |
| 工具链一致性 | 🟢 强（复用 Buildroot sysroot） |
| 依赖管理 | 🟢 **好**（colcon/rosdep 自动解析） |
| 维护成本 | 🟡 中（跟随 ROS 上游，但需维护交叉编译工具链文件） |
| 构建时间 | 🟡 中 |
| 最终镜像体积 | 🟡 中（需手工裁剪 colcon 产物） |
| 升级难度 | 🟢 **较低**（换 rosdistro 分支即可） |
| **rosidl 交叉编译** | 🟢 **较好**：colcon 提供 `--cmake-toolchain-file`，社区有成熟做法 |
| 引入 Buildroot 外依赖 | 🟡 需要在 host 安装 colcon（Python 包） |

**最大优点**：**避开 ament/colcon 的 Buildroot 打包工作**，直接用 ROS 官方构建系统，
这是 ROS 社区事实上的交叉编译路径。
**最大风险**：产物不受 Buildroot 追踪，需要自定义"打包进 RootFS"的钩子（可用
`BR2_ROOTFS_OVERLAY` 或自定义 post-build 步骤）。

---

### 方案 3：独立 ROS 2 交叉编译工作空间 + 产物集成到 Robotics RootFS

**做法**：完全独立于 Buildroot 的 ROS 2 工作空间（自己的工具链文件、自己的 sysroot），
构建出 `install/` 目录，再整体作为 RootFS overlay 或 tar 集成。

| 维度 | 评估 |
|---|---|
| 可重复构建 | 🟡 中（依赖独立工作空间的状态） |
| 工具链一致性 | 🟡 **弱**（必须手工保证与 Buildroot 工具链一致，否则 ABI 风险） |
| 依赖管理 | 🟢 好（colcon 自动） |
| 维护成本 | 🟢 低 |
| 构建时间 | 🟡 中 |
| 最终镜像体积 | 🟡 中 |
| 升级难度 | 🟢 低 |
| **ABI 风险** | 🔴 **最高**（两套工具链易漂移） |

**最大优点**：与 Buildroot 完全解耦，最易实现。
**最大风险**：**ABI 漂移**——若独立工作空间的 glibc/libstdc++ 与镜像不一致，运行期崩溃。
本方案若要安全，**必须强制复用 Buildroot 的 sysroot 与工具链**，那实际就退化为方案 2。

---

## 2. 对比矩阵

| 维度 | 方案 1（BR 原生） | 方案 2（BR 工具链 + colcon） | 方案 3（独立工作空间） |
|---|---|---|---|
| 可重复构建 | 🟢 最强 | 🟡 中 | 🟡 中 |
| 工具链一致性 | 🟢 最强 | 🟢 强 | 🔴 弱（易漂移） |
| 依赖管理 | 🔴 最难 | 🟢 好 | 🟢 好 |
| 维护成本 | 🔴 最高 | 🟡 中 | 🟢 低 |
| 构建时间 | 🟡 中 | 🟡 中 | 🟡 中 |
| 镜像体积可控性 | 🟢 最好 | 🟡 中 | 🟡 中 |
| 升级难度 | 🔴 高 | 🟢 较低 | 🟢 低 |
| 与 Aether 现有体系一致 | 🟢 一致 | 🟡 新增工具 | 🔴 割裂 |
| ABI 风险 | 🟢 低 | 🟢 低 | 🔴 高 |
| **综合可行性** | 🔴 低（工作量） | 🟢 **最高** | 🟡 中 |

---

## 3. 推荐方案：**方案 2（Buildroot 工具链 + sysroot 驱动的 colcon 交叉构建）+ 方案 1 的分阶段收敛**

### 3.1 推荐理由（逐条对应约束）

1. **绕过 C2（ament/colcon 缺失）**：直接在 host 用 colcon，不必在 Buildroot 里
   重建 29–60 个 Python 包。这是本方案相对方案 1 的决定性优势。
2. **满足 C4（rosidl 目标侧代码生成）**：colcon/ament 的交叉编译流程允许在
   **host 上运行生成器**、把结果按 target 编译，这正是 ROS 官方工具链文件模式。
3. **守住 C1/C3 的"非支持平台"现实**：既然得不到官方支持，就应尽量贴近
   **ROS 上游最小改动**的路径，而 colcon 正是上游自己的构建系统。
4. **保证 ABI 一致性（C5/R5）**：强制 `--cmake-toolchain-file` 指向
   Buildroot 产出的 `aarch64-buildroot-linux-gnu-` 工具链，并令
   `CMAKE_SYSROOT` 指向 `output/host/aarch64-buildroot-linux-gnu/sysroot`。
5. **符合产品优先级**：可分阶段只构建基础 Runtime，镜像体积可控；
   ROS 按需启动，不阻塞 TUI。

### 3.2 混合策略（推荐落地方式）

```
阶段 R1（最小验证）
  colcon 交叉构建：rcutils → rcl → rclcpp → fastcdr → FastDDS → rmw_fastrtps_cpp
  → rosidl_runtime_c/cpp → std_msgs
  目标：跑通 talker/listener（C++）
  产物：作为 BR2_ROOTFS_OVERLAY 集成

阶段 R2（完整基础 Runtime）
  + rclpy（pybind11）、ros2cli、launch、tf2、lifecycle、参数管理
  + common_interfaces

阶段 R3（工程化收敛）
  对稳定不变的包，逐步迁移为 BR2_EXTERNAL 原生 package（方案 1 子集）
  以换取更强的可重复构建与体积控制
```

### 3.3 关键实现要点（供下一阶段执行）

| 要点 | 做法 |
|---|---|
| 工具链文件 | 手写 `aarch64-aether.cmake`：`CMAKE_SYSTEM_NAME=Linux`、`CMAKE_SYSTEM_PROCESSOR=aarch64`、`CMAKE_C_COMPILER=aarch64-buildroot-linux-gnu-gcc`、`CMAKE_CXX_COMPILER=...g++`、`CMAKE_SYSROOT=<sysroot>`、`CMAKE_FIND_ROOT_PATH_MODE_*=ONLY` |
| Python 版本 | 必须使用 **target python3.14**（需先启用 `BR2_PACKAGE_PYTHON3`）或与之 ABI 一致的 host python |
| rosidl 生成器 | 在 host 运行（`PYTHON_EXECUTABLE` 指向 host python），`*_GENERATOR_EXECUTABLE` 指向 host 版 |
| 依赖来源 | 按 `ros2.repos` 固定 commit（Git 写操作禁止 → 使用 `vcs import` 之外的**只读 tarball 下载**方案，需授权 A1） |
| 产物集成 | `BR2_ROOTFS_OVERLAY` 指向 `install/` 合并目录；不修改 Buildroot 包系统 |
| 版本锁定 | 记录 `ros2.repos` 中每个仓库的 commit hash，形成 `ROS-LOCK.md` |

---

## 4. 方案 2 的风险与缓解

| 风险 | 等级 | 缓解 |
|---|---|---|
| colcon 工作空间不可重复 | 🟡 | 固定 `ros2.repos` commit + 记录 `ros2 pkg xml` 输出 |
| host 缺少 colcon | 🟡 | 需授权 A4 安装 colcon/ament（pip，隔离在 venv） |
| 产物未被 Buildroot 追踪 | 🟡 | 生成 `ROS-MANIFEST.txt`（包名/版本/sha256）纳入交付 |
| 镜像体积失控 | 🟡 | 只集成 `ros2.repos` 子集；用 `install/` 中实际被依赖的包 |
| Python 3.14 兼容 | 🔴 | 见依赖矩阵 §3.2 阻塞 1；需早期冒烟验证 |
| 交叉编译时 rosidl 失败 | 🔴 | 优先用官方 `ros2.repos` + 社区已验证的 toolchain file |

---

## 5. 明确不推荐的路径

| 路径 | 不推荐原因 |
|---|---|
| 复制 Ubuntu ROS deb 包 | 任务书禁止；且 glibc/Python/依赖图不一致，**必然**不可靠 |
| 在 target 上本地编译 ROS | 镜像无编译器；且与"响应速度优先"矛盾 |
| 使用 `docker buildx` 交叉构建 | 需要 Docker daemon（当前未运行）且引入容器依赖，与任务书"不安装软件"冲突 |
| 直接用 Ubuntu Noble 替换 Buildroot | 违背项目定位（精简嵌入式 OS） |

---

## 6. 决策建议

> **首选：方案 2（Buildroot 工具链 + sysroot 驱动的 colcon 交叉构建），
> 并以方案 1 的子集作为长期收敛目标。**

先决条件（缺一不可）：

1. 解决 **Python 3.14 兼容性**（阻塞 1）—— 否则整个方案不成立。
2. 获得 **A1–A4 授权**（下载 ROS 源码、写文件、改 defconfig、装 host colcon）。
3. 先做 **R1 最小验证**（talker/listener），再决定是否投入完整 Runtime。

---

*本方案评估未执行任何实际 ROS 构建，符合 READ-ONLY 审计约束。*
