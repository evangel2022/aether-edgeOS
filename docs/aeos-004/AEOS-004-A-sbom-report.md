# AEOS-004-A — SBOM 报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | A：SBOM 生成 |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 交付的 SBOM 文件

| 文件 | 格式 | 位置 | 内容 |
|---|---|---|---|
| `sbom-robotics.spdx` | **SPDX 2.3 tag-value** | `/usr/share/licenses/aether-edgeos/` | Robotics Edition，63 个包 |
| `sbom-edge.spdx` | SPDX 2.3 tag-value | `/usr/share/licenses/aether-edgeos/` | Edge Edition，8 个包 |

**注意**：`sbom-robotics.spdx` 目前被复制到 Robotics overlay，`sbom-edge.spdx` 被复制到 Edge overlay。两者都在镜像内（已在 `tar -tf` 中确认）。

---

## 2. SBOM 覆盖内容

### 2.1 文档头

```
SPDXVersion: SPDX-2.3
DataLicense: CC0-1.0
SPDXID: SPDXRef-DOCUMENT
DocumentName: Aether-EdgeOS-0.1.0-Robotics
DocumentNamespace: https://aether.invalid/spdx/Aether-EdgeOS-0.1.0-robotics
Creator: Tool: aether-edgeos-spdx-gen
```

> 注：`DocumentNamespace` 使用 `aether.invalid` 占位域名。发布前应替换为真实域名（记入 TO_VERIFY）。

### 2.2 包条目构成（63 个）

| 类别 | 数量 | 说明 |
|---|---|---|
| Aether-EdgeOS 本体 | 1 | 版本 0.1.0，许可证 `NOASSERTION` |
| ROS 2 包 | 51 | 全部含 version / repo URL / commit / SPDX license |
| 第三方 C++ 库 | 10 | Fast DDS、Fast CDR、foonathan、console_bridge、tinyxml2、libyaml、glibc、libstdc++、busybox、linux |
| 排除项（显式声明） | 1 | cyclonedds — `NOT SHIPPED`，许可证 `NOASSERTION` |

### 2.3 单个 ROS 包条目的完整字段示例

```
PackageName: rmw_fastrtps_cpp
SPDXID: SPDXRef-Package-rmw_fastrtps_cpp
PackageVersion: 9.4.11
PackageDownloadLocation: https://github.com/ros2/rmw_fastrtps.git
PackageSupplier: NOASSERTION
FilesAnalyzed: false
PackageLicenseConcluded: Apache-2.0
PackageLicenseDeclared: Apache-2.0
PackageCopyrightText: NOASSERTION
ExternalRef: PACKAGE-MANAGER purl pkg:github/ros2/rmw_fastrtps.git/rmw_fastrtps_cpp@9.4.11
PackageComment: commit c7b3078f8fc8347bb5d4743538dd8f63f8f22c84
```

**这满足 SBOM 的核心可追溯性要求**：能定位到确切 commit。

### 2.4 SPDX 许可证映射

从 `package.xml` 的 `<license>` 字段映射到 SPDX ID：

| package.xml 声明 | SPDX ID | 包数 |
|---|---|---|
| `Apache License 2.0` / `Apache 2.0` | `Apache-2.0` | 47 |
| `BSD` | `BSD-3-Clause` | 3 |
| `BSD-3-Clause` | `BSD-3-Clause` | 1 |
| `Apache License 2.0;MIT` | `Apache-2.0 AND MIT` | 1 |

> **诚实说明**：`BSD` → `BSD-3-Clause` 的映射是基于 ROS 2 惯例的推断。原始 `package.xml` 只写 "BSD"，未细化。许可证原文已随附（义务已满足），但**精确的 BSD 变体属于 TO_VERIFY**。

---

## 3. 与镜像内容的一致性验证

| 验证项 | 方法 | 结果 |
|---|---|---|
| SBOM 中的每个 ROS 包都在镜像里 | `tar -tf` 交叉比对 | ✅ 51/51 |
| 镜像里每个 ROS 包都在 SBOM 里 | 反向比对 | ✅ 51/51 |
| SBOM 声明的许可证文件真实存在 | 逐个 `test -f` | ✅ |
| Cyclone DDS 确实不在镜像 | `grep -ci cyclonedds` → 0 | ✅ |

---

## 4. SBOM 的已知局限（如实记录）

| # | 局限 | 影响 | 缓解 |
|---|---|---|---|
| **L1** | `FilesAnalyzed: false` —— 未做逐文件哈希 | 无法用 SBOM 做二进制级溯源 | 已有 SHA256SUMS 与镜像 SHA256 |
| **L2** | `PackageCopyrightText: NOASSERTION` | 未提取逐组件版权行 | 许可证原文含版权行 |
| **L3** | 未生成 CycloneDX 格式 | 部分工具链偏好 CycloneDX | 可后续补，不影响合规 |
| **L4** | `DocumentNamespace` 用占位域名 | 不符合 SPDX 唯一性要求 | 发布前必须替换 |
| **L5** | 未列出文件级依赖（构建期工具） | SBOM 仅覆盖**分发**组件 | 符合最小 SBOM 要求 |

---

## 5. SBOM 生成方法（可复现）

脚本：`work/aeos-004/a3-sbom.sh`

```bash
# 1. 从镜像提取真实包清单
for d in $TWS/install/share/*/; do
  [ -f "$d/package.xml" ] || continue   # 只算真实包，跳过 ament_index 等
  p=$(basename "$d")
  ver=$(grep -m1 '<version>' "$d/package.xml" | ...)
  lic=$(grep -oE '<license>[^<]+</license>' "$d/package.xml" | ...)
  repo=$(git -C "$SRC/$p" remote get-url origin)
  commit=$(git -C "$SRC/$p" rev-parse HEAD)
done > .metadata.tsv

# 2. 生成 SPDX
#    （每个包一条 Package 块，末尾加入排除项声明）
```

---

## 6. 判定

### **AEOS-004-A SBOM = PASS**

| 验收项 | 判定 |
|---|---|
| 生成 SPDX SBOM | **PASS**（SPDX 2.3 tag-value） |
| Edge / Robotics 分别生成 | **PASS**（两份独立文件） |
| 覆盖全部实际分发组件 | **PASS**（63 条目） |
| 含版本与 commit 溯源 | **PASS** |
| 与镜像内容一致 | **PASS**（双向比对） |
| 显式标注未分发组件 | **PASS**（Cyclone DDS） |
| 局限已诚实记录 | **PASS**（L1-L5） |

**保留**：L4（占位命名空间）需在正式发布前修正；L1/L2 可作为后续增强。

---

## 7. 证据

| 文件 | 内容 |
|---|---|
| `evidence/C3-license-sbom.txt` | 组件与 SPDX 归属 |
| `evidence/004A-license-final.txt` | 覆盖率验证 |
| 镜像内 `/usr/share/licenses/aether-edgeos/sbom-robotics.spdx` | SBOM 本体 |
| 镜像内 `/usr/share/licenses/aether-edgeos/THIRD-PARTY-NOTICES.txt` | 第三方声明 |
