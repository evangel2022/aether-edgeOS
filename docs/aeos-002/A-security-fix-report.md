# AEOS-002-A 安全修复报告（Secure Foundation）

| 项目 | 值 |
|---|---|
| 阶段 | AEOS-002-A |
| 状态 | ✅ **PASS** |
| 安全验收 | 6/6 PASS |
| 回归验收 | AEOS-001 六项 6/6 PASS |
| 验证环境 | QEMU 4.2.1 / virt / Cortex-A53 / **TCG 软件模拟** / 2 vCPU / 512 MB |
| 虚拟机结果性质 | **仅为 QEMU TCG 模拟结果，非真实 ARM64 硬件验收** |

---

## 1. 根因分析（FACT）

AEOS-001 遗留的 "BusyBox login 拒绝口令，但 su 成功" 实际由**两个独立缺陷叠加**造成。

### 缺陷 1：`/etc/securetty` 缺失 —— 导致 login 在校验口令之前就直接失败

BusyBox `login` 源码（`loginutils/login.c`）：

```c
if (pw->pw_uid == 0 && !is_tty_secure(short_tty))
    goto auth_failed;
```

`libbb/securetty.c` 中 `is_tty_secure()` 的行为：**文件不存在时视为空列表**。
镜像中**没有** `/etc/securetty`，因此 root（uid==0）在 `ttyAMA0` 上永远被判为
"非安全 tty"，在**读取/比较口令之前**就 `goto auth_failed`。

**证据：**
- 镜像内确认：`/etc/securetty` 不存在。
- Guest 内用同一 salt 计算 `cryptpw -m sha256`，结果与 `/etc/shadow` 中的 hash
  **逐字节相同**（59 字符）。
- Guest 内 `su` 用同一口令**成功**（`SU_OK`）——证明 crypt 与 shadow 均正常。
- 补上 `/etc/securetty`（仅含 `ttyAMA0`）后，login 立即成功。

### 缺陷 2：串口输入时序丢字符（次要，影响自动化测试）

`getty` 将控制权交给 `login` 后，`login` 才把 tty 切换为口令模式。
在 `Password:` 提示出现前灌入的字符会被 line discipline 丢弃。
AEOS-001 的自动化脚本一次性写入整串口令，导致 `login` 只读到最后一个字符：

```
Password: w
Login incorrect
```

这**不是**安全缺陷，而是测试驱动缺陷。修复方式是测试等待 `Password:` 提示后再逐字输入。

### 与 AEOS-001 报告的关系（更正）

AEOS-001 报告中曾推断 "BusyBox login 在此 glibc/kernel 组合下不接受 SHA-256 hash"。
**该推断不正确，本报告予以更正**。真实原因是上述 securetty 缺失 + 输入时序。
AEOS-001 因此采取的 `getty -n -l /bin/sh`（免登录 root shell）**本身就是本阶段要修复的安全缺陷**，
且它掩盖了真实的根因。

---

## 2. 修复内容

| # | 修复项 | 变更 |
|---|---|---|
| 1 | **移除免登录 root shell** | `post-build.sh` 删除 `getty -n -l /bin/sh`，恢复标准 `getty -L ttyAMA0 115200 vt100` |
| 2 | **恢复认证登录** | 新增 `/etc/securetty`（仅 `ttyAMA0`），使 root 可在串口登录，且**不能**在其他 tty 登录 |
| 3 | **root 口令** | 移除 AEOS-001 的空口令；改为构建期从 `AEOS_ROOT_PASSWORD` 注入，镜像内仅存 SHA-256 crypt hash（`$5$`） |
| 4 | **明文口令不入库** | 口令随机生成，存于 `.credentials/root-password.txt`（mode 0600），**不写入镜像、日志、文档**；`.config` 在同步时被脱敏 |
| 5 | **关闭 telnetd** | BusyBox `CONFIG_TELNETD=n`（不编译服务端）+ 删除 `/etc/init.d/S50telnet`；post-build 若仍发现 telnetd 启动脚本则**使构建失败** |
| 6 | **关闭其他远程服务** | `CONFIG_FTPD=n` / `TFTPD=n` / `INETD=n` / `TELNET=n`；post-build 移除 ftpd/tftpd/rshd/rexecd/rlogind/inetd 初始化脚本 |
| 7 | **SSH** | 镜像**未安装** dropbear/openssh。按任务书「若未完成安全验证则保持关闭」，本阶段保持未启用 |
| 8 | **文件权限** | `/etc/shadow`、`/etc/gshadow` 置为 `0600 root:root`；`/root` 目录 `0700` |
| 9 | **shadow 组** | 补充 `shadow:x:42:` 组与 `/etc/gshadow` 条目（工具链编辑 shadow 需要） |
| 10 | **构建期安全断言** | post-build 检测 root hash 为空/锁定（`!`、`*`、空）时**构建失败**，杜绝发布无口令镜像 |

### 2.1 防御纵深

telnetd 被三层拦截：

1. **编译期**：`CONFIG_TELNETD=n`，二进制里不存在该 applet。
2. **打包期**：post-build 删除 `busybox.mk` 无条件安装的 `/etc/init.d/S50telnet`。
3. **校验期**：post-build 末尾若仍发现 `*telnet*` 初始化脚本则 `exit 1` 使构建失败。

---

## 3. 安全验收结果（FACT）

测试脚本：`scripts/test-security.py`，在 QEMU/TCG 中经串口真实驱动。

| 检查 | 结果 | 证据 |
|---|---|---|
| S1 未认证访问不能获得 shell | **PASS** | 在 login 提示处输入内容后回到登录提示，未进入 shell |
| S2 合法认证成功 | **PASS** | 正确口令后获得 `#` root shell |
| S3 错误凭据被拒绝 | **PASS** | 错误口令 → `Login incorrect`，无 shell |
| S4 telnetd 未运行、23 端口未监听 | **PASS** | 无 telnetd 进程；`/proc/net/tcp` 无 `:0017` 监听 |
| S5 认证后为 uid 0 | **PASS** | `id -u` = 0，`uid=0(root)` |
| S6 文件系统中无明文凭据 | **PASS** | `grep -rqF` 在 `/etc /bin /sbin /usr` 未找到口令副本 |

结果文件：[`logs/aeos-002/security-result.json`](../logs/aeos-002/security-result.json)

```
S1 未认证无 shell              PASS
S2 合法认证成功                PASS
S3 错误凭据拒绝                PASS
S4 telnetd 关闭                PASS
S5 认证会话 uid=0              PASS
S6 镜像无明文凭据              PASS
------------------------------
OVERALL: PASS (6/6)
```

## 4. 回归验收结果（FACT）

AEOS-001 六项基础测试在 AEOS-002 镜像上全部通过（需先认证）：

| # | 检查 | 结果 |
|---|---|---|
| 1 | 启动 / OS 身份 | PASS (`PRETTY_NAME="Aether-EdgeOS AEOS-002"`) |
| 2 | AArch64 架构识别 | PASS (`uname_m=aarch64`) |
| 3 | Shell 功能 | PASS (`arith_test=42`) |
| 4 | VirtIO 网络 / DHCP / 连通性 | PASS (`virtio_net`, ping 网关通) |
| 5 | 虚拟磁盘读写 | PASS (`AEOS-DISK-TEST-OK`) |
| 6 | 重启 | PASS (`reboot_test_done`) |

结果文件：[`logs/aeos-002/regression-result.json`](../logs/aeos-002/regression-result.json)

---

## 5. 凭据处理说明

- 口令在首次构建时由 `/dev/urandom` 生成（24 字符，大小写+数字）。
- 存放位置：`.credentials/root-password.txt`，权限 `0600`，**不属于交付文档**。
- 镜像内仅有 `$5$` SHA-256 crypt hash。
- 构建日志只记录「hash present (…redacted)」，不打印任何口令片段。
- 同步脚本 `sync-artifacts.sh` 将 `output/.config` 中的口令**脱敏**后再写入项目目录。
- 测试脚本仅以变量形式使用口令，结果 JSON / transcript 中的口令被替换为 `<redacted-password>`。

> 若需轮换口令：`scripts/root-credential.sh --regenerate` 后重新构建。

---

## 6. 停机条件核查

任务书规定的停机条件在 A 阶段**均未触发**：

| 停机条件 | 状态 |
|---|---|
| 需要修改保护范围以外的文件 | 未触发 |
| 需要修改 Windows 系统配置 | 未触发 |
| 需要启用未授权虚拟化功能 | 未触发（始终 TCG） |
| **认证安全问题无法解决** | **未触发**（已解决） |
| 需要安装未授权系统级依赖 | 未触发（rustup 已经用户授权） |
| 既有项目文件被意外覆盖/损坏 | 未触发（AEOS-001 已完整备份于 `backup/aeos-001-baseline/`） |
| 发现严重数据损坏或系统安全问题 | 未触发 |

**结论：可继续进入 AEOS-002-B。**

---

## 7. 备注（UNVERIFIED）

1. **U1**：真实 ARM64 硬件上的串口输入时序是否同样敏感 —— 未验证（TCG 与真实 UART
   FIFO 时序不同）。
2. **U2**：`/etc/securetty` 只允许 `ttyAMA0`，若后续引入虚拟终端（tty1..）
   或 SSH，需要按需追加并重新验证 —— 当前未启用。
3. **U3**：任务书要求「检查 PAM（如存在）」—— 本镜像**未启用 PAM**
   （BusyBox 使用内置 `check_password` + `USE_BB_SHADOW`），已在源码层面确认。
