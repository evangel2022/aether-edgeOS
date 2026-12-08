# ARCHITECTURE

How Aether-EdgeOS `0.1.0` is put together.

> **Verification status:** the architecture described here has only been
> exercised under QEMU ARM64 TCG software emulation. Physical ARM64 hardware
> acceptance has not been completed. In particular, no real SoC networking,
> storage, interrupt controller or peripheral driver has been validated.

---

## 1. Design priorities

In order:

1. **Response speed** — the system must react quickly on constrained targets.
2. **Small size** — every megabyte in the image has to justify itself.
3. **Modularity** — components can be added or left out cleanly.

These priorities explain most of the decisions below, including the two-edition
split: if you are not running robots, you should not be paying for a robotics
stack.

---

## 2. Layer model

```
┌─────────────────────────────────────────────────────────────┐
│  Clients                                                    │
│    aether-tui  ·  scripts  ·  (Robotics) ROS 2 nodes        │
└───────────────────────────┬─────────────────────────────────┘
                            │  Unix domain socket
                ┌───────────▼───────────┐
                │  Aether Core          │
                │  /usr/sbin/aetherd    │
                │  · IPC server         │
                │  · privilege gate     │
                │  · system monitor     │
                └───────────┬───────────┘
                            │
┌───────────────────────────▼─────────────────────────────────┐
│  Linux 6.18.66 kernel                                       │
│    cgroup v2  ·  namespaces  ·  virtio (QEMU)               │
└───────────────────────────┬─────────────────────────────────┘
                            │
┌───────────────────────────▼─────────────────────────────────┐
│  Userspace: BusyBox 1.37.0 · glibc 2.42 · util-linux ·      │
│             e2fsprogs · ncurses                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 3. Two editions

| | Edge | Robotics |
|---|---|---|
| Aether Core | ✅ | ✅ |
| Aether TUI | ✅ | ✅ |
| ROS 2 runtime | ❌ | ✅ (51 packages) |
| DDS transport (Fast DDS / Fast CDR) | ❌ | ✅ |
| `ros` account | ❌ | ✅ (uid 1000) |
| cgroup ROS subtree | ❌ | ✅ (`/sys/fs/cgroup/aether-ros`) |
| Rootfs (tar) | 15,994,880 B | 44,072,960 B |

The split is enforced at build time by separate defconfigs, and verified at
release time by inspecting the images themselves — not by trusting the config.

### Why Edge must not carry DDS

The ROS 2 transport stack (Fast DDS, Fast CDR, foonathan_memory, console_bridge,
tinyxml2) is 11.1 MB. Nothing in the Edge image links it. Shipping it in Edge
was a real defect in an earlier candidate: it wasted 42 % of the rootfs, was
undeclared in the SBOM, and contradicted the edition boundary. The Edge defconfig
now contains no ROS or DDS package selections, and the release gate asserts this
from the image file list.

---

## 4. Aether Core

`aetherd` (`/usr/sbin/aetherd`) is the system daemon. It:

- owns the IPC control socket at `/run/aether/aetherd.sock`
- serves the TUI and any other client
- samples the system monitor at a low fixed rate
- enforces a privilege boundary on IPC methods

It is written in Rust and built for `aarch64-unknown-linux-gnu`.

### Process model

`aetherd` runs as root and is started by `/etc/init.d/S45aetherd`. It is the only
long-lived process in the Edge image.

A key property, verified by test: **a ROS failure cannot take down Aether Core.**
Killing every ROS process with `SIGKILL` leaves `aetherd`'s PID unchanged.

---

## 5. IPC and the privilege boundary

### 5.1 Socket permissions

| Edition | `/run/aether` |
|---|---|
| Edge | `drwxrwx--- root:root` |
| Robotics | `drwxrwx--- root:ros` |

The socket itself is inside that directory. Users outside the directory's group
cannot reach it — verified with `nobody` and `www-data`, both of which get
`Permission denied`.

### 5.2 Method authorisation

The IPC server classifies each method:

- **Privileged** methods (service start/stop/restart) are root-only. The check is
  `uid == 0` and has not been relaxed.
- **Read-only** methods are available to the ROS runtime identity, identified by
  its **primary gid** (1000), because `SO_PEERCRED` reports only the primary GID.

Anything else is denied.

### 5.3 Why this matters

The socket is not merely hidden behind file permissions — a client that could
reach it still cannot call privileged methods. The two layers are independent.

---

## 6. Non-root ROS runtime (Robotics)

### 6.1 The account

```
ros:x:1000:1000:"ROS 2 runtime (unprivileged)":/var/lib/ros:/bin/false
```

- uid 1000, gid 1000
- no supplementary groups (in particular not `root`)
- shell `/bin/false`, password locked (`*`)

### 6.2 `ros-runtime`

`/usr/sbin/ros-runtime` is the only supported way to run ROS programs:

```sh
ros-runtime start|stop|status|limits|selftest
ros-runtime run <command>       # run one command as ros, inside the cgroup
ros-runtime script <file>       # run a shell script as ros, inside the cgroup
```

Both entry points place the process in the resource-limited cgroup and populate
the ROS environment (`LD_LIBRARY_PATH`, `AMENT_PREFIX_PATH`,
`RMW_IMPLEMENTATION`, …) themselves.

### 6.3 The AT_SECURE problem and its solution

This is the subtlest part of the design, and it was a real bug that shipped
once.

`/bin/busybox` is installed **SUID root** (standard for `su`, `mount`, `passwd`).
When the unprivileged `ros` user execs a busybox shell, the kernel sets
`AT_SECURE`, and the dynamic linker then **strips `LD_LIBRARY_PATH`** from the
environment. That is correct security behaviour — but it means a shell script
started as `ros` gets no library path, and every ROS binary it launches fails
with `librclcpp.so: cannot open shared object file`.

Measured behaviour:

```
su -c 'LD_LIBRARY_PATH=/x exec <binary>'          -> works
su -c 'export LD_LIBRARY_PATH=/x; exec <script>'  -> variable GONE
```

The first exec keeps the variable because the linker has already resolved that
binary's dependencies. A nested shell crosses the trust boundary again.

**Solution:** a second, **non-SUID** copy of BusyBox is installed at
`/opt/ros/lyrical/busybox` (mode 0755, owner root, no setuid). `ros-runtime
script` invokes that copy as the interpreter, so no `AT_SECURE` transition
occurs and the environment survives.

Properties:

| | `/bin/busybox` | `/opt/ros/lyrical/busybox` |
|---|---|---|
| Mode | `-rwsr-xr-x` | `-rwxr-xr-x` |
| setuid | **yes** | **no** |
| Bytes | identical | identical |
| Grants privilege | yes (by design, system-wide) | **no** |

The original `/bin/busybox` privileges are **deliberately not changed** — that
would weaken system-wide hardening and is out of scope for a runtime fix.

---

## 7. Resource isolation

ROS runs in a cgroup v2 subtree at `/sys/fs/cgroup/aether-ros`, created by
`/etc/init.d/S46cgroupros`.

| Limit | Value | Meaning |
|---|---|---|
| `cpu.max` | `20000 100000` | 20 % of one CPU |
| `memory.max` | `134217728` | 128 MiB |
| `pids.max` | `256` | at most 256 tasks |

Delegated controllers: `cpuset cpu io memory pids`.

### What was measured

| Property | Result |
|---|---|
| Process lands in the cgroup | ✅ uid 1000, `0::/aether-ros` |
| CPU throttling actually happens | ✅ `nr_throttled` rises under load (e.g. 191 → 311) |
| Memory accounting tracks real usage | ✅ `memory.current` 0 → 32,641,024 B when a node starts |
| Limits persist after the workload exits | ✅ `cpu.max` unchanged |
| cgroup is cleaned up | ✅ `cgroup.procs` returns to empty |
| OOM counters readable | ✅ `memory.events` exposes low/high/max/oom |

### What was NOT measured

Nobody drove a workload **past** `pids.max` or `memory.max` to observe the kernel
reject a fork or invoke the OOM killer. The limits are set and enforced by the
kernel, and the counters demonstrably track usage, but the rejection path itself
is untested. This is limitation **R2**.

---

## 8. Boot sequence

```
firmware (QEMU)  ->  Image (raw kernel, aarch64)  ->  /dev/vda (ext2 rootfs)
   -> /sbin/init (BusyBox)
   -> /etc/init.d/S10.. S40.. (system setup)
   -> S45aetherd        starts Aether Core
   -> S46cgroupros      mounts cgroup2, creates /aether-ros  (Robotics only)
   -> login prompt on ttyAMA0
```

`S46cgroupros` exists only in the Robotics image; the Edge image has no ROS
cgroup at all.

---

## 9. Virtual-First reference platform

The reference platform is QEMU `virt`:

| Property | Value |
|---|---|
| Machine | `virt` (virtio-MMIO peripheral bus) |
| CPU | `cortex-a53` |
| Acceleration | `tcg,thread=multi` (no KVM for AArch64 on x86 hosts) |
| Console | PL011 UART at `0x9000000`, 115200 baud |
| Root disk | `virtio-blk-device` (MMIO) |

### Consequences

- The kernel uses **virtio** drivers, not real SoC drivers.
- Device-tree based discovery only; no ACPI.
- virtio-MMIO devices probe in reverse order, which is why the root disk must be
  declared **last** in the QEMU command line.
- `virtio-net-pci` / `virtio-blk-pci` do not work without PCI firmware.

Bringing up a real board would require: board device tree, real peripheral
drivers, and re-validation of everything in the test matrix.

---

## 10. Component inventory

### Edge

| Component | Version | Licence |
|---|---|---|
| Linux kernel | 6.18.66 | GPL-2.0-only |
| BusyBox | 1.37.0 | GPL-2.0-only |
| glibc | 2.42 | LGPL-2.1-or-later |
| libstdc++ / libgcc | 14.3.0 | GPL-3.0+ with GCC exception |
| ncurses | 6.6 | MIT-style |
| e2fsprogs | 1.47.3 | GPL-2.0 / LGPL-2.1 |
| util-linux | 2.41.4 | GPL-2.0+ / BSD-3-Clause |
| Aether Core | 0.1.0 | Apache-2.0 |

### Robotics adds

| Component | Version | Licence |
|---|---|---|
| ROS 2 (51 packages) | Lyrical Luth | Apache-2.0 / BSD |
| Fast DDS | 3.6.3 | Apache-2.0 |
| Fast CDR | 2.3.8 | Apache-2.0 |
| foonathan_memory | vendor-1.4.1 | Zlib |
| console_bridge | 1.0.1 | BSD-3-Clause |
| tinyxml2 | 11.0.0 | Zlib |
| libyaml | 0.2.5 | MIT |

**Not shipped in either edition:** Cyclone DDS. Recorded as `NOT SHIPPED` in the
SBOMs; its licence status remains unverified and it must not be added without
resolving that.

---

## 11. Design trade-offs recorded honestly

| Decision | Trade-off |
|---|---|
| BusyBox instead of GNU coreutils | Much smaller; some GNU-specific behaviours differ (e.g. `grep -c` prints `0` and still exits 1) |
| Second non-SUID busybox copy | Adds ~1 MB to Robotics; avoids weakening system-wide SUID hardening |
| No user namespaces | Kept out deliberately; isolation is via cgroup + UID checks instead |
| ext2 rootfs | Simpler, no journal; relies on clean shutdown or fsck |
| TCG-only validation | Reproducible and CI-friendly; proves nothing about real SoC drivers (see R0) |
