# AEOS-004-B — 非 root ROS Runtime

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | **B：ROS 非 root 运行与 IPC 权限** |
| 目标 | 关闭发布阻断项 **B2** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 验证环境 | **QEMU ARM64 TCG**（非真实硬件） |

---

## 1. 核心结果

**B2 已关闭。** ROS 2 节点现在以专用非特权账户 `ros`（uid=1000, gid=1000）运行，并完成真实的 Node/Topic 通信。

```
INFO ros_user_ids uid=1000 gid=1000
PASS ros_process_uid=1000
PASS ros_process_not_root
PASS rmw_plugin_dlopen_nonroot
PASS rcl_node_created_nonroot
INFO e2e tx=8 rx=8
PASS publisher_sent=8
PASS subscriber_received=8
```

**不再以 root 运行作为验收。**

---

## 2. 账户设计

### 2.1 最终身份

| 属性 | 值 |
|---|---|
| 用户名 | `ros` |
| **UID** | **1000** |
| **GID** | **1000** |
| 主组 | `ros` |
| 补充组 | **无**（`groups -`） |
| 密码 | `*`（**锁定**，从未设置任何口令） |
| 登录 shell | `/bin/false` |
| home | `/var/lib/ros` |

### 2.2 为什么这些取值

| 决策 | 理由 |
|---|---|
| **uid=1000 显式固定**（不用 `-1`） | `aether-ipc` 中 `ROS_RUNTIME_GID = 1000` 常量必须与账户主组匹配。`mkusers` 的 `-1` 会分配 100..999 的系统 id，会破坏该常量 |
| **无补充组** | 避免进入 `disk`/`video`/`dialout`/`netdev` 等设备组；尤其**不在 `root` 组** |
| **`*` 密码 + `/bin/false`** | 账户无法登录，也没有任何口令可泄漏（满足任务书 §4「不允许明文凭据」） |
| **home 在 `/var/lib/ros`** | 不在 `/root`，避免任何隐式访问 |

### 2.3 实现方式：Buildroot users table（构建期烘焙）

`external/board/aether-edgeos/users-table-robotics.txt`：

```
ros 1000 ros 1000 * /var/lib/ros /bin/false - "ROS 2 runtime (unprivileged)"
```

defconfig 接线：

```kconfig
BR2_ROOTFS_USERS_TABLES="$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/board/aether-edgeos/users-table-robotics.txt"
```

**为何用 users table 而非运行时脚本**：账户在**镜像构建期**创建，无法被跳过的启动脚本遗漏；`/etc/passwd` 与 `/etc/shadow` 直接烘焙进镜像。

### 2.4 镜像内验证（FACT）

```bash
$ tar -xOf rootfs.tar ./etc/passwd | grep '^ros:'
ros:x:1000:1000:"ROS 2 runtime (unprivileged)":/var/lib/ros:/bin/false

$ tar -xOf rootfs.tar ./etc/group | grep '^ros:'
ros:x:1000:
```

---

## 3. 目录权限设计

| 路径 | 属主 | 模式 | 世界可访问 | 变更 |
|---|---|---|---|---|
| `/run/aether` | **root:ros** | **0770** | ❌ 否 | 由 `root:root` 改为 `root:ros` |
| `/run/aether/aetherd.sock` | root:root | 0660 | ❌ 否 | 未改 |
| `/run/ros-runtime` | ros:ros | 0750 | ❌ 否 | 新增 |
| `/var/log/ros` | ros:ros | 0750 | ❌ 否 | 新增 |
| `/var/lib/ros` | ros:ros | 0750 | ❌ 否 | 新增（home） |

### 3.1 关键安全属性

**`/run/aether` 从 0770 root:root → 0770 root:ros。**

- **仍然是 0770**：不是 0777，**不是世界可访问**
- 只有 `root` 和 `ros` 组成员能进入
- `www-data`(33)、`nobody`(65534) 等**仍被拒绝**

### 3.2 QEMU 实测验证

```
PASS run_aether_perm=drwxrwx--- root:ros
PASS run_aether_not_world
PASS wwwdata_cannot_reach_socket
PASS wwwdata_cannot_traverse
PASS nobody_cannot_traverse
```

---

## 4. ROS 运行机制

### 4.1 `ros-runtime` 控制脚本

`/usr/sbin/ros-runtime {start|stop|status|limits|selftest|run <prog>}`

核心：`run` 子命令通过 `su -s /bin/sh ros -c "..."` 以 uid 1000 启动，并先把当前 shell 放入 cgroup：

```sh
if [ -w "$CG/cgroup.procs" ]; then
    echo $$ > "$CG/cgroup.procs"     # 子进程继承 cgroup 成员资格
fi
setsid su -s /bin/sh "$ROS_USER" -c "$1" &
```

### 4.2 实测身份

```
INFO ros_user_ids uid=1000 gid=1000
PASS ros_process_uid=1000
PASS ros_process_not_root
```

`/proc/<pid>/status` 实测：
```
Uid:	1000	1000	1000	1000
Gid:	1000	1000	1000	1000
```

### 4.3 已验证的 ROS 功能（全部以 uid=1000 运行）

| 功能 | 结果 |
|---|---|
| Fast DDS RMW 插件 dlopen | ✅ `AETHER_RMW_DLOPEN_OK` |
| RMW probe 完整 | ✅ `AETHER_RMW_PROBE_OK` |
| rcl Node 创建 | ✅ `AETHER_RCL_NODE_OK` |
| Publisher 发送 | ✅ `TX=8` |
| Subscriber 接收 | ✅ `RX=8` |
| 消息内容一致 | ✅ `aether-payload-1..8` 逐条对应 |

---

## 5. 故障隔离验证

| 测试 | 结果 |
|---|---|
| SIGKILL 全部 ROS 进程后 aetherd PID | **128 → 128（未变）** |
| aetherd 存活 | ✅ |
| TUI 二进制完整 | ✅ |
| `/run/aether` 权限未损 | ✅ |

```
PASS core_survives_ros_sigkill pid=128
```

---

## 6. 可复现操作

```bash
# 状态
ros-runtime status
# 输出示例：
#   ROS_PREFIX  : present
#   ROS_USER    : ros (present)
#   RMW         : rmw_fastrtps_cpp (default)
#   CGROUP      : /sys/fs/cgroup/aether-ros
#     cpu.max   : 20000 100000
#     memory.max: 134217728
#     pids.max  : 256
#   RUNNING     : no

# 以非 root 运行任意 ROS 程序
ros-runtime run /opt/ros/lyrical/bin/rcl_probe

# 自检（身份 + 插件 + 节点）
ros-runtime selftest
```

---

## 7. 本批次修复的一个真实脚手架缺陷（重要）

### 7.1 现象

集成构建失败：

```
error: could not execute process `rustc -vV` (never executed)
```

### 7.2 根因

`scripts/root-credential.sh` 第 22 行：

```bash
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
```

`build.sh` 先设置了包含 `/root/.cargo/bin` 的 PATH，**紧接着 source 这个文件，PATH 被整个覆盖**，导致 cargo 找不到 `rustc`。

### 7.3 这是预先存在的缺陷，不是本批次引入

此前未暴露，是因为 `/root/.cargo/bin` 恰好通过 rustup shim 在默认 PATH 上。本批次 Rust 工具链环境变动后暴露。

### 7.4 修复（保持安全语义）

```bash
_AEOS_CALLER_PATH="${PATH:-}"
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
# 保留调用者额外路径，追加（不前置）系统路径之后
```

**安全属性保持**：
- 系统路径**仍然最前**（这是原本要保证的）
- Windows PATH 仍被排除（WSL 追加的路径不在列表中）
- 脱敏自检仍 PASS

实测：
```
resulting PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin:/root/.cargo/bin
redaction selftest: PASS
```

---

## 8. 判定

### **AEOS-004-B = PASS**

| 验收项（任务书 §4） | 判定 |
|---|---|
| 1. 建立专用 ROS 运行用户，禁止默认 root 启动 | **PASS**（`ros` uid 1000） |
| 2. 明确 UID/GID 和运行时目录属主 | **PASS**（§2、§3） |
| 3. ROS 只能获得实际需要的 IPC 权限 | **PASS**（见 `AEOS-004-B-ipc-security.md`） |
| 4. 修改 UID 校验时保留服务端授权检查 | **PASS**（保留并加固） |
| 5. 不通过删除 `uid==0` 检查解决 | ✅ **严格遵守** |
| 6. 验证未授权 UID 无法调用特权 Core 操作 | **PASS**（§7 + 单测） |
| 7. 禁止不必要的文件/设备/系统管理权限 | **PASS**（无补充组、不可登录） |
| 8. 验证插件加载 / Node / Pub-Sub | **PASS**（§4.3） |
| 9. ROS 异常退出后 Core/TUI 继续工作 | **PASS**（§5） |
| 10. Edge 不因 Robotics 用户配置而启用 ROS | **PASS**（users table 只接在 Robotics defconfig 上） |

### 安全原则核查

| 原则 | 遵守 |
|---|---|
| 不以 root 运行作为最终验收 | ✅ **本轮验证全部以 uid=1000 完成** |
| 不允许明文凭据 | ✅ 账户口令为 `*`，从未设置 |
| 不降低 Core 的 IPC 安全边界 | ✅ 权限收窄而非放宽（见 IPC 报告） |
| 不引入通用免认证接口 | ✅（见 IPC 报告） |

---

## 9. 证据

| 文件 | 内容 |
|---|---|
| `evidence/004B-account-design.txt` | UID/GID 选型依据 |
| `evidence/004B-ipc-design.txt` | IPC 授权设计 |
| `evidence/004B-rust-build.log` | Rust 构建与 26 个单测结果 |
| `evidence/004-qemu-serial.log` | **QEMU 完整回归日志（29/29）** |
| `evidence/004-qemu-rss.log` | 非 root 节点 RSS 实测 |
| `evidence/scaffold-backup/root-credential.sh.pre-004` | 脚手架备份 |
