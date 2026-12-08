# Aether-EdgeOS 0.1.0-rc2 — Known Limitations

**Version:** `0.1.0-rc2` (frozen 2026-12-08)
**Verification environment:** QEMU ARM64 `virt` / TCG software emulation only.

This file lists every limitation honestly. Nothing here is a formality — each
item states what was **not** proven and what would be needed to prove it.

---

## R0 — No physical ARM64 hardware acceptance

**Severity:** HIGH
**Status:** Open (by design — no hardware available)

### What was NOT done

No Aether-EdgeOS image has ever been booted on a physical ARM64 board.

### What that means

All 25 Edge rc2 checks and all 48 Robotics checks were run under QEMU with
`-M virt -cpu cortex-a53 -accel tcg`. That exercises:

- AArch64 instruction set and ABI ✅
- dynamic linking, glibc, BusyBox ✅
- ROS 2 node creation and Fast DDS messaging ✅
- cgroup v2 CPU throttling and memory accounting ✅
- IPC file permissions and UID-based authorisation ✅

It does **not** exercise:

- real SoC network, storage, GPIO, UART, interrupt controller drivers
- real memory bandwidth, cache behaviour, NUMA
- power management and thermal behaviour
- physical secure-boot chain
- performance of any kind (TCG is 10–100× slower than silicon)

### What would close it

Boot both images on a target ARM64 board, re-run the full matrices, and add
driver, performance, thermal and soak testing.

### How this release may be described

> "Aether-EdgeOS 0.1.0-rc2 passes its functional test matrix under QEMU ARM64
> TCG emulation."

It must **not** be described as hardware-validated, hardware-accepted, or
production-ready on any specific board.

---

## R1 — AEOS-004 pre-fix Robotics image was overwritten

**Severity:** MEDIUM
**Status:** Open, partially mitigated

### What happened

During AEOS-005-ERRATA-001, the Robotics image was rebuilt into the same path
`/root/aeos-004-robotics/output/images/`, overwriting the pre-fix binaries. No
archive of the pre-fix image was taken first.

### What was salvaged

The pre-fix `ros-runtime` **source file** was recovered from the AEOS-004 Edge
build-workspace snapshot:

| Item | Value |
|---|---|
| File | `work/aeos-005/evidence/ros-runtime.AEOS-004-PREFIX.ORIGINAL` |
| SHA256 | `9ddb8594c7b9e0ad731bc17d173bf2d4b5da52970d0c8d0edfab9bdd44a82da5` |
| Size | 5224 bytes |

### What is permanently lost

The pre-fix Robotics **binaries** (Image, rootfs). They cannot be reconstructed
bit-for-bit because the build embeds a timestamp and a per-build password hash
salt.

### Mitigation

The defect can still be reproduced from the preserved source, and the fixed
version is fully verified. The process lesson was applied immediately:
AEOS-006 used a fresh workspace `/root/aeos-006-rc2-edge` and did not touch any
historical build area.

---

## R2 — `pids.max` / `memory.max` exceeding behaviour untested

**Severity:** MEDIUM
**Status:** Open

### What was proven

- The limits are set and readable: `pids.max=256`, `memory.max=134217728`
  (128 MiB), `cpu.max=20000 100000`.
- `memory.current` tracks real usage: it rose from `0` to `32,641,024` bytes
  when a ROS node started, against the node's own RSS of 26,248 kB.
- `memory.events` is readable and exposes `low / high / max / oom` counters.
- CPU throttling demonstrably occurs: `nr_throttled` increased `191 → 311`
  under load.

### What was NOT proven

No test drove a workload past `pids.max` or `memory.max` to observe the kernel
actually rejecting a fork or invoking the OOM killer inside the cgroup.

### What would close it

A fork bomb bounded by `pids.max`, and an allocation exceeding `memory.max`,
with `memory.events` OOM counters checked afterwards.

---

## R3 — No long-duration soak test

**Severity:** MEDIUM
**Status:** Open

Every test ran for seconds to a few minutes. Nothing ran for hours. Memory
leaks, file-descriptor leaks, counter overflow and gradual degradation would
not have been detected.

### What would close it

A multi-hour run of the ROS pub/sub loop plus periodic Aether Core IPC traffic,
with RSS and fd counts sampled throughout.

---

## R5 — Cyclone DDS licence status

**Severity:** LOW for this release
**Status:** Not shipped — not a blocker

### Confirmed in AEOS-006 by direct inspection

| Artefact | Occurrences of "cyclonedds" |
|---|---|
| Edge image file list | 0 |
| Robotics image file list | 0 |
| `libddsc` / `libcyclone` in Robotics | 0 |
| Release licence trees | 0 |
| Release source directory | 0 |

Cyclone DDS is **not distributed**. Its `TO_VERIFY` licence status therefore
does not affect this release.

It is nonetheless recorded in **both** SPDX SBOMs as:

```
PackageName: cyclonedds
PackageLicenseConcluded: NOASSERTION
PackageComment: NOT SHIPPED in this release. License remains TO_VERIFY.
```

### If it is ever shipped

It must be listed in §B of this file with a resolved licence before release.

---

## R6 — Build-host paths embedded in binaries

**Severity:** LOW (hygiene, not security)
**Status:** Open

### What was found

Strings such as `/root/aeos-c0-batch1`, `/root/aeos-005-rc-robotics` and
`/root/aeos-006-rc2-edge` appear inside some binaries:

| File | Path present |
|---|---|
| `usr/bin/aether-tui` | `/root/aeos-005-rc-robotics` |
| `usr/lib/libfastdds.so.3.6.3.0` | `/root/aeos-005-rc-robotics` |
| `usr/lib/libstdc++.so.6.0.33-gdb.py` | `/root/aeos-005-rc-robotics` |
| ROS 2 libraries (`librclcpp.so`, `librmw_*.so`, …) | `/root/aeos-c0-batch1` |
| `opt/ros/lyrical/bin/aether_listener`, `aether_talker` | `/root/aeos-c0-batch1` |
| 25 libraries total in Robotics | `/root/aeos-c0-batch1`, `/root/aeos-c2-verify` |

### Why it is not a leak

These are **workspace directory names** produced by the compiler when it records
debug/DWARF paths. They contain:

- ❌ no username
- ❌ no password, key, or token
- ❌ no hostname of a personal machine
- ❌ no email address

They reveal only that the build ran in a directory named `/root/aeos-<batch>`.

### What would close it

Build with `-ffile-prefix-map` / DWARF path remapping, or strip debug
information from the shipped binaries.

---

## R7 — TUI interaction not exercised

**Severity:** LOW
**Status:** Open

`/usr/bin/aether-tui` was verified to exist and to be executable. Its
interactive key handling was not driven under automation.

---

## R8 — Edge edition has only 25 checks

**Severity:** LOW
**Status:** Accepted

The Robotic edition has a 48-check matrix because it carries a much larger
surface (ROS 2, DDS, cgroups, the `ros` account). Edge carries only the Aether
Core, so its matrix is smaller: 25 checks covering boot, Core, IPC
authorisation, absence of ROS/DDS, licences and system tools.

This is proportionate coverage, not missing coverage — but it is fewer
independent assertions than Robotics has.

---

## Summary

| ID | Limitation | Severity | Blocks release? |
|---|---|---|---|
| R0 | No physical ARM64 hardware acceptance | HIGH | **No** — but must be stated wherever the release is described |
| R1 | AEOS-004 pre-fix Robotics image overwritten | MEDIUM | No (source preserved) |
| R2 | `pids.max`/`memory.max` exceeding untested | MEDIUM | No |
| R3 | No soak test | MEDIUM | No |
| R5 | Cyclone DDS not shipped, licence `TO_VERIFY` | LOW | No |
| R6 | Build-workspace paths in debug info | LOW | No |
| R7 | TUI interaction not driven | LOW | No |
| R8 | Edge matrix smaller than Robotics | LOW | No |

**No limitation in this list blocks release. R0 must accompany every public
description of this candidate.**

---

*All results in this release come from QEMU ARM64 TCG software emulation.*
