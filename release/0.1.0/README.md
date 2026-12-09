# Aether-EdgeOS 0.1.0 — Release Package

| | |
|---|---|
| Version | `0.1.0` |
| Frozen from | `0.1.0-rc2` (byte-identical images) |
| Editions | Edge (no ROS 2), Robotics (Edge + ROS 2 Lyrical) |
| Target | AArch64 / QEMU `virt` |
| Licence | Apache-2.0 |
| Copyright | Lei Meng — see below |

> **Verification status:** This version has only been verified under QEMU ARM64
> TCG software emulation. Physical ARM64 hardware acceptance has not been
> completed, and it does not represent that real SoC networking, storage,
> interrupt handling or hardware compatibility has been verified.

---

## Verify first

```bash
sha256sum -c SHA256SUMS
```

Every line must report `OK`. Do not boot an image that fails verification.

---

## Contents

| Path | What it is |
|---|---|
| `images/edge/` | Edge kernel + rootfs |
| `images/robotics/` | Robotics kernel + rootfs |
| `licenses/` | per-edition third-party licence texts |
| `sbom/` | SPDX 2.3 SBOM, one per edition |
| `source/` | BusyBox + Linux source, 14 patches, build configs |
| `LICENSE` | Apache-2.0 (unmodified text) |
| `NOTICE` | third-party attribution |
| `LICENSE-COMPLIANCE.txt` | how each licence obligation is met |
| `SOURCE-OFFER.txt` | GPL-2.0 written offer of source |
| `SOURCE-MANIFEST.txt` | source archives and patch checksums |
| `BUILD-MANIFEST.txt` | toolchain and configuration hashes |
| `RELEASE-NOTES.md` | what is in this release |
| `KNOWN-LIMITATIONS.md` | everything not yet proven |
| `RELEASE-MANIFEST.md` | frozen image list with SHA256 |
| `RELEASE-CHECKLIST.md` | release gate record |
| `FINAL-GO-NO-GO.md` | release decision |
| `SHA256SUMS` | checksums for every file here |

---

## Boot it

```bash
cp images/edge/rootfs.ext2 /tmp/edge.ext2

qemu-system-aarch64 -M virt -cpu cortex-a53 -accel tcg,thread=multi \
  -smp 2 -m 1024M \
  -kernel images/edge/Image \
  -append "root=/dev/vda rootwait rw console=ttyAMA0,115200 earlycon=pl011,0x9000000" \
  -drive file=/tmp/edge.ext2,if=none,format=raw,id=hd0 \
  -device virtio-blk-device,drive=hd0 \
  -nographic
```

Log in as `root`. Exit with `Ctrl-A` then `X`.

For Robotics use `images/robotics/*` and `-m 2048M`.

Full instructions are in the repository: `INSTALL.md`, `BUILDING.md`,
`ARCHITECTURE.md`.

---

## Licence summary

Project: Apache-2.0. GPL-2.0 components (BusyBox, Linux) ship with complete
corresponding source in `source/`. See `SOURCE-OFFER.txt`.

---

## Licence

Aether-EdgeOS is licensed under the **Apache License, Version 2.0** (`LICENSE`, unmodified text).

Copyright © 2026 Lei Meng. All rights reserved.

Third-party attribution is in `NOTICE`. GPL-2.0 source is provided per `SOURCE-OFFER.txt`.

**Publication status:** published. This package is the formal `0.1.0` release,
distributed through the project's GitHub Release, tagged `v0.1.0`.

---

## Verification status

This version has only been verified under QEMU ARM64 TCG software emulation.
Physical ARM64 hardware acceptance has not been completed, and it does not
represent that real SoC networking, storage, interrupt handling or hardware
compatibility has been verified.

See `KNOWN-LIMITATIONS.md` for the complete list of open limitations (R0-R8).
