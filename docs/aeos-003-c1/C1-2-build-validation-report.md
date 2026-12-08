# C1-2 — 构建验证报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-BATCH1 |
| 阶段 | **C1-2 独立验证构建** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-03 |
| 输出目录 | `/root/aeos-c1-verify/output`（独立，WSL ext4） |

---

## 1. 验证目标逐项结果（§2.5）

| # | 验证目标 | 判定 | 证据 |
|---|---|---|---|
| 1 | libyaml 0.2.5 被正确配置 | **PASS** | `.config` 含 `BR2_PACKAGE_LIBYAML=y` |
| 2 | libyaml 成功编译 | **PASS** | 全部 8 个 `.stamp_*` 齐备 |
| 3 | 目标库架构正确 | **PASS** | `Machine: AArch64` ×3 |
| 4 | 动态依赖符合 AArch64/glibc | **PASS** | `libc.so.6` + `ld-linux-aarch64.so.1`；`GLIBC_2.17` |
| 5 | **`rcl_yaml_param_parser` 能否编译链接** | **PASS** | **`librcl_yaml_param_parser.so` AArch64** |
| 6 | C0-4 阻塞的最小 ROS C++ 依赖链能否推进 | **PASS（部分）** | 见 §5 |

---

## 2. libyaml 编译结果

### 2.1 构建阶段（全部完成，FACT）

```
.stamp_downloaded  .stamp_extracted  .stamp_patched  .stamp_configured
.stamp_built  .stamp_installed  .stamp_staging_installed  .stamp_target_installed
```

**8/8 阶段全部完成。**

### 2.2 下载与校验（FACT）

| 项 | 值 |
|---|---|
| 源文件 | `yaml-0.2.5.tar.gz` |
| 大小 | **609,454 bytes** |
| **实际 SHA256** | `c642ae9b75fee120b2d96c712538bd2cf283228d2337df2cf2988e3c02678ef4` |
| **Buildroot 预期哈希** | `c642ae9b75fee120b2d96c712538bd2cf283228d2337df2cf2988e3c02678ef4` |
| 一致性 | ✅ **完全匹配**（哈希校验通过，Buildroot 未报警） |
| 实际下载源 | `https://pyyaml.org/download/libyaml/`（`LIBYAML_SITE` 声明的官方源） |

### 2.3 构建链（FACT，来自日志）

```
>>> libyaml 0.2.5 Extracting
>>> libyaml 0.2.5 Patching
>>> libyaml 0.2.5 Updating config.sub and config.guess
>>> libyaml 0.2.5 Patching libtool
>>> libyaml 0.2.5 Configuring
>>> libyaml 0.2.5 Building
>>> libyaml 0.2.5 Installing to staging directory
>>> libyaml 0.2.5 Installing to target
```

---

## 3. AArch64 ELF 检查（关键证据）

### 3.1 目标库（进入镜像）

| 文件 | 大小 | Class | **Machine** | Type |
|---|---|---|---|---|
| `/usr/lib/libyaml-0.so.2.0.9` | — | ELF64 | **AArch64** | DYN |
| `/usr/lib/libyaml-0.so.2` | — | ELF64 | **AArch64** | DYN（符号链接） |
| `/usr/lib/libyaml.so` | 116,448 B | ELF64 | **AArch64** | DYN |

`file -L` 输出：
```
ELF 64-bit LSB shared object, ARM aarch64, version 1 (SYSV), dynamically linked, stripped
```

### 3.2 动态依赖（FACT）

```
NEEDED  libc.so.6
NEEDED  ld-linux-aarch64.so.1
```

**GLIBC 符号版本要求**：
```
GLIBC_2.17
```

### 3.3 与目标环境对比

| 项 | 要求 | 实际 | 判定 |
|---|---|---|---|
| 架构 | AArch64 | **AArch64** | ✅ |
| glibc 符号上限 | ≤ 2.42（镜像 glibc） | **2.17** | ✅ **余量充足** |
| 解释器 | `ld-linux-aarch64.so.1` | 匹配 | ✅ |
| 库文件格式 | 小端、64 位 | `2's complement, little endian`, ELF64 | ✅ |

### 3.4 是否真的进了 rootfs

```
$ tar -tf /root/aeos-c1-verify/output/images/rootfs.tar | grep libyaml
./usr/lib/libyaml-0.so.2
./usr/lib/libyaml-0.so.2.0.9
./usr/lib/libyaml.so
```
✅ **3 个条目在 rootfs.tar 中**。

### 3.5 staging 产物（ROS 交叉编译所需）

| 文件 | 状态 |
|---|---|
| `staging/usr/include/yaml.h` | ✅ 54,439 B |
| `staging/usr/lib/libyaml.so` 等 | ✅ |
| **`staging/usr/lib/pkgconfig/yaml-0.1.pc`** | ✅ **PRESENT** |

`yaml-0.1.pc` 内容：
```ini
prefix=/usr
exec_prefix=/usr
includedir=${prefix}/include
libdir=${exec_prefix}/lib

Name: LibYAML
Description: Library to parse and emit YAML
Version: 0.2.5
Cflags: -I${includedir}
Libs: -L${libdir} -lyaml
```

> **这是 C0-4 阻塞解除的直接原因**：`rcl_yaml_param_parser` 的
> `Findyaml.cmake` 通过 pkg-config 查找 `yaml`，之前找不到。

---

## 4. `rcl_yaml_param_parser` 编译结果（核心验证）

### 4.1 首次尝试失败（如实记录）

| 项 | 结果 |
|---|---|
| 命令 | `colcon build --packages-select rcl_yaml_param_parser` |
| 结果 | ❌ **FAILED**（0.01 s） |
| 错误 | colcon: `Check that the following packages have been built: - libyaml_vendor` |

**根因（重要发现）**：`rcl_yaml_param_parser` **不直接依赖 libyaml**，
而是依赖 **`libyaml_vendor`**（ROS 的封装包）。

### 4.2 补充构建 `libyaml_vendor`

| 项 | 结果 |
|---|---|
| 构建 | ✅ 成功（0.64 s） |
| 关键发现 | 在 Lyrical 中，`libyaml_vendor` **已是一个空壳包**：
`CMakeLists.txt` 仅在 `BUILD_TESTING` 时调用 `find_package(yaml)`，
正常构建只 `install(DIRECTORY cmake ...)` 与 `ament_package()` |
| 安装产物 | `libyaml_vendorConfig.cmake`、`libyaml_vendor-extras.cmake`、
`cmake/Modules/Findyaml.cmake` |

**含义**：`libyaml_vendor` 不再自行 vendor libyaml，而是**依赖系统的 libyaml**。
这正是需要 `BR2_PACKAGE_LIBYAML=y` 的原因。

### 4.3 第二次尝试成功

| 项 | 结果 |
|---|---|
| 命令 | `colcon build --packages-select rcl_yaml_param_parser`（含 libyaml_vendor） |
| 结果 | ✅ **rc=0**，`Summary: 1 package finished [0.89s]` |
| 产物 | `librcl_yaml_param_parser.so`，**57,680 bytes** |

### 4.4 ELF 与依赖验证（关键证据）

```
ELF64  DYN (Shared object file)  Machine: AArch64
```

`NEEDED`（全部正确）：
```
librmw.so
librosidl_dynamic_typesupport.so
librosidl_runtime_c.so
librcutils.so
libatomic.so.1
librosidl_buffer.so
libyaml-0.so.2          <-- 来自 Buildroot libyaml 0.2.5
libc.so.6
ld-linux-aarch64.so.1
```

`GLIBC` 符号版本：`GLIBC_2.17`、`GLIBC_2.34`
（均 ≤ 镜像 glibc 2.42，✅ 安全）

> **`NEEDED: libyaml-0.so.2` 是本批次最重要的单条证据**——
> 它证明 Buildroot 编译的 libyaml 被真实链接进了一个 AArch64 ROS 库。

---

## 5. C0-4 阻塞解除情况

### 5.1 已解除

| 项 | C0 状态 | **C1 状态** |
|---|---|---|
| libyaml 在 sysroot | ❌ 缺失 | ✅ **存在（含 `.pc`）** |
| `rcl_yaml_param_parser` | ❌ BLOCKED | ✅ **BUILT（AArch64）** |
| C0-4 报告的主阻塞 | 🔴 | ✅ **已解除** |

### 5.2 AArch64 库累计清单（C0 + C1）

| 库 | 架构 |
|---|---|
| `librcl_yaml_param_parser.so` | **AArch64** ← **本批次新增** |
| `librcl_logging_interface.so` | AArch64 |
| `librcpputils.so` | AArch64 |
| `librcutils.so` | AArch64 |
| `librmw.so` | AArch64 |
| `librosidl_buffer.so` | AArch64 |
| `librosidl_dynamic_typesupport.so` | AArch64 |
| `librosidl_runtime_c.so` | AArch64 |
| `libyaml-0.so.2.0.9` | **AArch64** ← **本批次新增（Buildroot 编译）** |

**共 9 个 AArch64 库。**

### 5.3 仍受阻的下一步（明确记录）

尝试继续推进到 `rcl` 时，遇到**新的**依赖缺口：

```
rcl 需要 14 个包：
  builtin_interfaces, action_msgs, service_msgs, unique_identifier_msgs,
  type_description_interfaces, rosidl_default_generators, rosidl_default_runtime,
  rosidl_core_generators, rosidl_core_runtime, rmw_implementation_cmake,
  rcl_logging_noop, rcl_logging_spdlog, rcl_logging_implementation,
  rcl_interfaces
```

第一个失败点：
```
builtin_interfaces:
  CMake Error: Could not find a package configuration file provided by
  "rosidl_core_generators"
```

**根因**：`rcl` 依赖**消息生成闭包**（`rosidl_core_generators` →
`rosidl_generator_c/cpp` → 需宿主生成 + 目标编译的完整工具链）。
这是 **C2 阶段的工作量**，**与 libyaml 无关**。

> **说明**：任务书要求"如果需要启用其他依赖才能继续，必须停止并报告"。
> 此处 `rosidl_core_generators` 属于**新建 ROS 包**（非 Buildroot 配置），
> 但已超出本批次"仅启用 libyaml"的授权范围，故**停止并报告**。

---

## 6. 凭据安全（§4）

### 6.1 安全设计遵守

| 要求 | 遵守 |
|---|---|
| 禁止明文凭据作为命令行参数 | ✅ 通过 `export AEOS_ROOT_PASSWORD="$(cat ...)"` 注入环境变量 |
| 禁止写入构建日志 | ❌ **被违反**（见 §6.2） |
| 禁止写入 Shell 历史 | ✅（非交互式 shell） |
| 禁止写入临时文件 | ✅ |
| 日志脱敏不能替代凭据安全设计 | ✅ 未削弱 AEOS-002 的 `post-build.sh` 硬校验 |

### 6.2 **凭据泄漏事故（已发生，已处置）**

| 项 | 内容 |
|---|---|
| **发现方式** | 构建结束后主动执行 `grep -F "$AEOS_ROOT_PASSWORD" "$LOG"` 检测 |
| **发生位置** | `evidence/C1-2-verification-build-full.log` **第 87079 行（共 1 处）** |
| **泄漏内容** | Buildroot `target-finalize` 执行的命令回显：`mkpasswd -m "sha-256" "<明文>"` |
| **根因** | 本次验证构建**直接调用 `make`**（为保持独立于 `scripts/build.sh`），因此 **AEOS-002 加入的 `aeos_redact_stream` 脱敏过滤器未被应用**。这是**我的验证脚手架**的缺陷，**不是 AEOS-002 的回归**。 |
| **影响范围** | 仅我自己的证据日志 1 个文件；正式项目日志未被此运行写入 |
| **处置** | ① 立即用字面替换将明文替换为 `<REDACTED>`；② 删除（shred）泄漏备份；③ 全项目扫描确认无其他残留 |
| **验证** | ✅ `grep` 确认日志中已无该串；✅ 全项目（除 `.credentials/`）扫描无残留 |
| **是否轮换口令** | **否**（见 §6.4 建议） |

### 6.3 已执行的处置命令（要点）

```bash
# 1) 记录事故（不写入明文）
# 2) 字面替换脱敏
python3 - "$LOG" "$PW" <<'PY'   # 用 argv 传参，不落 shell history
data = open(path).read(); data = data.replace(pw, '<REDACTED>'); open(path,'w').write(data)
PY
# 3) 删除泄漏备份
shred -u "$LOG.leaked.bak"
# 4) 全项目扫描
grep -rlF -- "$PW" . | grep -v '^./.credentials/'   # -> 空
```

### 6.4 建议（需用户决定）

| # | 建议 | 理由 |
|---|---|---|
| S1 | **轮换 root 口令** | 明文曾存在于一个文件约 20 秒；虽已 shred，但按纵深防御应视为已暴露 |
| S2 | 后续所有验证构建**必须**通过 `scripts/build.sh` 或复用 `aeos_redact_stream` | 避免重复该事故 |
| S3 | 考虑让 `post-build.sh` 从**文件**读取而不是让 make 展开 `$(AEOS_ROOT_PASSWORD)` | 根治"make 回显命令行即泄漏"的机制 |

---

## 7. 独立验证镜像

| 项 | 值 |
|---|---|
| **验证 Image SHA256** | `9f6262034177d0359e5d631f2e02bfadcc2601088ef9c125c000582b29aeea76` |
| **验证 rootfs.ext2 SHA256** | `6fde63ab2c11eb36af32904f1e6b320507c931ef5fef44f26c2939ed9076188b` |
| 验证 Image 大小 | 13,498,880 B |
| 验证 rootfs.ext2 大小 | 134,217,728 B |
| 验证 rootfs.tar 大小 | 15,984,640 B |
| 位置 | `/root/aeos-c1-verify/output/images/` |
| **是否覆盖正式镜像** | ❌ **否**（完全独立目录） |

> **注意**：验证镜像与正式镜像 SHA256 **不同**，这是**预期**的
> （多了 libyaml）。正式镜像 `output/images/` 的两个 SHA256 **未变**（见 §8）。

---

## 8. 历史镜像 SHA256 对比（基线保护）

| 镜像 | 执行前 | 执行后 | 判定 |
|---|---|---|---|
| `output/images/Image` | `dcd83be08dc5b3760e50a31ac91c06b3126892d7783327ae1fe97b6ba7c7c83d` | `dcd83be08dc5b3760e50a31ac91c06b3126892d7783327ae1fe97b6ba7c7c83d` | **UNCHANGED** |
| `output/images/rootfs.ext2` | `90feb9adb6f766a112b031c5476873bd5378a372c496962d9e4beca59a5ce2a7` | `90feb9adb6f766a112b031c5476873bd5378a372c496962d9e4beca59a5ce2a7` | **UNCHANGED** |
| `sha256sum -c SHA256SUMS` | — | `Image: OK` / `rootfs.ext2: OK` | **PASS** |

**全部历史正式镜像未变。**

---

## 9. 未解决的依赖（明确列出）

| # | 缺失项 | 阻塞什么 | 性质 | 归属 |
|---|---|---|---|---|
| U1 | `rosidl_core_generators` / `rosidl_core_runtime` | `builtin_interfaces` → `rcl` | 需交叉构建 rosidl 生成器链 | **C2** |
| U2 | `rosidl_default_generators` / `rosidl_default_runtime` | 同上 | 同上 | **C2** |
| U3 | `builtin_interfaces` / `action_msgs` / `service_msgs` / `unique_identifier_msgs` / `type_description_interfaces` | `rcl` | 需消息生成后构建 | **C2** |
| U4 | `rmw_implementation` / `rcl_logging_spdlog` / `rcl_logging_noop` | `rcl` | 需 `spdlog` 等 | **C2** |
| U5 | Boost（Fast DDS 需要 asio） | DDS 构建 | **需新授权** | **C2** |
| U6 | Fast CDR / foonathan_memory（无 Buildroot 包） | DDS 构建 | 需新建包 | **C2** |

**以上均与 libyaml 无关。**

---

## 10. 判定

### **C1-2 构建验证 = PASS**

| 任务书要求验证的项 | 结果 |
|---|---|
| libyaml 0.2.5 正确配置 | ✅ |
| libyaml 成功编译 | ✅ |
| 目标库架构正确（AArch64） | ✅ |
| 动态依赖符合 AArch64/glibc | ✅ `GLIBC_2.17` ≤ 2.42 |
| **`rcl_yaml_param_parser` 编译链接** | ✅ **通过，`NEEDED: libyaml-0.so.2`** |
| C0-4 最小 ROS C++ 依赖链推进 | ✅ **主阻塞解除**；后续受消息生成闭包限制 |

**附加发现**：`rcl_yaml_param_parser` 依赖 `libyaml_vendor` 而非直接依赖 libyaml；
Lyrical 的 `libyaml_vendor` 已退化为空壳包，实际使用系统 libyaml——
**这印证了启用 `BR2_PACKAGE_LIBYAML` 是正确且必要的**。

---

## 11. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C1-2-verification-build-full.log` | 完整构建日志（**已脱敏**） |
| `evidence/C1-2-libyaml-verification.txt` | libyaml 完整验证输出 |
| `evidence/C1-2-rcl-yaml-param-parser.log` | `rcl_yaml_param_parser` 验证 |
| `evidence/C1-2-rcl-chain-build.log` | 依赖链构建 |
| `evidence/CREDENTIAL-LEAK-INCIDENT.txt` | **事故记录** |
| `evidence/C1-BASELINE-VERIFICATION.txt` | 基线未变更证明 |
| `artifacts/libyaml/` | libyaml 库、头文件、`.pc` |
| `artifacts/aarch64-libs/` | 9 个 AArch64 库 |
| `artifacts/verification-images/VERIFICATION-SHA256SUMS.txt` | 验证镜像校验和 |
