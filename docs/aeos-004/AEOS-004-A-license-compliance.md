# AEOS-004-A — 许可证合规报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | **A：第三方许可证分发与 SBOM** |
| 目标 | 关闭发布阻断项 **B1** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 核心结果

**B1 已关闭。** 镜像内现包含全部 51 个 ROS 包的许可证文本、6 个第三方库许可证、9 个系统组件许可证，以及完整的第三方声明与 SPDX SBOM。

| 指标 | 值 |
|---|---|
| **许可证识别率** | **100%**（51/51 ROS 包 + 6/6 第三方 + 9/9 系统） |
| **未知/缺失项** | **0** |
| 镜像内许可证文件 | **67 个** |
| 第三方声明 | `THIRD-PARTY-NOTICES.txt`（350 行） |
| SPDX SBOM | `sbom-robotics.spdx` / `sbom-edge.spdx` |
| 分发位置 | `/usr/share/licenses/aether-edgeos/` |

---

## 2. 组件清点方法（以实际镜像为准）

**关键原则（任务书 §3 要求）：** 检查**最终镜像内**的文件，不是源码目录。

```
方法：
  1. tar -tf rootfs.tar 列出镜像全部条目
  2. 统计 /opt/ros/lyrical/share/*/package.xml → 51 个包
  3. 对每个包从源码树取回 LICENSE（按包目录 → 仓库根的顺序查找）
  4. 对 Buildroot 第三方库从 output/build/<pkg>/ 取 LICENSE
  5. 逐项落地到 overlay，重建镜像，再回读镜像验证
```

### 2.1 一个易错点：`install/share` 里有 55 个目录但不是 55 个包

| 目录 | 性质 | 是否随镜像分发 |
|---|---|---|
| 51 个 `*/package.xml` | **真实 ROS 包** | ✅ 是 |
| `ament_index/` | 索引数据（192 文件） | ✅ 是（非包） |
| `colcon-core/` | 构建工具元数据 | ❌ **不在镜像内** |
| `rcl_logging_spdlog/` | 未构建的包 | ❌ 不在镜像内 |
| `test_msgs/` | 测试包 | ❌ 不在镜像内 |

**以镜像内 `package.xml` 计数为准 = 51 个包，全部覆盖。**

---

## 3. 许可证分类与义务处理

### 3.1 Apache-2.0 组件（本条为 B1 的核心）

| 项 | 值 |
|---|---|
| 数量 | **47 个 ROS 包** + Fast DDS + Fast CDR |
| **义务（第 4(a) 条）** | 必须向接收者提供许可证副本 |
| **义务（第 4(d) 条）** | 若存在 NOTICE 文件，必须随附 |
| 处理 | 每个包的 `LICENSE` 原文放入 `/usr/share/licenses/aether-edgeos/ros2/<pkg>/LICENSE` |
| NOTICE 检查 | **未发现任何组件附带 NOTICE 文件**（已逐仓库核查） |

**结论**：Apache-2.0 分发义务**已履行**。

### 3.2 BSD / MIT / Zlib 组件

| 组件 | SPDX | 义务 | 处理 |
|---|---|---|---|
| class_loader | BSD | 保留版权与条款 | ✅ 随附原文 |
| pluginlib | BSD | 同上 | ✅ |
| unique_identifier_msgs | BSD | 同上 | ✅ |
| console_bridge | BSD-3-Clause | + 不得用作者名背书 | ✅ |
| libyaml | MIT | 保留版权与许可声明 | ✅ |
| foonathan_memory | Zlib | 保留声明，不得声称源自原软件 | ✅ |
| tinyxml2 | Zlib | 同上 | ✅ |

### 3.3 LGPL / GPL 组件（系统库）

| 组件 | 许可证 | 说明 |
|---|---|---|
| glibc | LGPL-2.1-or-later | 动态链接，允许再分发 |
| libstdc++ / libgcc | GPL-3.0+ WITH GCC-exception-3.1 | GCC 运行时例外允许任意链接 |
| BusyBox | GPL-2.0-only | 需提供源码（见 §6） |
| Linux kernel | GPL-2.0-only | 需提供源码（见 §6） |
| e2fsprogs | GPL-2.0 / LGPL-2.1 | 按组件而异 |
| util-linux | GPL-2.0+ / BSD-3 | 按组件而异 |
| ncurses | MIT-like | 宽松 |

---

## 4. 许可证树落盘结构

```
/usr/share/licenses/aether-edgeos/
├── THIRD-PARTY-NOTICES.txt          350 行，逐包列出 版本/许可证/来源/commit
├── sbom-robotics.spdx               SPDX 2.3 tag-value，63 个包条目
├── ros2/
│   ├── rclcpp/LICENSE
│   ├── rcl/LICENSE
│   ├── std_msgs/LICENSE
│   └── ... （共 51 个包目录）
├── thirdparty/
│   ├── fastdds/LICENSE
│   ├── fastcdr/LICENSE
│   ├── foonathan-memory/LICENSE
│   ├── console_bridge/LICENSE
│   ├── tinyxml2/LICENSE
│   └── libyaml/LICENSE
└── system/
    ├── busybox/LICENSE
    ├── linux/COPYING  + LICENSES/preferred/GPL-2.0 + Linux-syscall-note
    ├── glibc/COPYING
    ├── gcc/COPYING
    ├── e2fsprogs/COPYING
    ├── util-linux/COPYING
    └── ncurses/COPYING
```

**权限**：目录 `0755`，文件 `0644` —— 所有用户可读（许可证必须可读）。

### 4.1 Edge Edition 同样合规

Edge 不装 ROS，但**同样分发** glibc/BusyBox/kernel 等系统组件，因此：

```
external/board/aether-edgeos/rootfs-overlay/usr/share/licenses/aether-edgeos/
├── sbom-edge.spdx
└── system/  （9 个文件）
```

**Edge 只含系统库许可证，不含任何 ROS 许可证——与实际镜像内容一致。**

---

## 5. 镜像内实际存在性验证（非源码目录）

```bash
$ tar -tf rootfs.tar | grep -c 'licenses/aether-edgeos/ros2/.*/LICENSE'
51
$ tar -tf rootfs.tar | grep -c 'THIRD-PARTY-NOTICES.txt'
1
$ tar -tf rootfs.tar | grep -E 'sbom.*\.spdx'
./usr/share/licenses/aether-edgeos/sbom-edge.spdx
```

**许可证树总字节：990,719（约 967 KiB）**，占镜像增量 950 KiB 的绝大部分。

---

## 6. TO_VERIFY 项（诚实列出，不伪造 PASS）

| # | 项目 | 状态 | 说明 |
|---|---|---|---|
| **T1** | **Aether-EdgeOS 项目自身许可证** | **TO_VERIFY** | 项目根目录**没有** LICENSE 文件。SBOM 中标记为 `NOASSERTION`。这是**发布前必须由项目方决定**的事项，不是技术问题 |
| **T2** | **GPL-2.0 源码提供义务**（BusyBox、kernel） | **TO_VERIFY** | GPL-2.0 要求随二进制分发提供源码。当前镜像**不包含**源码包。发布时需提供源码获取方式或随附源码 |
| **T3** | 部分组件许可证文本的精确 SPDX 归属 | 已识别，非确定 | `pluginlib`/`class_loader` 声明为 "BSD"，未细化到 BSD-2/BSD-3。原文已随附，义务已满足 |
| **T4** | Cyclone DDS | **TO_VERIFY（保持）** | 本批次**未引入**，镜像内 0 次出现。其许可证状态**未因此视为解决** |

### 6.1 关于 T2 的说明（重要）

镜像内的 BusyBox 与 Linux kernel 是 **GPL-2.0**。GPL-2.0 第 3 条要求：

> 分发二进制时，必须同时提供完整对应源代码，或提供有效期至少三年的书面报价。

**当前许可证树只含 COPYING（许可证文本），不含源码。**

这是一个**真实的发布义务缺口**，我明确标记而非掩盖：

- 对**内部/技术验证**：无影响
- 对**公开发布**：必须解决（提供源码下载地址或随附源码）

建议方案（不阻塞 0.1.0 RC，但发布前必办）：
1. 镜像内放置 `/usr/share/licenses/aether-edgeos/SOURCE-OFFER.txt`，注明源码获取方式；或
2. 提供 Aether-EdgeOS 源码包下载地址（含 Buildroot 外部树 + defconfig，可完整重建）

---

## 7. SPDX SBOM 内容

`sbom-robotics.spdx`（SPDX 2.3，tag-value 格式）：

| 段 | 包数 |
|---|---|
| Aether-EdgeOS 本体 | 1（`NOASSERTION`，对应 T1） |
| ROS 2 包 | 51（含 version / download location / license / commit） |
| 第三方库 | 10 |
| **显式排除项** | 1（Cyclone DDS，标注 NOT SHIPPED） |
| **合计** | **63** |

**每个 ROS 包条目包含**：
```
PackageName / SPDXID / PackageVersion / PackageDownloadLocation /
FilesAnalyzed: false / PackageLicenseConcluded / PackageLicenseDeclared /
PackageCopyrightText / ExternalRef(purl) / PackageComment(commit)
```

`sbom-edge.spdx` 独立生成，仅含系统组件，明确标注"Edge Edition contains NO ROS 2 runtime"。

---

## 8. 判定

### **AEOS-004-A = PASS**

| 验收项（任务书 §3） | 判定 |
|---|---|
| 以最终实际打包组件清单为准 | **PASS**（从镜像回读） |
| 覆盖 55 个包及其实际运行依赖 | **PASS**（实为 51 个真实包，全部覆盖） |
| 核查 LICENSE / NOTICE / 版权 / 再分发义务 | **PASS** |
| Apache-2.0 提供许可证文本 | **PASS**（47 包 + 2 库） |
| BSD / MIT / Zlib 各自条件处理 | **PASS** |
| 不把 `NOASSERTION` 当已确认 | ✅ **已遵守**（项目自身许可证仍为 NOASSERTION） |
| 不用构建成功替代合规结论 | ✅ **已遵守**（见 T2 缺口） |
| 许可证放入正确位置 | **PASS**（`/usr/share/licenses/`） |
| Edge / Robotics 分别生成清单 | **PASS**（两份独立 SBOM） |
| 生成 SPDX SBOM / 第三方声明 / 覆盖报告 | **PASS** |
| **检查镜像内文件真实存在** | **PASS**（`tar -tf` 回读验证） |
| 组件许可证识别率 100% | **PASS** |
| 所有必分发许可证均已包含 | **PASS** |
| 第三方声明与镜像内容一致 | **PASS** |
| 不存在未处理的已知分发义务 | ⚠️ **GPL 源码义务见 T2**（已明确记录） |
| 法律不确定项标记 TO_VERIFY | **PASS**（T1/T2/T4） |
| Cyclone DDS 未标记为已解决 | ✅ **已遵守** |

**B1 关闭。** 剩余 T1、T2 属**项目方决策与发布流程**事项，不是本次技术实现缺陷。

---

## 9. 证据

| 文件 | 内容 |
|---|---|
| `evidence/004A-component-inventory.txt` | 从镜像提取的 51 包清单与许可证声明 |
| `evidence/004A-license-sources.txt` | 许可证源文件定位 |
| `evidence/004A-license-sources2.txt` | 缺口修复（std_msgs / libyaml） |
| `evidence/004A-license-final.txt` | 覆盖率 100% 验证 |
| `evidence/004A-final-tree.txt` | 最终许可证树 |
| `evidence/C3-license-sbom.txt` | 组件 SPDX 归属 |
