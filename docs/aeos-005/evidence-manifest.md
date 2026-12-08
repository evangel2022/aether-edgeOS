# AEOS-005 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-005-BATCH1 |
| 采集日期 | **2026-12-08** |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-005\` |
| 报告目录 | `E:\OS\aether-edgeOS\docs\aeos-005\` |
| 镜像工作区 | `/root/aeos-004-robotics`（Robotics） |

---

## 1. 核心产物

### 1.1 修复前原件（AEOS-004 交付版）

| 项 | 值 |
|---|---|
| 证据文件 | `evidence/ros-runtime.AEOS-004-PREFIX.ORIGINAL` |
| **SHA256** | **`9ddb8594c7b9e0ad731bc17d173bf2d4b5da52970d0c8d0edfab9bdd44a82da5`** |
| 大小 | 5224 字节 |
| 来源 | `/root/aeos-004-edge/external/board/aether-edgeos/rootfs-overlay-ros/usr/sbin/ros-runtime` |
| 有效性 | 经 `cmp` 与源文件字节一致 |

> **为何取自 Edge 工作区**：Robotics 工作区在本轮重建时已被覆盖；
> Edge 工作区构建于修复之前，保留了原始版本。

### 1.2 修复后代码

| 文件 | SHA256 | 大小 |
|---|---|---|
| `rootfs-overlay-ros/usr/sbin/ros-runtime` | `2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b` | 9166 B |
| `external/board/aether-edgeos/post-build-ros-shell.sh` | `fc2b7b58362b712f709819fdca9fc9c933445390ceb4b1fc96d8f3747c8f8a3a` | 1511 B |
| `external/configs/..._robotics_defconfig` | `fd8a9708a8d0f4ff21b01a6e69443f80c5a9405d9fefc4c356eb6b8c799b3135` | 7772 B |

### 1.3 RC 候选镜像

| 文件 | SHA256 | 大小 |
|---|---|---|
| `Image` | `1fdcbf774c47f1fac5bc20c3c2aec20385b3f20e7e5ac4eb6db55d46fb54ebb5` | 13,505,024 |
| `rootfs.ext2` | `9f0fae6a947f9e2f1e9b24108144eb86cbc9cafe41f5040fb4fe5d694670a50e` | 134,217,728 |
| `rootfs.tar` | `016d9c680f0f24656d87e1ca487d4d23e72d916f8de187487eb55f0d8c335cdf` | 45,137,920 |

**镜像内 `ros-runtime` 核验**：
```
in-image: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
source  : 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
VERDICT : image SHIPS THE FIXED CODE
```

---

## 2. 证据文件清单

### 2.1 状态核查

| 文件 | 内容 |
|---|---|
| `evidence/ERRATA-001-precheck.txt` | 修复前完整状态（原报告 SHA256、各版本文件、RC 镜像版本判定） |
| `evidence/ERRATA-001-recover.txt` | 版本恢复过程 |
| `evidence/ERRATA-001-image-contents.txt` | RC 镜像内容核验 |

### 2.2 diff 与哈希

| 文件 | 内容 |
|---|---|
| `evidence/ros-runtime.AEOS-004-PREFIX.ORIGINAL` | 修复前原件（5224 B） |
| `evidence/ros-runtime.AEOS-005-FIXED.ORIGINAL` | 修复后原件 |
| `evidence/ERRATA-001-ros-runtime.diff` | 完整 unified diff（62 行） |
| `evidence/ERRATA-001-hashes.txt` | **全部 SHA256 清单** |

### 2.3 根因定位实验

| 文件 | 内容 |
|---|---|
| `evidence/ERRATA-001-diag-asecure.log` | SUID 位发现（`-rwsr-xr-x`）、`/etc/busybox.conf` 缺失 |
| `evidence/ERRATA-001-diag-exec.log` | E1/E2/E3 分层实验（`exec` vs `exec sh`） |
| `evidence/ERRATA-001-diag-layers.log` | L1–L7 逐层验证 |
| `evidence/ERRATA-001-diag-su-ld.log` | `su` 环境下 `LD_LIBRARY_PATH` 可见性 |
| `evidence/ERRATA-001-diag-t8.log` | T8 原始失败复现 |
| `evidence/ERRATA-001-diag-t8b.log` | T8B/T8C 对照（不 export vs export） |

### 2.4 验证结果

| 文件 | 内容 |
|---|---|
| **`evidence/ERRATA-001-final.log`** | **定向测试 10/10 PASS** |
| **`evidence/ERRATA-001-full-regression.log`** | **全量回归 41/42** |
| `evidence/ERRATA-001-memory.log` | 内存统计专项复测（0 → 32,374,784） |
| `evidence/ERRATA-001-targeted-final.log` | 早期定向测试（8 项版） |
| `evidence/rebuild.log` | rootfs 重打包日志 |

### 2.5 备份

| 文件 | 内容 |
|---|---|
| `evidence/robotics_defconfig.pre-errata` | defconfig 修改前备份 |

---

## 3. 关键证据摘录

### 3.1 SUID 发现（根因）

```
$ ls -l /bin/busybox
-rwsr-xr-x    1 root     root       1055176 Dec  8 04:09 /bin/busybox
      ↑ setuid

$ ls /etc/busybox.conf
(不存在)
```

### 3.2 分层实验

| 实验 | 命令 | 结果 |
|---|---|---|
| E1 | `su -c 'LD_LIBRARY_PATH=/lib exec <binary>'` | ✅ `DLOPEN_OK` |
| E2 | `su -c 'export LD=...; exec <binary>'` | ✅ `DLOPEN_OK` |
| **E3** | `su -c 'export LD=...; exec sh <script>'` | ❌ 变量为空 |
| F | root 执行 E3 | ✅ 成功（不触发 AT_SECURE） |

### 3.3 定向测试 T8（核心）

```
--- T8: script 完整 PUB/SUB（不写 export）---
  输出: [F8TX=5 F8RX=5]
PASS [8] script_pubsub_5_5
```

测试脚本内容（**不含任何 export**）：
```sh
#!/bin/sh
B=/opt/ros/lyrical/bin
$B/aether_listener > /tmp/f8_l.log 2>&1 &
LP=$!
sleep 6
AETHER_MSG_COUNT=5 $B/aether_talker > /tmp/f8_t.log 2>&1
sleep 3
kill $LP 2>/dev/null
echo "F8TX=... F8RX=..."
```

### 3.4 内存统计有效方法

```
=== 等待 cgroup 静默 ===
  静默于第 2s
=== 基线: 0 bytes ===
=== 启动 ROS 节点 ===
  before : 0
  after  : 32374784
  delta  : 32374784 bytes (31616 KiB)
  cgroup 内进程: pid=167 rss=26412kB comm=aether_listener
PASS memory_tracked (delta=31616KiB vs rss=26412KiB)
```

### 3.5 历史证据未被修改

```
## 4. original AEOS-004 report (UNCHANGED, preserved)
  sha256: 914e001bb38b1d3bb5540293c3ce88b2f73add5ae348dac548a0deed694c5c54
  size  : 8095 bytes

## 6. formal images (MUST be unchanged)
  Image: OK
  rootfs.ext2: OK
```

---

## 4. 复现命令

```bash
# ── 核验 RC 镜像包含修复 ──────────────────────────────
T=/root/aeos-004-robotics/output/images/rootfs.tar
TMP=$(mktemp)
tar -xf "$T" -C /tmp ./usr/sbin/ros-runtime -O > "$TMP"
sha256sum "$TMP"
# 期望: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b

# ── 核验非 SUID shell 已分发 ─────────────────────────
tar -tf "$T" | grep -E 'opt/ros/lyrical/(busybox|sh)$'

# ── 运行定向测试 ─────────────────────────────────────
cp -f /root/aeos-004-robotics/output/images/rootfs.ext2 /root/004-qemu-disk.ext2
SUITE=/mnt/e/OS/aether-edgeOS/work/aeos-005/verify-final.sh \
  python3 /mnt/e/OS/aether-edgeOS/work/manual-test/run-all.py /tmp/final.log
# 期望: FINAL_RESULT=PASS (10/10)

# ── 运行全量回归 ─────────────────────────────────────
SUITE=/mnt/e/OS/aether-edgeOS/work/aeos-005/full-regression.sh \
  python3 /mnt/e/OS/aether-edgeOS/work/manual-test/run-all.py /tmp/full.log

# ── 内存统计专项 ─────────────────────────────────────
SUITE=/mnt/e/OS/aether-edgeOS/work/aeos-005/verify-mem-final.sh \
  python3 /mnt/e/OS/aether-edgeOS/work/manual-test/run-all.py /tmp/mem.log
# 期望: MEM_RESULT=PASS

# ── 核验历史未被篡改 ─────────────────────────────────
sha256sum /mnt/e/OS/aether-edgeOS/docs/aeos-004/AEOS-004-B-nonroot-runtime.md
# 期望: 914e001bb38b1d3bb5540293c3ce88b2f73add5ae348dac548a0deed694c5c54

cd /mnt/e/OS/aether-edgeOS/output/images && sha256sum -c SHA256SUMS
# 期望: Image: OK / rootfs.ext2: OK
```

---

## 5. 未能提供的证据

| # | 缺失项 | 原因 |
|---|---|---|
| M1 | AEOS-004 修复前 Robotics 镜像 | 同路径重建时被覆盖，未预先归档（**流程疏漏**） |
| M2 | 真实 ARM64 硬件验证 | 无硬件 |
| M3 | `pids.max` / `memory.max` 超限拒绝 | 未触达上限 |
| M4 | 长时间 soak | 单次运行 |

---

## 6. 合规声明

| 要求 | 遵守 |
|---|---|
| 不静默覆盖历史结论 | ✅ 原报告 SHA256 `914e001b...` 未变 |
| 不修改历史正式镜像 | ✅ `sha256sum -c` OK |
| 不覆盖 `output/images/` | ✅ |
| 不修改 AEOS-001~004 历史证据 | ✅ 12 份报告 SHA256 逐一致 |
| 核实 SHA256SUMS | ✅ |
| 修复纳入 RC 镜像 | ✅ 镜像内 SHA256 == 源码 |
| 不执行 Git 操作 | ✅ 无 `.git`，无 commit/push |
| 不公开发布 | ✅ |

---

*证据清单结束。全部运行结果为 QEMU ARM64 TCG 模拟。*
