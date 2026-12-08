# Aether-EdgeOS 0.1.0-rc1 — Release Notes

**Release date:** 2026-12-08
**Status:** Release Candidate 1
**Target:** AArch64 (ARM64), QEMU `virt` machine

---

## 1. What this is

Aether-EdgeOS is a minimal AArch64 edge/robotics operating system built with
Buildroot. It ships in two editions that differ only in whether the ROS 2
runtime is present:

| Edition | Purpose | ROS 2 runtime |
|---|---|---|
| **Edge** | Minimal OS with Aether Core + TUI | **Not included** |
| **Robotics** | Edge + ROS 2 Lyrical runtime (Fast DDS) | **Included** |

Both editions provide the same Aether Core daemon (`aetherd`), the
terminal UI (`aether-tui`), and a hardened IPC boundary.

---

## 2. What is in this release

### 2.1 Images

| File | Edition | Notes |
|---|---|---|
| `images/edge/Image` | Edge | Linux 6.18.66 kernel |
| `images/edge/rootfs.ext2` | Edge | 128 MiB ext2 rootfs |
| `images/edge/rootfs.tar` | Edge | uncompressed rootfs |
| `images/robotics/Image` | Robotics | Linux 6.18.66 kernel |
| `images/robotics/rootfs.ext2` | Robotics | 128 MiB ext2 rootfs |
| `images/robotics/rootfs.tar` | Robotics | uncompressed rootfs |

Boot one of these with QEMU (`-M virt`, `-cpu cortex-a53`, `-accel tcg`) as
described in the project scripts.

### 2.2 Licence and compliance material

| File | Purpose |
|---|---|
| `LICENSE` | Apache License 2.0 — the project's own licence |
| `NOTICE` | Attribution notice for third-party components |
| `LICENSE-COMPLIANCE.txt` | How each licence obligation is met |
| `SOURCE-OFFER.txt` | GPL-2.0 written offer of source |
| `SOURCE-MANIFEST.txt` | Source archives, patches, checksums |
| `source/` | BusyBox + Linux source and the applied patch series |
| `sbom/*.spdx` | SPDX 2.3 SBOM, one per edition |
| `licenses/edge/`, `licenses/robotics/` | The licence texts as shipped in each image |

### 2.3 Checksums

`SHA256SUMS` covers every file in this release directory.

---

## 3. Key properties of this candidate

### 3.1 Non-root ROS runtime

ROS 2 nodes run as the unprivileged account `ros`:

- uid = 1000, gid = 1000
- No supplementary groups (in particular not `root`)
- Shell `/bin/false`, password locked (`*`)

The Aether IPC socket directory is `root:ros` mode `0770` — not world
accessible. Privileged IPC methods (`service.start/stop/restart`) remain
root-only; the check is `uid == 0` and was not weakened.

### 3.2 Resource isolation

ROS runs inside a cgroup v2 subtree with enforced limits:

| Limit | Value |
|---|---|
| `cpu.max` | `20000 100000` (20 % of one CPU) |
| `memory.max` | 134217728 (128 MiB) |
| `pids.max` | 256 |

CPU throttling and memory accounting were both observed to work in QEMU.

### 3.3 The AEOS-005-ERRATA-001 fix is included

`ros-runtime` had a defect where compound commands and shell scripts lost
`LD_LIBRARY_PATH`. The cause was that `/bin/busybox` is SUID root, so any
nested shell the `ros` user starts triggers `AT_SECURE` and the dynamic
linker scrubs the variable.

This is fixed in the shipped image by:

- `run` executing the caller's command in the same shell (`exec $CMD`)
- a new `script` subcommand
- a non-SUID copy of BusyBox at `/opt/ros/lyrical/busybox` (mode `0755`)

Verification: a test script containing **no** `export` statements ran a
publisher and subscriber pair successfully (5 messages sent, 5 received).

Full detail: `docs/aeos-005/AEOS-005-ERRATA-001.md`.

---

## 4. Verification performed

All testing was done in **QEMU ARM64 `virt` with TCG software emulation**.

| Area | Result |
|---|---|
| Edge Edition matrix | 12 checks, 11 pass + 1 script defect (re-tested, passes) |
| Robotics Edition matrix | 48 checks, 47 pass + 1 threshold defect (re-tested, passes) |
| Re-tests | 3/3 pass |
| Non-root ROS pub/sub | TX = 5, RX = 5 |
| Environment propagation without script-side export | pass |
| CPU throttling | observed (`nr_throttled` increases under load) |
| Memory accounting | observed (0 → ~31 MiB when a node starts) |
| Core survives ROS SIGKILL | pass (aetherd PID unchanged) |
| Unauthorised UID access | denied (nobody, www-data) |

---

## 5. KNOWN LIMITATIONS

**Read these before treating this candidate as validated hardware support.**

1. **QEMU TCG only.** Every result in this release comes from software
   emulation. **No physical ARM64 hardware has been tested.** Performance
   numbers from QEMU are not representative of real hardware.

2. **`pids.max` and `memory.max` exceeding behaviour is untested.** The limits
   are finite and enforced by the kernel, and the counters were observed to
   track real usage, but no test drove the workloads past the limits to observe
   the kernel killing or rejecting them.

3. **No long-duration soak test.**

4. **TUI interaction was checked only for presence and executability**, not for
   interactive key handling under automation.

5. **AEOS-004's pre-fix Robotics image was overwritten** during the
   AEOS-005-ERRATA-001 repair. The pre-fix source file was preserved (recovered
   from an Edge build workspace snapshot), but the pre-fix image itself was not
   archived. Recorded as limitation R1 in the AEOS-005 reports.

6. **Cyclone DDS is not shipped.** Its licence status remains `TO_VERIFY`.

7. **`utils` — the Aether IPC full round-trip from a non-root client** was
   verified through filesystem reachability and unit tests rather than an
   end-to-end privileged-method attempt from uid 1000.

---

## 6. Reproducing

The build configuration for both editions is in the repository:

```
external/configs/aether_edgeos_qemu_aarch64_virt_defconfig
external/configs/aether_edgeos_qemu_aarch64_virt_robotics_defconfig
scripts/build.sh
```

Toolchain versions, configuration hashes and image hashes are recorded in
`BUILD-MANIFEST.txt`.

---

## 7. Licence

Aether-EdgeOS is released under the Apache License, Version 2.0. See `LICENSE`.
Third-party attribution is in `NOTICE`; compliance status is in
`LICENSE-COMPLIANCE.txt`; GPL source is provided per `SOURCE-OFFER.txt`.
