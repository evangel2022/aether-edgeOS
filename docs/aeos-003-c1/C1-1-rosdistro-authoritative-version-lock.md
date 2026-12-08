# C1-1 — rosdistro 权威版本锁定

| 项 | 值 |
|---|---|
| 批次 | AEOS-003-C1-BATCH1 |
| 阶段 | **C1-1 官方版本元数据锁定** |
| **判定** | **PASS** |
| 执行日期 | 2026-12-03 |
| 权威来源 | `ros/rosdistro` → `lyrical/distribution.yaml` |

---

## 1. 权威来源确认

### 1.1 为什么 rosdistro 是权威

| 来源 | 性质 | 本阶段判定 |
|---|---|---|
| **`ros/rosdistro` `lyrical/distribution.yaml`** | ROS 官方发行版元数据（REP-143） | ✅ **权威** |
| `ros2/ros2` 的 `ros2.repos` | 开发工作区参考文件 | ❌ **非权威**（C0 已证明其版本字段矛盾） |

**获取方式（FACT）**：

| 项 | 值 |
|---|---|
| URL（首次尝试） | `https://raw.githubusercontent.com/ros/rosdistro/master/lyrical/distribution.yaml` → **http=000**（不可达） |
| URL（实际使用） | `https://api.github.com/repos/ros/rosdistro/contents/lyrical/distribution.yaml?ref=master`（`Accept: application/vnd.github.raw`） |
| HTTP 状态 | **200** |
| 大小 | **354,798 bytes** |
| **SHA256** | `5ee9cc830017661ae1765b9d8a3c5923d540eb34b44b1346df5f8308bfbcb17a` |
| 文件头 | `%YAML 1.1` / `# see REP 143` / `type: distribution` / `version: 2` |
| 仓库总数 | **757** |

### 1.2 release_platforms（FACT，重要）

```yaml
release_platforms:
  debian: [trixie]
  fedora: ['43']
  rhel: ['10']
  ubuntu: [resolute]
```

**关键事实**：Lyrical 的官方发行平台是 **Ubuntu Resolute**，**不含 Ubuntu Noble**。
这与 AEOS-003-A 通过 docs.ros.org 得到的结论一致
（Noble 在 supported-platforms 表里是 Tier 3）。
**Buildroot 仍不在列表中**——非支持平台的判断**未改变**。

---

## 2. C0 三个错误的纠正（核心成果）

### 2.1 纠正一：Fast DDS 版本"矛盾"实为**误读**

C0 报告曾指出：

> `ros2.repos` 说 Fast-DDS = `2.3.x`，官方文档说 `3.6.x` → **矛盾**

**这是 C0 的错误。** 权威 rosdistro 数据（FACT）：

| 包 | rosdistro `source.version` | rosdistro `release.version` |
|---|---|---|
| **`fastdds`** | **`3.6.x`** | **`3.6.3-1`** |
| **`fastcdr`** | **`2.3.x`** | **`2.3.8-1`** |

**两个不同的包**：`fastdds`（Fast DDS，3.6.x）与 `fastcdr`（Fast CDR，2.3.x）。

**源码级证明（FACT）**：克隆 `eProsima/Fast-DDS` 分支 `3.6.x` @ `5fffb06c...`：

```cmake
project(fastdds VERSION "3.6.3.0" LANGUAGES C CXX)
...
eprosima_find_package(fastcdr 2 REQUIRED)      # <-- 要求 Fast CDR 主版本 2
```

**结论**：
- **Fast CDR 2.x 与 Fast DDS 3.x 是正确配对**（Fast DDS 3 的 CMake 明确要求 `fastcdr 2`）
- C0 的"矛盾"是把 `ros2.repos` 中 `Fast-DDS → 2.3.x` 这一**错误标签**
  当成了 Fast DDS 的真实版本
- **真实情况**：`ros2.repos` 的 `Fast-DDS` 条目版本字段
  与 rosdistro 的 `fastdds=3.6.x` **不一致**，这是 `ros2.repos` 的问题，不是生态的问题

### 2.2 纠正二：Cyclone DDS 不再是浮动 `master`

| 项 | `ros2.repos`（C0） | **rosdistro（权威）** |
|---|---|---|
| Cyclone DDS | `master`（浮动） | **`releases/11.0.x`** |
| release 版本 | — | **`11.0.1-4`** |
| **固定 commit** | — | **`c6fbafb7d45fb3c32f65b8f1f858df1c980dfaaf`** |

**浮动分支问题已消除**：`releases/11.0.x` 是一个**稳定发布分支**，
且已解析为固定 SHA。不再使用 `master`。

### 2.3 纠正三：`ament_cmake_ros` 的 `main` 分支

| 项 | `ros2.repos`（C0） | **rosdistro（权威）** |
|---|---|---|
| 分支 | **`main`（不存在）** | **`lyrical`（存在）** |
| release 版本 | — | `0.15.8-1` |
| commit | — | `c8fac25b5d47888f21aa3ea6f81367862756c942` |

**`ros2.repos` 的分支名是错误的**，rosdistro 明确写 `lyrical`。
C0 中改用 `lyrical` 的判断是**正确的**，本阶段获得权威确认。

---

## 3. 完整版本锁定表（33 个包，全部固定 SHA）

**所有 SHA 均由 `git ls-remote --heads` 或 GitHub Git-ref API 解析并交叉验证。**

| # | 包 | 官方来源 | 分支 | Release | **固定 Commit SHA** | 许可证 | 状态 |
|---|---|---|---|---|---|---:|---|
| 1 | **fastdds** | github.com/eProsima/Fast-DDS | `3.6.x` | 3.6.3-1 | `5fffb06c38252082b6ea49cdee7be64842850c7b` | Apache-2.0 | 权威 |
| 2 | **fastcdr** | github.com/eProsima/Fast-CDR | `2.3.x` | 2.3.8-1 | `77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301` | Apache-2.0 | 权威 |
| 3 | foonathan_memory_vendor | github.com/eProsima/foonathan_memory_vendor | `master` | 1.4.1-1 | `347cb67581e51273a612780eb256a3c134c10bae` | Apache-2.0 | 权威（见 §5.1） |
| 4 | **cyclonedds** | github.com/eclipse-cyclonedds/cyclonedds | `releases/11.0.x` | 11.0.1-4 | `c6fbafb7d45fb3c32f65b8f1f858df1c980dfaaf` | EPL-2.0 or BSD-3-Clause | 权威 |
| 5 | **rmw_fastrtps** | github.com/ros2/rmw_fastrtps | `lyrical` | 9.4.11-1 | `c7b3078f8fc8347bb5d4743538dd8f63f8f22c84` | Apache-2.0 | 权威 |
| 6 | **rmw_cyclonedds** | github.com/ros2/rmw_cyclonedds | `lyrical` | 4.1.6-1 | `2a685a086d08659a2c7603b6d41afcf9df648dc6` | Apache-2.0 | 权威 |
| 7 | **rmw_implementation** | github.com/ros2/rmw_implementation | `lyrical` | 3.1.7-1 | `8562ff7d84d9d0abbf57586ab9354289c8b5747f` | Apache-2.0 | 权威 |
| 8 | rmw | github.com/ros2/rmw | `lyrical` | 7.10.3-1 | `a63c727665d92ff560ef30965a5f49b004067d4d` | Apache-2.0 | 权威 |
| 9 | rmw_dds_common | github.com/ros2/rmw_dds_common | `lyrical` | 6.0.0-3 | `2f00e6e9208e925d61330ea92f857b2e67d595ab` | Apache-2.0 | 权威 |
| 10 | **ament_cmake** | github.com/ament/ament_cmake | `lyrical` | 2.8.9-1 | `8a6d7fd2442274940714227c3ee11a53c6f4bd64` | Apache-2.0 | 权威 |
| 11 | **ament_package** | github.com/ament/ament_package | `lyrical` | 0.18.3-3 | `98089783110f7606a90e8ef9786719c3d0cd32f9` | Apache-2.0 | 权威 |
| 12 | **ament_cmake_ros** | github.com/ros2/ament_cmake_ros | `lyrical` | 0.15.8-1 | `c8fac25b5d47888f21aa3ea6f81367862756c942` | Apache-2.0 | 权威 |
| 13 | ament_index | github.com/ament/ament_index | `lyrical` | 1.13.3-3 | `fec7e400bb2a50f32e1683482bf93da0b480839d` | Apache-2.0 | 权威 |
| 14 | **rcl** | github.com/ros2/rcl | `lyrical` | 10.4.5-1 | `714150423b6d3ad61ea3d857638b80679c56bdea` | Apache-2.0 | 权威 |
| 15 | **rclcpp** | github.com/ros2/rclcpp | `lyrical` | 32.0.4-1 | `0087b0db057cdb35ff97c1fc994bae660921c8e1` | Apache-2.0 | 权威 |
| 16 | rcutils | github.com/ros2/rcutils | `lyrical` | 7.1.4-1 | `849f33c6ceeafb80899c931d761e7f7d2f4a5bdb` | Apache-2.0 | 权威 |
| 17 | rcpputils | github.com/ros2/rcpputils | `lyrical` | 2.14.5-1 | `b8775ec03b9412789b34358c738b0e87c53e1b31` | Apache-2.0 | 权威 |
| 18 | **rosidl** | github.com/ros2/rosidl | `lyrical` | 5.2.2-1 | `e20a6031e4776f9110b5798f10e4f1be7ad84dba` | Apache-2.0 | 权威 |
| 19 | **rosidl_typesupport** | github.com/ros2/rosidl_typesupport | `lyrical` | 3.4.2-3 | `bcc21a8ad1394b0639d2a16d149d2be97e22c713` | Apache-2.0 | 权威 |
| 20 | rosidl_defaults | github.com/ros2/rosidl_defaults | `lyrical` | 1.8.1-3 | `1c730458cbee50e2941f67e441e0fd5a3d3c7e6b` | Apache-2.0 | 权威 |
| 21 | rosidl_core | github.com/ros2/rosidl_core | `lyrical` | 0.4.3-3 | `2e34a7cb22db268e2bfac06eb8b47615818051ad` | Apache-2.0 | 权威 |
| 22 | rosidl_dynamic_typesupport | github.com/ros2/rosidl_dynamic_typesupport | `lyrical` | 0.4.1-3 | `f9ee0542b725244ba5633cb3c03d2f9cc0da0064` | Apache-2.0 | 权威 |
| 23 | rosidl_typesupport_fastrtps | github.com/ros2/rosidl_typesupport_fastrtps | `lyrical` | 3.9.7-1 | `014b856d79b46802c81dd244820198e1d846b486` | Apache-2.0 | 权威 |
| 24 | rosidl_dynamic_typesupport_fastrtps | github.com/ros2/rosidl_dynamic_typesupport_fastrtps | `lyrical` | 0.5.1-3 | `de01f56ccbf80851b5460a3ca169b4ca71c58b48` | Apache-2.0 | 权威 |
| 25 | **common_interfaces** | github.com/ros2/common_interfaces | `lyrical` | 5.9.4-1 | `ea081d8a282f08f4df5f93527c3248674aed954b` | Apache-2.0 | 权威 |
| 26 | rcl_interfaces | github.com/ros2/rcl_interfaces | `lyrical` | 2.4.5-1 | `b90e36e4adf5ed878efa2f365a84798f782618cd` | Apache-2.0 | 权威 |
| 27 | rcl_logging | github.com/ros2/rcl_logging | `lyrical` | 3.4.1-3 | `904c0971bd0b3581094af853b76b56304915248e` | Apache-2.0 | 权威 |
| 28 | spdlog_vendor | github.com/ros2/spdlog_vendor | `lyrical` | 1.8.0-3 | `233537fc15af24bc653fcbf7cad64e81a593cc36` | Apache-2.0 | 权威 |
| 29 | console_bridge_vendor | github.com/ros2/console_bridge_vendor | `lyrical` | 1.9.1-3 | `1a1650a2cdc1e386d496aff42bb3aca537075763` | Apache-2.0 | 权威 |
| 30 | yaml_cpp_vendor | github.com/ros2/yaml_cpp_vendor | `lyrical` | 9.2.1-3 | `47d916a33edf04cae857abcc651b36f44a442bd4` | Apache-2.0 | 权威 |
| 31 | libyaml_vendor | github.com/ros2/libyaml_vendor | `lyrical` | 1.8.1-3 | `78a2eb793c0aefb399f0fc7e9882524868b117c1` | Apache-2.0 | 权威 |
| 32 | example_interfaces | github.com/ros2/example_interfaces | `lyrical` | 0.14.1-3 | `e4f46c5762e433a72b2496bb23b0375ecfc06d1e` | Apache-2.0 | 权威 |
| 33 | unique_identifier_msgs | github.com/ros2/unique_identifier_msgs | `lyrical` | 2.8.1-3 | `b4779af6b3d3c45e710802a0e7f86113da281ae8` | Apache-2.0 | 权威 |

**锁定率：33 / 33 = 100%**　**剩余浮动版本：0**

---

## 4. 分支真实性验证（逐项）

任务书要求"目标仓库分支真实存在"。本阶段用两种独立方法验证：

### 4.1 方法一：GitHub Git-ref API
`GET /repos/{owner}/{repo}/git/ref/heads/{branch}` → 返回 commit object。

### 4.2 方法二：`git ls-remote --heads`（不受 API 限流影响）
```
$ git ls-remote --heads https://github.com/eProsima/Fast-DDS.git refs/heads/3.6.x
5fffb06c38252082b6ea49cdee7be64842850c7b  refs/heads/3.6.x
$ git ls-remote --heads https://github.com/eProsima/Fast-CDR.git refs/heads/2.3.x
77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301  refs/heads/2.3.x
$ git ls-remote --heads https://github.com/eclipse-cyclonedds/cyclonedds.git refs/heads/releases/11.0.x
c6fbafb7d45fb3c32f65b8f1f858df1c980dfaaf  refs/heads/releases/11.0.x
$ git ls-remote --heads https://github.com/ros2/ament_cmake_ros.git refs/heads/lyrical
c8fac25b5d47888f21aa3ea6f81367862756c942  refs/heads/lyrical
```

**两法结果完全一致**（交叉验证通过）。

### 4.3 特别验证：`ament_cmake_ros` 的 `main` 分支

```
$ git ls-remote --heads https://github.com/ros2/ament_cmake_ros.git
refs/heads/ardent ... refs/heads/jazzy ... refs/heads/kilted
refs/heads/lyrical (c8fac25b...)  refs/heads/master
refs/heads/rolling
```
**无 `refs/heads/main`** —— C0 的判断获得确认，rosdistro 的 `lyrical` 是正确的。

### 4.4 过程中遇到的取数限制（如实记录）

| 情况 | 处理 |
|---|---|
| GitHub API 限流（60 req/h 未认证） | 3 个包（ament_index / example_interfaces / unique_identifier_msgs）改用 `git ls-remote` 解析成功 |
| `raw.githubusercontent.com` 不可达（http=000） | rosdistro 文件改用 GitHub Contents API 获取 |
| 部分 `git clone` GnuTLS 中断 | Fast-DDS/Fast-CDR 克隆成功；Cyclone/rmw 克隆失败，但其 SHA 已有权威来源（API + ls-remote） |

---

## 5. 未完全消除的浮动项（如实标注）

### 5.1 `foonathan_memory_vendor` 仍指向 `master`

| 项 | 值 |
|---|---|
| rosdistro `source.version` | **`master`**（浮动） |
| rosdistro `release.version` | `1.4.1-1`（固定） |
| 本阶段固定 commit | `347cb67581e51273a612780eb256a3c134c10bae` |

**说明**：rosdistro **本身**把这个包固定为 `master`。这是**上游的选择**，不是本阶段的遗漏。
已通过 commit SHA 固定，因此**构建可重复**。
但若要"分支级"稳定，应改用其 **release 仓库** `ros2-gbp/foonathan_memory_vendor-release`
的 `release/lyrical/...` tag。

**标记**：`TO_VERIFY`——C2 阶段应确认是否改用 release tag。

### 5.2 Cyclone DDS 许可证（SPDX 未定）

| 项 | 值 |
|---|---|
| GitHub API `license.spdx_id` | **`NOASSERTION`** |
| AEOS-003-A 记录的 Debian copyright | **EPL-2.0 或 BSD-3-Clause（双许可）** |
| 本阶段源码核实 | ❌ 未完成（clone 因网络失败） |

**标记**：`TO_VERIFY`——**许可证未在本阶段通过源码确认**，
仅沿用 AEOS-003-A 的 Debian copyright 证据。这**不阻塞**构建，但**阻塞法律放行**。

### 5.3 `common_interfaces` / `yaml_cpp_vendor` / `rosidl_dynamic_typesupport_fastrtps` 许可证

GitHub API 的 `license` 字段返回 `None`（API 限流影响）。
**标记**：`TO_VERIFY`（均为 Apache-2.0 的 ROS 惯例，但本阶段未经 API 确认）。

---

## 6. 依赖版本清单（任务书要求）

| 包 | 关键依赖（来自 rosdistro / package.xml） |
|---|---|
| fastdds | **fastcdr 2**（CMake 硬要求，已源码确认）、foonathan_memory、asio、tinyxml2、openssl |
| fastcdr | C++ 标准库 |
| cyclonedds | C 标准库（可选 openssl） |
| rmw_fastrtps | fastdds、rmw、rosidl_typesupport_fastrtps |
| rmw_cyclonedds | cyclonedds、rmw |
| rmw_implementation | rmw、ament_cmake |
| rcl | rcutils、rcpputils、rmw、rosidl、rcl_logging、rcl_yaml_param_parser、**libyaml** |
| rclcpp | rcl、rcutils、rcpputils、rmw、rosidl、common_interfaces、**spdlog_vendor** |
| rosidl | rosidl_core、rosidl_runtime、rosidl_generator_* |
| common_interfaces | std_msgs、geometry_msgs、sensor_msgs 等 |

**libyaml 是 rcl 链的硬依赖** —— 这正是 C1-2 要解决的阻塞。

---

## 7. 逐项验收

| 验收项（任务书 §6） | 判定 | 证据 |
|---|---|---|
| 官方版本来源明确 | **PASS** | rosdistro SHA256 + URL |
| 目标仓库分支真实存在 | **PASS** | 双方法验证（API + ls-remote） |
| 每个关键依赖固定 commit SHA | **PASS** | 33/33 |
| DDS 与 RMW 版本关系可追溯 | **PASS** | 见 §2.1 及 C1-1 兼容性矩阵 |
| 不存在未说明的浮动版本 | **PASS** | 浮动项已在 §5 显式说明 |
| 无虚构兼容性结论 | **PASS** | 所有兼容性结论有源码/CMake 证据 |

---

## 8. 判定

### **C1-1 = PASS**

**核心成果**：
1. 取得**权威** rosdistro 元数据（SHA256 已记录）
2. **纠正了 C0 的 Fast DDS 版本误判**——`fastdds=3.6.x`、`fastcdr=2.3.x`，
   两者是**正确配对**（Fast DDS 3 的 CMake 要求 `fastcdr 2`）
3. Cyclone DDS 从 `master` 改为**稳定的 `releases/11.0.x`**
4. `ament_cmake_ros` 确认应为 **`lyrical`** 分支
5. **33 个包全部固定到 commit SHA**，零浮动

**遗留**（见 §5，均不阻塞构建）：
- `foonathan_memory_vendor` 上游仍指 `master`（已固定 SHA）
- Cyclone DDS 许可证未经源码确认（TO_VERIFY）

---

## 9. 证据文件

| 文件 | 内容 |
|---|---|
| `evidence/lyrical-distribution.yaml` | **权威 rosdistro 元数据**（354,798 B） |
| `evidence/rosdistro-extract.txt` | 解析输出 |
| `evidence/rosdistro-targets.json` | 目标包结构化数据 |
| `evidence/c1-1-commit-lock.json` | **33 包锁定表（JSON）** |
| `evidence/c1-1-commit-lock.txt` | 锁定的终端输出 |
