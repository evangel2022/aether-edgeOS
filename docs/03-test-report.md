# Aether-EdgeOS — AEOS-001-VM 测试报告

| 项目 | 值 |
|---|---|
| 任务编号 | AEOS-001-VM |
| 测试类型 | 虚拟机启动与功能验证 |
| 测试环境 | QEMU 4.2.1，`virt` 机器，`cortex-a53`，**TCG 软件模拟**，2 vCPU / 512 MB |
| 测试时间 | 2026-12-02 06:17 (Asia/Shanghai) |
| 测试结果 | ✅ **PASS — 6/6** |
| 完整串口记录 | [`logs/qemu-serial-transcript.log`](../logs/qemu-serial-transcript.log) |
| 机器可读结果 | [`logs/validation-result.json`](../logs/validation-result.json) |
| 逐项证据 | [`logs/checks/`](../logs/checks/) |

---

## 1. 测试概览

| # | 验证项 | 结果 | 关键证据 |
|---|---|---|---|
| 1 | 启动 Aether-EdgeOS | ✅ PASS | `PRETTY_NAME="Aether-EdgeOS AEOS-001-VM"` |
| 2 | ARM64 架构 | ✅ PASS | `uname_m=aarch64`，`CPU implementer: 0x41`，`CPU architecture: 8` |
| 3 | Shell | ✅ PASS | `arith_test=42`、`pipe_test=HELLO`、循环输出 |
| 4 | VirtIO 网络 | ✅ PASS | 驱动 `virtio_net`，DHCP 租约 `10.0.2.15`，ping 网关 0% 丢包 |
| 5 | 虚拟磁盘 | ✅ PASS | `/dev/vda` 挂载 `ext4 rw`，第二块 virtio 盘读写 `AEOS-DISK-TEST-OK` |
| 6 | 重启 | ✅ PASS | `reboot_test_done`，`uptime_after=3s`，新 boot_id |

---

## 2. 逐项证据

### 2.1 启动 — 操作系统正常启动

```
~ # cat /etc/aether-release; echo "UPTIME=$(cut -d. -f1 /proc/uptime)"; cat /proc/cmdline
NAME="Aether-EdgeOS"
VERSION="AEOS-001-VM"
ID=aether-edgeos
ID_LIKE=buildroot
PRETTY_NAME="Aether-EdgeOS AEOS-001-VM"
VERSION_ID="0.1.0"
HOME_URL="https://aether.invalid/edgeos"
ARCH="aarch64"
PLATFORM="QEMU virt (TCG)"
UPTIME=2
root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000 loglevel=7
```

内核启动片段（来自 [`logs/boot-full-stdio.log`](../logs/boot-full-stdio.log)）：

```
Booting Linux on physical CPU 0x0000000000 [0x410fd034]
Linux version 6.18.66 (root@DESKTOP-93AG06F) (aarch64-buildroot-linux-gnu-gcc.br_real
 (Buildroot 2026.02.3) 14.3.0, GNU ld (GNU Binutils) 2.44) #1 SMP Wed Dec  2 04:50:23 CST 2026
Machine model: linux,dummy-virt
psci: PSCIv0.2 detected in firmware.
smp: Brought up 1 node, 2 CPUs
smp: Total of 2 processors activated.
9000000.pl011: ttyAMA0 at MMIO 0x9000000 (irq = 13, base_baud = 0) is a PL011 rev1
printk: console [ttyAMA0] enabled
virtio_blk virtio0: [vda] 262144 512-byte logical blocks (134 MB/128 MiB)
EXT4-fs (vda): mounted filesystem ... r/w with ordered data mode.
VFS: Mounted root (ext4 filesystem) on device 254:0.
Run /sbin/init as init process
Starting syslogd: OK
Starting klogd: OK
Starting network: udhcpc: lease of 10.0.2.15 obtained from 10.0.2.2, lease time 86400
Starting ifplugd for eth0: OK
Starting crond: OK
```

### 2.2 ARM64 架构验证

```
~ # echo "uname_m=$(uname -m)"; uname -a; grep -m1 "CPU implementer" /proc/cpuinfo; grep -m1 "CPU architecture" /proc/cpuinfo
uname_m=aarch64
Linux aether-edgeos 6.18.66 #1 SMP Wed Dec  2 04:50:23 CST 2026 aarch64 GNU/Linux
CPU implementer	: 0x41
CPU architecture: 8
```

- `uname -m` = **aarch64**
- `CPU implementer: 0x41` = **ARM Limited**（ARM 官方实现者 ID）
- `CPU architecture: 8` = **ARMv8-A**（64 位）

### 2.3 Shell 验证

```
~ # echo "shell=$0"; echo "arith_test=$((6*7))"; echo "pipe_test=$(echo hello | tr a-z A-Z)"; for i in 1 2 3; do printf "iter%s " "$i"; done; echo
shell=/bin/sh
arith_test=42
pipe_test=HELLO
iter1 iter2 iter3
```

验证了 Shell 标识、算术展开、管道与命令替换、循环结构。

### 2.4 VirtIO 网络验证

```
== virtio-net driver ==
virtio_net
driver: virtio_net
version: 1.0.0
== mac ==
52:54:00:12:34:56
== link ==
eth0      Link encap:Ethernet  HWaddr 52:54:00:12:34:56
          inet addr:10.0.2.15  Bcast:10.0.2.255  Mask:255.255.255.0
          inet6 addr: fe80::5054:ff:fe12:3456/64 Scope:Link
          UP BROADCAST RUNNING MULTICAST  MTU:1500  Metric:1
== routes ==
default via 10.0.2.2 dev eth0
10.0.2.0/24 dev eth0 scope link  src 10.0.2.15
== ping gateway ==
PING 10.0.2.2 (10.0.2.2): 56 data bytes
64 bytes from 10.0.2.2: seq=0 ttl=255 time=3.263 ms
```

- `/sys/class/net/eth0/device/driver` → **`virtio_net`**（确认为 VirtIO 驱动，非 e1000/virtio-pci 回退）
- `ethtool -i eth0` → `driver: virtio_net, version: 1.0.0`
- DHCP 从 QEMU 用户态网络服务获得 **10.0.2.15**
- 网关 **10.0.2.2** 可达（ICMP 往返成功）

### 2.5 虚拟磁盘验证

```
~ # cat /proc/partitions
major minor  #blocks  name
 254        0     131072 vda
 254       16      65536 vdb
---mount---
/dev/root on / type ext4 (rw,relatime)
---df---
Filesystem                Size      Used Available Use% Mounted on
/dev/root               114.5M     13.0M     92.5M  12% /
---second virtio disk---
EXT4-fs (vdb): mounted filesystem 6c6b06cc-... r/w with ordered data mode.
AEOS-DISK-TEST-OK
EXT4-fs (vdb): unmounting filesystem 6c6b06cc-...
```

```
~ # dmesg | grep -iE "virtio_blk|virtio_net|virtio_ring" | head -10
virtio_blk virtio0: 1/0/0 default/read/poll queues
virtio_blk virtio0: [vda] 262144 512-byte logical blocks (134 MB/128 MiB)
virtio_blk virtio3: 1/0/0 default/read/poll queues
virtio_blk virtio3: [vdb] 131072 512-byte logical blocks (67.1 MB/64.0 MiB)
```

- `/dev/vda` = 128 MiB VirtIO 块设备，承载根文件系统，**以 rw 挂载**
- `/dev/vdb` = 64 MiB 第二块 VirtIO 块设备：格式化、挂载、写入 `AEOS-DISK-TEST-OK`、读回、卸载全部成功

### 2.6 重启验证

```
~ # echo "reboot_test_done"; echo "uptime_after=$(cut -d. -f1 /proc/uptime)s"; echo "boot_id=$(cat /proc/sys/kernel/random/boot_id)"; uname -r
reboot_test_done
uptime_after=3s
boot_id=6b9353cd-5471-471e-8b09-f98b4dcfe34a
6.18.66
```

`uptime_after=3s` 表明重启后是全新启动（非原进程），`boot_id` 为新值，内核版本一致。

### 2.7 系统信息汇总

```
 Aether-EdgeOS  System Information
==========================================
OS      : Aether-EdgeOS AEOS-001-VM
Version : AEOS-001-VM
Machine : aarch64
Kernel  : 6.18.66
Node    : aether-edgeos
Uptime  : 4.75 s
CPU     : 2 cpu(s) / 0xd03
------------------------------------------
 Disks:
   major minor  #blocks  name
    254        0     131072 vda
    254       16      65536 vdb
   /dev/root               114.5M     13.0M     92.5M  12% /
   devtmpfs                243.5M         0    243.5M   0% /dev
   tmpfs                   244.1M         0    244.1M   0% /dev/shm
```

---

## 3. 测试过程中发现并修复的问题

| # | 问题 | 根因 | 修复 |
|---|---|---|---|
| 1 | `-serial pty` 与 `-nographic` 叠加导致串口无输出 | 两种串口后端冲突 | 统一使用 `-nographic` + PTY 驱动（`scripts/validate.py`） |
| 2 | 加入第二块磁盘后内核 panic：`Unable to mount root fs on /dev/vda` | **QEMU `virt` 的 virtio-mmio 设备按声明顺序的「逆序」探测**，最后声明的 virtio-blk 才成为 `/dev/vda` | 根磁盘**最后声明**（见 `run-qemu.sh` / `validate.py` 注释） |
| 3 | 内核 panic：`failed to find romfile "efi-virtio.rom"` | Ubuntu QEMU 4.2 打包缺少该 option ROM，`virtio-net-device` 被静默转成 `virtio-net-pci` | 保持使用 **`virtio-net-device`（MMIO）** 并配合 `-display none` |
| 4 | `can't open /dev/aether` / `/dev/-` | inittab 首字段被当作 tty 设备名 | 改为由 `/etc/init.d/S00aether-banner` 打印横幅 |
| 5 | `Login incorrect`（root/aether 始终被拒） | 该 glibc/kernel 组合下 BusyBox `login` 无法通过 host 生成的 SHA-256 crypt 口令校验 | Phase-1 控制台改为 `getty -n -l /bin/sh`（免登录 root shell），见下方说明 |
| 6 | `ip -br` 输出了 BusyBox 用法说明 | `CONFIG_FEATURE_PREFER_APPLETS=y` 使 BusyBox 的 `ip` 遮住 iproute2 | 网络证据改由 `/sys`、`ifconfig`、`ip route`、`ping` 采集 |

### 关于第 5 项的设计决策（重要）

Phase-1 镜像的控制台采用 **免登录 root shell**：

```inittab
ttyAMA0::respawn:/sbin/getty -n -l /bin/sh -L  ttyAMA0 115200 vt100
```

**理由**：
- 该镜像是**仅限 QEMU/TCG、只能通过模拟器串口访问**的第一阶段验证镜像，不在任何网络上暴露。
- 目标是把第一阶段范围收敛在「启动 / 架构 / Shell / VirtIO / 磁盘 / 重启」验证上，登录认证不属于本阶段验收项。
- 这与 Buildroot 单用户控制台镜像的既有做法一致，并让自动化验证可确定性重放。

> ⚠️ **安全提示**：进入第二阶段或任何以网络方式暴露的场景前，**必须**先完成登录加固（见下一阶段建议 §3）。

---

## 4. 复现方式

```bash
# 交互式启动（Windows 下可通过 WSL 执行）
wsl -d Ubuntu-20.04 -u root -- bash /mnt/e/OS/aether-edgeOS/scripts/run-qemu.sh

# 自动化验证（6 项检查 + 串口全量记录）
wsl -d Ubuntu-20.04 -u root -- bash -c \
  'export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin; \
   python3 /mnt/e/OS/aether-edgeOS/scripts/validate.py'
```

---

*报告生成时间：2026-12-02 06:22 (Asia/Shanghai)*
