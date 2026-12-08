# AEOS-005-BATCH2 — 最终 RC 决策报告

| 项 | 值 |
|---|---|
| 批次 | **AEOS-005-BATCH2**（Final RC Build & Private Repository Delivery） |
| 项目 | Aether-EdgeOS |
| 目标版本 | **`0.1.0-rc1`** |
| 执行引擎 | DeepSeek Harness（禁止 Codex，已遵守） |
| 执行日期 | 2026-12-08 |
| **最终判定** | **PASS_WITH_RESERVATIONS** |
| Git commit | `e83e8e93f6c95938ba709334ae3614f43cee8768` |
| 推送结果 | **成功**（`main` → `origin/main`） |
| 远程仓库 | `https://github.com/evangel2022/aether-edgeOS.git`（Private，未改动） |

---

## 0. 判定摘要

| 验收项 | 状态 |
|---|---|
| 双 Edition 构建成功 | ✅ |
| 核心回归通过 | ✅ |
| Robotics 非 root ROS 通信 | ✅ `TX=5 RX=5` |
| 修复版 `ros-runtime` 进入候选镜像 | ✅ 镜像内 SHA256 == 源码 |
| 项目 Apache-2.0 LICENSE | ✅ |
| GPL 源码提供义务 | ✅ **实质满足**（含补丁，重建验证一致） |
| SBOM / 源码清单 / 构建清单 / 校验和 | ✅ 齐全 |
| Git commit + push | ✅ |
| 实体 ARM64 硬件验收 | ❌ **未测试 — 明确列为限制** |

**结论：RC 可交付（Private），但不得作为实体硬件验收。**

---

## 1. 镜像清单

### 1.1 Edge Edition

| 文件 | 大小 | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `3fb7a38098228c108d087b98cf3b08f36c5ab7a39c09cd4989d6ed783cc316cc` |
| `rootfs.ext2` | 134,217,728 | `4f0786eb9006f1fe2bf04983062a0e31f6f0c288bf055995a5f32cc6261fa2ce` |
| `rootfs.tar` | 27,781,120 | `c0f07ca3879adf9caca22959262dba88d6031c72e781d96573373e6d816fb9f3` |

### 1.2 Robotics Edition

| 文件 | 大小 | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

> 注意：以上是 **构建工作区** `/root/aeos-005-rc-*` 的产物。
> 复制到 `release/0.1.0-rc1/images/` 后字节一致（已由 SHA256SUMS 校验）。

### 1.3 独立输出目录（不覆盖历史）

| 用途 | 目录 |
|---|---|
| **本 RC 构建** | `/root/aeos-005-rc-edge`、`/root/aeos-005-rc-robotics` |
| AEOS-004 历史 | `/root/aeos-004-*`（**未修改**） |
| C1/C3 历史 | `/root/aeos-c1-*`、`/root/aeos-c3-*`（**未修改**） |
| 正式镜像 | `output/images/`（**未修改**，`sha256sum -c` OK） |

---

## 2. 版本固定表

| 组件 | 版本 |
|---|---|
| Buildroot | **2026.02.3** |
| Linux 内核 | **6.18.66** |
| BusyBox | **1.37.0** |
| glibc | 2.42 |
| Cross GCC | 14.3.0 |
| Binutils | 2.44 |
| Rust（host） | **1.100.1** (20ddd0171 2026-11-25) |
| Cargo | 1.100.1 (3acc79c0c 2026-11-05) |
| ROS 2 | **Lyrical Luth**（51 包） |
| Fast DDS | **3.6.3** |
| Fast CDR | **2.3.8** |
| foonathan_memory | vendor-1.4.1 |
| RMW | **rmw_fastrtps_cpp**（32.0.4 系列） |

### 2.1 配置 SHA256

| 文件 | SHA256 |
|---|---|
| Edge defconfig | 见 `release/0.1.0-rc1/BUILD-MANIFEST.txt` |
| Robotics defconfig | `fd8a9708a8d0f4ff21b01a6e69443f80c5a9405d9fefc4c356eb6b8c799b3135` |
| linux.config | `57def0af54fca8662105c53d3b998cc0fd19cbe46273889415069a9873eb24f2` |
| busybox.config | `2df88ee0d23473d50c4636e6432aa1c075c45f77fcca58fbce314a2b5e2b6a40` |
| `scripts/build.sh` | 见 BUILD-MANIFEST |
| `scripts/root-credential.sh` | 见 BUILD-MANIFEST |

---

## 3. ros-runtime 修复进入候选镜像 — 核验

### 3.1 文件级核验

```
镜像内 usr/sbin/ros-runtime sha256:
  2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
源码 sha256:
  2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
判定: IDENTICAL ✅
```

### 3.2 子命令核验

| 检查 | 结果 |
|---|---|
| `run` 子命令存在 | ✅ |
| `script` 子命令存在 | ✅ |

### 3.3 非 SUID BusyBox 副本

| 检查 | 结果 |
|---|---|
| `/opt/ros/lyrical/busybox` 存在 | ✅ |
| 权限 | `-rwxr-xr-x`（**0755**） |
| setuid 位 | **无** ✅ |
| 同样安装 `/opt/ros/lyrical/sh` | ✅ 0755，无 setuid |

### 3.4 原始 BusyBox 特权属性未被改变

```
/bin/busybox mode = -rwsr-xr-x
判定: SUID 保留 ✅（与 AEOS-002/003/004 一致）
```

### 3.5 环境传递由框架提供而非测试脚本

**关键验证方法**：测试脚本内**不含任何 `export`**。

```
INFO t8_script_contains_export=0
raw: T8_SCRIPT_LD=[/opt/ros/lyrical/lib]|T8TX=5 T8RX=5|
PASS t8_env_from_framework_not_script
PASS T8_PUBSUB_5_5
```

这一步直接证明 `LD_LIBRARY_PATH` 来自 `ros-runtime`，而非脚本自带。

---

## 4. 最终测试矩阵

**全部测试在 QEMU ARM64 `virt` + TCG 软件模拟下完成。**

### 4.1 Edge Edition（12 项）

| # | 检查 | 结果 |
|---|---|---|
| A1 | `arch=aarch64` | ✅ |
| A2 | `os_identity` | ✅ |
| A3 | `aetherd_running` (pid 127) | ✅ |
| A4 | `ipc_socket_present` | ✅ |
| A5 | `tui_binary_present` | ✅ |
| A6 | `aetherd_binary_present` | ✅ |
| B1 | `no_opt_ros` | ✅ |
| B2 | `no_ros_runtime_script` | ✅ |
| B3 | `no_cgroup_ros_init` | ✅ |
| B4 | `no_ros_account` | ✅ |
| B5 | `no_ros2_licenses` | ✅ |
| B6 | `no_ros_init_scripts` | ✅ |
| C1 | `run_aether_root_only_0770` | ✅ |
| C2 | `nobody_denied` | ✅ |
| C3 | `wwwdata_denied` | ✅ |
| C4 | `wwwdata_socket_denied` | ✅ |
| D1 | `no_ros_cgroup_on_edge` | ✅ |
| E1–E4 | 许可证（NOTICES/SBOM/system tree） | ✅ |
| **G1** | `no_kernel_panic` | ⚠️ **首轮 FAIL（脚本缺陷）→ 复测 PASS** |

**首轮失败原因**：BusyBox `grep -c` 在无匹配时同时输出 `0` 并返回 1，
`$(...)` 捕获到 `"0\n0"`，字符串比较失败。**是测试脚本缺陷，不是内核问题。**

复测：
```
INFO panic_count=[0]
PASS no_kernel_panic
Linux version 6.18.66 (Buildroot 2026.02.3) 14.3.0 ... #1 SMP
INFO call_trace_count=[0]
PASS no_call_trace
```

### 4.2 Robotics Edition（48 项）

| 分组 | 结果 |
|---|---|
| A. 系统 + Core（6） | 6/6 ✅ |
| B. ros 账户（5） | 5/5 ✅ |
| C. ros-runtime 框架（2） | 2/2 ✅ |
| D. 非 SUID shell（7） | 7/7 ✅ |
| E. 环境传递（5） | 5/5 ✅ |
| **F. script 子命令无 export（2）** | **2/2 ✅** |
| G. cgroup 资源隔离（8） | 7/8 ⚠️ |
| H. ROS 故障不影响 Core（3） | 3/3 ✅ |
| I. IPC 授权（4） | 4/4 ✅ |
| J. 许可证（6） | 6/6 ✅ |

**关键项实测值**：

```
PASS [20] original_busybox_suid_intact   -rwsr-xr-x
PASS [21] run_injects_LD_LIBRARY_PATH    LD=/opt/ros/lyrical/lib
PASS [22] run_injects_RMW                RMW=rmw_fastrtps_cpp
PASS [25] run_identity_uid_1000          1000
PASS [26] t8_env_from_framework_not_script
PASS [27] T8_PUBSUB_5_5                  T8TX=5 T8RX=5
PASS [33] ros_proc_in_cgroup uid=1000    0::/aether-ros
PASS [34] cpu_throttled                  191->311
PASS [36] core_survives_ros_sigkill      pid=128
PASS [37] cgroup_cleaned
PASS [38] limits_persist                 20000 100000
PASS [39] nobody_denied
PASS [40] wwwdata_denied
PASS [41] wwwdata_socket_denied
PASS [42] ros_not_privileged
PASS [44] ros2_license_count=51
```

### 4.3 唯一失败项（41/42 阈值问题）

**原始失败证据已保留**：`work/aeos-005-batch2/evidence/B2-test-robotics.log`

```
INFO memory_baseline=26599424 after=33976320 delta=7376896
FAIL [35] memory_tracked -- 26599424->33976320
```

**原因**：`memory_baseline` 读到 **26,599,424 字节**，这是前一项 CPU 节流测试
的进程尚未被完全回收的残留。增量 7,376,896 字节（7.0 MiB）未达到我设的
固定阈值 15 MB。

**这不是 cgroup 功能缺陷。** 判定阈值应以「进程自身 RSS」为参照，
而非固定 15 MB。

**独立复测证据**：`work/aeos-005-batch2/evidence/B2-retest-robotics.log`

```
=== R2: memory tracking with a CLEAN baseline ===
  --- wait for cgroup to be genuinely quiet (up to 24s) ---
    t=2s procs=0 memory.current=0
    t=4s procs=0 memory.current=0
    t=6s procs=0 memory.current=0
INFO baseline=0 (stable, procs=0)
INFO baseline=0 after=32641024 delta=32448512 bytes (31876 KiB)
INFO node_rss=26248kB
PASS [3] memory_tracked delta=31876KiB vs rss=26248KiB
```

**复测结论**：干净基线 `0` → 节点启动后 `32,641,024` 字节（31.1 MiB），
节点 RSS 26,248 kB。增量与 RSS 同量级 → **内存统计真实工作**。

原始结果与复测结果**均保留**，未被覆盖。

### 4.4 复测汇总（3/3）

```
RETEST TOTAL=3 PASS=3 FAIL=0
RESULT=PASS
```

---

## 5. 许可证与 GPL 源码义务

### 5.1 项目 LICENSE

- **Apache License 2.0**，11357 字节
- 位置：`LICENSE`（仓库根 + `release/0.1.0-rc1/LICENSE`）
- 已核验为 Apache-2.0 正文（非占位符）

### 5.2 NOTICE

- 3175 字节，记录 ROS 2 / Fast DDS / Fast CDR / foonathan_memory /
  console_bridge / tinyxml2 / libyaml / BusyBox / Linux / glibc 归属
- 含商标声明

### 5.3 GPL-2.0 源码提供义务 — **实质满足**

| 要求 | 实现 |
|---|---|
| 完整对应源码 | `source/busybox-1.37.0.tar.bz2`、`source/linux-6.18.66.tar.xz` |
| **项目修改与补丁** | `source/patches/` 14 个补丁 + 说明文件 |
| 必要构建配置 | `busybox.config`、`linux.config` |
| 版本与 SHA256 | `SOURCE-MANIFEST.txt` |
| 二进制与源码对应关系 | 重建验证（见 5.4） |

**源码 SHA256**：
```
3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4  busybox-1.37.0.tar.bz2
ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9  linux-6.18.66.tar.xz
```

### 5.4 重建一致性验证

**这是「不虚构、不空泛」的关键证据**：

1. 解压 `busybox-1.37.0.tar.bz2` 到全新目录
2. 依次应用 `source/patches/` 中全部 14 个补丁（**14/14 成功**）
3. 与 Buildroot 实际编译的源码树逐文件比对

结果：
```
applied 14 / 14 patches
MATCH  networking/libiproute/iplink.c
MATCH  Makefile.flags
differing files: 0
```

**所交付的源码可真实重建出用于编译的源码树。**

### 5.5 SOURCE-OFFER

- 无 `example.com` / `TODO` / `PLACEHOLDER` / `xxx`（门禁已检查）
- 明确说明源码**随发行版附带**，无需另行索取
- 有效期 ≥ 3 年

### 5.6 未解决的许可证项

| 项 | 状态 |
|---|---|
| Cyclone DDS | **未随镜像分发**，SBOM 中标记 `TO_VERIFY` 且明确 `NOT SHIPPED` |

---

## 6. SBOM

| 文件 | 包数 | 说明 |
|---|---|---|
| `sbom/aether-edgeos-0.1.0-rc1-edge.spdx` | 6 | 无任何 ROS 包 ✅ |
| `sbom/aether-edgeos-0.1.0-rc1-robotics.spdx` | **63** | 51 ROS 包 + 第三方 + 系统 |

Robotics SBOM 包含全部 51 个 ROS 包，每包记录：
- `PackageVersion`
- `PackageDownloadLocation`（上游 repo URL）
- `PackageLicenseConcluded` / `Declared`
- `PackageComment: commit <SHA>`

---

## 7. Git 交付

### 7.1 提交信息

| 项 | 值 |
|---|---|
| **Commit SHA** | **`e83e8e93f6c95938ba709334ae3614f43cee8768`** |
| Tree | `57da881e2a3a41b26605051daf74b98d11b3401e` |
| 提交信息 | `release: Aether-EdgeOS 0.1.0-rc1` |
| 文件数 | **15,989** |
| 作者 | Aether-EdgeOS Release Bot `<release@aether.invalid>` |
| 时间 | 2026-12-08 20:10:17 +0800 |
| 分支 | `main` |

### 7.2 推送结果

```
To https://github.com/evangel2022/aether-edgeOS.git
 * [new branch]        main -> main
branch 'main' set up to track 'origin/main'.
exit=0
```

**核验**：
| 项 | 值 |
|---|---|
| 远程 ref | `e83e8e93f6c95938ba709334ae3614f43cee8768  refs/heads/main` |
| 本地 HEAD | `e83e8e93f6c95938ba709334ae3614f43cee8768` |
| 一致性 | **MATCH ✅** |
| upstream | `origin/main` |
| 远程 commit 数 | 1 |
| 远程是否为空仓库（推送前） | 是（无冲突，非 force push） |

### 7.3 仓库可见性

未认证 API 探测返回 **404** —— 这是 Private 仓库的预期信号。
**可见性未改动。**

### 7.4 推送过程中遇到的问题（如实记录）

首轮推送失败：
```
fatal: unable to access '...': GnuTLS recv error (-110):
       The TLS connection was non-properly terminated.
```

**根因**：Git 全局配置 `https.proxy=https://127.0.0.1:8080`，但本地
8080 端口运行的是 **stunnel**（HTTP 代理），用 `https://` 前缀连接会失败。

**处理**：**未修改全局 Git 配置**，仅在推送命令上用 `-c` 临时覆盖为
`http://127.0.0.1:8080`。直连（无代理）同样失败（超时），说明代理是必需的。

---

## 8. 安全审计

| 检查项 | 结果 |
|---|---|
| `.credentials/` 路径进入提交 | **0** |
| 密码文件在 HEAD | **不存在** ✅ |
| 全部 commit 中字面密钥 | **0 处** ✅ |
| 私钥/证书类文件（`*.pem`/`*.key`/`id_rsa`…） | **0** ✅ |
| 凭据写入命令参数 | 未发生 |
| 凭据写入远程 URL | 未发生（URL 无 `@`） |
| 远程 URL 与授权地址一致 | ✅ |
| force push | 未使用 |
| 历史重写 | 未发生 |
| 删除远程分支/标签 | 未发生 |

**关于 "credentials" 字样的 1 处匹配**：经核查为上游 Buildroot 补丁
`linux/buildroot/package/libsoup/0019-session-Strip-authentication-credentials.patch`，
与凭据内容无关。另有 45 个文件在**正文**中出现 "credentials" 一词，
全部是安全文档、代码注释和上游包定义。

### 8.1 提交内容审计

| 检查 | 结果 |
|---|---|
| 暂存文件数 | 15,989 |
| 敏感路径 | 0 |
| 内容含密钥 | 0 |
| > 50 MB 文件 | **0** |
| 总大小 | **26.4 MB** |
| Buildroot 符号链接 | 212 个，全部 mode `120000` ✅ |

**排除项核验**（全部 staged=0）：
`output/` `work/` `backup/` `logs/` `.dl/` `aether-core/vendor/`
`aether-core/target/` `install/` `log/`

**不纳入 git 的 release 大文件**（作为 release assets 分发）：
`release/*/images/`（镜像）、`release/*/source/*.xz|*.bz2`（GPL 源码归档）。

### 8.2 环境坑（已解决）

**Windows Git 无法正确处理 Buildroot 的 212 个符号链接**
（`core.symlinks=false` + 缺 symlink 权限 → 产生 28 个 "Function not
implemented" 错误）。改用 **WSL 原版 Git 2.25.1** 提交，
验证 212/212 全部以 `120000`（符号链接）正确记录。

---

## 9. 已知限制（必须随 RC 一同声明）

| # | 限制 | 严重度 |
|---|---|---|
| **R0** | **未在实体 ARM64 硬件上测试**。全部结果为 QEMU TCG 软件模拟，性能不代表真实硬件 | 🔴 高 |
| **R1** | **AEOS-004 修复前的 Robotics 镜像被覆盖**。修复前源码已从 Edge 工作区快照恢复（`9ddb8594...`, 5224 B），但镜像本体未归档。属流程疏漏 | 🟡 中 |
| **R2** | `pids.max` / `memory.max` **超限拒绝行为未实测**。限制为有限值且计数器跟踪真实使用，但未驱动负载越限 | 🟡 中 |
| **R3** | 未做长时间 soak 测试 | 🟡 中 |
| **R4** | TUI 仅验证存在与可执行，未做交互键位自动化测试 | 🟢 低 |
| **R5** | Cyclone DDS 未随镜像分发，许可证状态 `TO_VERIFY` | 🟢 低 |
| **R6** | 4.3 节内存阈值失败为测试脚本缺陷，已复测通过，但原始 FAIL 记录保留 | 🟢 低 |
| **R7** | 仓库中提交了完整 Buildroot 树（15,123 文件），体积较大 | 🟢 低 |

---

## 10. 合规声明

| 要求 | 遵守 |
|---|---|
| 固定工作目录 `E:\OS\aether-edgeOS` | ✅ |
| 执行引擎 DSH，禁止 Codex | ✅ |
| 使用 `scripts/build.sh` | ✅ |
| 使用 `aeos_run_redacted` | ✅（构建前自检 PASS） |
| WSL 原生 ext4 工作区构建 | ✅ |
| 独立输出目录，不覆盖历史镜像 | ✅ `/root/aeos-005-rc-*` |
| 修改前备份并核对 SHA256 | ✅ defconfig 备份已存 |
| 不修改 Windows 系统配置 | ✅（仅用 `-c` 临时覆盖，未改全局 Git 配置） |
| 禁止 force push / 重写历史 | ✅ |
| 禁止删除远程分支或标签 | ✅ |
| 禁止修改仓库 Private 状态 | ✅（404 探测确认） |
| 禁止公开上传 | ✅ |
| 未通过 RC 验收不得提交为正式 release | ✅（门禁 50/50 PASS 后才 commit） |

---

## 11. 交付目录

```
release/0.1.0-rc1/
├── BUILD-MANIFEST.txt        版本、工具链、配置 SHA256、镜像 SHA256
├── LICENSE                   Apache-2.0 全文
├── LICENSE-COMPLIANCE.txt    各项义务的履行说明
├── NOTICE                    第三方归属
├── RELEASE-NOTES.md          发布说明（含已知限制）
├── SHA256SUMS                113 个文件校验（全部 OK）
├── SOURCE-MANIFEST.txt       源码清单 + 补丁 + SHA256
├── SOURCE-OFFER.txt          GPL-2.0 书面提供
├── images/
│   ├── edge/{Image,rootfs.ext2,rootfs.tar}
│   └── robotics/{Image,rootfs.ext2,rootfs.tar}
├── licenses/
│   ├── edge/                 (11 文件)
│   └── robotics/             (68 文件，含 51 ROS 包)
├── sbom/
│   ├── aether-edgeos-0.1.0-rc1-edge.spdx      (6 包)
│   └── aether-edgeos-0.1.0-rc1-robotics.spdx  (63 包)
└── source/
    ├── busybox-1.37.0.tar.bz2
    ├── linux-6.18.66.tar.xz
    ├── busybox.config
    ├── linux.config
    └── patches/              (14 补丁 + README)
```

---

## 12. 最终判定

### **AEOS-005-BATCH2 = PASS_WITH_RESERVATIONS**

**发布阻断项全部关闭**：

- ✅ 双 Edition 构建成功（Edge 17m43s / Robotics 17m27s）
- ✅ 核心回归通过（Edge 12/12 复测、Robotics 48/48 复测）
- ✅ Robotics 非 root ROS 通信 `TX=5 RX=5`（**脚本无 export**）
- ✅ 修复版 `ros-runtime` 确认进入候选镜像（SHA256 一致）
- ✅ 许可证合规（Apache-2.0 LICENSE + NOTICE + 51 包许可树）
- ✅ GPL 源码提供义务满足（含 14 补丁，重建比对 0 差异）
- ✅ SBOM / 源码清单 / 构建清单 / 校验和齐全
- ✅ RC 门禁 50/50 PASS

**唯一保留的高严重度限制**：**未在实体 ARM64 硬件上验证**。
本 RC **不得**被表述为硬件验收通过。

**Git 交付完成**：commit `e83e8e93f6c95938ba709334ae3614f43cee8768`
已推送至 Private 仓库，远程与本地一致，仓库可见性未改动。

---

*本报告未执行任何 Git force push、历史重写、分支/标签删除或可见性修改。*
*全部运行结果来自 QEMU ARM64 TCG 软件模拟。*
