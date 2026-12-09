# Aether-EdgeOS 0.1.0 — Release Notes

**Version:** `0.1.0`
**Derived from:** `0.1.0-rc2` (frozen 2026-12-08)
**Status:** Release preparation complete; **publication pending owner authorisation**
**Target:** AArch64 (ARM64), QEMU `virt` machine

> **Verification status:** This version has only been verified under QEMU ARM64
> TCG software emulation. Physical ARM64 hardware acceptance has not been
> completed, and it does not represent that real SoC networking, storage,
> interrupt handling or hardware compatibility has been verified.

---

## 1. What this release is

Aether-EdgeOS is a minimal AArch64 Linux system for edge and robotics targets,
built with Buildroot. It ships in two editions that differ only in whether the
ROS 2 runtime is present.

| Edition | Purpose | ROS 2 |
|---|---|---|
| **Edge** | Minimal system: Aether Core + TUI | **not included** |
| **Robotics** | Edge + ROS 2 Lyrical with Fast DDS | included |

The images in this package are the frozen `0.1.0-rc2` binaries, verified
byte-identical. **Nothing was rebuilt for this release.**

---

## 2. Images

| File | Size (bytes) | SHA256 |
|---|---|---|
| `images/edge/Image` | 13,505,024 | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| `images/edge/rootfs.ext2` | 134,217,728 | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| `images/edge/rootfs.tar` | 15,994,880 | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |
| `images/robotics/Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `images/robotics/rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `images/robotics/rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

`SHA256SUMS` covers every file in this directory.

---

## 3. Build system

| Component | Version |
|---|---|
| Buildroot | 2026.02.3 |
| Linux kernel | 6.18.66 |
| BusyBox | 1.37.0 |
| glibc | 2.42 |
| Cross GCC | 14.3.0 |
| Binutils | 2.44 |
| Rust (host) | 1.100.1 |
| ROS 2 | Lyrical Luth (51 packages) |
| Fast DDS | 3.6.3 |
| Fast CDR | 2.3.8 |
| RMW | `rmw_fastrtps_cpp` |

Configuration hashes are in `BUILD-MANIFEST.txt`.

---

## 4. Edition contents

### 4.1 Edge

Aether Core (`aetherd`), `aether-tui`, BusyBox 1.37.0, glibc 2.42, ncurses 6.6,
e2fsprogs 1.47.3, util-linux 2.41.4, Linux 6.18.66.

**Contains no ROS 2, no DDS libraries, no `ros` account.** This is asserted from
the image file list at release time, not just from the build configuration.

### 4.2 Robotics

Everything in Edge, plus 51 ROS 2 packages and their transport stack
(Fast DDS / Fast CDR / foonathan_memory / console_bridge / tinyxml2 / libyaml),
running under a non-root account with cgroup resource limits.

---

## 5. Runtime characteristics (Robotics)

| Property | Value |
|---|---|
| ROS account | `ros`, uid 1000, gid 1000, no supplementary groups, locked password |
| IPC socket directory | `/run/aether`, `root:ros`, mode `0770` |
| Privileged IPC methods | root only (`uid == 0`) |
| `cpu.max` | `20000 100000` (20 % of one CPU) |
| `memory.max` | 134217728 (128 MiB) |
| `pids.max` | 256 |
| Core resilience | `aetherd` PID unchanged after `SIGKILL` of all ROS processes |

---

## 6. What was fixed relative to earlier candidates

### 6.1 AEOS-006 — Edge carried DDS libraries

An earlier candidate (`0.1.0-rc1`) shipped the **Edge** image with 11.1 MB of
DDS libraries that nothing linked, which were absent from the Edge SBOM and
contradicting the "Edge has no ROS 2" boundary.

Fixed by removing six dead package selections from the Edge defconfig and
rebuilding. Edge `rootfs.tar` went from 27,781,120 B to 15,994,880 B (−42.4 %),
and the Edge SBOM was regenerated from the actual image.

### 6.2 AEOS-007 — licence declaration conflict

`aether-core/Cargo.toml` declared `license = "GPL-2.0-only"` while the project
LICENSE, NOTICE, SBOMs and all release documents said Apache-2.0. All nine
crates inherit that field, so the source tree carried a licence assertion
contradicting the distribution. Corrected to `Apache-2.0`.

The same file also carried a fabricated repository URL
(`https://aether.invalid/edgeos`, a reserved `.invalid` TLD). Corrected to the
real repository.

### 6.3 AEOS-007 — NOTICE coverage

NOTICE omitted five distributed components (Fast DDS, Fast CDR, ncurses,
e2fsprogs, util-linux). Rewritten to name every shipped component per edition.

### 6.4 Earlier — `ros-runtime` environment loss (AEOS-005-ERRATA-001)

`ros-runtime` lost `LD_LIBRARY_PATH` for compound commands and scripts, because
`/bin/busybox` is SUID root and the resulting `AT_SECURE` transition made the
dynamic linker strip the variable. Fixed by executing the caller's command in
the same shell (`run`) and by adding a `script` subcommand backed by a non-SUID
BusyBox copy at `/opt/ros/lyrical/busybox`.

---

## 7. Verification performed

All testing was done in **QEMU ARM64 `virt` with TCG software emulation**.

| Area | Result |
|---|---|
| Edge regression | 25/25 pass |
| Robotics matrix | 48 checks, 47 pass; 1 test-threshold defect, re-tested pass |
| Non-root ROS pub/sub | TX = 5, RX = 5 |
| Environment propagation without script-side export | pass |
| CPU throttling | observed (`nr_throttled` rises under load) |
| Memory accounting | observed (0 → ~31 MiB when a node starts) |
| Core survives ROS `SIGKILL` | pass |
| Unauthorised UID access | denied |
| Source rebuild proof | 771 files compared, 0 differ |

---

## 8. Known limitations

Retained from the frozen release and **not** reworded as resolved:

| ID | Limitation |
|---|---|
| **R0** | **No physical ARM64 hardware acceptance.** All results are QEMU TCG. |
| R1 | AEOS-004 pre-fix Robotics image was overwritten; the pre-fix source was preserved, the pre-fix binary is gone. |
| R2 | `pids.max` / `memory.max` exceeding behaviour is untested. |
| R3 | No long-duration soak test. |
| R5 | Cyclone DDS licence is `TO_VERIFY`; confirmed not distributed. |
| R6 | Build-workspace paths appear in debug strings (no usernames or credentials). |
| R7 | TUI interaction has not been driven under automation. |
| R8 | The Edge test matrix (25 checks) is smaller than Robotics (48). |

Full detail: `KNOWN-LIMITATIONS.md`.

---

## 9. Licence

Aether-EdgeOS is licensed under the **Apache License, Version 2.0**
(`LICENSE`, unmodified text).

Third-party attribution is in `NOTICE`. Each component's licence text ships
inside every image under `/usr/share/licenses/aether-edgeos/` and is mirrored per
edition in `licenses/`.

**Copyright holder:** Lei Meng (individual).

Copyright © 2026 Lei Meng. All rights reserved.

---

## 10. GPL source availability

BusyBox and the Linux kernel are GPL-2.0. Their complete corresponding source
ships in `source/`:

| Item | File |
|---|---|
| BusyBox 1.37.0 | `source/busybox-1.37.0.tar.bz2` |
| 14 Buildroot patches applied to BusyBox | `source/patches/` |
| Linux 6.18.66 (unmodified) | `source/linux-6.18.66.tar.xz` |
| Build configurations | `source/busybox.config`, `source/linux.config` |

Checksums and rebuild instructions: `SOURCE-MANIFEST.txt`, `SOURCE-OFFER.txt`.

---

## 11. Publication status

**Published.** This is the formal `0.1.0` release.

| Item | Value |
|---|---|
| Release tag | `v0.1.0` |
| Distribution | GitHub Release of the Aether-EdgeOS repository |
| Copyright holder | Lei Meng |
| Copyright statement | Copyright © 2026 Lei Meng. All rights reserved. |
| Assets | the six images, the GPL source archives and patches, `SHA256SUMS` |

Download and verify before use:

```bash
sha256sum -c SHA256SUMS
```

Every line must report `OK`. Do not boot an image that fails verification.

---

## 12. Hardware verification status (mandatory statement)

**本版本仅完成 QEMU ARM64 TCG 软件模拟验证，尚未完成实体 ARM64 硬件验收，不代表真实
SoC 的网络、存储、中断及硬件兼容性已经验证。**

This version has only been verified under QEMU ARM64 TCG software emulation.
Physical ARM64 hardware acceptance has not been completed, and it does not
represent that real SoC networking, storage, interrupt handling or hardware
compatibility has been verified.

The eight known limitations (R0-R8) remain open and are listed in
`KNOWN-LIMITATIONS.md`. None has been closed by this release.
