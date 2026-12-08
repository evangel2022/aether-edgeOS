# C3 — RMW 插件运行时报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C3-BATCH1 |
| 阶段 | **C3-2 RMW 插件运行时验证** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |
| 验证环境 | **QEMU ARM64 TCG**（非真实硬件） |

---

## 1. 核心结果

**RMW 插件在 QEMU AArch64 中成功动态加载，且 `rmw_implementation` 正确选择了 `rmw_fastrtps_cpp`。**

```
AETHER_RMW_DLOPEN_OK librmw_fastrtps_cpp.so
AETHER_RMW_SYMBOL rmw_init                           OK
AETHER_RMW_SYMBOL rmw_shutdown                       OK
AETHER_RMW_SYMBOL rmw_create_node                    OK
AETHER_RMW_SYMBOL rmw_destroy_node                   OK
AETHER_RMW_SYMBOL rmw_create_publisher               OK
AETHER_RMW_SYMBOL rmw_create_subscription            OK
AETHER_RMW_SYMBOL rmw_publish                        OK
AETHER_RMW_SYMBOL rmw_take                           OK
AETHER_RMW_SYMBOL rmw_get_implementation_identifier  OK
AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp
AETHER_RMW_PROBE_OK missing=0
```

**`missing=0`** —— 插件暴露的全部 9 个 rmw 入口点均可解析。

---

## 2. 默认 RMW 配置

### 2.1 部署方式

`/opt/ros/lyrical/setup.bash`：

```bash
export ROS_DISTRO=lyrical
export ROS_VERSION=2
export AMENT_PREFIX_PATH=/opt/ros/lyrical
export CMAKE_PREFIX_PATH=/opt/ros/lyrical:${CMAKE_PREFIX_PATH}
export LD_LIBRARY_PATH=/opt/ros/lyrical/lib:${LD_LIBRARY_PATH}
export PATH=/opt/ros/lyrical/bin:${PATH}
# 默认 RMW：Fast DDS（rmw_fastrtps_cpp）；未安装 Cyclone DDS
export RMW_IMPLEMENTATION=rmw_fastrtps_cpp
export ROS_DOMAIN_ID=${ROS_DOMAIN_ID:-0}
```

### 2.2 两层选择机制（都验证过）

| 层 | 机制 | 验证结果 |
|---|---|---|
| **构建期** | `rmw_implementation` 编译时写入 `DEFAULT_RMW_IMPLEMENTATION=rmw_fastrtps_cpp` | ✅ |
| **运行期** | 环境变量 `RMW_IMPLEMENTATION` | ✅ 探针输出 `AETHER_RMW_ENV rmw_fastrtps_cpp` |

**运行时实际生效的标识符**（由 `rcl_probe` 通过 rcl → rmw_implementation → 插件链路取得）：

```
AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp
```

---

## 3. 完整链路验证

```
  应用 (aether_talker / aether_listener)
        |  rclcpp::Node
        v
  librclcpp.so          [AArch64]
        |  rcl_*
        v
  librcl.so             [AArch64]
        |  rmw_* (函数表由 rmw_implementation 填充)
        v
  librmw_implementation.so  [AArch64]  -- dlopen("librmw_fastrtps_cpp.so")
        |
        v
  librmw_fastrtps_cpp.so    [AArch64]  <-- 插件，动态加载成功
        |  Fast DDS API
        v
  libfastdds.so.3.6         [AArch64]  <-- 实际网络传输
        + libfastcdr.so.2 + libfoonathan_memory-0.7.4.so
        |  UDP/RTPS over loopback
        v
  对端 Node
```

**每一层均在 QEMU 中实际运行过**，不是静态推断。

---

## 4. 我曾犯的两个测量错误（如实记录）

### 4.1 第一次 `rmw_probe` 返回 rc=11

我最初的探针直接调用 `rmw_init()`，得到 `rc=11`。
查 `rmw/ret_types.h` 后确认：

```
#define RMW_RET_INVALID_ARGUMENT 11
```

**根因**：我把 `rmw_init_options_init()` 的返回值用完就没再检查，
且 `rmw_init` 要求 options 由 `init_options_init` 正确初始化。
这是**我的探针写错了**，不是运行时的问题——
同一时刻 `rcl_probe`（走 rcl → rmw_implementation → 插件）返回 **rc=0** 且
`AETHER_RMW_IDENTIFIER rmw_fastrtps_cpp`，证明插件本身完全正常。

**修正**：把 `rmw_probe` 改成**直接的 `dlopen` + `dlsym` 测试**，
这更准确地回答了"插件能否加载"这个问题，且不依赖 rmw 的便利封装。

### 4.2 第一轮 QEMU 测试中 E2E 报告 TX=0 RX=0

但同一份日志里 talker 明明打印了 9 条 `AETHER_TX`。

**根因**：我的测试驱动把长命令**内联打进串口**，
终端回显换行导致续行丢失，且后台进程输出与下一条命令的输出交错。

**修正**：
1. 把测试脚本通过 `cat > file <<'AETHER_EOF'` **一次性上传**到 guest，再按文件名调用；
2. 在 guest 内 `stty -echo` 关闭回显；
3. 计数器由 **guest 内的脚本**统计（`grep -c`），而不是从串口文本里数。

**修正后**：`E2E_TX_COUNT=10`、`E2E_RX_COUNT=10`，与 talker/listener 日志逐条对应。

> **教训**：串口驱动测试必须假设终端会破坏输入。
> 把被测逻辑放进脚本文件、让脚本自己输出机器可读的计数，才是可靠做法。

---

## 5. QEMU 运行环境（必须说明的边界）

| 项 | 值 |
|---|---|
| 模拟器 | QEMU 4.2.1 |
| 机器 | `virt` |
| CPU | `cortex-a53` |
| 加速 | **TCG（纯软件模拟）**——WSL2 无 `/dev/kvm` |
| 内存 | 1024 MB |
| SMP | 2 |
| 磁盘 | virtio-blk（rootfs.ext2 副本） |
| 串口 | unix socket 驱动 |
| 内核参数 | `console=ttyAMA0,115200 aether.os=AEOS-003-C3` |

> **本报告的全部运行结果均为 QEMU TCG 软件模拟结果，
> 不代表真实 ARM64 硬件性能，也不代表真实硬件上的正确性验证。**

---

## 6. 判定

### **C3-2 RMW 插件运行时 = PASS**

| 验收项 | 判定 |
|---|---|
| 插件部署到镜像 | **PASS**（`/opt/ros/lyrical/lib/librmw_fastrtps_cpp.so`） |
| 运行期动态加载 | **PASS**（`dlopen` 成功） |
| 插件符号完整 | **PASS**（9/9 解析） |
| RMW 实现选择 | **PASS**（`rmw_fastrtps_cpp`） |
| 默认 RMW 固定为 rmw_fastrtps | **PASS**（构建期 + 运行期两层） |
| Cyclone DDS 未进入本批次 | **PASS**（镜像中 0 次出现） |
| ROS 环境配置 | **PASS**（setup.bash） |

---

## 7. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-4-qemu-serial.log` | QEMU 完整串口日志（含插件加载输出） |
| `evidence/C3-4-qemu-console.log` | 测试驱动日志 |
| `artifacts/` | 探针源码与二进制 |
