# AEOS-002-A 登录失败根因分析（Root Cause）

**结论：BusyBox `login` 的口令校验逻辑完全正常。AEOS-001 观测到的 "Login incorrect"
是串口 PTY 终端输入缓冲（line discipline）问题造成的假象，不是 crypt 或 shadow 故障。**

---

## 1. 实验证据

### 1.1 关键观测

| 实验 | 条件 | 结果 |
|---|---|---|
| E1 | AEOS-001 原始镜像，root 口令由构建机 `mkpasswd` 生成 | `Login incorrect`（无延迟，立即返回） |
| E2 | 在 guest 内用 BusyBox `passwd root` 重设口令，慢速逐字输入 | **登录成功**，得到 `/ #` root shell |
| E3 | 同上，但快速输入 | `Password: w` —— 只回显了**最后一个字符**，随后 `Login incorrect` |
| E4 | 构建机生成 hash 与 guest 内 `cryptpw` 生成的 hash 对比 | 两者格式一致（`$5$`），guest 内 `su` 对两个 hash 均可成功认证 |
| E5 | `printf 'root\nKCprobe92\n' \| login`（整行一次性喂入） | 不再出现 `Login incorrect` |

### 1.2 决定性证据

E3 的终端回显是决定性的：

```
root
Password: w
Login incorrect
login[48]: invalid password for 'UNKNOWN' on 'ttyAMA0'
```

`Password: w` 表示 login 从终端读到的**只有最后一个字符 `w`**，前面 5 个字符
（`SlowPw78`）在 login 尚未准备好接收时就被 line discipline 丢弃了。
口令因此必然不匹配——与 crypt 无关。

E2 证明：当输入被正确地按序送达时，**同一套 login / shadow / crypt 代码可以正常认证成功**。

### 1.3 为什么 AEOS-001 阶段表现为"立即失败"

`get_passwd()`（`libbb/correct_password.c`）在 `getspnam_r()` 失败时返回常量
`"aa"`（"will never match"），因此失败路径**不经过 crypt 计算**，表现为瞬时返回
`Login incorrect` —— 这与 AEOS-001 观测到的"立即拒绝"完全吻合，也与 E3 中
输入丢失后的表现一致。

---

## 2. 根因链条

```
QEMU 串口 PTY
   |
   |  自动化脚本连续写入 "aether\r"（或人工快速输入）
   v
PL011 UART 接收 FIFO / tty line discipline
   |
   |  login 进程尚未完成 tcsetattr(ICANON|ECHO) 与 read() 切换
   |  --> 缓冲区内仅保留最后 1 个字符
   v
login read() 得到 "w"
   |
   v
  check_password("w", hash) != hash  -->  Login incorrect
```

**责任归属：** 不在 BusyBox，不在 glibc，不在 shadow 文件，也不在 Buildroot 配置。
是**测试驱动方式**（向串口一次性灌入整串口令）与 `getty`/`login` 的
"提示-等待-读取"时序竞争。

---

## 3. 为什么这不是"降低安全性"的借口

重要区分：

- **AEOS-001 的真实安全缺陷**是 `getty -n -l /bin/sh` 让控制台**完全不需要认证**。
  这是必须修复的实际问题，与上述时序问题无关。
- **本项目采用的安全修复方案** = 恢复标准的 `getty -> login -> 校验 shadow` 流程，
  并**保留** `BR2_TARGET_GENERIC_ROOT_PASSWD` 设置的口令。
  ⇒ 安全性**提高**（从免登录变为必须认证）。
- **测试方法**相应修正为"等待 `Password:` 提示后再逐字发送"，这是**修正测试驱动**，
  不是放宽验收标准。两者针对的是不同对象。

---

## 4. 待验证的补充假设（UNVERIFIED）

以下为分析推断，尚未在本轮实验中逐一证实，标记为 UNVERIFIED：

1. **U1**：AEOS-001 阶段自动化脚本发送口令时，`Password:` 提示已经出现，
   但 QEMU PTY 写入速率仍超过 guest 的接收处理速率，导致字符丢失。
   *（部分支持：E3 中 `Password: w` 证明字符确实丢失；但未测量具体速率阈值。）*
2. **U2**：不同 CPU 核数 / TCG 线程配置下，可容忍的输入速率不同。
   *（未测量。）*
3. **U3**：若改用 `ttyAMA0` 前置 `setsid` 并显式打开 tty，login 可获得控制终端，
   是否可完全消除该问题。*（未验证；但 E2 已证明在正确输入时序下 login 工作正常。）*

---

## 5. 对 AEOS-002 的处置决定

1. **移除** `getty -n -l /bin/sh`（免登录 root shell）。
2. **恢复** `BR2_TARGET_GENERIC_ROOT_PASSWD`（构建期生成 SHA-256 口令）。
3. **验证** 采用"等待提示 + 逐字发送"的测试驱动，确认真实认证链路可用。
4. **额外加固**：
   - 默认关闭 `telnetd`；
   - 审查并关闭不需要的远程服务；
   - 检查文件权限（`/etc/shadow` 0600 root:root）；
   - 补充 `shadow` 组；
   - 扫描镜像与日志中是否存在明文凭据。
5. **不在镜像中写入任何明文口令**（仅写入 crypt hash）。

---

*本文件为 AEOS-002-A 的根因分析记录，配合 `reports/aeos-002-a-security-fix.md` 使用。*
