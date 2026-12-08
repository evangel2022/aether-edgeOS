# Aether-EdgeOS 0.1.0-rc2 — Release Notes

**Release date:** 2026-12-08
**Status:** Release Candidate 2 (frozen)
**Target:** AArch64 (ARM64), QEMU `virt` machine
**Supersedes:** 0.1.0-rc1

---

## 1. Why rc2 exists

rc1 was found during AEOS-006 delivery verification to be **not releasable**:

The **Edge edition shipped 11.1 MB of DDS libraries** that it never used:

```
/usr/lib/libfastdds.so.3.6.3.0
/usr/lib/libfastcdr.so.2.3.8
/usr/lib/libfoonathan_memory-0.7.4.so
/usr/lib/libconsole_bridge.so.1.0
/usr/lib/libtinyxml2.so.11.0.0
```

Nothing in the Edge image links them (`aetherd` and `aether-tui` need only
`libc.so.6` and `libgcc_s.so.1`). Worse, they were **absent from the Edge SPDX
SBOM and from the Edge NOTICE**, and they contradict the documented edition
boundary ("Edge carries no ROS 2").

**rc2 fixes this**: the six DDS package selections were removed from the Edge
defconfig, the image was rebuilt, and its SBOM regenerated from actual image
contents. **Robotics was unaffected and is carried forward byte-for-byte.**

---

## 2. What is in this release

### 2.1 Images

| File | Edition |
|---|---|
| `images/edge/Image` | Edge — Linux 6.18.66 |
| `images/edge/rootfs.ext2` | Edge — 128 MiB ext2 rootfs |
| `images/edge/rootfs.tar` | Edge — uncompressed rootfs (15,994,880 B) |
| `images/robotics/Image` | Robotics — Linux 6.18.66 |
| `images/robotics/rootfs.ext2` | Robotics — 128 MiB ext2 rootfs |
| `images/robotics/rootfs.tar` | Robotics — uncompressed rootfs (44,072,960 B) |

Boot with QEMU `-M virt -cpu cortex-a53 -accel tcg`, as described in
`scripts/manual-test-qemu.sh`.

### 2.2 Licence and compliance material

| File | Purpose |
|---|---|
| `LICENSE` | Apache License 2.0 (the project's own licence) |
| `NOTICE` | Third-party attribution |
| `LICENSE-COMPLIANCE.txt` | How each licence obligation is met |
| `SOURCE-OFFER.txt` | GPL-2.0 written offer of source |
| `SOURCE-MANIFEST.txt` | Source archives, patch series, checksums |
| `source/` | BusyBox + Linux source, 14 BusyBox patches, build configs |
| `sbom/*.spdx` | SPDX 2.3 SBOM per edition |
| `licenses/edge/`, `licenses/robotics/` | Licence texts as shipped in each image |
| `RELEASE-MANIFEST.md` | **Frozen manifest** |
| `SHA256SUMS` | Checksums for every file in this directory |

---

## 3. Edition contents

### 3.1 Edge Edition

Contains: Aether Core (`aetherd`), `aether-tui`, BusyBox 1.37.0, glibc 2.42,
ncurses, e2fsprogs, util-linux, Linux 6.18.66.

**Does NOT contain:** ROS 2, DDS libraries, the `ros` account, `ros-runtime`,
or any cgroup ROS init script. Verified programmatically — see
`docs/aeos-006/`.

### 3.2 Robotics Edition

Contains everything in Edge, plus ROS 2 Lyrical Luth with:

- 51 ROS packages, 100 shared libraries
- Fast DDS 3.6.3 / Fast CDR 2.3.8 / foonathan_memory 1.4.1
- `rmw_fastrtps_cpp`

---

## 4. Key runtime properties (Robotics)

### 4.1 Non-root ROS runtime

- ROS nodes run as `ros` (uid 1000, gid 1000), not in group root
- Shell `/bin/false`, password locked
- `/run/aether` is `root:ros` mode `0770`
- Privileged IPC methods remain root-only

### 4.2 Resource isolation

| Limit | Value |
|---|---|
| `cpu.max` | `20000 100000` (20 % of one CPU) |
| `memory.max` | 134217728 (128 MiB) |
| `pids.max` | 256 |

CPU throttling and memory accounting were both observed to work under QEMU.

### 4.3 AEOS-005-ERRATA-001 fix included

`ros-runtime` previously lost `LD_LIBRARY_PATH` for compound commands and
scripts, because `/bin/busybox` is SUID root and the resulting `AT_SECURE`
scrub removed the variable.

Fixed by:

- `run` executing the caller's command in the same shell
- a new `script` subcommand
- a **non-SUID** BusyBox copy at `/opt/ros/lyrical/busybox` (mode `0755`)

Verified with a test script containing **no `export` statements**: 5 messages
sent, 5 received, from uid 1000.

---

## 5. Verification performed

**All testing was done in QEMU ARM64 `virt` with TCG software emulation.**

| Area | Result |
|---|---|
| Edge rc2 regression | **25/25 pass** |
| Robotics regression (AEOS-005) | 48 checks, 47 pass + 1 test-threshold defect, re-tested pass |
| Non-root ROS pub/sub | TX = 5, RX = 5 |
| Environment propagation without script-side export | pass |
| CPU throttling | observed |
| Memory accounting | observed (0 → ~31 MiB when a node starts) |
| Core survives ROS SIGKILL | pass |
| Unauthorised UID access | denied |
| Source rebuild proof | 771 files compared, 0 differ |

---

## 6. KNOWN LIMITATIONS

**Read these before treating this candidate as hardware-validated.**

1. **R0 — No physical ARM64 hardware was tested.** Every result comes from
   software emulation. QEMU TCG is 10–100× slower than real silicon, and the
   `virt` machine exposes virtio devices, not real SoC drivers. Do not cite
   performance figures from this release as hardware measurements.

2. **R1 — The AEOS-004 pre-fix Robotics image was overwritten** during the
   AEOS-005-ERRATA-001 repair and could not be recovered. The pre-fix *source
   file* was preserved (recovered from an Edge build-workspace snapshot,
   SHA256 `9ddb8594…`), so the defect can be reproduced, but the pre-fix
   *binary* is gone.

3. **R2 — `pids.max` / `memory.max` exceeding behaviour is untested.** The
   limits are finite and the counters were observed tracking real usage, but
   no test drove a workload past them to watch the kernel reject or kill.

4. **R3 — No long-duration soak test.**

5. **R5 — Cyclone DDS is not shipped.** AEOS-006 confirmed it appears in
   neither image, nor in the source package, nor in the licence trees. Its
   licence status therefore does not block this release; it remains
   `TO_VERIFY` and is recorded as such in both SBOMs.

6. **Build-host paths are embedded in some binaries.** Debug strings such as
   `/root/aeos-005-rc-robotics` appear in `aether-tui`, `libfastdds`, the
   GCC Python helper, and the ROS libraries. These are workspace directory
   names, **not usernames, credentials, or personal data**. They come from
   compiler debug/DWARF information and are cosmetic.

7. **TUI interaction was verified only for presence and executability**, not
   for interactive key handling under automation.

---

## 7. Reproducing

```
external/configs/aether_edgeos_qemu_aarch64_virt_defconfig
external/configs/aether_edgeos_qemu_aarch64_virt_robotics_defconfig
external/board/aether-edgeos/linux.config
external/board/aether-edgeos/busybox.config
scripts/build.sh
```

Toolchain versions, configuration hashes and image hashes are recorded in
`RELEASE-MANIFEST.md` and `SHA256SUMS`.

---

## 8. Licence

Aether-EdgeOS is released under the Apache License, Version 2.0. See `LICENSE`.
Third-party attribution is in `NOTICE`; compliance status is in
`LICENSE-COMPLIANCE.txt`; GPL source is provided per `SOURCE-OFFER.txt`.
