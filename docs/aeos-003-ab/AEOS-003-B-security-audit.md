# AEOS-003-B — 当前权限模型安全审计

| 项 | 值 |
|---|---|
| 阶段 | AEOS-003-B |
| 模式 | **READ-ONLY AUDIT**（未创建账户、未修改 `/etc/passwd`/`group`/`shadow`、未改任何文件） |
| 证据日期 | 2026-12-02 |
| 审计基线 | AEOS-002 最终镜像 `output/images/rootfs.ext2`（SHA256 `90feb9ad…`）与源码 `aether-core/` |

---

## 1. 账户现状（FACT）

直接从镜像 `output/target/etc/{passwd,group,shadow}` 读取：

### 1.1 /etc/passwd

| 用户 | UID | GID | HOME | Shell |
|---|---:|---:|---|---|
| **root** | 0 | 0 | /root | /bin/sh |
| daemon | 1 | 1 | /usr/sbin | /bin/false |
| bin | 2 | 2 | /bin | /bin/false |
| sys | 3 | 3 | /dev | /bin/false |
| sync | 4 | 100 | /bin | /bin/sync |
| mail | 8 | 8 | /var/spool/mail | /bin/false |
| www-data | 33 | 33 | /var/www | /bin/false |
| operator | 37 | 37 | /var | /bin/false |
| nobody | 65534 | 65534 | /home | /bin/false |

**FACT：镜像中不存在 `aether` 用户，不存在 `ros` 用户，不存在 `operator` 之外的普通交互用户。**
`operator` 是 Buildroot 骨架自带的**空壳账户**（UID 37，home `/var`，shell `/bin/false`），
**不可登录**，也不承担任何实际角色。

### 1.2 /etc/shadow

- `root`：`$5$…`（SHA-256 crypt，58 字符）——**唯一设置了口令的账户**
- 其余全部：`*`（锁定，无法登录）

**FACT：当前系统只有 root 可登录。**

### 1.3 /etc/group（相关组）

| 组 | GID | 成员 |
|---|---:|---|
| root | 0 | root |
| wheel | 10 | root |
| disk | 6 | — |
| dialout | 18 | — |
| video | 28 | — |
| staff | 50 | — |
| users | 100 | — |
| **shadow** | **42** | —（AEOS-002-A 新增） |

**FACT：`dialout`/`disk`/`video` 等设备组已存在但无成员。**

---

## 2. 目录与文件权限（FACT）

| 路径 | 权限 | 属主（**镜像内实测**） | 评估 |
|---|---|---|---|
| `/run/aether` | `drwxrwx---` (0770) | **root:root** | 🔴 只有 root 可访问（**运行时由 S45aetherd 创建**） |
| `/etc/aether` | `drwxr-xr-x` (0755) | **0:0 (root:root)** | 🟢 合理 |
| `/var/lib/aether` | **不存在** | — | 无持久状态目录 |
| `/var/log/aether` | `drwxr-x---` (0750) | **运行时创建** | 🟢 合理 |
| `/root` | `drwx------` (0700) | **0:0 (root:root)** | 🟢 合理 |
| `/home` | **不存在** | — | 无用户主目录基础 |
| `/etc/shadow` | 0600 root:root | 0:0 | 🟢 |
| `/etc/securetty` | 0644 root:root | 0:0 | 🟢 |
| `/dev/shm` | `tmpfs mode=1777` | — | 🟡 全员可读写（ROS 共享内存场景需收紧） |

> **更正（重要）**：仅查看 `output/target/` 目录时，`/etc/aether` 与 `/root` 显示为
> `user:user`——那是构建主机用户泄漏到未打包目录视图的现象。
> **实际 loop 挂载最终 ext4 镜像后确认属主为 `0:0`（root:root）**，权限正确。
> 此前的 TO_VERIFY 项已关闭。

### 2.1 SUID 二进制（新发现，FACT）

在最终镜像内 `find / -perm -4000` 发现 **3 个 SUID 二进制**：

| 路径 | 权限 | 说明 |
|---|---|---|
| `/bin/busybox` | `-rwsr-xr-x root:root` | BusyBox 多调用二进制 |
| `/bin/ping` | `-rwsr-xr-x root:root` | ICMP 需原始套接字 |
| `/usr/bin/clockdiff` | `-rwsr-xr-x root:root` | iputils 时钟差测量 |

**`/etc/busybox.conf`：不存在（FACT，`ABSENT`）。**
相应的 busybox 编译选项：`CONFIG_FEATURE_SUID=y`、`CONFIG_FEATURE_SUID_CONFIG=y`、
`CONFIG_FEATURE_SUID_CONFIG_QUIET=y`。

### 2.2 SUID 实际行为分析（源码级，FACT）

从 `libbb/appletlib.c` 的 `check_suid()` 得出的**精确行为**：

```
if (ruid == 0) return;                 // root 运行，不检查
if (suid_cfg_readable) { ...基于 /etc/busybox.conf 精细控制... }

// 无 /etc/busybox.conf 时走 "fallback suid method"：
if (APPLET_SUID(applet) == BB_SUID_REQUIRE) {
    if (geteuid()) die("must be suid to work properly");
    // euid == 0 → 保持 root 权限运行
} else if (APPLET_SUID(applet) == BB_SUID_DROP) {
    setgid(rgid); setuid(ruid);        // 主动丢弃特权
}
```

**结论（FACT）**：
1. 无配置文件时 busybox 使用 **fallback suid method**——**不做基于用户/组的细粒度访问控制**。
2. `BB_SUID_REQUIRE` 的 applet 以 **euid=0 运行**（共 **9 个**，含
   `login`、`passwd`、`su`、`vlock`、`crontab`、`wall` 等）。
3. `BB_SUID_DROP` 的 applet（如 `sh`、`cat` 等常见 applet）**会主动丢弃特权**，
   因此 **`busybox sh` 不会直接获得 root**。
4. 但 **`busybox su` 是 SUID_REQUIRE**：它会以 root 身份运行，然后走 `su` 的认证逻辑。
   只要 `su` 的口令校验正常，非 root 用户必须知道 root 口令才能提权。

**精确风险评级（修正）**：

| 判断 | 依据 | 等级 |
|---|---|---|
| `busybox sh` 直接提权 | ❌ **不成立**——`sh` 是 SUID_DROP | — |
| `busybox su` 成为提权入口 | ⚠️ **成立但需 root 口令** | 🟡 中 |
| 无 `/etc/busybox.conf` 即无细粒度控制 | ✅ 成立（fallback 路径） | 🟡 中 |
| `passwd`/`crontab`/`vlock` 以 root 运行 | ✅ 成立，改变口令/计划任务可提权 | 🟡 中 |

**修正后的结论**：风险等级从 🔴 高**下调为 🟡 中**——
**不是**"任意用户可直接拿到 root shell"（先前表述过强），
而是"缺少 `/etc/busybox.conf` 导致 9 个 SUID applet 以 root 运行且无访问控制"。

**仍建议在引入 `operator` 普通用户前配置 `/etc/busybox.conf`**，理由：
- 可限制哪些组能执行 `su`/`passwd`/`crontab`
- 显式优于隐式
- 符合最小权限原则

> **本节的自我更正**：初版审计将此项评为 🔴 高并表述为"任何用户可通过 busybox applet
> 获得 root 权限"，经源码核实**表述不准确**（`sh` 等 applet 会 DROP 特权）。
> 此处按实际证据更正为 🟡 中。

---

## 3. 启动脚本与进程（FACT）

| 脚本 | 内容要点 | 权限 |
|---|---|---|
| `S45aetherd` | `start-stop-daemon ... -c root:root -- --foreground`；`mkdir -p /run/aether; chmod 770` | 755 |
| `S00aether-banner` | 打印 MOTD | 755 |
| `S40network` | DHCP / 网络 | 755 |
| `S41ifplugd` | 网络插拔检测 | 755 |
| `S50crond` | **cron 守护进程** | 755 |

**FACT：`aetherd` 以 `root:root` 身份运行**（`start-stop-daemon -c root:root`）。

### 3.1 aetherd 启动流程（源码 FACT）

```
aetherd --foreground
  → Config::load_or_default("/etc/aether/aether.conf")   // 若失败回退默认值
  → Daemon::new()
      → register_default_units()  // 注册 aether-heartbeat
      → Server::bind(ServerConfig { path: /run/aether/aetherd.sock,
                                     dir_mode: 0770, sock_mode: 0660, ... })
  → run()
      → 采样循环 + 服务监督循环 + IPC 服务线程 + 信号处理线程
```

---

## 4. IPC 权限模型（FACT，逐条核对源码）

### 4.1 传输层安全

| 项 | 实现 | 文件:行 |
|---|---|---|
| 传输 | Unix domain socket | `aether-ipc/src/server.rs` |
| 目录权限 | `dir_mode = 0770` | `server.rs:66` |
| socket 权限 | `sock_mode = 0660` | `server.rs:67` |
| 拒绝替换非 socket 文件 | `symlink_metadata` + `is_socket()` 检查 | `server.rs:~96` |
| 空闲连接超时 | `read_timeout`（默认 1500 ms） | `server.rs:64` |
| 并发上限 | `max_clients = 16`，超限直接关闭 | `server.rs:65,153` |
| 单帧上限 | `MAX_FRAME = 1 MiB` | `protocol.rs` |

### 4.2 身份识别

| 项 | 实现 | 文件:行 |
|---|---|---|
| 获取对端凭据 | `getsockopt(SO_PEERCRED)` | `server.rs:201,219` |
| 获取失败时 | **降级为 `uid=u32::MAX`（即非特权）** | `server.rs:238` |
| `is_privileged()` | `uid == 0` | `server.rs:40-41` |

### 4.3 授权判定（两层）

| 层 | 位置 | 逻辑 |
|---|---|---|
| 第 1 层（服务端） | `server.rs:309` | `if req.method.is_privileged() && !cred.is_privileged() → 拒绝` |
| 第 2 层（handler 纵深防御） | `handlers.rs:13` | 同样的检查**再次执行** |

`is_privileged()` 的方法集合（`protocol.rs`）：
`ServiceStart` / `ServiceStop` / `ServiceRestart` —— **仅这三个**。

**FACT：授权在服务端强制，不依赖 UI 隐藏。**（符合 AEOS-002-E 要求）

### 4.4 现有模型的**关键缺陷**（对 ROS 场景）

| # | 缺陷 | 影响 | 等级 |
|---|---|---|---|
| **D1** | `/run/aether` 为 `root:root 0770` | **任何非 root 用户（包括 ros）都连不上 IPC** | 🔴 **阻塞** |
| **D2** | 授权只有"root / 非 root"两档 | 无法表达"ros 可查询状态但不可启停服务" | 🟡 |
| **D3** | 所有只读方法对所有能连上的人开放 | 无法按角色区分 | 🟡 |
| **D4** | `aetherd` 以 root 运行且可启动任意绝对路径程序（`UnitSpec.program`） | 若 IPC 权限放宽，可能成为提权面 | 🟡 |
| **D5** | 无审计日志（仅 `aether_logging` 的 warn/info） | 越权尝试无法追溯 | 🟢 |

> **D1 是 ROS 落地的硬前置**：ROS 管理器（非 root）若需通过 IPC 查询系统状态，
> 当前模型**完全不允许**。B2/B3 必须解决。

---

## 5. 设备访问方式（FACT）

| 项 | 现状 |
|---|---|
| 设备节点创建 | `devtmpfs`（内核自动） |
| 权限 | 内核默认（串口 `dialout` 组、块设备 `disk` 组等） |
| 是否有 udev | ❌ 无（BusyBox `mdev` 在 busybox.config 中启用，但 `/etc/init.d` 无 mdev 启动脚本——**FACT：`S11modules` 只加载模块**） |
| 是否有设备权限规则 | ❌ 无 udev rules |
| `securetty` | 仅 `ttyAMA0` |

**FACT：系统没有任何设备权限管理机制。** ROS 若要访问机器人硬件（CAN、串口、GPIO），
当前没有受控的设备访问通道。

---

## 6. 服务启动方式（FACT）

| 项 | 现状 |
|---|---|
| init 系统 | **BusyBox init**（`BR2_INIT_BUSYBOX=y`），SysV 风格 `S**` 脚本 |
| 服务定义 | `/etc/init.d/S<nn><name>` |
| 已启用服务 | banner、seedrng、syslogd、klogd、sysctl、modules、network、ifplugd、**aetherd**、crond |
| 服务账户 | **全部以 root 运行**（BusyBox init 无 `User=` 概念） |
| 是否支持非 root 服务 | ⚠️ 需在脚本内用 `start-stop-daemon -c user` 切换 |

**FACT：当前没有任何非 root 服务。** 这是 ROS 非 root 运行的关键约束——
需要在启动脚本层用 `start-stop-daemon -c ros` 显式降权。

---

## 7. 日志与配置目录（FACT）

| 项 | 现状 |
|---|---|
| 系统日志 | `syslogd`（BusyBox），默认写 `/var/log/messages` |
| aetherd 日志 | `aether_logging`：stderr（→ 控制台）+ 环形缓冲；**未启用文件 sink**（`init(level, None)`） |
| `/var/log/aether` | 已创建（0750 root:root），但**当前未被写入** |
| 配置 | `/etc/aether/aether.conf`（0755 目录，文件 0644 级） |
| ROS 配置/日志目录 | **不存在**（ROS 尚未集成） |

---

## 8. TUI 权限（FACT）

| 项 | 现状 |
|---|---|
| TUI 连接方式 | 通过 `aether-ipc` Client 连 `/run/aether/aetherd.sock` |
| 运行身份 | 由登录用户决定（当前只有 root 能登录） |
| 是否能绕过授权 | **否**（授权在服务端） |
| 服务操作 | Enter=restart / s=start / x=stop，均为 privileged 方法 |

**FACT：TUI 本身不做权限判断，全部依赖服务端。** 设计正确。

---

## 9. 新增风险发现（本轮审计发现）

| # | 风险 | 等级 | 说明 | 状态 |
|---|---|---|---|---|
| **N0** | **SUID busybox 且无 `/etc/busybox.conf`** | 🟡 **中** | 9 个 SUID_REQUIRE applet 以 root 运行，无细粒度控制；`sh` 等会 DROP 特权 | **本轮新发现** |
| **N1** | `S50crond` 默认启用 | 🟡 | 未被任务书要求；cron 可执行任意脚本，扩大攻击面 | 既有 |
| **N2** | `/dev/shm` 为 `1777` | 🟡 | ROS 共享内存段可被任意用户读写 | 新增关注 |
| **N3** | `aetherd` 可启动任意绝对路径程序 | 🟡 | 若 IPC 放宽需审计 | 既有 |
| **N4** | 无设备权限管理 | 🟡 | ROS 访问硬件无受控通道 | 新增关注 |
| **N5** | ~~`/etc/aether` 属主异常~~ | ✅ **已关闭** | loop 挂载确认镜像内为 `root:root` | 已核实 |
| **N6** | 无审计日志 | 🟢 | 越权尝试不可追溯 | 既有 |
| **N7** | BusyBox init 无服务账户概念 | 🟡 | 非 root 服务需脚本手工降权 | 既有 |
| **N8** | `/usr/bin/clockdiff` 为 SUID | 🟡 | iputils 组件，非必需 | 既有 |
| **N9** | 无 cgroup2 挂载 | 🟡 | `BR2_PACKAGE_CGROUPFS_V2_MOUNT` 未设（FACT） | 本轮确认 |

---

## 10. 审计结论

| 项 | 结论 |
|---|---|
| 当前是否已有 `aether`/`ros` 用户 | **否**（FACT，镜像内 grep 计数 = 0） |
| 当前是否只有 root 可登录 | **是**（FACT） |
| IPC 授权是否在服务端强制 | **是**（FACT，两层） |
| 非 root 用户能否访问 IPC | **不能**（D1，FACT） |
| 是否存在设备访问控制 | **否**（FACT） |
| 是否存在非 root 服务 | **否**（FACT） |
| 是否存在 SUID 提权面 | **是**（3 个 SUID；`/etc/busybox.conf` 缺失 → 9 个 applet 以 root 运行，但 `sh` 等会 DROP） |
| 是否挂载 cgroup2 | **否**（`BR2_PACKAGE_CGROUPFS_V2_MOUNT` 未设） |
| 本轮是否修改任何权限/账户 | **否**（READ-ONLY） |

**两个必须优先处理的前置阻塞**：

1. **D1**：`/run/aether` 的 `root:root 0770` 使任何非 root 的 ROS 进程
   **无法连接 Aether IPC**。必须在 B2/B3 中设计并授权修改。
2. **N0**：`/bin/busybox` 为 SUID 且无 `/etc/busybox.conf`。在引入 `operator`
   普通用户之前，**应**配置 `/etc/busybox.conf` 以限制 `su`/`passwd`/`crontab` 等
   applet 的执行组，落实最小权限。**（等级 🟡 中，非阻塞但应处理）**

---

## 11. 本轮审计的操作边界确认

| 规则 | 是否遵守 |
|---|---|
| 未创建账户 / 未修改 passwd·group·shadow | ✅ |
| 未修改任何源码/配置/镜像 | ✅ |
| 未执行 Git 写操作 | ✅ |
| 未修改 Windows 配置 | ✅ |
| 未安装任何软件 | ✅ |
| 未启用虚拟化 | ✅（未启动 QEMU） |

---

*本审计为只读操作；未创建账户、未修改 `/etc/passwd`/`group`/`shadow`、未修改任何文件。*
