# AEOS-003-AB — 证据清单

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-A + AEOS-003-B |
| 模式 | READ-ONLY AUDIT |
| 证据采集日期 | **2026-12-02** |
| 审计执行引擎 | DeepSeek Harness（唯一引擎） |

---

## 1. 本地证据（FACT，可复现）

所有本地证据均通过**只读命令**采集，未修改任何文件。以下命令可在下一轮重新执行验证。

### 1.1 项目基线

| # | 证据项 | 命令 | 结果 |
|---|---|---|---|
| E1 | 项目根目录 | `Get-Location` → `E:\OS\aether-edgeOS` | ✅ 存在 |
| E2 | AEOS-001 备份 | `Test-Path backup/aeos-001-baseline` | ✅ True（含 artifacts/configs/docs/scripts） |
| E3 | AEOS-002 交付物 | `ls docs/aeos-002` | ✅ 8 个报告 |
| E4 | Buildroot 版本 | `head -1 linux/buildroot/CHANGES` | `2026.02.3, released June 16, 2026` |
| E5 | Buildroot 源码包 | `ls .dl/buildroot-*.tar.*` | `buildroot-2026.02.3.tar.xz`（6,059,504 B） |

### 1.2 工具链与运行时

| # | 证据项 | 命令 | 结果 |
|---|---|---|---|
| E6 | 内核版本 | `grep BR2_LINUX_KERNEL_VERSION output/.config` | `6.18.66` |
| E7 | 内核启动日志 | `grep 'Linux version' logs/boot-full-stdio.log` | `Linux version 6.18.66` |
| E8 | GCC | `aarch64-buildroot-linux-gnu-gcc --version` | `14.3.0` |
| E9 | glibc | `strings output/target/lib/libc.so.6 \| grep 'GNU C Library'` | `stable release version 2.42` |
| E10 | libstdc++ | `find output/target -name 'libstdc++*'` | `libstdc++.so.6.0.33`（2,386,800 B） |
| E11 | C++ ABI 上限 | `strings libstdc++.so.6.0.33 \| grep GLIBCXX` | `GLIBCXX_3.4.33` / `CXXABI_1.3.15` |
| E12 | C++20 可用 | `g++ -std=c++20 -c test.cpp` | ✅ 编译成功 |
| E13 | BusyBox | `ls -d output/build/busybox-*` | `busybox-1.37.0` |
| E14 | **目标 Python 缺失** | `ls output/target/usr/bin/python*` | **不存在** |
| E15 | Buildroot Python3 版本 | `grep VERSION package/python3/python3.mk` | `3.14.5` |
| E16 | Buildroot CMake 版本 | `grep VERSION package/cmake/cmake.mk` | `4.2.3` |
| E17 | Buildroot Ninja | `grep NINJA_VERSION` | `1.13.2`（仅 host） |
| E18 | pkgconf | `grep PKGCONF_VERSION` | `2.3.0` |

### 1.3 Buildroot 包可用性（逐个 `ls package/<name>`）

| # | 证据项 | 结果 |
|---|---|---|
| E19 | ROS 相关包搜索 | `ls package \| grep -iE '^ament\|^colcon\|^ros'` → **空** |
| E20 | DDS 包搜索 | `fastcdr`/`fastrtps`/`fastdds`/`cyclonedds` → **全部 absent** |
| E21 | 已有包确认 | `python3`、`cmake`、`ninja`、`pkgconf`、`openssl`(3.6.2)、`boost`(1.83.0)、`tinyxml2`(11.0.0)、`libyaml`(0.2.5)、`yaml-cpp`(0.8.0)、`log4cxx`(1.7.0)、`spdlog`(1.17.0)、`fmt`(12.1.0) |
| E22 | 缺失的 Python 包 | `python-empy`、`python-catkin-pkg`、`python-colcon-*`、`python-rosdistro`、`python-rosdep`、`python-vcstool` → **absent** |
| E23 | 已有的 Python 包 | `python-lark`(1.3.1)、`python-numpy`(2.4.0)、`python-pyyaml`(6.0.3)、`python-packaging`(25.0)、`python-argcomplete`(3.6.3)、`python-cryptography`(46.0.3)、`python-typing-extensions`(4.15.0)、`python-attrs`(25.4.0)、`python-pyparsing`(3.3.1) |

### 1.4 内核能力（cgroups / 命名空间）

| # | 证据项 | 结果 |
|---|---|---|
| E24 | cgroups 基础 | `CONFIG_CGROUPS=y`、`CGROUP_SCHED=y`、`FAIR_GROUP_SCHED=y`、`CGROUP_CPUACCT=y`、**`MEMCG=y`**、`CGROUP_DEVICE=y`、`CGROUP_WRITEBACK=y` |
| E25 | **cgroups 缺失项** | **`CFS_BANDWIDTH` NOT SET**、**`CGROUP_PIDS` NOT SET**、**`CGROUP_FREEZER` NOT SET**、`RT_GROUP_SCHED` NOT SET |
| E26 | 命名空间 | `NAMESPACES=y`、`NET_NS=y`、`PID_NS=y`、`IPC_NS=y`、`UTS_NS=y`；**`USER_NS` NOT SET** |
| E27 | 安全 | `SECCOMP=y`、`SECCOMP_FILTER=y`、`CPUSETS=y` |
| E28 | cgroup2 未挂载 | `grep cgroup etc/fstab` → 无；`grep -rln cgroup etc/init.d/` → 无 |
| E29 | `/dev/shm` | `tmpfs /dev/shm tmpfs mode=1777` |

### 1.5 账户与权限

| # | 证据项 | 结果 |
|---|---|---|
| E30 | `/etc/passwd` 用户 | root、daemon、bin、sys、sync、mail、www-data、operator、nobody —— **无 aether、无 ros** |
| E31 | `/etc/shadow` | 仅 `root` 有 `$5$` hash；其余 `*`（锁定） |
| E32 | `/etc/group` | 含 `shadow:x:42:`（AEOS-002 新增）、`wheel`、`disk`、`dialout`、`video` 等 |
| E33 | `/run/aether` | `drwxrwx--- root:root` (0770) —— **🔴 非 root 无法访问** |
| E34 | `/etc/aether` | `drwxr-xr-x user:user` —— ⚠️ 属主待确认 |
| E35 | `/var/log/aether` | `drwxr-x--- root:root` |
| E36 | `/var/lib/aether` | **不存在** |
| E37 | `/home` | **不存在** |
| E38 | `/etc/securetty` | 存在，仅 `ttyAMA0` |
| E39 | init.d 服务清单 | S00aether-banner、S01seedrng、S01syslogd、S02klogd、S02sysctl、S11modules、S40network、S41ifplugd、**S45aetherd**、**S50crond** |

### 1.6 源码级证据（AEOS-002 IPC 权限）

| # | 证据项 | 文件:行 | 内容 |
|---|---|---|---|
| E40 | `SO_PEERCRED` 获取 | `aether-ipc/src/server.rs:201,219` | `getsockopt(... SO_PEERCRED ...)` |
| E41 | 凭据获取失败降级 | `server.rs:238` | `unwrap_or(PeerCred { uid: u32::MAX, ... })` → 非特权 |
| E42 | `is_privileged()` | `server.rs:40-41` | `self.uid == 0` |
| E43 | 服务端授权 | `server.rs:309` | `if req.method.is_privileged() && !cred.is_privileged()` → 拒绝 |
| E44 | handler 二次断言 | `aetherd/src/handlers.rs:13` | 同样的检查再执行一次 |
| E45 | 特权方法集合 | `protocol.rs` | `ServiceStart`/`ServiceStop`/`ServiceRestart` |
| E46 | socket 配置 | `server.rs:64-67` | `read_timeout 1500ms`、`max_clients 16`、`dir_mode 0770`、`sock_mode 0660` |
| E47 | 进程 spawn 校验 | `aether-runtime/src/lib.rs:498,520` | 绝对路径校验 + `Stdio::null()` |
| E48 | 配置路径 | `aether-config/src/lib.rs:24` | `/etc/aether/aether.conf` |
| E49 | `aetherd` 启动身份 | `S45aetherd` | `start-stop-daemon -c root:root` |

### 1.7 AEOS-002 已验证行为（FACT，来自既有测试）

| # | 证据项 | 来源 | 结果 |
|---|---|---|---|
| E50 | TUI 退出不影响守护进程 | `logs/aeos-002/integration-result.json` 检查 13 | PASS |
| E51 | 服务崩溃自动恢复 | 同上，检查 14 | PASS |
| E52 | 失败单元不影响健康单元 | `aether-runtime` 单测 | PASS |
| E53 | 守护进程缺失时 UI 不冻结 | `aether-tui` 单测 | PASS |
| E54 | 安全基线（认证/telnetd/无明文凭据） | `logs/aeos-002/security-result.json` 6/6 | PASS |

---

## 2. 外部官方资料（FACT，访问日期 2026-12-02）

| # | 资料 | URL | 用于 |
|---|---|---|---|
| W1 | ROS 2 Lyrical 文档首页 | https://docs.ros.org/en/lyrical/ | 发行版存在性 |
| W2 | **Lyrical Supported Platforms** | https://docs.ros.org/en/lyrical/Releases/lyrical/supported-platforms.html | **平台矩阵、语言要求、依赖版本、DDS 版本** |
| W3 | Lyrical Release 页面 | https://docs.ros.org/en/humble/Releases/Release-Lyrical-Luth.html | LTS 至 2031-05 |
| W4 | Lyrical Release Timeline | https://docs.ros.org/en/ros2_documentation/rolling/Releases/lyrical/release-timeline.html | GA 2026-05-22 |
| W5 | ros2/ros2 Releases | https://github.com/ros2/ros2/releases | Patch Release 2 (2026-08-07) |
| W6 | ROS 2 交叉编译文档 | https://docs.ros.org/en/lyrical/Developer-Tools/Build/About-Cross-Compilation.html | 无 Buildroot 方案 |
| W7 | REP-2000 | http://docs.ros.org/en/independent/api/rep/html/rep-2000.html | 平台分层定义（注：本轮 fetch 超时，仅搜索结果佐证） |
| W8 | eProsima Fast DDS 官网 | https://www.eprosima.com/middleware/fast-dds | Apache-2.0 许可证 |
| W9 | Fast DDS 3.6.1 发布 | https://www.eprosima.com/component/ars/releases/eprosima-fast-dds | 3.6.1（2026-06-28） |
| W10 | Debian Cyclone DDS copyright | https://metadata.ftp-master.debian.org/changelogs//main/c/cyclonedds/cyclonedds_0.10.5-1_copyright | EPL-2 or BSD-3 |
| W11 | ROS 2 Lyrical 发布公告 | https://discourse.openrobotics.org/t/ros-2-lyrical-luth-released/55021 | 平台层级确认 |

---

## 3. 证据强度分级

| 级别 | 说明 | 本报告中的数量 |
|---|---|---|
| **A：直接读取** | 本机文件/命令输出 | E1–E49（49 项） |
| **B：既有测试结果** | AEOS-002 已验证 | E50–E54（5 项） |
| **C：官方文档** | ROS/OSRF 官方页面 | W1–W6, W8–W11（10 项） |
| **D：搜索结果** | 搜索引擎摘要（未 fetch 全文） | W7 及相关条目 |
| **E：推断/假设** | 无直接证据 | 标记为 ASSUMPTION / TO_VERIFY |

---

## 4. 未能获取的证据（明确说明）

| # | 缺失项 | 原因 | 影响 |
|---|---|---|---|
| M1 | REP-2000 全文 | `web_fetch` 超时（30 s） | 平台分层定义仅靠搜索结果佐证；不影响核心结论（supported-platforms 页已含完整矩阵） |
| M2 | ROS 2 GitHub 仓库实际 commit hash | 未 clone（READ-ONLY 且禁止 Git 写操作） | 无法锁定精确版本；下一阶段需授权下载 |
| M3 | `ros2.repos` 内容 | 同上 | 无法精确统计包数；矩阵中的"29–60"为估算 |
| M4 | 镜像启动后 `/sys/fs/cgroup` 实际状态 | 未启动 QEMU（避免产生运行时状态） | 标注 TO_VERIFY |
| M5 | `/etc/aether` 在 ext4 镜像内的实际属主 | 未 loop 挂载（本轮未执行） | 标注 TO_VERIFY |
| M6 | Fast DDS / Cyclone DDS 实际编译 | 任务书禁止完整 ROS 构建 | 全部标记 TO_VERIFY |
| M7 | ament/colcon 在 Python 3.14 上的行为 | 需安装/构建 | TO_VERIFY |

---

## 5. 复现方式

```bash
# 本地证据复现（只读）
wsl -d Ubuntu-20.04 -u root -- bash -c '
  export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
  P=/mnt/e/OS/aether-edgeOS; WS=/root/aeos-build
  head -1 $P/linux/buildroot/CHANGES
  grep -E "BR2_LINUX_KERNEL_VERSION=|BR2_GCC_VERSION=" $WS/output/.config
  strings $WS/output/target/lib/libc.so.6 | grep -m1 "GNU C Library"
  ls $P/linux/buildroot/package | grep -icE "ament|colcon|fastcds|fastrtps|cyclonedds"
  ls $WS/output/target/etc/{passwd,group}
  stat -c "%A %U:%G" $WS/output/target/run/aether
'
```

---

## 6. 本轮文件变更清单

**仅新增** `docs/aeos-003-ab/` 目录下的 10 个报告文件。
**未修改**任何现有文件（源码、配置、镜像、历史交付物）。

| 新增文件 | 说明 |
|---|---|
| `AEOS-003-A-compatibility-audit.md` | A 阶段兼容性审计 |
| `AEOS-003-A-dependency-matrix.md` | 依赖矩阵 |
| `AEOS-003-A-build-strategy.md` | 构建方案 |
| `AEOS-003-A-dds-comparison.md` | DDS 对比 |
| `AEOS-003-B-security-audit.md` | 权限模型审计 |
| `AEOS-003-B-user-permission-design.md` | 账户与权限设计 |
| `AEOS-003-B-resource-isolation-design.md` | 资源隔离设计 |
| `AEOS-003-B-fault-boundary-design.md` | 故障域设计 |
| `AEOS-003-AB-final-report.md` | 最终报告 |
| `AEOS-003-AB-evidence-manifest.md` | 本文件 |

**临时文件**：审计期间在 `logs/` 下创建的只读检查脚本已于审计结束后删除，未遗留。

---

*证据清单结束。所有 FACT 均可通过 §5 命令复现。*
