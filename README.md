![Aether-EdgeOS banner — ARM64 edge operating system](docs/images/aether-edgeos-banner.png)

# Aether-EdgeOS

> An AArch64 operating system for edge computing and robotics.
> Small, fast to respond, and modular by design.

**Version:** `0.1.0` — published (tag `v0.1.0`)
**Licence:** Apache-2.0
**Copyright:** Lei Meng

[中文说明](README.zh-CN.md)

---

## ⚠️ Verification status — read this first

> **This version has only been verified under QEMU ARM64 TCG software
> emulation. Physical ARM64 hardware acceptance has not been completed, and it
> does not represent that real SoC networking, storage, interrupt handling or
> hardware compatibility has been verified.**

Every test result referenced in these documents comes from a QEMU `virt` machine
running TCG (software CPU emulation). Performance figures from QEMU are not
representative of real hardware. See [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md).

---

## What it is

Aether-EdgeOS is a minimal AArch64 Linux system built with Buildroot. It provides
its own system daemon (**Aether Core**) and terminal UI, and boots in a few
seconds on constrained hardware targets.

It ships in **two editions** that differ only in whether the ROS 2 runtime is
present.

### Edge Edition

The smallest useful system. Boots straight into Aether Core with no robotics
stack at all.

Contains: `aetherd` (Aether Core daemon), `aether-tui`, BusyBox 1.37.0,
glibc 2.42, ncurses, e2fsprogs, util-linux, Linux 6.18.66.

**Does not contain** ROS 2, DDS libraries, or anything from the robotics stack.
This is verified in the release gate, not merely stated.

### Robotics Edition

Edge Edition plus a complete ROS 2 runtime.

Adds: ROS 2 **Lyrical Luth** (51 packages), **Fast DDS 3.6.3**,
**Fast CDR 2.3.8**, `rmw_fastrtps_cpp`, and a non-root ROS runtime with
enforced resource limits.

ROS nodes run as an unprivileged account (`ros`, uid 1000), inside a cgroup v2
subtree with CPU, memory and process-count limits.

---

### 📬 Contact the Author

**Author:** Lei Meng

**Email:** [evangel2022@163.com](mailto:evangel2022@163.com)

For project collaboration, technical discussions, bug reports, and other inquiries, please feel free to contact me by email.

---

## System architecture

Both editions share one base: no bootloader in the image (QEMU loads the kernel directly), Linux 6.18.66, the same root filesystem libraries, and the same Aether Core. Robotics adds the ROS 2 stack and a resource-limited cgroup.

![Aether-EdgeOS system architecture: boot, kernel, root filesystem, system services and applications, shown side by side for the Edge and Robotics editions](docs/images/aether-edgeos-architecture.png)

Components that are **not** included are labelled as such in the diagram. `NOT INCLUDED` does not mean planned — it means absent from the shipped images.

---

## Virtual-First positioning

Aether-EdgeOS is developed **virtual-first**: the QEMU `virt` machine is the
reference platform, and every release is validated there before any hardware
claim is made.

Why this matters:

1. **Reproducibility.** A QEMU target is identical for everyone. Two developers
   building the same commit get the same boot behaviour, so a failure can be
   reproduced exactly.
2. **Determinism.** Bugs are separated from board-specific quirks. If something
   fails on `virt`, it is an OS bug, not a driver bug.
3. **CI-friendly.** The whole test matrix runs headless in a container.
4. **Honest boundaries.** Because the reference platform is virtual, the project
   states plainly what virtual validation does and does not prove — rather than
   implying hardware support it has not earned.

**What virtual-first does NOT claim:** that the software runs on any particular
board. Bringing up a physical SoC still requires driver work, performance
measurement, thermal characterisation and long-duration testing.

---

## Quick start

You need QEMU with AArch64 support and a released image.

```bash
# 1. verify the images before you boot them
cd release/0.1.0-rc2
sha256sum -c SHA256SUMS

# 2. boot the Edge edition
qemu-system-aarch64 \
  -M virt -cpu cortex-a53 -accel tcg,thread=multi \
  -smp 2 -m 1024M \
  -kernel images/edge/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000" \
  -drive file=images/edge/rootfs.ext2,if=none,format=raw,id=hd0 \
  -device virtio-blk-device,drive=hd0 \
  -nographic
```

Log in as `root`. Exit QEMU with `Ctrl-A` then `X`.

For the Robotics edition use `images/robotics/Image` and
`images/robotics/rootfs.ext2`, and allow more memory (`-m 2048M` recommended for
the ROS 2 stack).

**Copy the rootfs before booting** if you want to keep a pristine image — QEMU
writes to the disk.

Full instructions: [INSTALL.md](INSTALL.md).

---

## Verified under QEMU (TCG)

The screenshot below is the **verbatim serial console** of a real boot of the published 0.1.0 Edge image under QEMU ARM64 TCG. It is a capture, not an illustration: every line is output the guest actually printed.

![QEMU ARM64 TCG boot of the Aether-EdgeOS 0.1.0 Edge image: init services start, aetherd runs, Linux 6.18.66 is reported, and /opt/ros is absent as expected for the Edge edition](docs/images/aether-edgeos-qemu-boot.png)

QEMU ARM64 TCG — Software Emulation. No physical ARM64 hardware was used.

---

## Documentation

| Document | Contents |
|---|---|
| [INSTALL.md](INSTALL.md) | Boot the images, verify checksums, troubleshoot |
| [BUILDING.md](BUILDING.md) | Reproducible build from source |
| [ARCHITECTURE.md](ARCHITECTURE.md) | System design, editions, IPC and isolation model |
| [RELEASE-NOTES.md](RELEASE-NOTES.md) | What is in this release, and what changed |
| [KNOWN-LIMITATIONS.md](KNOWN-LIMITATIONS.md) | **Everything not yet proven** |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to contribute |
| [SECURITY.md](SECURITY.md) | Reporting vulnerabilities |

---

## Release contents

Each release package contains:

```
images/edge/            Image, rootfs.ext2, rootfs.tar
images/robotics/        Image, rootfs.ext2, rootfs.tar
licenses/               per-edition third-party licence texts
sbom/                   SPDX 2.3 SBOM, one per edition
source/                 BusyBox + Linux source, patch series, build configs
LICENSE                 Apache-2.0
NOTICE                  third-party attribution
LICENSE-COMPLIANCE      how each licence obligation is met
SOURCE-OFFER            GPL-2.0 written offer of source
SOURCE-MANIFEST         source archive and patch checksums
BUILD-MANIFEST          toolchain and configuration hashes
RELEASE-MANIFEST        **frozen** list of images with SHA256
SHA256SUMS              checksums for every file above
```

---

## Source code and GPL compliance

BusyBox and the Linux kernel ship under GPL-2.0, so their complete
corresponding source ships with the release.

| Item | Location |
|---|---|
| BusyBox 1.37.0 source | `source/busybox-1.37.0.tar.bz2` |
| 14 Buildroot patches applied to BusyBox | `source/patches/` |
| Linux 6.18.66 source | `source/linux-6.18.66.tar.xz` |
| Build configurations | `source/busybox.config`, `source/linux.config` |
| Checksums and rebuild steps | `SOURCE-MANIFEST.txt`, `SOURCE-OFFER.txt` |

The Linux kernel is used unmodified — no project patches are applied.

The shipped source was verified to reproduce the compiled tree exactly by
rebuilding it and comparing 771 files byte-for-byte (0 differences). That
verification is recorded in the release documentation.

---

## Licence

Aether-EdgeOS is licensed under the **Apache License, Version 2.0**. See
[LICENSE](LICENSE) for the unmodified licence text.

Third-party attribution is in [NOTICE](NOTICE). Per-component licence texts ship
inside each image under `/usr/share/licenses/aether-edgeos/` and are mirrored in
the release package.

**Copyright holder:** an individual, name pending confirmation.
`Copyright © 2026 Lei Meng. All rights reserved.`

---

## Project status

| | |
|---|---|
| Version | `0.1.0-rc2` frozen |
| Maturity | Release candidate; not production-ready |
| Hardware validation | **Not done** — QEMU TCG only |
| Test matrix (Robotics) | 48 checks + 3 re-tests |
| Test matrix (Edge) | 25 checks |
| Known limitations | 8 open, documented in KNOWN-LIMITATIONS.md |

This is an early release candidate. It is published so the work can be reviewed
and reproduced, not as a production drop-in.
