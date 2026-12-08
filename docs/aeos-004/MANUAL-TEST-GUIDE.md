# Aether-EdgeOS 手工测试手册

**适用镜像**：AEOS-004 Robotics Edition（`/root/aeos-004-robotics/output/images`）
**环境**：QEMU 4.2.1 + TCG 软件模拟（无 KVM）
**预计耗时**：启动 1–2 分钟，完整测试约 20 分钟

> 本手册每条命令都已在 2026-12-08 实际运行验证过。

---

## 0. 前置知识

| 项目 | 值 |
|---|---|
| 控制台 | 串口 ttyAMA0，直接在 QEMU 窗口里 |
| 登录用户 | `root` |
| **root 口令** | 见 `.credentials/root-password.txt`（24 字符，请自己打开看，**不要写进任何日志**） |
| 镜像架构 | aarch64 |

**读口令的安全做法**：
```bash
# 只显示内容，不落盘、不进历史
cat /mnt/e/OS/aether-edgeOS/.credentials/root-password.txt
```

---

## 1. 启动虚拟机

### 1.1 准备磁盘副本（重要）

**永远不要直接用 `output/images/rootfs.ext2` 启动**——QEMU 会写它，把产物改脏。

```bash
cp -f /root/aeos-004-robotics/output/images/rootfs.ext2 /root/manual-test-disk.ext2
```

### 1.2 启动

复制整段到 WSL 终端（**注意**：这是一整条命令，不要断行断开）：

```bash
qemu-system-aarch64 \
  -M virt \
  -cpu cortex-a53 \
  -accel tcg,thread=multi \
  -smp 2 \
  -m 1024M \
  -kernel /root/aeos-004-robotics/output/images/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=4" \
  -netdev "user,id=net0" \
  -device "virtio-net-device,netdev=net0" \
  -device virtio-rng-device \
  -drive "file=/root/manual-test-disk.ext2,if=none,format=raw,id=hd0" \
  -device "virtio-blk-device,drive=hd0" \
  -nographic
```

### 1.3 参数说明（出问题时要看这节）

| 参数 | 作用 | 常见坑 |
|---|---|---|
| `-M virt` | ARM 虚拟平台 | — |
| `-cpu cortex-a53` | ARMv8-A | — |
| `-accel tcg,thread=multi` | 纯软件模拟 | **没有 `thread=multi` 会慢很多** |
| `-smp 2` | 2 个 CPU | — |
| `-m 1024M` | 1 GB 内存 | **少于 1024M 可能 OOM** |
| `-append ... root=/dev/vda` | 根分区 | **`root=/dev/vda` 必须是 vda** |
| `-drive ... id=hd0` + `-device virtio-blk-device,drive=hd0` | 磁盘 | **root 盘必须最后声明**，否则会被挂成 vdb 导致 panic |
| `-nographic` | 串口直接连到终端 | 退出用 `Ctrl-A` 然后按 `X` |

### ⚠️ 两个已知的踩坑点

**坑 1：不要加 `-display none` 配 `-nographic`**
两者冲突。要么用 `-nographic`（推荐），要么 `-display none -serial unix:...`（脚本用）。

**坑 2：不要用 `-device virtio-net-pci`**
QEMU 4.2 缺少 `efi-virtio.rom`，会报：
```
Initialization of device virtio-net-pci failed: failed to find romfile "efi-virtio.rom"
```
**必须用 `virtio-net-device`（MMIO 版），不是 `-pci`。**

---

## 2. 登录

启动后等待约 **7 秒**（TCG 下可能 1–2 分钟），看到：

```
aether-edgeos login:
```

输入：

```
root
```

回车后提示 `Password:`，粘贴第 0 节的口令，回车。

成功后看到 `#` 提示符。

**如果登录失败**：口令错了。到 WSL 里重新 `cat` 一次口令文件，注意不要多复制空格。

---

## 3. 基础功能测试

### 3.1 系统与架构

```sh
uname -m
```
**期望**：`aarch64`

```sh
cat /etc/os-release
```
**期望**：`NAME="Aether-EdgeOS"`、`ARCH="aarch64"`

### 3.2 Aether Core 守护进程

```sh
pgrep -a aetherd
```
**期望**：类似 `128 /usr/sbin/aetherd`（数字可能不同）

```sh
ls -ld /run/aether
```
**期望**：
```
drwxrwx--- 2 root ros 60 ... /run/aether
```
> 关键：属主是 `root:ros`，权限 `0770`。**不是 0777**。

### 3.3 TUI 界面

TUI 会在你登录后自动启动。如果没看到，手动运行：

```sh
/usr/bin/aether-tui
```

**测试项**：
| 操作 | 期望 |
|---|---|
| 看到界面 | 有边框、页签、底部状态栏 |
| 按 `Tab` 或方向键 | 页签切换，内容变化 |
| 按 `q` 或 `Ctrl-C` | 退出 TUI，回到 `#` |

> TUI 需要终端尺寸。如果显示错乱，先执行 `stty rows 40 cols 120` 再启动。

**退出 QEMU**：`Ctrl-A` 松开，再按 `X`。

---

## 4. ROS 运行时测试（核心）

### 4.1 检查 ROS 是否安装

```sh
ls /opt/ros/lyrical/
```
**期望**：`bin  lib  setup.bash  share`

```sh
ls /opt/ros/lyrical/lib | wc -l
```
**期望**：`100`

### 4.2 检查非 root 账户

```sh
id ros
```
**期望**：
```
uid=1000(ros) gid=1000(ros) groups=1000(ros)
```
> `groups` 里**只有** `1000(ros)`，没有 `root`。

```sh
grep '^ros:' /etc/shadow
```
**期望**：第二个字段是 `*`（密码锁定，从未设置）
```
ros:*:...
```

```sh
awk -F: '$1=="ros"{print $7}' /etc/passwd
```
**期望**：`/bin/false`（不可登录）

### 4.3 一键状态检查

```sh
ros-runtime status
```

**期望输出**：
```
ROS_PREFIX  : present
ROS_USER    : ros (present)
RMW         : rmw_fastrtps_cpp (default)
CGROUP      : /sys/fs/cgroup/aether-ros
  cpu.max   : 20000 100000
  memory.max: 134217728
  pids.max  : 256
  members   : 0
RUNNING     : no
```

### 4.4 验证 ROS 真的以非 root 身份运行

```sh
ros-runtime run 'id -u'
```
**期望**：`1000`

```sh
ros-runtime run 'id'
```
**期望**：`uid=1000(ros) gid=1000(ros) groups=1000(ros)`

> **这是 B2 的核心验证**：ROS 进程不是 root。

### 4.5 验证 RMW 插件加载

```sh
ros-runtime run /opt/ros/lyrical/bin/rmw_probe
```

**期望**：
```
AETHER_RMW_DLOPEN_OK librmw_fastrtps_cpp.so
AETHER_RMW_SYMBOL rmw_init                           OK
...
AETHER_RMW_PROBE_OK missing=0
```

> `missing=0` 是关键——插件所有入口点都解析成功。

### 4.6 验证 Node 创建

```sh
ros-runtime run /opt/ros/lyrical/bin/rcl_probe
```

**期望**：
```
AETHER_RCL_INIT_OK
AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp
AETHER_RCL_NODE_OK name=aether_c_node
AETHER_RCL_SHUTDOWN rc=0
```

### 4.7 ⭐ 发布/订阅通信测试（最重要）

> **⚠️ 重要（2026-12-08 实测修正）**
>
> **不要**用这种写法：
> ```sh
> ros-runtime run 'sh -c "... & sleep 30"' &      # ❌ 会失败
> ```
> 原因：镜像里 `su` 是 BusyBox 版，**嵌套的 `sh -c` 会丢失 `LD_LIBRARY_PATH`**，
> 报 `librclcpp.so: cannot open shared object file`。
>
> **正确做法**：把测试写进一个独立脚本，脚本里自己 `export`，再用
> `ros-runtime run 'sh /path/script.sh'` 调用。

**第 1 步**：创建测试脚本

```sh
cat > /tmp/pubsub.sh <<'EOF'
#!/bin/sh
export LD_LIBRARY_PATH=/opt/ros/lyrical/lib
export RMW_IMPLEMENTATION=rmw_fastrtps_cpp
B=/opt/ros/lyrical/bin

$B/aether_listener > /tmp/l.log 2>&1 &
LP=$!
sleep 6

AETHER_MSG_COUNT=5 $B/aether_talker > /tmp/t.log 2>&1
sleep 3
kill $LP 2>/dev/null

echo "TX=$(grep -c '^AETHER_TX ' /tmp/t.log)"
echo "RX=$(grep -c '^AETHER_RX ' /tmp/l.log)"
EOF
chmod +x /tmp/pubsub.sh
```

**第 2 步**：运行

```sh
ros-runtime run 'sh /tmp/pubsub.sh'
```

**期望输出**：
```
TX=5
RX=5
```

**第 3 步**：看详细日志

```sh
cat /tmp/t.log
cat /tmp/l.log
```

**期望**（talker）：
```
AETHER_TX 1 aether-payload-1
AETHER_TX 2 aether-payload-2
...
AETHER_TX 5 aether-payload-5
AETHER_TALKER_DONE sent=5
```

**期望**（listener）：
```
AETHER_RX 1 aether-payload-1
...
AETHER_RX 5 aether-payload-5
```

**判据**：`TX=5`、`RX=5`，且 payload 字符串逐条一致。

### 4.8 一键全自动 E2E（省事版）

镜像里已经带了一个自测脚本：

```sh
ros-runtime run 'sh /opt/ros/lyrical/e2e_nonroot.sh'
```

**期望结尾**：
```
E2E_TX_COUNT=8
E2E_RX_COUNT=8
E2E_RESULT=PASS
```

---

## 5. 资源隔离测试（B3）

### 5.1 查看限制

```sh
ros-runtime limits
```

**期望**：
```
cgroup.controllers cpu memory pids
cpu.max            20000 100000
memory.max         134217728
memory.current     0
pids.max           256
pids.current       0
```

### 5.2 CPU 限制真实生效

**第 1 步**：记录节流计数

```sh
awk '/nr_throttled/{print $2}' /sys/fs/cgroup/aether-ros/cpu.stat
```

**第 2 步**：跑一个 CPU 满载任务（约 15 秒）

```sh
ros-runtime run 'sh -c "i=0; while [ \$i -lt 3000000 ]; do i=\$((i+1)); done"' &
sleep 12
```

**第 3 步**：再看节流计数

```sh
awk '/nr_throttled/{print $2}' /sys/fs/cgroup/aether-ros/cpu.stat
```

**判据**：第二个数字**必须大于**第一个。
> 实测多次：850→970、981→1130、945→1024、962→1041。这说明 CPU 上限真的在起作用。

**清理**：
```sh
pkill -9 -f while
```

### 5.3 内存限制真实生效

> **⚠️ 注意（2026-12-08 实测修正）**
>
> `head -c 60000000 /dev/zero` **不会**让内存上涨——它是流式的，
> 数据流过去就没了，进程 RSS 不增长。必须用**真正驻留**的方式。

**方法 A：启动一个 ROS 节点**（最贴近实际，推荐）

**第 1 步**：等 cgroup 静默后取基线
```sh
sleep 3
cat /sys/fs/cgroup/aether-ros/memory.current
```

**第 2 步**：启动节点
```sh
ros-runtime run /opt/ros/lyrical/bin/aether_listener >/dev/null 2>&1 &
sleep 10
```

**第 3 步**：再读
```sh
cat /sys/fs/cgroup/aether-ros/memory.current
```

**判据**：应上升约 **30 MiB**。实测：
```
before=0        after=32448512   delta=32448512 (30 MiB)
cgroup 内进程: pid=167 uid=1000 rss=26524kB comm=aether_listener
```

**方法 B：往 tmpfs 写文件**（更快）

```sh
# 基线
cat /sys/fs/cgroup/aether-ros/memory.current

# 写 30MB 到 /tmp（tmpfs，计入 cgroup 内存）
ros-runtime run 'dd if=/dev/zero of=/tmp/h2 bs=1M count=30; sleep 8' >/dev/null 2>&1 &
sleep 4
cat /sys/fs/cgroup/aether-ros/memory.current   # 应增加约 30MB
```

实测：`before=26021888 -> after=58032128`，增量 30 MiB。

**清理**：
```sh
pkill -9 -f aether_listener
pkill -9 -f dd
rm -f /tmp/h2
```

**查看 OOM 统计**：
```sh
cat /sys/fs/cgroup/aether-ros/memory.events
```
**期望**：包含 `low / high / max / oom` 四个计数器

### 5.4 ROS 进程确实在 cgroup 里

```sh
ros-runtime run 'sh -c "sleep 25"' &
sleep 4
P=$(pgrep -f 'sleep 25' | head -1)
cat /proc/$P/cgroup
```

**期望**：包含 `/aether-ros`
```
0::/aether-ros
```
> 这是内核给出的权威证据，不是配置推断。

**清理**：
```sh
pkill -9 -f 'sleep 25'
```

### 5.5 负载下 Core 是否还活着

**第 1 步**：记录 aetherd PID
```sh
pgrep -f '^/usr/sbin/aetherd'
```

**第 2 步**：制造 CPU 压力
```sh
ros-runtime run 'sh -c "i=0; while [ \$i -lt 5000000 ]; do i=\$((i+1)); done"' &
sleep 3
```

**第 3 步**：确认 Core 存活
```sh
pgrep -f '^/usr/sbin/aetherd'
ls -l /run/aether/aetherd.sock
```

**判据**：PID 不变，socket 仍在。

**清理**：`pkill -9 -f while`

---

## 6. 故障隔离测试

### 6.1 强杀 ROS，Core 必须不受影响

**第 1 步**：
```sh
pgrep -f '^/usr/sbin/aetherd'
```
记下 PID，比如 `128`

**第 2 步**：启动一个 ROS 进程再强杀
```sh
ros-runtime run 'sh -c "/opt/ros/lyrical/bin/aether_listener >/tmp/k.log 2>&1 & sleep 20"' &
sleep 5
pkill -9 -f aether_listener
```

**第 3 步**：
```sh
pgrep -f '^/usr/sbin/aetherd'
```

**判据**：PID **和之前完全一样**（不重启、不退出）。

```sh
ros-runtime status
```
**期望**：仍显示 `ROS_USER : ros (present)`，cgroup 信息正常。

### 6.2 cgroup 自动清理

```sh
sleep 3
wc -w < /sys/fs/cgroup/aether-ros/cgroup.procs
```

**期望**：`0`（ROS 进程退出后 cgroup 自动变空）
```sh
cat /sys/fs/cgroup/aether-ros/cpu.max
```
**期望**：仍是 `20000 100000`（限制配置不会因进程退出而丢失）

---

## 7. 权限测试

### 7.1 非授权用户被拒绝

```sh
su -s /bin/sh nobody -c 'ls /run/aether'
```
**期望**：`Permission denied`

```sh
su -s /bin/sh www-data -c 'ls /run/aether'
```
**期望**：`Permission denied`

```sh
su -s /bin/sh www-data -c 'cat /run/aether/aetherd.sock'
```
**期望**：`Permission denied`

### 7.2 目录不可被世界访问

```sh
ls -ld /run/aether
```

**判据**：权限位必须是 `drwxrwx---`（第三组 `---`，表示其他人完全无权）。

### 7.3 ros 用户不能提权

```sh
ros-runtime run 'id -u'
```
**期望**：`1000`（不是 `0`）

```sh
ros-runtime run 'su -c id'
```
**期望**：失败（root 需要密码，ros 不知道）

---

## 8. 许可证测试（B1）

### 8.1 许可证目录

```sh
ls /usr/share/licenses/aether-edgeos/
```
**期望**：`THIRD-PARTY-NOTICES.txt  ros2  sbom-edge.spdx  system  thirdparty`

> 注意：`sbom-edge.spdx` 是 Edge 版 SBOM 副本。Robotics 的完整 SBOM 文件名见下节。

### 8.2 ROS 包许可证数量

```sh
ls /usr/share/licenses/aether-edgeos/ros2/ | wc -l
```
**期望**：`51`（每个 ROS 包一份）

```sh
ls /usr/share/licenses/aether-edgeos/ros2/rclcpp/
```
**期望**：`LICENSE`

```sh
head -3 /usr/share/licenses/aether-edgeos/ros2/rclcpp/LICENSE
```
**期望**：Apache License 2.0 的开头

### 8.3 第三方库许可证

```sh
ls /usr/share/licenses/aether-edgeos/thirdparty/
```
**期望**：`console_bridge fastcdr fastdds foonathan-memory libyaml tinyxml2`

```sh
ls /usr/share/licenses/aether-edgeos/system/
```
**期望**：`busybox e2fsprogs gcc glibc linux ncurses util-linux`

### 8.4 第三方声明

```sh
head -20 /usr/share/licenses/aether-edgeos/THIRD-PARTY-NOTICES.txt
```

**期望**：看到 "Aether-EdgeOS -- THIRD-PARTY NOTICES" 开头，列出组件。

```sh
grep -c 'license :' /usr/share/licenses/aether-edgeos/THIRD-PARTY-NOTICES.txt
```
**期望**：`51` 或更多（ROS 包条目）

---

## 9. 常见问题排查

### Q1: 启动后黑屏，没有 login

**等待更久**。TCG 模拟下首次启动可能需要 2 分钟。
如果 3 分钟还没动静，检查：
```bash
# 在 WSL 里看 QEMU 有没有报错
```

### Q2: `VFS: Unable to mount root fs on /dev/vda`

**磁盘声明顺序错了**。确保 `-drive ... id=hd0` 和 `-device virtio-blk-device,drive=hd0` 是**最后两组参数**。

### Q3: `failed to find romfile "efi-virtio.rom"`

你用了 `-device virtio-net-pci`。改成 `-device virtio-net-device`。

### Q4: 登录口令不对

```bash
cat /mnt/e/OS/aether-edgeOS/.credentials/root-password.txt | od -c | head -3
```
确认没有多余的换行/空格。文件应该是 24 字节。

### Q5: `ros-runtime run` 报 `librclcpp.so: cannot open shared object file`

说明 `LD_LIBRARY_PATH` 没设置。用 `ros-runtime run` 会自动处理；如果手动 `su` 启动就会缺。

**正确**：`ros-runtime run /opt/ros/lyrical/bin/rcl_probe`
**错误**：`su -s /bin/sh ros -c /opt/ros/lyrical/bin/rcl_probe`

### Q6: TUI 显示错乱

```sh
stty rows 40 cols 120
/usr/bin/aether-tui
```
或在启动 QEMU 前把终端窗口拉大。

### Q7: 退出 QEMU

`Ctrl-A`，松开，再按 `X`。

### Q8: 想确认镜像没被改脏

```bash
# 在 WSL 里
sha256sum /root/aeos-004-robotics/output/images/rootfs.ext2
```
对比之前的记录。**如果变了，说明你直接启动产物而非副本。**

---

## 10. 测试记录表

copy 到你的笔记里逐项打勾：

| # | 测试项 | 命令摘要 | 期望 | 结果 |
|---|---|---|---|---|
| 1 | 架构 | `uname -m` | aarch64 | ☐ |
| 2 | aetherd 运行 | `pgrep -a aetherd` | 有输出 | ☐ |
| 3 | /run/aether 权限 | `ls -ld /run/aether` | `root:ros 0770` | ☐ |
| 4 | TUI 可交互 | `aether-tui` | 界面 + 可切换 | ☐ |
| 5 | ROS 已安装 | `ls /opt/ros/lyrical/lib \| wc -l` | 100 | ☐ |
| 6 | ros 账户 | `id ros` | uid=1000 | ☐ |
| 7 | ros 无 root 组 | `id ros` | groups 只有 1000 | ☐ |
| 8 | ros 不可登录 | `/etc/passwd` 第 7 字段 | /bin/false | ☐ |
| 9 | RMW 插件加载 | `ros-runtime run .../rmw_probe` | missing=0 | ☐ |
| 10 | Node 创建 | `ros-runtime run .../rcl_probe` | NODE_OK | ☐ |
| 11 | **Pub/Sub 通信** | §4.7 | TX/RX 一致 | ☐ |
| 12 | CPU 限制生效 | §5.2 | nr_throttled 增加 | ☐ |
| 13 | 内存统计生效 | §5.3 | memory.current 上升 | ☐ |
| 14 | 进程在 cgroup | §5.4 | `/aether-ros` | ☐ |
| 15 | 负载下 Core 存活 | §5.5 | PID 不变 | ☐ |
| 16 | 强杀 ROS 不伤 Core | §6.1 | PID 不变 | ☐ |
| 17 | cgroup 自动清理 | §6.2 | 0 | ☐ |
| 18 | 非授权被拒 | §7.1 | Permission denied | ☐ |
| 19 | 许可证 51 份 | §8.2 | 51 | ☐ |
| 20 | 第三方声明 | §8.4 | 有内容 | ☐ |

---

## 11. Edge Edition 对照测试（可选）

Edge 版**不应该有 ROS**。

```bash
cp -f /root/aeos-004-edge/output/images/rootfs.ext2 /root/edge-test-disk.ext2
```

启动命令同上，把两处 `rootfs` / `Image` 路径换成 `aeos-004-edge`。

登录后验证：

```sh
ls -d /opt/ros 2>/dev/null || echo NO_ROS
```
**期望**：`NO_ROS`

```sh
grep -c '^ros:' /etc/passwd
```
**期望**：`0`

```sh
ls /etc/init.d/ | grep -c cgroupros
```
**期望**：`0`

```sh
ls /usr/share/licenses/aether-edgeos/
```
**期望**：`THIRD-PARTY-NOTICES.txt  sbom-edge.spdx  system`（**没有 ros2 和 thirdparty**）

```sh
pgrep -a aetherd
```
**期望**：正常运行（Core 不受影响）

---

*本手册基于 AEOS-004 实测镜像编写。所有数值为 QEMU TCG 软件模拟结果。*
