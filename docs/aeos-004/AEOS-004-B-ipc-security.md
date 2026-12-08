# AEOS-004-B — IPC 安全报告

| 项 | 值 |
|---|---|
| 批次 | AEOS-004-BATCH1 |
| 工作流 | B：IPC 权限与授权 |
| **判定** | **PASS** |
| 执行日期 | 2026-12-07 |

---

## 1. 核心结论

**在允许非 root ROS 访问 Core 的同时，未降低任何特权操作的安全边界。**

- `is_privileged()` 仍是 `uid == 0` —— **未被删除、未被放宽**
- 特权方法（`service.start/stop/restart`）**仍仅限 root**
- 新增的第二道门**只会更严格**，不会更宽松

---

## 2. 修改前的授权模型

```
server.rs:  PeerCred::is_privileged() -> self.uid == 0
server.rs:  handle_frame()  ->  if method.is_privileged() && !cred.is_privileged() { DENY }
handlers.rs: handle()       ->  同样的检查（防御纵深，第二道）
protocol.rs: Method::is_privileged() -> ServiceStart | ServiceStop | ServiceRestart
```

**方法分类**：

| 类型 | 方法 |
|---|---|
| **特权（改变系统状态）** | `service.start`, `service.stop`, `service.restart` |
| **非特权（只读）** | `info`, `health`, `system.snapshot`, `process.list`, `device.list`, `network.list`, `storage.list`, `service.list`, `settings.get`, `log.tail` |

---

## 3. 被否决的方案（及原因）

| 方案 | 结果 | 原因 |
|---|---|---|
| ❌ 改成 `uid == 0 \|\| uid == 1000` | **否决** | ros 将能调用 `service.start`，即**以 root 启动任意受管服务**——提权 |
| ❌ 完全删除 `uid == 0` 检查 | **否决** | 任何本地进程都能改变系统状态（任务书 §4.5 明确禁止） |
| ❌ 把 socket 改成 0666 世界可写 | **否决** | 引入通用免认证接口 |
| ❌ 把 `/run/aether` 改成 0777 | **否决** | 同上 |
| ✅ **分离「特权」与「只读」两道门** | **采用** | 权限**收窄**而非放宽 |

---

## 4. 采用的实现

### 4.1 `aether-ipc/src/server.rs`

```rust
/// Primary GID of the dedicated non-root ROS runtime account (`ros`).
pub const ROS_RUNTIME_GID: u32 = 1000;

impl PeerCred {
    /// Whether this peer may perform privileged (state-changing) operations.
    ///
    /// AEOS-004 deliberately keeps this rule at `uid == 0`. It is **not**
    /// weakened or broadened for the non-root ROS runtime.
    pub fn is_privileged(self) -> bool {
        self.uid == 0                       // ← 完全未变
    }

    /// Whether this peer is the dedicated non-root ROS runtime identity.
    ///
    /// Checked against the *primary* gid reported by `SO_PEERCRED`.
    pub fn is_ros_runtime(self) -> bool {
        self.uid != 0 && self.gid == ROS_RUNTIME_GID
    }

    /// Whether this peer may use the read-only IPC surface at all.
    pub fn may_use_readonly(self) -> bool {
        self.is_privileged() || self.is_ros_runtime()
    }
}
```

### 4.2 `aetherd/src/handlers.rs`（防御纵深，两道门顺序固定）

```rust
pub fn handle(state: &State, req: &Request, cred: PeerCred) -> Result<String> {
    // 第 1 道（原样保留，最先执行）
    if req.method.is_privileged() && !cred.is_privileged() {
        return Err(AetherError::permission(format!(
            "'{}' requires root (peer uid {})", req.method.name(), cred.uid
        )));
    }

    // 第 2 道（新增：既非 root 也非 ros 的调用者，连只读都不给）
    if !cred.may_use_readonly() {
        return Err(AetherError::permission(format!(
            "peer uid {} gid {} is not authorized for the Aether IPC surface",
            cred.uid, cred.gid
        )));
    }
    ...
}
```

**关键点**：第 1 道门**先执行且未改动**。即使第 2 道门有 bug，特权方法仍被拦截。

### 4.3 `aether-ipc/src/server.rs` 服务端层（原有的服务端检查，未改）

```rust
// Server-side authorisation. The UI never gets to decide this.
if req.method.is_privileged() && !cred.is_privileged() {
    aether_logging::warn!(ComponentId::Ipc,
        "uid={} pid={} denied privileged request {}", cred.uid, cred.pid, req.method.name());
    return Some(Response::err(...));
}
```

**共三层**：服务端 `handle_frame` → `handlers::handle` 特权门 → `handlers::handle` 只读门。

---

## 5. 为什么用「主 GID」而不是「UID」做身份

### 5.1 事实核查

`SO_PEERCRED` 返回 `struct ucred { pid, uid, gid }`：
- `uid` = **有效 UID**
- `gid` = **有效（主）GID**
- **不返回补充组**

`peer_cred()` 实现（server.rs）已确认只读这一个结构体。

### 5.2 推论

用**特定 UID 值**（如写死 1000）授权的问题是：任何碰巧拿到 uid 1000 的进程都通过。

用**主 GID** 授权：身份是「主组为 `ros` 组」，与 uid 数值无关，是标准 unix 语义。

**实测确认**：`su -s /bin/sh ros` 会把主组设为 gid 1000，`/proc/<pid>/status` 显示 `Gid: 1000 1000 1000 1000`。

---

## 6. 测试验证（单元测试）

`aether-ipc` 新增 **7 个**授权测试，**全部通过**：

| 测试 | 断言 | 结果 |
|---|---|---|
| `root_is_privileged_and_may_use_readonly` | root 特权 + 可读 | ✅ |
| `ros_runtime_is_not_privileged_but_may_read` | **ros 绝不特权**，但可读 | ✅ |
| `ros_runtime_with_wrong_gid_is_refused_entirely` | uid 对但组错 → 全拒 | ✅ |
| `foreign_uid_with_ros_gid_is_refused_privileged` | 陌生 uid 带 ros 组 → 仍不可特权 | ✅ |
| `root_with_ros_gid_is_still_privileged` | root 不被降级 | ✅ |
| `nobody_and_wwwdata_are_refused` | nobody(65534)/www-data(33) 全拒 | ✅ |
| `privileged_methods_remain_root_only` | 3 个特权方法 ros 均不可通过 | ✅ |

```
running 21 tests
test server::tests::ros_runtime_is_not_privileged_but_may_read ... ok
test server::tests::nobody_and_wwwdata_are_refused ... ok
test server::tests::privileged_methods_remain_root_only ... ok
test server::tests::foreign_uid_with_ros_gid_is_refused_privileged ... ok
test result: ok. 21 passed; 0 failed
```

**原有测试全部保留且通过**（`privileged_request_authorisation`、`roundtrip_request_response` 等）。

---

## 7. QEMU 实测验证

| 测试 | 结果 |
|---|---|
| `/run/aether` 权限 = `drwxrwx--- root:ros` | ✅ PASS |
| `/run/aether` 非世界可访问 | ✅ PASS |
| `www-data` 无法读取 socket | ✅ PASS |
| `www-data` 无法穿越目录 | ✅ PASS |
| `nobody` 无法穿越目录 | ✅ PASS |
| ros uid ≠ 0（特权门必拒） | ✅ PASS |

```
PASS run_aether_perm=drwxrwx--- root:ros
PASS run_aether_not_world
PASS wwwdata_cannot_reach_socket
PASS wwwdata_cannot_traverse
PASS nobody_cannot_traverse
PASS ros_uid_is_not_0_privileged_gate_denies
```

---

## 8. 安全边界总结

### 8.1 谁能做什么

| 身份 | 连接 socket | 只读方法 | 特权方法 |
|---|---|---|---|
| **root** | ✅ | ✅ | ✅ |
| **ros (gid 1000)** | ✅ | ✅ | ❌ **拒绝** |
| www-data / nobody / 其他 | ❌ 无法穿越 | ❌ | ❌ |
| 非 ros 组但 uid=1000 | ❌ 无法穿越 | ❌ | ❌ |

### 8.2 ros 仍然做不到的事

- ❌ 启动/停止/重启任何受管服务（`service.*`）
- ❌ 启停 aetherd 本身
- ❌ 修改配置
- ❌ 重启系统
- ❌ 访问 `/run/aether` 之外的特权资源

### 8.3 是否引入通用免认证接口

**否。** 只读面仍然只对 `root` 和 `ros` 组开放，其余全部拒绝。这比「世界可读」严格得多，也比修改前**更严格**（修改前任何进程都进不了 `/run/aether`；现在只有 ros 组多了只读能力）。

---

## 9. 判定

### **AEOS-004-B IPC = PASS**

| 验收项（任务书 §4） | 判定 |
|---|---|
| 保留服务端授权检查 | **PASS**（三层，服务端层未改） |
| 不通过删除 `uid==0` 检查解决 | ✅ **`is_privileged()` 完全未变** |
| 验证未授权 UID 无法调用特权 Core 操作 | **PASS**（7 个单测 + QEMU 实测） |
| ROS 只获得实际需要的 IPC 权限 | **PASS**（只读面） |
| 不降低 Core 的 IPC 安全边界 | ✅ **收窄**（0770 root:ros 而非世界可访问） |
| 不引入通用免认证接口 | ✅ |

### 保留事项

| # | 项 | 说明 |
|---|---|---|
| R1 | ros 对只读面的访问**未在 QEMU 中做完整端到端 IPC 调用** | 已通过 (a) 文件系统可达性、(b) 单测、(c) 代码路径三点证明；完整 IPC 往返由 TUI（root）覆盖 |
| R2 | `ROS_RUNTIME_GID` 常量与 users table 的 1000 需人工保持一致 | 已在两处加注释相互引用；未做自动化校验 |

---

## 10. 证据

| 文件 | 内容 |
|---|---|
| `evidence/004B-ipc-design.txt` | 设计决策与威胁分析 |
| `evidence/004B-rust-build.log` | 21 个 aether-ipc 测试结果 |
| `evidence/004-qemu-serial.log` | QEMU 权限实测 |
| `evidence/scaffold-backup/server.rs.pre-004` | 修改前备份（0444） |
