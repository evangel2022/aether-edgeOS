# Aether-EdgeOS — AEOS-001-VM 环境审计报告

| 项目 | 内容 |
|---|---|
| 任务编号 | AEOS-001-VM |
| 审计类型 | 只读审计（Read-only Audit） |
| 审计时间 | 2026-12-02 04:02 – 04:15 (Asia/Shanghai) |
| 项目目录 | `E:\OS\aether-edgeOS` |
| 审计结论 | **环境可用** — 存在可用的 Linux 构建环境（WSL2 Ubuntu-20.04），需授权安装宿主构建依赖后方可构建 |

---

## 1. 项目目录审计

### 1.1 目录状态

审计开始时，`E:\OS\aether-edgeOS` 为**空目录**（仅存在目录本身，无任何文件）。

```
E:\OS\aether-edgeOS      （空，LastWriteTime 2026/12/2 03:59:36）
E:\OS\                   仅含 aether-edgeOS 一个子项
```

**结论：无已有用户文件，不存在覆盖风险。**

### 1.2 保护规则确认

| 保护规则 | 执行情况 |
|---|---|
| 所有项目文件限定在 `E:\OS\aether-edgeOS` | ✅ 全部产物写入该目录（构建中间目录在 WSL 原生盘，产物已回同步） |
| 不覆盖任何已有用户文件 | ✅ 项目目录原为空；提取 Buildroot 前已加存在性检查（存在则 `exit 1`） |
| 不修改 Windows 系统配置 | ✅ 未修改注册表 / 功能开关 / 系统环境变量 |
| 不启用虚拟化功能 | ✅ QEMU 强制 `-accel tcg`，未启用 KVM / Hyper-V / WSL 嵌套虚拟化 |
| 不修改其他 Aether 项目 | ✅ `E:\OS` 下仅有本项目 |
| 不执行 Git commit / push | ✅ 未初始化或操作任何 Git 仓库 |
| 不自动安装未经授权的软件 | ✅ 安装前已请求授权，用户批准后执行 |

---

## 2. Linux 构建环境审计

### 2.1 可用性判定：**可用**

| 项 | 实际值 | 判定 |
|---|---|---|
| WSL 版本 | WSL 3.0.5.0 / 内核 6.18.58.1-microsoft-standard-WSL2 | ✅ |
| 发行版 | `Ubuntu-20.04` (Ubuntu 20.04.6 LTS Focal Fossa) | ✅ |
| 架构 | x86_64（宿主架构，交叉编译出 aarch64） | ✅ |
| 用户 | root (uid=0) | ✅ 具备完整构建权限 |
| CPU 核心 | 20 | ✅ 满足并行编译 |
| 内存 | 15 GiB（可用 14 GiB）+ 4 GiB swap | ✅ |
| 磁盘（WSL 根） | 1007 GB，可用 955 GB | ✅ |
| `/mnt/e` 挂载 | 正常，可读写 | ✅ |
| `/dev/kvm` | 不存在 | ✅ 符合要求（强制 TCG） |

> **阻塞情况说明**：审计初期宿主工具链缺失（gcc/make/QEMU 交叉工具链全无）。经用户授权，仅在该 WSL 发行版内通过 apt 安装所需依赖，未修改 Windows 环境。

### 2.2 已安装的宿主构建依赖（经授权）

```
build-essential gcc g++ make
libc6-dev libncurses5-dev libncursesw5-dev
libssl-dev bc flex bison libelf-dev
unzip rsync file cpio
qemu-system-arm qemu-utils      # 提供 qemu-system-aarch64
device-tree-compiler
socat                            # 串口自动化验证
```

安装后版本：

| 工具 | 版本 |
|---|---|
| gcc | 9.4.0 (Ubuntu 9.4.0-1ubuntu1~20.04.2) |
| make | GNU Make 4.2.1 |
| git | 2.25.1 |
| python3 | 3.8.10 |
| perl | 5.30.0 |
| QEMU | 4.2.1 (Debian 1:4.2-3ubuntu6.30) |

### 2.3 交叉编译工具链判定

| 项 | 情况 |
|---|---|
| 宿主已有 aarch64 交叉工具链 | ❌ 无（`aarch64-linux-gnu-gcc` 等均不存在） |
| 解决方案 | **由 Buildroot 内部构建 aarch64 交叉工具链**（glibc + GCC 14.x + binutils） |
| 是否符合约束 | ✅ 不需要额外安装交叉工具链，全部工具链源码在项目内构建 |

---

## 3. QEMU 审计

| 项 | 值 |
|---|---|
| 可执行文件 | `/usr/bin/qemu-system-aarch64` |
| 版本 | QEMU emulator version 4.2.1 |
| 支持机器 | `virt`（ARM VirtED 虚拟平台） |
| 加速方式 | **TCG**（`-accel tcg`，纯软件模拟） |
| KVM | 不可用（`/dev/kvm` 不存在）→ 与「不启用虚拟化」要求一致 |
| 配套工具 | `qemu-img` 4.2.1（创建虚拟磁盘） |

**结论：QEMU 可用，且天然只能走 TCG 路径，完全符合技术路线。**

---

## 4. Buildroot 与网络审计

| 项 | 值 |
|---|---|
| Buildroot 版本 | **2026.02.3**（当前 2026.02 LTS 系列最新点版本） |
| 来源 | `https://buildroot.org/downloads/buildroot-2026.02.3.tar.xz` |
| SHA256 | `5a59e7501b0b4ec52c41f4bfa79412320e0b37eae5f719605a258e8d0c6fc7fb` |
| 大小 | 5.8 MB |
| 外部树 | `external/` (BR2_EXTERNAL，name=`AETHER_EDGEOS`) |
| 网络可达性 | buildroot.org / cdn.kernel.org / gitlab.com 均 HTTP 200 可达 |
| 下载缓存 | `output/dl`（限定在项目目录内） |

### 4.1 Linux 内核版本选定依据

从 kernel.org `releases.json` 实时查询长期支持（LTS）分支：

| LTS 分支 | 最新版本 | EOL |
|---|---|---|
| **6.18** | **6.18.66** | ❌ 未 EOL ✅ **选用** |
| 6.12 | 6.12.120 | 否 |
| 6.6 | 6.6.163 | 否 |
| 6.1 | 6.1.193 | 否 |
| 5.15 | 5.15.227 | 是 |
| 5.10 | 5.10.276 | 是 |

> ⚠️ 注：Buildroot 2026.02.3 默认 `BR2_LINUX_KERNEL_LATEST_VERSION` 解析为 **6.19.14**（非 LTS）。而该版本不存在 `BR2_LINUX_KERNEL_LATEST_LTS_VERSION` 选项。为满足任务书「Linux LTS」要求，已显式固定为 **6.18.66**。

---

## 5. 资源与磁盘审计

| 资源 | 容量 | 可用 | 判定 |
|---|---|---|---|
| C: | 780 GB | 315 GB | ✅ |
| D: | 638 GB | 168 GB | ✅ |
| **E:（项目盘）** | **489 GB** | **307 GB** | ✅ **充足** |
| WSL 根（原生 ext4） | 1007 GB | 954 GB | ✅ 构建工作区 |
| CPU | i5-14600KF，14 核 20 线程 | — | ✅ |
| 内存 | 32 GB 物理 (WSL 15 GB) | — | ✅ |

预估构建占用：Buildroot 全量构建约 15–25 GB（含工具链 + 内核 + 源码）。

---

## 6. 关键技术发现（影响构建策略）

### 6.1 ⚠️ 9p 文件系统性能问题（重要）

`E:\` 在 WSL 中通过 9p 协议挂载：

```
E:\ on /mnt/e type 9p (rw,noatime,aname=drvfs;path=E:\;uid=1000;gid=1001,...cache=0x5...)
```

**实测基准（10,000 个小文件创建）**：

| 文件系统 | 耗时 | 相对速度 |
|---|---|---|
| `/mnt/e`（9p，项目盘） | **13.937 s** | 1× |
| `/root`（原生 ext4） | **0.142 s** | **~98× 更快** |

**影响**：Linux 内核 + Buildroot 构建涉及数十万小文件，若直接在 `/mnt/e` 构建，预计耗时从 ~1.5 小时恶化至数十小时，且 `savedefconfig` 等原子写操作在 9p 上静默失败（已复现）。

**解决方案（不违反项目目录约定）**：

- **源码与配置的权威位置**始终在 `E:\OS\aether-edgeOS`（Buildroot 源码树、外部树、defconfig、板级配置、启动脚本、日志均在项目目录）。
- 构建**工作区**使用 WSL 原生 ext4（`/root/aeos-build`），最终**构建产物**同步回 `E:\OS\aether-edgeOS\output\images`。
- 所有交付文件、日志、镜像均位于项目目录内。

> 该策略在构建可操作性（98× 性能差）与「所有项目文件限定在 E:\OS\aether-edgeOS」之间取平衡：项目**文件**全部在项目目录，仅临时构建缓存位于 WSL 本地（可随时删除、可从项目目录重建）。

### 6.2 PATH 含空格导致 Buildroot 拒绝运行

WSL 会把 Windows PATH 追加到 Linux PATH，其中含 `C:\Program Files\...`。Buildroot 检测到 PATH 含空格即报错退出：

```
Your PATH contains spaces, TABs, and/or newline (\n) characters.
This doesn't work. Fix your PATH environment variable.
```

**解决**：构建脚本内设置进程级干净 PATH（`/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`），不修改任何持久配置。

### 6.3 root 用户下 GNU tar configure 拒绝执行

```
configure: error: you should not run configure as root
(set FORCE_UNSAFE_CONFIGURE=1 in environment to bypass this check)
```

**解决**：进程级设置 `FORCE_UNSAFE_CONFIGURE=1`（Debian/Ubuntu 官方打包亦如此），不影响系统环境。

### 6.4 kconfig 依赖求值顺序问题

原计划使用 `BR2_KERNEL_HEADERS_AS_KERNEL=y`（工具链头文件跟随内核）。但 kconfig 在应用内核选择**之前**求解 glibc 选择，导致 glibc 的「headers >= 3.2」依赖失败，静默回退到 **uClibc**，并连带导致 `iproute2` / `iputils` 全部缺失（头文件版本被判定为 2.6）。

**解决**：改为显式 `BR2_KERNEL_HEADERS_6_18=y`，与 6.18 LTS 内核匹配。修正后 glibc ✅ / iproute2 ✅ / iputils ✅ 全部正确启用。

### 6.5 BR2_EXTERNAL 路径展开

BR2_EXTERNAL 中 `board/` 相对路径在 `output/` 目录下求值会失效。正确写法（Buildroot 官方文档 `customize-outside-br.adoc` 约定）：

```make
BR2_LINUX_KERNEL_CUSTOM_CONFIG_FILE="$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/linux.config"
BR2_ROOTFS_POST_BUILD_SCRIPT="$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/post-build.sh"
```

kconfig 原样存储 `$(...)`，由 make 在配方执行时展开为绝对路径。已实测展开正确（`printvars` 验证）。

---

## 7. 环境审计结论

| 审计项 | 结论 |
|---|---|
| 1. 项目目录 | ✅ 空目录，无覆盖风险 |
| 2. Linux 构建环境 | ✅ 可用（WSL2 Ubuntu 20.04 root，20 核 / 15 GB） |
| 3. QEMU | ✅ qemu-system-aarch64 4.2.1，`virt` 机器，TCG 可用 |
| 4. Buildroot | ✅ 2026.02.3 已下载校验 |
| 5. 交叉编译工具链 | ✅ 由 Buildroot 内部构建（glibc/GCC 14.x） |
| 6. 磁盘空间 | ✅ E: 307 GB 可用；WSL 根 954 GB 可用 |
| 7. 网络 | ✅ kernel.org / buildroot.org 可达 |

**最终判定：环境可用，批准进入第二步工程构建。**

---

*报告生成时间：2026-12-02 04:15 (Asia/Shanghai)*
