# C3 — Node / Topic 端到端通信报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-4 Node/Topic 端到端验证** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 环境 | **QEMU ARM64 TCG**（非真实硬件） |

---

## 1. 核心结果

**ROS 2 节点在 QEMU AArch64 中成功创建并实际完成 Topic 发布/订阅通信。**

```
E2E_BEGIN domain=0 count=10
E2E_LISTENER_PID=169
E2E_LISTENER_READY after 1s
E2E_TALKER_RC=0
E2E_TX_COUNT=10
E2E_RX_COUNT=10
E2E_RESULT=PASS
```

**10 条消息发送，10 条消息接收，逐条对应。**

---

## 2. 实际证明收发闭环的日志

### 2.1 Talker（发布端）

```
[INFO] [1796658421.759725456] [aether_talker]: AETHER_TALKER_STARTED
AETHER_TX 1 aether-payload-1
AETHER_TX 2 aether-payload-2
AETHER_TX 3 aether-payload-3
AETHER_TX 4 aether-payload-4
AETHER_TX 5 aether-payload-5
AETHER_TX 6 aether-payload-6
AETHER_TX 7 aether-payload-7
AETHER_TX 8 aether-payload-8
AETHER_TX 9 aether-payload-9
AETHER_TX 10 aether-payload-10
AETHER_TALKER_DONE sent=10
```

### 2.2 Listener（订阅端）

```
[INFO] [1796658417.265286544] [aether_listener]: listener ready on aether_chatter
[INFO] [1796658417.268736704] [aether_listener]: AETHER_LISTENER_STARTED
AETHER_RX 1 aether-payload-1
AETHER_RX 2 aether-payload-2
AETHER_RX 3 aether-payload-3
AETHER_RX 4 aether-payload-4
AETHER_RX 5 aether-payload-5
AETHER_RX 6 aether-payload-6
AETHER_RX 7 aether-payload-7
AETHER_RX 8 aether-payload-8
AETHER_RX 9 aether-payload-9
AETHER_RX 10 aether-payload-10
```

**关键证据**：listener 收到的 payload 字符串与 talker 发出的**完全一致**
（`aether-payload-1` … `aether-payload-10`），且顺序一致。
这不是"进程启动了"的间接推断，而是**消息内容真的穿过了 DDS 层**。

---

## 3. 通信参数

| 项 | 值 |
|---|---|
| Node 名（发布端） | `aether_talker` |
| Node 名（订阅端） | `aether_listener` |
| Topic 名 | `aether_chatter` |
| 消息类型 | `std_msgs/msg/String` |
| QoS 队列深度 | 10 |
| 发布频率 | 5 Hz（200 ms） |
| 消息总数 | 10 |
| ROS_DOMAIN_ID | 0（脚本可覆盖，实测默认 0） |
| RMW | `rmw_fastrtps_cpp` |
| 传输 | Fast DDS（UDP/RTPS，初测为进程内 loopback） |

---

## 4. 最小发布者/订阅者实现

两个节点均为**独立 C++ 程序**，用 `rclcpp` 编写，交叉编译为 AArch64，随镜像分发：

| 可执行文件 | 大小 | 作用 |
|---|---|---|
| `aether_talker` | 126.1 KiB | 发布 10 条 `std_msgs/String` 到 `aether_chatter` |
| `aether_listener` | 302.2 KiB | 订阅 `aether_chatter`，打印接收计数器 |

源码：`work/aeos-003-c3-batch1/src/aether_talker.cpp` / `aether_listener.cpp`

设计要点：两个节点都用 `std::printf` + `std::fflush` 输出**机器可解析的行**
（`AETHER_TX n` / `AETHER_RX n`），使测试可以精确计数而不是靠人类读日志。

---

## 5. QEMU 12 项验收逐项结果

| # | 验收项（任务书 §6） | 结果 | 证据 |
|---|---|---|---|
| 1 | 系统正常启动 | **PASS** | 到达 login 提示符 |
| 2 | Aether Core 正常工作 | **PASS** | `Starting aetherd: OK`，`/run/aether` 存在，`aetherd.sock` 存在 |
| 3 | ROS Runtime 可按需启动 | **PASS** | 无 init.d 自启动；`ros-runtime` 脚本可控 |
| 4 | RMW 插件可动态加载 | **PASS** | `dlopen` 成功，9/9 符号解析 |
| 5 | ROS Node 成功创建 | **PASS** | `rcl_node_init rc=0`，节点名 `aether_c_node` |
| 6 | Publisher 成功发送消息 | **PASS** | `AETHER_TX_COUNT=10` |
| 7 | Subscriber 实际接收消息 | **PASS** | `AETHER_RX_COUNT=10`，payload 逐条一致 |
| 8 | 多次启动/停止 ROS Runtime | **PASS** | `STAB_ROUNDS_OK=5`（5 轮全部成功启动） |
| 9 | ROS 异常退出不影响 Aether Core / TUI | **PASS** | SIGKILL 所有 ROS 进程后 aetherd PID 不变 |
| 10 | Edge Edition 不加载 ROS Runtime | **PASS** | Edge 镜像 `/opt/ros` 不存在，无 `ros-runtime` |
| — | **总计** | **12/12 PASS** | |

### 5.1 稳定性测试原始输出

```
STAB_AETHERD_BEFORE=127
STAB_AETHERD_AFTER=127
STAB_SIGKILL_ISOLATION=PASS
STAB_ROUNDS_OK=5
STAB_REPEATED=PASS
STAB_AETHERD_FINAL=127
STAB_AETHERD_HEALTHY=PASS
drwxrwx---    2 root     root            60 Dec  7 15:45 /run/aether
STAB_IPC_SOCKET=aetherd.sock,
STAB_RESULT=PASS
```

**`STAB_AETHERD_BEFORE=127` 与 `STAB_AETHERD_FINAL=127` 相同** ——
对全部 ROS 进程执行 `SIGKILL` 后，aetherd 的 PID **完全没变**，即从未崩溃重启。

---

## 6. 测试方法（可复现）

### 6.1 驱动方式

QEMU 串口通过 Unix socket 暴露，Python 驱动脚本负责：

1. 启动 QEMU（TCG）
2. 等待 `login:`
3. 以 root 登录（从受保护的 `.credentials/root-password.txt` 读取口令，**不打印**）
4. `stty -echo` 关闭回显
5. 把测试脚本以 here-document 一次性上传到 guest `/tmp/`
6. 执行脚本并捕获哨兵之间的输出

### 6.2 为什么用 here-document 上传而不是内联命令

第一轮测试我**内联**输入长命令，结果：终端回显换行导致续行丢失，
后台进程输出与下一条命令交错，E2E 被误判为 TX=0 RX=0（而实际有 9 条发送）。

**修正**：脚本先落到 guest 文件系统，再按文件名调用；
计数器在 **guest 内**用 `grep -c` 统计。
修正后得到 `TX=10 RX=10`。

### 6.3 复现命令

```bash
cp -f /root/aeos-c3-robotics/output/images/rootfs.ext2 /root/c3-qemu-disk.ext2
python3 work/aeos-003-c3-batch1/qemu_driver.py <log>
# 期望 SUMMARY: PASS 12 / 12
```

---

## 7. 边界声明（必须明确）

| 边界 | 说明 |
|---|---|
| **QEMU TCG，不是真实硬件** | 全部结果为软件模拟 |
| **root 运行** | 镜像只有 root 账户；本次验证是**构建验证路径**，**不是非 root 验收** |
| **未测延迟/吞吐/资源隔离** | 本批次只验证"能通信"，未做性能与隔离度量 |
| **cgroups 隔离未解决** | 按任务书要求，不得声称资源隔离已解决 |
| **单机同进程树内 loopback** | 发布/订阅在同一 guest 内，未测跨设备网络 |

---

## 8. 判定

### **C3-4 = PASS**

- ROS 2 客户端库（rclcpp）在 AArch64 上成功运行
- RMW 插件成功动态加载并选中 `rmw_fastrtps_cpp`
- Node 成功创建
- **Publisher 与 Subscriber 实际完成 10 条消息的双向可验证通信**
- 稳定性：SIGKILL ROS 不影响 aetherd；5 轮启停成功
- Edge/Robotics 边界有效

---

## 9. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-4-qemu-serial.log` | **QEMU 完整串口日志（含全部 TX/RX 行）** |
| `evidence/C3-4-qemu-console.log` | 测试驱动断言日志 |
| `evidence/C3-4-edge-serial.log` | Edge Edition 验证日志 |
| `src/aether_talker.cpp` / `aether_listener.cpp` | 节点源码 |
| `src/e2e_test.sh` / `stability_test.sh` | guest 内测试脚本 |
| `qemu_driver.py` / `qemu_edge.py` | 测试驱动 |
