# AEOS-005-BATCH2 — 与 AEOS-005-ERRATA-001 的关联说明

| 项 | 值 |
|---|---|
| 批次 | AEOS-005-BATCH2 |
| 关联勘误 | [`AEOS-005-ERRATA-001.md`](AEOS-005-ERRATA-001.md) |
| 关联范围 | ros-runtime 环境传递缺陷的修复在本 RC 中的落实状态 |
| 结论 | **ERRATA-001 修复已完整进入 RC 镜像并通过验证** |

---

## 1. 背景回顾

AEOS-005-ERRATA-001 记录的缺陷：

> AEOS-004 交付的 `ros-runtime run` 无法正确传递环境变量给含空格的复合命令
> 与脚本。根因是镜像内 `/bin/busybox` 为 **SUID root**，`ros`（uid 1000）
> 执行其派生的 shell 时内核设置 `AT_SECURE`，动态链接器据此清除
> `LD_LIBRARY_PATH`。

该缺陷导致：

- `ros-runtime run '<复合命令>'` 丢失环境
- `ros-runtime run 'sh script.sh'` 时脚本及其子进程全部找不到 `librclcpp.so`

**旧 E2E 测试未发现**，因为 `e2e_nonroot.sh` 自己写了 `export LD_LIBRARY_PATH`，
掩盖了缺陷 —— 测试脚手架替被测对象打了补丁。

---

## 2. 修复内容在本 RC 中的落实

### 2.1 三项修复均已进入镜像

| 修复项 | 实现 | RC 镜像中 |
|---|---|---|
| `run` 复合命令 | `exec $CMD` 在同一个 shell 内执行 | ✅ |
| `script` 子命令 | 新增，经非 SUID busybox 解释脚本 | ✅ |
| 非 SUID busybox 副本 | `post-build-ros-shell.sh` 构建期安装 | ✅ |

### 2.2 文件级核验

```
镜像内 usr/sbin/ros-runtime      sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
源码   usr/sbin/ros-runtime      sha256: 2ba8c87ecad17b42f1d45dab4c05c9458ef44bdfed04d56d99735588ab4f652b
判定: IDENTICAL ✅
```

`script` 子命令在镜像内存在：
```
grep -q 'script)   shift; runscript' <镜像内 ros-runtime>  →  匹配 ✅
```

### 2.3 非 SUID 副本属性

| 路径 | 权限 | setuid |
|---|---|---|
| `/opt/ros/lyrical/busybox` | `-rwxr-xr-x` | **无** ✅ |
| `/opt/ros/lyrical/sh` | `-rwxr-xr-x` | **无** ✅ |

### 2.4 原始 busybox 特权未被意外改变

```
/bin/busybox mode = -rwsr-xr-x
判定: SUID 保留 ✅
```

这是很重要的一点：修复引入了第二个 busybox 副本，但**没有**去改系统
`/bin/busybox` 的权限 —— 那会削弱系统既有的提权保护语义，且超出本次
勘误的范围。

---

## 3. 验证：环境由框架提供，而非测试脚本

### 3.1 为什么这一点是本次 RC 的核心

ERRATA-001 的教训是：**测试脚本自己 export 环境，不能证明运行时框架在传环境。**

因此本次 RC 的 T8 测试被**专门设计为脚本内不含任何 export**。

### 3.2 实际测试

脚本内容（`/tmp/t8_final.sh`，注意**没有** `export` 行）：
```sh
#!/bin/sh
B=/opt/ros/lyrical/bin
echo "T8_SCRIPT_LD=[$LD_LIBRARY_PATH]"
$B/aether_listener > /tmp/t8_l.log 2>&1 &
LP=$!
sleep 6
AETHER_MSG_COUNT=5 $B/aether_talker > /tmp/t8_t.log 2>&1
sleep 3
kill $LP 2>/dev/null
TX=$(grep -c '^AETHER_TX ' /tmp/t8_t.log 2>/dev/null || true)
RX=$(grep -c '^AETHER_RX ' /tmp/t8_l.log 2>/dev/null || true)
echo "T8TX=${TX:-0} T8RX=${RX:-0}"
```

执行与结果：
```
$ ros-runtime script /tmp/t8_final.sh
raw: T8_SCRIPT_LD=[/opt/ros/lyrical/lib]|T8TX=5 T8RX=5|

INFO t8_script_contains_export=0
PASS [26] t8_env_from_framework_not_script
PASS [27] T8_PUBSUB_5_5
```

### 3.3 证明了什么

| 断言 | 证明方式 |
|---|---|
| 脚本内无 export | `grep -c 'export'` = **0** |
| `LD_LIBRARY_PATH` 由框架注入 | 脚本正确打印 `/opt/ros/lyrical/lib` |
| 非 root | 节点以 uid=1000 运行 |
| 通信真实工作 | **TX=5, RX=5** |

**这直接对应 ERRATA-001 §3 指出的「测试设计缺陷」——本次已修正测试方法本身。**

### 3.4 run 路径同样验证

```
PASS run_injects_LD_LIBRARY_PATH    LD=/opt/ros/lyrical/lib
PASS run_injects_RMW                RMW=rmw_fastrtps_cpp
PASS run_rmw_probe                  AETHER_RMW_PROBE_OK missing=0
PASS run_rcl_node                   AETHER_RCL_NODE_OK
PASS run_identity_uid_1000          1000
```

---

## 4. 与 ERRATA-001 结论的一致性

| ERRATA-001 原结论 | 本 RC 状态 |
|---|---|
| B2「非 root ROS 运行成功」成立 | ✅ 复验通过（TX=5 RX=5） |
| 「ros-runtime 环境传递」原不成立 | ✅ **已修复并复验** |
| B1 许可证不受影响 | ✅ 本 RC 已完成 LICENSE/NOTICE/SBOM |
| B3 cgroup 成立，内存证据待补 | ✅ 本 RC 已补（干净基线 0 → 31.1 MiB） |
| R1 修复前镜像被覆盖 | ⚠️ **仍为限制**，见 §5 |

---

## 5. R1 限制：修复前 Robotics 镜像被覆盖

### 5.1 事实

AEOS-005-ERRATA-001 修复过程中，Robotics 镜像在**同一路径**
`/root/aeos-004-robotics/output/images/` 被重建覆盖。

**未在修复前备份镜像本体。**

### 5.2 已抢救的部分

| 产物 | 状态 |
|---|---|
| 修复前 `ros-runtime` 源码 | ✅ **已恢复**，SHA256 `9ddb8594c7b9e0ad731bc17d173bf2d4b5da52970d0c8d0edfab9bdd44a82da5`（5224 B），取自 `/root/aeos-004-edge` 工作区快照 |
| 修复前镜像本体 | ❌ **未保存** |

### 5.3 影响评估

| 影响面 | 评估 |
|---|---|
| RC 正确性 | **无影响** —— RC 使用修复后代码，已充分验证 |
| 历史可追溯性 | **有影响** —— 无法再从镜像本身取回修复前二进制做对照 |
| 缺陷复现 | **仍可** —— 修复前源码已保存，可重新构建出缺陷版本 |
| 正式镜像 `output/images/` | **无影响** —— 未触碰 |

### 5.4 教训

**规程疏漏**：在修改共享路径下的构建产物之前，应先归档旧版本。
AEOS-005-BATCH2 已吸取此教训 —— 双 Edition 构建使用**全新独立工作区**
`/root/aeos-005-rc-{edge,robotics}`，历史工作区一律未动。

---

## 6. 缺陷未复发确认

| 检查 | 结果 |
|---|---|
| `run` 含空格命令 | ✅ 正常 |
| `run` 复合命令 `&&` | ✅ 正常 |
| `script` 脚本（无 export） | ✅ 正常 |
| 脚本内后台进程 | ✅ 存活 |
| PUB/SUB 5/5 | ✅ |
| 原 busybox SUID 未被削弱 | ✅ |

**ERRATA-001 缺陷在本 RC 中未复发。**

---

## 7. 时序关系

```
AEOS-004-BATCH1          B2 交付，含缺陷，未察觉
      ↓
AEOS-004 + 手工测试      52 项测试暴露 F23
      ↓
AEOS-005-ERRATA-001      定位根因（AT_SECURE / SUID busybox）
                         修复 run + 新增 script + 非 SUID 副本
                         定向 10/10、全量 41/42
      ↓
AEOS-005-BATCH2（本批）  全新工作区重建双 Edition
                         确认修复进入 RC 镜像
                         T8 以「脚本无 export」方式复验 → TX=5 RX=5
                         RC 门禁 50/50 PASS
                         commit e83e8e93... 推送至 Private 仓库
```

---

## 8. 结论

**AEOS-005-ERRATA-001 的修复已完整、正确地落实到 0.1.0-rc1 候选镜像。**

- 三项修复全部在镜像中，文件 SHA256 与源码一致
- 原始 busybox 特权未被削弱
- 环境传递经「脚本零 export」方式验证
- 缺陷未复发
- R1（修复前镜像被覆盖）作为独立限制如实记录，不影响 RC 正确性

---

*全部验证在 QEMU ARM64 TCG 下完成。*
