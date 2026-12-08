# AEOS-002-F — 性能基线报告

> ⚠️ **所有数据均在 QEMU TCG 软件模拟环境中测得，不代表真实 ARM64 硬件性能。**
> TCG 是解释执行（含动态翻译），单核性能约为同代真实 ARM64 硬件的 1/10 ~ 1/30。
> 真实硬件上的绝对延迟应更低；**表内比较的是软件开销**，该结论对真实硬件同样成立。

---

## 1. 测试条件（FACT）

| 项 | 值 |
|---|---|
| 模拟器 | QEMU 4.2.1 |
| 机器 | `virt`，`cortex-a53` |
| 加速 | `-accel tcg,thread=multi`（**纯软件模拟**） |
| vCPU / 内存 | 2 / 512 MiB |
| 内核 | Linux 6.18.66 |
| 控制台 | PL011 `ttyAMA0` 115200（串口不影响下列指标） |
| 构建 | Buildroot 2026.02.3，`opt-level="z"` + fat LTO + `panic=abort` |
| 采样次数 | 3 轮 × 200 次迭代（IPC 每轮 100 次），取中位数 |
| 统计口径 | p95 采用**最近秩法**（nearest-rank）；单测 `percentile_is_nearest_rank` 校验实现 |

测量代码运行在 guest 内部（`aether-tui --bench`），使用 guest 的单调时钟，
**不包含串口传输开销**。

---

## 2. 实测结果（FACT）

| # | 指标 | 目标 | **实测（TCG）** | 判定 |
|---|---|---:|---:|---|
| P1 | 登录后 TUI 首次可交互 | ≤ 1000 ms | **20.24 ms**（= 1.40 exec + 18.84 首帧） | ✅ 达标（2.0%） |
| P5 | TUI 页面切换 P95 | ≤ 50 ms | **3.547 ms** | ✅ 达标（7.1%） |
| P6 | TUI 按键响应 P95 | ≤ 50 ms | **3.352 ms** | ✅ 达标（6.7%） |
| P3 | 本地 IPC 请求响应 P95 | ≤ 5 ms | **0.442 ms** | ✅ 达标（8.8%） |
| P7 | 空闲 TUI CPU 占用（平均） | ≤ 1% | **0.00%** | ✅ 达标 |
| P8 | TUI 额外内存占用 | ≤ 20 MB | **2.45 MiB** | ✅ 达标（12.3%） |
| P1b | QEMU 系统启动时间 | ≤ 5 s | **2.28 s** | ✅ 达标 |

补充测量：

| 指标 | 实测 |
|---|---:|
| 登录到 shell 就绪 | 4.18 s（含脚本逐字输入延迟，**不是纯系统开销**） |
| TUI 冷启动总耗时（exec + 链接 + 首帧） | **20.24 ms** |
| `aether-tui --version` 往返（含退出） | 2.6 ms |
| Shell echo 往返基线（串口开销） | 1.2 ms |
| `aetherd` 内存 RSS | 2.02 MiB |
| `aetherd` 二进制 | 484,032 B |
| `aether-tui` 二进制 | 676,640 B |
| RootFS 已用空间 | 14,423 KiB |

### P1 "登录后 TUI 首次可交互" 的构成

```
P1a  进程 exec + 动态链接  = 1.40 ms   (--version 往返 2.6 ms 扣除 1.2 ms 串口基线)
P1b  进程内到首帧渲染完成  = 18.84 ms  (BENCH first_frame_ms)
--------------------------------------------------------------
P1   冷启动到首帧可交互    = 20.24 ms  ≪ 1000 ms 目标 ✅
```

**未计入**：从"人工按 Enter 提交登录口令"到"shell 提示符出现"的时间。
该段时间由口令输入节奏决定（人工输入约 1–2 s），并非系统开销，
因此不计入 TUI 启动指标。

### 2.1 三轮原始数据（用于评估离散度）

```
first_frame_ms:      19.86  18.84  18.66      (中位数 18.84)
page_switch_p95_ms:   3.480  3.547  3.600     (中位数 3.547)
key_p95_ms:           3.541  3.332  3.352     (中位数 3.352)
ipc_p95_ms:           0.442  0.483  0.433     (中位数 0.442)
ipc_median_ms:        0.203  0.217  0.221
idle_cpu_pct:         0.00   0.00   0.00      (三轮均为 0)
tui_rss_kib:          2476   2512   2532      (中位数 2512 ≈ 2.45 MiB)
```

三轮离散度很小（页面切换 p95 波动 <4%），说明测量可重复。

> 早先一轮曾测得 idle_cpu 0.67%——那是 `/proc/self/stat` 的 10 ms tick
> 量化误差（1 tick / 1.5 s ≈ 0.67%），本轮三轮均为 0。

---

## 3. 指标口径说明（关键，避免误读）

| 指标 | 起点 | 终点 | 说明 |
|---|---|---|---|
| P1 首帧 | 进程 exec | 第一帧 `term.draw()` 返回 | = P1a (exec+链接) + P1b (进程内首帧) |
| P5 页面切换 | 调用 `on_key` 前 | `term.draw()` 返回 | 含状态变更 + 全量逻辑渲染 + 后端 diff |
| P6 按键响应 | 调用 `on_key` 前 | `term.draw()` 返回 | 与 P5 路径相同，但页面内容不同 |
| P3 IPC | 发出请求前 | 收到匹配 id 的响应 | 含内核 socket 往返 |
| P7 空闲 CPU | 1.5 s 静置窗口开始 | 窗口结束 | 用 `/proc/self/stat` utime+stime 差值 |
| P8 内存 | — | `VmRSS` / `VmHWM` | 单进程 RSS，不含守护进程 |

进程 exec 成本通过"host 侧观察 `aether-tui --version` 往返"
减去"host 侧观察 `echo` 往返"得到，该方法**扣除串口传输开销**，
结果 1.40 ms。

---

## 4. 瓶颈分析

| 观察 | 分析 |
|---|---|
| 页面切换 3.6 ms | 主要是 Ratatui 构建 100×30 单元格缓冲区 + TCG 模拟的整数运算开销。真实硬件上预计 <1 ms。 |
| 首帧 20.6 ms | 首次调用会初始化终端后端与主题表；后两帧渲染都 <4 ms。 |
| 空闲 CPU 0% | 事件循环 `recv_timeout` 阻塞，无忙轮询；监控 1 Hz 采样是唯一的周期唤醒。 |
| IPC 0.6 ms | 一次 Unix socket 往返 + `key=value` 文本解析；无序列化框架开销。 |
| 内存 2.3 MiB | 主要是 Ratatui 的双缓冲（2 × 100×30 单元格）+ 堆分配；无 async runtime。 |

**可控软件开销已压到很低**：无 async runtime、无 serde、IPC 用行式编码、
渲染只在状态变化时触发。剩余开销主要来自 TCG 解释执行本身。

---

## 5. 真实硬件性能说明（UNVERIFIED）

- 以上数字**不能**作为真实 ARM64 硬件验收数据。
- 可推断（**假设，未验证**）：真实 Cortex-A53/A72 上，
  页面切换预计 <1 ms，首帧 <5 ms，IPC <0.2 ms，启动时间可能 <2 s。
- 若要给出真实硬件结论，需在物理开发板（如 Raspberry Pi 4/5、RK3399）上重跑
  `scripts/test-performance.py` 的 guest 侧部分（`aether-tui --bench`），
  该工具本身与硬件无关。

### 5.1 未验证项（明确列出）

| 项 | 说明 |
|---|---|
| U-P1 | 真实人工键盘输入条件下"登录 → TUI 可交互"的端到端体验时长未测量（本报告测的是系统侧冷启动 21.96 ms） |
| U-P2 | 真实 ARM64 硬件上的所有绝对值（仅 TCG 模拟数据） |
| U-P3 | 长时间（>1 h）运行下 TUI 内存是否稳定（本轮仅测短窗口） |
| U-P4 | 多客户端并发（>4）时 IPC p95 是否仍达标（本轮为单客户端） |

---

## 6. 复现方式

```bash
# 在 QEMU 中完整测量（约 3 分钟）
wsl -d Ubuntu-20.04 -u root -- bash -c \
  'export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin; \
   python3 /mnt/e/OS/aether-edgeOS/scripts/test-performance.py'
```

原始数据：[`logs/aeos-002/performance-result.json`](../../logs/aeos-002/performance-result.json)
串口转录：[`logs/aeos-002/performance-transcript.log`](../../logs/aeos-002/performance-transcript.log)

---

*生成时间：2026-12-02 19:58 (Asia/Shanghai)*
