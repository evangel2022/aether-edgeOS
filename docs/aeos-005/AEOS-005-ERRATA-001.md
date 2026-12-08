# AEOS-005-ERRATA-001 — ros-runtime 环境传递缺陷勘误

| 项 | 值 |
|---|---|
| 勘误编号 | **AEOS-005-ERRATA-001** |
| 项目 | Aether-EdgeOS |
| 影响批次 | AEOS-004-BATCH1（工作流 B：非 root ROS Runtime） |
| 受影响文件 | `external/board/aether-edgeos/rootfs-overlay-ros/usr/sbin/ros-runtime` |
| 发现日期 | 2026-12-08 |
| 发现方式 | AEOS-004 后追加的「全常用命令实测」（52 项） |
| 执行引擎 | DeepSeek Harness |
| **勘误性质** | **实现缺陷 + 原验收证据不完整** |
| **对原结论的影响** | **B2「非 root ROS Runtime 实际运行」结论成立，但原证据链有缺口，已补齐** |

---

## 0. 摘要（TL;DR）

AEOS-004 交付的 `ros-runtime run` **无法正确传递环境变量给含空格的复合命令**。
原 E2E 测试之所以通过，是因为测试脚本**自己** `export` 了 `LD_LIBRARY_PATH`，
掩盖了缺陷。

**修复后**：`ros-runtime run`（单命令/复合命令）与新增的 `ros-runtime script`
（脚本，经非 SUID 的 busybox 副本解释）均可正确传递环境。

**本文不覆盖原始 AEOS-004 报告**，仅新增勘误并保留原文与原始 SHA256。

---

## 1. 缺陷现象

### 1.1 用户可见症状

```sh
# 单命令 —— 正常
$ ros-runtime run /opt/ros/lyrical/bin/rmw_probe
AETHER_RMW_DLOPEN_OK librmw_fastrtps_cpp.so
AETHER_RMW_PROBE_OK missing=0

# 复合命令 —— 失败
$ ros-runtime run 'sh -c "echo $LD_LIBRARY_PATH"'
                                          ← 空

$ ros-runtime run 'sh /opt/ros/lyrical/e2e_nonroot.sh'   （若脚本不自带 export）
/opt/ros/lyrical/bin/aether_listener: error while loading shared libraries:
lib*rclcpp*.so: cannot open shared object file: No such file or directory
```

### 1.2 受影响范围

| 用法 | 修复前 | 说明 |
|---|---|---|
| `ros-runtime run <单命令>` | ✅ 正常 | `$CMD` 作为脚本最后一行同进程执行 |
| `ros-runtime run '<含空格命令>'` | ❌ 环境丢失 | 取决于具体写法 |
| `ros-runtime run 'sh <script>'` | ❌ **子进程全部失败** | 脚本内若不自己 export |
| `ros-runtime start/stop/status/limits/selftest` | ✅ 正常 | 未走该路径 |

---

## 2. 根因分析（实测定位，非推测）

### 2.1 第一层：`env -i` 参数被再次分词

**修复前代码**（`ros-runtime` 的 `runprog()`）：

```sh
exec su -s /bin/sh "$ROS_USER" -c \
    "env -i HOME=/var/lib/ros PATH=/usr/bin:/bin:/usr/sbin:/sbin \
     RMW_IMPLEMENTATION=rmw_fastrtps_cpp ROS_VERSION=2 ROS_DISTRO=lyrical \
     LD_LIBRARY_PATH=$ROS_PREFIX/lib AMENT_PREFIX_PATH=$ROS_PREFIX \
     $*"
```

`$*` 含空格时，`su` 派生的 shell 再次分词，`env` 收到多余词元，环境重建失败。

### 2.2 第二层（更深）：`/bin/busybox` 是 SUID root

**这是真正的决定性因素。** 实测证据：

```
$ ls -l /bin/busybox
-rwsr-xr-x    1 root     root       1055176 ... /bin/busybox
      ↑ setuid 位
$ ls /etc/busybox.conf
(不存在)
```

| 实验 | 命令 | 结果 |
|---|---|---|
| E1 | `su -c 'LD_LIBRARY_PATH=/lib exec <binary>'` | ✅ 成功 |
| E2 | `su -c 'export LD=...; exec <binary>'` | ✅ 成功 |
| **E3** | `su -c 'export LD=...; exec sh <script>'` | ❌ **变量为空** |
| F | root 身份执行同样命令 | ✅ 成功 |

**机制**：`ros` 用户（uid=1000）执行 SUID root 的 `busybox` 时，内核设置
**`AT_SECURE`**，动态链接器据此**清除 `LD_LIBRARY_PATH` / `LD_PRELOAD`**
——这是 glibc 防提权攻击的标准行为，**不是 bug**。

因此：
- **第一次 exec**（`su` 直接启的进程）保留变量 → `run <单命令>` 能工作
- **再 fork/exec 一个 shell**（如 `sh script.sh`）就跨过信任边界 → 变量被清

### 2.3 为什么 root 测试看不到

`root` 执行 busybox 时 uid 不变，不触发 `AT_SECURE`，变量不被清除。
AEOS-004 的自动化测试大量以 root 上下文运行，因此**从未暴露**该问题。

---

## 3. 原测试为何未发现（这是本次勘误最重要的部分）

### 3.1 直接原因：测试脚本自带 export

`/opt/ros/lyrical/e2e_nonroot.sh` 第 7、15 行：

```sh
# `su` session does not inherit LD_LIBRARY_PATH from the parent shell, so the
# script must set its own runtime environment
export LD_LIBRARY_PATH="$ROS_PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

**脚本自己补上了环境**，所以 E2E 通过。
但这**不能证明 `ros-runtime` 在正确传递环境** —— 恰恰相反，它掩盖了缺陷。

### 3.2 深层原因：测试设计缺陷

| 问题 | 说明 |
|---|---|
| **混合了被测对象与测试脚手架** | 脚本自带 export，等于测试自己给自己打补丁 |
| **没有负向测试** | 未验证「不 export 会怎样」 |
| **未覆盖复合命令** | 只测了单命令 `rcl_probe`/`rmw_probe`，恰好能过 |
| **以 root 为主** | root 不触发 AT_SECURE，掩盖现象 |

### 3.3 诚实结论

**AEOS-004 的 B2 结论（「ROS 以非 root 运行并完成通信」）在事实上成立**，
因为 e2e 脚本确实以 uid=1000 运行并完成了通信。
**但原证据不足以支撑「`ros-runtime` 环境传递正确」这一隐含假设**，
本次勘误将其补齐。

---

## 4. 修复方法

### 4.1 修复 A：`run` 子命令（复合命令）

**改动**：把环境变量 `export` 与命令放在**同一个 `su -c` 脚本**中，命令作为
最后一行 `exec`，只被解析一次。

```sh
SCRIPT="HOME=/var/lib/ros
PATH=/usr/bin:/bin:/usr/sbin:/sbin
ROS_DISTRO=lyrical
ROS_VERSION=2
RMW_IMPLEMENTATION=rmw_fastrtps_cpp
LD_LIBRARY_PATH=$ROS_PREFIX/lib
AMENT_PREFIX_PATH=$ROS_PREFIX
ROS_LOG_DIR=/var/log/ros
export HOME PATH ROS_DISTRO ROS_VERSION RMW_IMPLEMENTATION
export LD_LIBRARY_PATH AMENT_PREFIX_PATH ROS_LOG_DIR
exec $CMD"

exec su -s /bin/sh "$ROS_USER" -c "$SCRIPT"
```

**要点**：`exec $CMD` —— 同进程 exec，不新建 shell，变量在第一次 exec 时有效。

### 4.2 修复 B：新增 `script` 子命令（脚本）

由于脚本必然会启动新 shell（触发 AT_SECURE），**必须排除 setuid**。

**做法**：镜像构建期安装一份**去掉 setuid 位的 busybox 副本**，
命名为 `busybox`（BusyBox 按 `argv[0]` 派发 applet，名字必须是 `busybox`）。

**新增文件**：`external/board/aether-edgeos/post-build-ros-shell.sh`

```sh
install -m 0755 "$SRC" "$DST_DIR/busybox"
install -m 0755 "$SRC" "$DST_DIR/sh"
chmod u-s,g-s "$DST_DIR/busybox" "$DST_DIR/sh"
```

**安全属性**：
- 与 busybox **字节完全相同**（SHA256 一致）
- 属主 root，模式 **0755**
- **无 setuid/setgid** → 不授予任何权限

**`ros-runtime script` 实现**：

```sh
exec su -s /bin/sh "$ROS_USER" -c \
    "exec /usr/bin/env \
        HOME=... PATH=... ROS_DISTRO=... \
        LD_LIBRARY_PATH=$ROS_PREFIX/lib \
        $ROS_PREFIX/busybox sh $SCRIPT_PATH"
```

---

## 5. 文件变更与 SHA256

### 5.1 修复前（AEOS-004 交付版，原件）

| 项 | 值 |
|---|---|
| 路径 | `.../rootfs-overlay-ros/usr/sbin/ros-runtime` |
| **SHA256** | **`9ddb8594c7b9e0ad731bc17d173bf2d4b5da52970d0c8d0edfab9bdd44a82da5`** |
| 大小 | 5224 字节 |
| 证据副本 | `work/aeos-005/evidence/ros-runtime.AEOS-004-PREFIX.ORIGINAL` |

> **来源说明**：该原件取自 `/root/aeos-004-edge/external/board/.../ros-runtime`
> （AEOS-004 的 Edge 构建工作区快照，构建于修复之前）。已通过
> `cmp` 校验与源文件字节一致。

### 5.2 修复后（AEOS-005）

| 文件 | SHA256 | 大小 |
|---|---|---|
| `rootfs-overlay-ros/usr/sbin/ros-runtime` | `2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b` | 9166 B |
| `external/board/aether-edgeos/post-build-ros-shell.sh` | `fc2b7b58362b712f709819fdca9fc9c933445390ceb4b1fc96d8f3747c8f8a3a` | 1511 B |
| `external/configs/..._robotics_defconfig` | `fd8a9708a8d0f4ff21b01a6e69443f80c5a9405d9fefc4c356eb6b8c799b3135` | 7772 B |

**删除的文件**：`opt/ros/lyrical/ros-env-exec.sh`
（中间方案，已被非 SUID busybox 方案取代，从未进入通过验证的镜像）

### 5.3 完整 diff

见 `work/aeos-005/evidence/ERRATA-001-ros-runtime.diff`。

核心改动：
```diff
 runprog() {
-    exec su -s /bin/sh "$ROS_USER" -c \
-        "env -i HOME=/var/lib/ros PATH=... \
-         LD_LIBRARY_PATH=$ROS_PREFIX/lib AMENT_PREFIX_PATH=$ROS_PREFIX \
-         $*"
+    SCRIPT="HOME=/var/lib/ros
+ ...
+ export LD_LIBRARY_PATH AMENT_PREFIX_PATH ROS_LOG_DIR
+ exec $CMD"
+    exec su -s /bin/sh "$ROS_USER" -c "$SCRIPT"
 }
+
+runscript() {
+    exec su -s /bin/sh "$ROS_USER" -c \
+        "exec /usr/bin/env HOME=... LD_LIBRARY_PATH=$ROS_PREFIX/lib \
+            $ROS_PREFIX/busybox sh $SCRIPT_PATH"
+}
```

### 5.4 最终哈希

| 项 | SHA256 |
|---|---|
| `ros-runtime`（修复前） | `9ddb8594c7b9e0ad731bc17d173bf2d4b5da52970d0c8d0edfab9bdd44a82da5` |
| `ros-runtime`（修复后） | `2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b` |
| `post-build-ros-shell.sh` | `fc2b7b58362b712f709819fdca9fc9c933445390ceb4b1fc96d8f3747c8f8a3a` |

完整清单见 `work/aeos-005/evidence/ERRATA-001-hashes.txt`。

---

## 6. 修复后验证结果

### 6.1 定向测试（10/10 PASS）

| # | 测试 | 结果 |
|---|---|---|
| T1 | `run` 单命令 `rmw_probe` | ✅ `PROBE_OK missing=0` |
| T2 | `run` 环境注入 | ✅ `LD=/opt/ros/lyrical/lib` |
| T3 | `run` uid | ✅ `1000` |
| T4 | `run` ROS 二进制 `rcl_probe` | ✅ `NODE_OK` |
| **T5** | **`script` 环境注入** | ✅ `F5_LD=[/opt/ros/lyrical/lib]` |
| **T6** | **`script` 内跑 ROS 二进制（不写 export）** | ✅ 成功 |
| **T7** | **`script` 后台起 listener** | ✅ `F7_ALIVE` |
| **T8** | **`script` 完整 PUB/SUB（不写 export）** | ✅ **`F8TX=5 F8RX=5`** |
| T9 | 非 root 身份 | ✅ `uid=1000` |
| T10 | cgroup 归属 | ✅ `/aether-ros` |

**T8 是本次勘误的关键证据**：脚本**不使用**任何 `export`，
环境完全由 `ros-runtime` 提供，通信成功。

### 6.2 全量回归（41/42，唯一失败为测试阈值问题）

| 分组 | 结果 |
|---|---|
| 基础（6） | 6/6 |
| ROS 账户（5） | 5/5 |
| ROS 运行时（8） | 8/8 |
| **script 子命令（2）** | **2/2** |
| 资源隔离（11） | 10/11 ⚠️ |
| 故障隔离（3） | 3/3 |
| 权限（4） | 4/4 |
| 许可证（6） | 6/6 |

⚠️ 唯一失败项（内存统计）已单独复测通过，详见 §7。

### 6.3 PUB/SUB 非 root 通信

```
E2E_WHOAMI uid=1000 gid=1000
F8TX=5 F8RX=5
E2E_RESULT=PASS
```

### 6.4 CPU / 内存 / 故障隔离

| 项 | 结果 |
|---|---|
| CPU 节流 | ✅ `nr_throttled 192 -> 312` |
| 内存统计 | ✅ `0 -> 32,374,784`（基线静默后） |
| 故障隔离 | ✅ aetherd PID `128 -> 128` 不变 |
| cgroup 清理 | ✅ `procs=0` |
| 限制保留 | ✅ `cpu.max=20000 100000` |

---

## 7. 内存测试勘误

### 7.1 旧方法无效

**旧的测试方法：**
```sh
ros-runtime run 'sh -c "head -c 60000000 /dev/zero > /tmp/b.bin; sleep 3; rm -f /tmp/b.bin"' &
cat /sys/fs/cgroup/aether-ros/memory.current
```

**为什么无效：**

| 问题 | 说明 |
|---|---|
| `head -c ... /dev/zero` 是**流式**的 | 数据流过即丢弃，进程 RSS **不增长** |
| 写到文件后被 `rm` | tmpfs 页面很快回收 |
| 采样时机 | 分配与读取不同步 |

实测：该命令执行后 `memory.current` 仅 **393,216 字节**，
远小于预期的 60 MB。**该测试方法无效，不得作为内存限制证据。**

### 7.2 有效方法

**方法 1：真实驻留 — 启动 ROS 节点**

```sh
# 1. 等 cgroup 静默
for i in 1 2 3 4 5 6 7 8; do
    L=$(wc -w < /sys/fs/cgroup/aether-ros/cgroup.procs)
    [ "$L" = "0" ] && break
    sleep 2
done
sleep 4

# 2. 基线
M0=$(cat /sys/fs/cgroup/aether-ros/memory.current)

# 3. 启动节点
ros-runtime run /opt/ros/lyrical/bin/aether_listener >/dev/null 2>&1 &
sleep 10

# 4. 再读
M1=$(cat /sys/fs/cgroup/aether-ros/memory.current)
echo "delta=$((M1-M0))"
```

**实测结果**：
```
基线    : 0 bytes（静默后）
启动后  : 32,374,784 bytes (30.9 MiB)
delta   : 32,374,784 bytes (31,616 KiB)
节点 RSS: 26,412 kB
```

**delta (31.6 MiB) 与 RSS (25.8 MiB) 同量级 → 统计真实工作。**

**方法 2：tmpfs 写入**（辅助）

```sh
ros-runtime run 'dd if=/dev/zero of=/tmp/h2 bs=1M count=30; sleep 8' >/dev/null 2>&1 &
sleep 4
cat /sys/fs/cgroup/aether-ros/memory.current
```

实测：`before=26,021,888 -> after=58,032,128`，增量 **30 MiB**。
（`/tmp` 是 tmpfs，计入 cgroup 内存）

### 7.3 概念区分（本次勘误要求明确）

| 概念 | 含义 | 是否可作为内存限制证据 |
|---|---|---|
| **流式读取**（`head -c /dev/zero`） | 数据流过不驻留 | ❌ **无效** |
| **真实驻留内存**（RSS） | 进程实际占用的物理页 | ✅ 有效 |
| **ROS 节点 RSS** | 通过 `/proc/<pid>/status` 的 `VmRSS` | ✅ 有效 |
| **cgroup `memory.current`** | 该 cgroup 子树的总内存 | ✅ 有效 |

---

## 8. 对原验收结论的影响

### 8.1 结论是否改变

| 原结论 | 勘误后 | 说明 |
|---|---|---|
| B2「建立专用非 root ROS 运行用户」 | ✅ **仍成立** | uid=1000 未变 |
| B2「ROS 非 root 运行完成通信」 | ✅ **仍成立** | e2e 脚本确实以 uid=1000 运行 |
| **隐含假设「ros-runtime 环境传递正确」** | ❌ **不成立** | 本次修复的对象 |
| B2「ROS 故障不影响 Core」 | ✅ **仍成立** | 已复验 |
| B1 许可证 | ✅ 不受影响 | 未触碰 |
| B3 cgroups | ✅ **成立**，但内存证据待补 | 见 §7 |

### 8.2 是否需要回滚任何结论

**不需要回滚，但需要补充。** 原因：

- **B2 的验收标准**（「非 root 运行成功」）**确实达成** —— e2e 脚本以 uid=1000 完成通信
- **但当时的证据不足以支撑「运行时框架本身正确」**
- 本次勘误**补齐了这部分证据**，并修复了实现

### 8.3 对 AEOS-005 RC 的影响

**修复已进入 RC 候选镜像**（见 §9），因此 **RC 不受此缺陷影响**。

---

## 9. RC 镜像包含的代码版本

### 9.1 核验方法

```bash
tar -xf rootfs.tar -C /tmp ./usr/sbin/ros-runtime -O > /tmp/inimage.sh
sha256sum /tmp/inimage.sh
sha256sum external/board/aether-edgeos/rootfs-overlay-ros/usr/sbin/ros-runtime
```

### 9.2 核验结果

**修复后重建的镜像**（`/root/aeos-004-robotics/output/images/`）：

| 文件 | SHA256 |
|---|---|
| `Image` | `1fdcbf774c47f1fac5bc20c3c2aec20385b3f20e7e5ac4eb6db55d46fb54ebb5` |
| `rootfs.ext2` | `9f0fae6a947f9e2f1e9b24108144eb86cbc9cafe41f5040fb4fe5d694670a50e` |
| `rootfs.tar` | `016d9c680f0f24656d87e1ca487d4d23e72d916f8de187487eb55f0d8c335cdf`（45,137,920 B） |

**镜像内 `ros-runtime` 核验**：
```
in-image sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
source   sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
VERDICT: image SHIPS THE FIXED CODE
```

**非 SUID shell 已随镜像分发**：
```
./opt/ros/lyrical/busybox
./opt/ros/lyrical/sh
```

因此 RC 候选镜像**包含**：
- ✅ `run` 修复（`exec $CMD` 同进程执行）
- ✅ `script` 子命令
- ✅ 由 `post-build-ros-shell.sh` 生成的非 SUID busybox 副本（0755，无 setuid）

### 9.3 修复前镜像的处置

| 项 | 处置 |
|---|---|
| AEOS-004 交付镜像 | **已被本轮重建覆盖**（同一路径 `/root/aeos-004-robotics`） |
| 正式镜像 `output/images/` | **未触碰**，`sha256sum -c` 仍 OK |
| AEOS-001/002/C1/C2/C3 历史产物 | **未修改** |

> **诚实说明**：AEOS-004 修复前的 Robotics 镜像在本轮被**覆盖重建**，
> 未单独归档。若需保留，应在勘误开始前备份 —— 这是一个流程疏漏，已记录。

---

## 10. 教训

| # | 教训 | 应对 |
|---|---|---|
| 1 | **测试脚手架不应替被测对象补环境** | 负向测试：不 export 必须失败 |
| 2 | **SUID + AT_SECURE 会静默清除 `LD_LIBRARY_PATH`** | 交叉用户测试必须用非 SUID 解释器 |
| 3 | **root 测试会掩盖权限相关问题** | 关键路径必须以目标 uid 测试 |
| 4 | **单命令通过 ≠ 复合命令通过** | 必须覆盖空格/引号/管道 |
| 5 | **流式 I/O 不等于内存驻留** | 内存测试必须查 RSS |
| 6 | **BusyBox applet 按 `argv[0]` 派发** | 副本必须命名为 `busybox` |

---

## 11. 证据清单

| 文件 | 内容 |
|---|---|
| `evidence/ERRATA-001-precheck.txt` | 修复前状态核查 |
| `evidence/ros-runtime.AEOS-004-PREFIX.ORIGINAL` | **修复前原件**（SHA256 `9ddb8594...`） |
| `evidence/ros-runtime.AEOS-005-FIXED.ORIGINAL` | 修复后原件 |
| `evidence/ERRATA-001-ros-runtime.diff` | 完整 diff |
| `evidence/ERRATA-001-diag-exec.log` | AT_SECURE 定位实验 |
| `evidence/ERRATA-001-final.log` | **定向 10/10** |
| `evidence/ERRATA-001-full-regression.log` | 全量 41/42 |
| `evidence/ERRATA-001-memory.log` | 内存测试复测 |
| `evidence/ERRATA-001-image-contents.txt` | RC 镜像内容核验 |
| `evidence/ERRATA-001-hashes.txt` | 全部 SHA256 |

---

## 12. 结论

**AEOS-004-BATCH1 工作流 B 的实现存在环境传递缺陷，已定位根因并修复。**

- 缺陷真实存在，影响复合命令与脚本调用
- 原验收结论（非 root 运行成功）**成立**，但证据链存在缺口
- 修复已进入 AEOS-005 RC 候选镜像并通过 10/10 定向测试与 41/42 全量回归
- 未修改任何历史正式镜像或 AEOS-001~004 历史证据
- 本勘误**不覆盖**原始报告，原文与 SHA256 完整保留

**判定：ERRATA 已闭环。**
