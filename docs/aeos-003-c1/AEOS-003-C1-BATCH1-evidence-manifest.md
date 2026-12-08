# AEOS-003-C1-BATCH1 — 证据清单

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-BATCH1 |
| 证据采集日期 | **2026-12-03** |
| 执行引擎 | DeepSeek Harness |
| 证据根目录 | `E:\OS\aether-edgeOS\work\aeos-003-c1-batch1\` |
| 独立构建目录 | `/root/aeos-c1-verify/output`（WSL ext4） |

---

## 0. 工作区映射

| 用途 | Windows | WSL |
|---|---|---|
| 证据/产物/报告 | `E:\OS\aether-edgeOS\work\aeos-003-c1-batch1\` | `/mnt/e/.../work/aeos-003-c1-batch1` |
| **验证构建输出** | （不使用） | **`/root/aeos-c1-verify/output`（ext4）** |
| ROS 交叉编译工作区 | （不使用） | `/root/aeos-c0-batch1/`（延续 C0） |
| 报告 | `E:\OS\aether-edgeOS\docs\aeos-003-c1\` | — |
| **正式构建输出（未触碰）** | — | `/root/aeos-build/output` |

---

## 1. 权威来源（C1-1）

### 1.1 rosdistro 元数据

| 项 | 值 |
|---|---|
| 文件 | `lyrical/distribution.yaml` |
| **权威 URL** | `https://raw.githubusercontent.com/ros/rosdistro/master/lyrical/distribution.yaml` → **http=000（不可达）** |
| **实际获取 URL** | `https://api.github.com/repos/ros/rosdistro/contents/lyrical/distribution.yaml?ref=master`（`Accept: application/vnd.github.raw`） |
| HTTP 状态 | **200** |
| 大小 | **354,798 bytes** |
| **SHA256** | `5ee9cc830017661ae1765b9d8a3c5923d540eb34b44b1346df5f8308bfbcb17a` |
| 格式校验 | `type: distribution`、`version: 2`、`repositories: 757` |
| 本地副本 | `evidence/lyrical-distribution.yaml` |

### 1.2 release_platforms（FACT）

```yaml
debian: [trixie]
fedora: ['43']
rhel: ['10']
ubuntu: [resolute]
```

---

## 2. 版本锁定证据（C1-1）

| 文件 | 内容 |
|---|---|
| `evidence/c1-1-commit-lock.json` | **33 包固定 SHA（结构化）** |
| `evidence/c1-1-commit-lock.txt` | 锁定过程终端输出 |
| `evidence/rosdistro-extract.txt` | rosdistro 解析结果 |
| `evidence/rosdistro-targets.json` | 目标包结构化数据 |

### 2.1 关键锁定结果（摘录）

| 包 | 分支 | Release | 固定 Commit SHA |
|---|---|---|---|
| **fastdds** | `3.6.x` | 3.6.3-1 | `5fffb06c38252082b6ea49cdee7be64842850c7b` |
| **fastcdr** | `2.3.x` | 2.3.8-1 | `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301` |
| **cyclonedds** | `releases/11.0.x` | 11.0.1-4 | `c6fbafb7d45fb3c32f65b8f1f858df1c980dfaaf` |
| **rmw_fastrtps** | `lyrical` | 9.4.11-1 | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` |
| **rmw_cyclonedds** | `lyrical` | 4.1.6-1 | `2a685a086d08659a2c7603b6d41afcf9df648dc6` |
| **ament_cmake_ros** | `lyrical` | 0.15.8-1 | `c8fac25b5d47888f21aa3ea6f81367862756c942` |

**完整 33 项见 `c1-1-commit-lock.json`。**

### 2.2 分支真实性验证方式

| 方法 | 说明 | 结果 |
|---|---|---|
| GitHub Git-ref API | `/repos/{slug}/git/ref/heads/{branch}` | 30/33 成功（后遇限流） |
| **`git ls-remote --heads`** | 不受 API 限流 | 3/33 补全 + 抽样复核 |
| **交叉验证** | 两者结果比对 | ✅ **完全一致** |

---

## 3. 配置修改证据（C1-2）

| 文件 | 内容 |
|---|---|
| `evidence/C1-2-pre-change-check.txt` | 修改前完整只读检查 |
| `evidence/defconfig-backup/aether_edgeos_qemu_aarch64_virt_defconfig.20261202T155745Z.bak` | **原始 defconfig（0444 只读）** |
| `evidence/C1-2-defconfig-backup-record.txt` | 备份记录 |
| `evidence/C1-2-defconfig-diff.txt` | **差异证明（仅 1 行 BR2_ 变更）** |

### 3.1 配置差异摘要

```
原始 SHA256 : c4af797035e84403856cf4da36e0cb39f503f4d50d2f7c7e1cf35062cb2b4659
新   SHA256 : b7c936c8aebb97af0dc3f5d4dfe6cc9e4b94cee98ab7e6d4619d5bf928fcda95
删除的 BR2_ 行 : 无
新增的 BR2_ 行 : BR2_PACKAGE_LIBYAML=y   （仅 1 行）
```

---

## 4. 构建验证证据（C1-2）

| 文件 | 内容 |
|---|---|
| `evidence/C1-2-verification-build-full.log` | **完整 Buildroot 构建日志（已脱敏）** |
| `evidence/C1-2-libyaml-verification.txt` | libyaml 完整验证输出 |
| `evidence/C1-2-rcl-yaml-param-parser.log` | `rcl_yaml_param_parser` 验证 |
| `evidence/C1-2-rcl-chain-build.log` | 依赖链构建日志 |
| `evidence/C1-2-libyaml-vendor-build.log` | `libyaml_vendor` 构建 |
| `evidence/C1-2-rcl-build.log` | `rcl` 尝试（记录新阻塞） |
| `evidence/C1-2-final-state.txt` | 最终状态汇总 |
| `evidence/C1-BASELINE-VERIFICATION.txt` | **基线未变更证明** |
| `evidence/BASELINE-PRE-SNAPSHOT.sha256` | **执行前 112 项快照** |

### 4.1 构建参数（FACT）

| 项 | 值 |
|---|---|
| Buildroot | `linux/buildroot`（2026.02.3） |
| BR2_EXTERNAL | `external/` |
| **输出目录** | `/root/aeos-c1-verify/output`（独立） |
| 下载缓存 | `/root/aeos-build/buildroot/dl`（只读复用） |
| 并行度 | `-j20` |
| 环境 | `FORCE_UNSAFE_CONFIGURE=1` |
| **最终结果** | **`BUILD_RC=0`** |

---

## 5. 产物清单（AArch64，均经 `readelf` 验证）

根目录：`work/aeos-003-c1-batch1/artifacts/`（16 文件，1.1 MB）

### 5.1 libyaml（本批次新增，Buildroot 编译）

| 文件 | 架构 | 大小 |
|---|---|---|
| `libyaml/libyaml-0.so.2.0.9` | **AArch64** | — |
| `libyaml/libyaml-0.so.2` | **AArch64** | 符号链接 |
| `libyaml/libyaml.so` | **AArch64** | 116,448 B |
| `libyaml/yaml.h` | 头文件 | 54,439 B |
| `libyaml/pkgconfig/yaml-0.1.pc` | pkg-config | 207 B |

### 5.2 ROS 交叉编译库（9 个 AArch64）

| 库 | 架构 | 来源 |
|---|---|---|
| **`librcl_yaml_param_parser.so`** | **AArch64** | **C1 新增** |
| `librcl_logging_interface.so` | AArch64 | C0 |
| `librcpputils.so` | AArch64 | C0 |
| `librcutils.so` | AArch64 | C0 |
| `librmw.so` | AArch64 | C0 |
| `librosidl_buffer.so` | AArch64 | C0 |
| `librosidl_dynamic_typesupport.so` | AArch64 | C0 |
| `librosidl_runtime_c.so` | AArch64 | C0 |
| **`libyaml-0.so.2.0.9`** | **AArch64** | **C1 新增（Buildroot）** |

### 5.3 验证镜像（独立，非正式镜像）

| 文件 | 内容 |
|---|---|
| `artifacts/verification-images/VERIFICATION-SHA256SUMS.txt` | 验证镜像校验和 |
| `artifacts/verification-images/AETHER-ARTIFACTS.txt` | 验证镜像清单 |

| 镜像 | SHA256 |
|---|---|
| 验证 `Image` | `9f6262034177d0359e5d631f2e02bfadcc2601088ef9c125c000582b29aeea76` |
| 验证 `rootfs.ext2` | `6fde63ab2c11eb36af32904f1e6b320507c931ef5fef44f26c2939ed9076188b` |

> 验证镜像位于 `/root/aeos-c1-verify/output/images/`，**未覆盖**正式镜像。

---

## 6. 凭据安全事件证据

| 文件 | 内容 |
|---|---|
| `evidence/CREDENTIAL-LEAK-INCIDENT.txt` | **事故完整记录**（含根因、位置、处置、验证） |

**要点**：
- 位置：`C1-2-verification-build-full.log` 第 87079 行，**1 处**
- 根因：本次验证构建直接调用 `make`，**AEOS-002 的 `aeos_redact_stream` 未生效**
- 处置：字面替换脱敏 + `shred -u` 删除备份 + 全项目扫描
- 验证：日志与全项目（除 `.credentials/`）**均无残留**
- **未轮换口令**（待用户决定）

---

## 7. 基线保护证明

| 类别 | 结果 |
|---|---|
| `output/images/Image` | **UNCHANGED** `dcd83be08dc5b3760e50a31ac91c06b3126892d7783327ae1fe97b6ba7c7c83d` |
| `output/images/rootfs.ext2` | **UNCHANGED** `90feb9adb6f766a112b031c5476873bd5378a372c496962d9e4beca59a5ce2a7` |
| `sha256sum -c SHA256SUMS` | **Image: OK / rootfs.ext2: OK** |
| defconfig | 仅 1 行授权变更 |
| linux.config / busybox.config / post-build.sh / post-image.sh | **UNCHANGED** |
| `external/package/` | **UNCHANGED**（2 文件） |
| Rust workspace | **UNCHANGED**（31 文件） |
| AEOS-001 备份 | **UNCHANGED**（24 文件） |
| AEOS-002 / 003-AB / 003-C0 报告 | **UNCHANGED**（8 / 10 / 8 文件） |
| Git | 无 `.git`，**无写操作** |

**详细比对见 `evidence/C1-BASELINE-VERIFICATION.txt`。**

---

## 8. 复现命令

```bash
# 1) 权威元数据
curl -sS -H "Accept: application/vnd.github.raw" \
  "https://api.github.com/repos/ros/rosdistro/contents/lyrical/distribution.yaml?ref=master" \
  | sha256sum
# 期望: 5ee9cc830017661ae1765b9d8a3c5923d540eb34b44b1346df5f8308bfbcb17a

# 2) 验证 libyaml 在镜像中且为 AArch64
R=/root/aeos-c1-verify/output/host/bin/aarch64-buildroot-linux-gnu-readelf
$R -h /root/aeos-c1-verify/output/target/usr/lib/libyaml-0.so.2.0.9 | grep Machine
# 期望: Machine: AArch64

# 3) 验证 rcl_yaml_param_parser 链接了 libyaml
$R -d /root/aeos-c0-batch1/rcl_ws/install/lib/librcl_yaml_param_parser.so | grep yaml
# 期望: Shared library: [libyaml-0.so.2]

# 4) 验证正式镜像未变
sha256sum /mnt/e/OS/aether-edgeOS/output/images/Image /mnt/e/OS/aether-edgeOS/output/images/rootfs.ext2
```

---

## 9. 未能获取的证据（明确说明）

| # | 缺失项 | 原因 | 影响 |
|---|---|---|---|
| M1 | Cyclone DDS 许可证源码确认 | `git clone` 遇 GnuTLS 网络故障 | SPDX 仍为 `NOASSERTION`；**阻塞法律放行** |
| M2 | `rcl` / `rclcpp` 的 AArch64 产物 | 消息生成闭包未构建 | 属 **C2** 范围 |
| M3 | 任何 DDS 构建产物 | 任务书 §0 未授权 | **未构建** |
| M4 | QEMU 运行验证 | 本批次未要求 | 产物**未经运行验证** |
| M5 | Fast DDS / Cyclone DDS 性能 | 未构建 | 全部 TO_VERIFY |

---

## 10. 本轮文件变更清单

### 新增（白名单内）

| 路径 | 内容 |
|---|---|
| `E:\OS\aether-edgeOS\work\aeos-003-c1-batch1\` | 工作区（证据 + 产物） |
| `E:\OS\aether-edgeOS\docs\aeos-003-c1\` | **6 份报告** |

### 修改（**唯一授权项**）

| 文件 | 变更 |
|---|---|
| `external/configs/aether_edgeos_qemu_aarch64_virt_defconfig` | **+1 行 `BR2_PACKAGE_LIBYAML=y`**（含 6 行注释） |

### 未修改（已用 SHA256 证明）

见 §7。

---

## 11. 隔离性证明

| 证明项 | 结果 |
|---|---|
| 验证构建输出与正式输出分离 | ✅ `/root/aeos-c1-verify/output` vs `/root/aeos-build/output` |
| 构建在 ext4 而非 9p | ✅ |
| 未覆盖正式镜像 | ✅ 正式镜像 SHA256 未变 |
| 未全局安装软件 | ✅ 仅复用 C0 的 venv |
| 未修改系统 Python | ✅ 仍为 3.8.10 |
| 未修改 Windows 配置 | ✅ |
| 未执行 Git 写操作 | ✅ 无 `.git` |
| defconfig 备份只读 | ✅ 0444 |

---

*证据清单结束。所有 FACT 均可通过 §8 命令复现。*
