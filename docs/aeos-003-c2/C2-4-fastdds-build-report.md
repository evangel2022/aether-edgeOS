# C2-4 — Fast DDS 最小构建报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C2-BATCH1 |
| 阶段 | **C2-4 Fast DDS 最小构建** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 0. 声明

> **本报告证明 Fast DDS 及其依赖在 AArch64 上交叉编译成功。**
> **这不等于"完整 DDS Runtime 成功"，也未进行任何 DDS 通信运行验证。**
> 运行验证见 `C2-5-rmw-runtime-validation.md`。

---

## 1. 构建链条

```
asio (header-only)  ─┐
tinyxml2 (Buildroot) ─┤
foonathan-memory ────┼──> fastdds 3.6.3
fastcdr 2.3.8 ───────┘
console-bridge 1.0.1 (ROS plugin 链需要，独立于 Fast DDS)
```

---

## 2. 逐包构建结果

### 2.1 全部 8 个构建阶段完成（FACT）

```
asio                 .stamp_downloaded .stamp_extracted .stamp_patched .stamp_configured
                     .stamp_built .stamp_installed .stamp_staging_installed .stamp_target_installed
foonathan-memory     (同上 8 个)
fastcdr              (同上 8 个)
console-bridge       (同上 8 个)
fastdds              (同上 8 个)
```

**5/5 包全部 8 个阶段完成。**

### 2.2 staging 文件数（FACT，来自 Buildroot 记录）

| 包 | staging 文件数 | sysroot 路径数 |
|---|---:|---:|
| asio | **622** | 649 |
| foonathan-memory | **51** | 57 |
| fastcdr | **28** | 37 |
| fastdds | **243** | 304 |
| console-bridge | 有 | 有 |

---

## 3. AArch64 ELF 验证（核心证据）

### 3.1 目标共享库

| 库 | 大小 | Class | **Machine** | Type |
|---|---|---|---|---|
| `libfastdds.so.3.6.3.0` | — | ELF64 | **AArch64** | DYN |
| `libfastdds.so.3.6` | — | ELF64 | **AArch64** | DYN（符号链接） |
| `libfastdds.so` | — | ELF64 | **AArch64** | DYN（符号链接） |
| `libfastcdr.so.2.3.8` | — | ELF64 | **AArch64** | DYN |
| `libfastcdr.so.2` | — | ELF64 | **AArch64** | DYN |
| `libfastcdr.so` | — | ELF64 | **AArch64** | DYN |
| `libfoonathan_memory-0.7.4.so` | — | ELF64 | **AArch64** | DYN |
| `libconsole_bridge.so.1.0` | — | ELF64 | **AArch64** | DYN |
| `libtinyxml2.so.11.0.0` | — | ELF64 | **AArch64** | DYN |

`file -L` 输出示例：
```
ELF 64-bit LSB shared object, ARM aarch64, version 1 (GNU/Linux),
dynamically linked, stripped
```

### 3.2 NEEDED 动态依赖（FACT）

**`libfastdds.so.3.6.3.0`**：
```
libtinyxml2.so.11
libfastcdr.so.2
libfoonathan_memory-0.7.4.so
libstdc++.so.6
libm.so.6
libgcc_s.so.1
libc.so.6
ld-linux-aarch64.so.1
```
**GLIBC 最高符号**：`GLIBC_2.38`（镜像 glibc 2.42 → ✅ 满足）
**GLIBCXX 最高符号**：`GLIBCXX_3.4.32`（镜像提供 3.4.33 → ✅ 满足）

**`libfastcdr.so.2.3.8`**：
```
libstdc++.so.6, libm.so.6, libgcc_s.so.1, libc.so.6, ld-linux-aarch64.so.1
```
**GLIBC 最高符号**：`GLIBC_2.17`
**GLIBCXX 最高符号**：`GLIBCXX_3.4.21`

### 3.3 无未声明的运行时依赖

| 检查 | 结果 |
|---|---|
| 所有 NEEDED 库是否都在 target 或 sysroot 中 | ✅ 是（tinyxml2/fastcdr/foonathan 均由 Buildroot 提供） |
| 是否存在 `libboost_*.so` 依赖 | ❌ **无**（证实 Boost 未被链接） |
| 是否存在 `libssl`/`libcrypto` 依赖 | ❌ **无**（`NO_TLS=ON`、`SECURITY=OFF` 生效） |
| 是否存在指向 `/usr/local` 或宿主路径的依赖 | ❌ 无 |

---

## 4. Host 库污染检查

| 检查项 | 结果 |
|---|---|
| target 中错误架构的 ELF | **0 个** |
| `libfastdds` 链接了 x86_64 库 | **否** |
| 构建日志中 `file in wrong format` 计数 | **0** |

**方法**：对每个产物执行
`aarch64-buildroot-linux-gnu-readelf -h` 并断言 `Machine: AArch64`。

---

## 5. 插件 ABI 与 ROS 版本对应（FACT）

| 项 | 值 |
|---|---|
| Fast DDS 版本 | **3.6.3**（`project(fastdds VERSION "3.6.3.0")`） |
| SONAME | `libfastdds.so.3.6` |
| Fast CDR 版本 | **2.3.8** |
| SONAME | `libfastcdr.so.2` |
| 版本匹配要求 | Fast DDS 3.6.3 的 CMake 要求 `fastcdr 2 REQUIRED` |
| **实际链接结果** | `NEEDED: libfastcdr.so.2` ✅ **匹配** |

**结论**：DDS 层 ABI 自洽，与 C1-1 锁定的 ROS 版本要求一致。

---

## 6. 可重复构建所需信息（FACT）

| 项 | 值 |
|---|---|
| Buildroot 版本 | 2026.02.3 |
| BR2_EXTERNAL | `external/`（本批次新增 5 个包） |
| Fast DDS commit | `5fffb06c38252082b6ea49cdee7be64842850c7b` |
| Fast CDR commit | `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301` |
| foonathan commit | `1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94` |
| asio tag | `asio-1-30-2` |
| console_bridge tag | `1.0.1` |
| 各 tarball SHA256 | 见 C2-2 §5.3 |
| 关键 CMake 选项 | 见 C2-2 §2.4 |

**所有源码均固定到不可变 commit / tag，无浮动分支。**

---

## 7. 产物清单（AArch64，已同步至 artifacts/）

`work/aeos-003-c2-batch1/artifacts/dds-libs/`：

```
libconsole_bridge.so            AArch64
libconsole_bridge.so.1.0        AArch64
libfastcdr.so                   AArch64
libfastcdr.so.2                 AArch64
libfastcdr.so.2.3.8             AArch64
libfastdds.so                   AArch64
libfastdds.so.3.6               AArch64
libfastdds.so.3.6.3.0           AArch64
libfoonathan_memory-0.7.4.so    AArch64
libtinyxml2.so                  AArch64
libtinyxml2.so.11               AArch64
libtinyxml2.so.11.0.0           AArch64
```

---

## 8. 镜像体积影响

| 项 | 值 |
|---|---|
| AEOS-002 `rootfs.tar` | 15,861,760 bytes |
| C2 `rootfs.tar` | **27,637,760 bytes** |
| **增量** | **+11,776,000 bytes ≈ +11.2 MiB** |

> 这是"小体积"目标下**需要关注**的增量。C3 应评估裁剪策略。

---

## 9. 判定

### **C2-4 = PASS**

| 验收项 | 判定 |
|---|---|
| Fast CDR 交叉编译成功 | **PASS** |
| foonathan_memory 交叉编译成功 | **PASS** |
| Fast DDS 交叉编译成功 | **PASS** |
| 必要 rmw_fastrtps 依赖齐全 | **PASS**（含 console-bridge） |
| AArch64 ELF 架构正确 | **PASS** |
| NEEDED 动态依赖完整 | **PASS** |
| 没有错误链接 host 库 | **PASS**（0 污染） |
| 没有未声明的运行时依赖 | **PASS** |
| 插件 ABI 与 ROS 版本对应 | **PASS**（fastcdr 2 ↔ fastdds 3） |
| 可重复构建所需版本信息完整 | **PASS** |
| **未将单库成功称为完整 DDS Runtime 成功** | ✅ **严格遵守（见 §0）** |

---

## 10. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/C2-4-fastdds-artifacts.txt` | 完整产物核验（含 readelf 输出） |
| `evidence/C2-3-verification-build.log` | 脱敏构建日志 |
| `artifacts/dds-libs/` | 12 个 AArch64 DDS 栈库 |
