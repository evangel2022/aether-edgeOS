# AEOS-006 — RELEASE MANIFEST (0.1.0-rc2, frozen)

| Field | Value |
|---|---|
| Product | Aether-EdgeOS |
| **Frozen version** | **`0.1.0-rc2`** |
| Freeze date | 2026-12-08 |
| Freeze batch | AEOS-006 |
| Supersedes | `0.1.0-rc1` (defective — see §6) |
| Target | AArch64 (ARM64), QEMU `virt` machine |
| Verification environment | **QEMU ARM64 virt / TCG software emulation** |

> Every SHA256 below was **recomputed from the actual files** during AEOS-006.
> None is copied from a task brief.

---

## 1. Images

### 1.1 Edge Edition

| Field | Value |
|---|---|
| Version | `0.1.0-rc2` |
| Edition | Edge (no ROS 2 runtime) |
| Kernel | Linux 6.18.66 |
| Build | rebuilt in AEOS-006 (DDS removed) |

| File | Size (bytes) | SHA256 |
|---|---|---|
| `images/edge/Image` | 13,505,024 | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| `images/edge/rootfs.ext2` | 134,217,728 | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| `images/edge/rootfs.tar` | 15,994,880 | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |

### 1.2 Robotics Edition

| Field | Value |
|---|---|
| Version | `0.1.0-rc2` |
| Edition | Robotics (Edge + ROS 2 Lyrical) |
| Kernel | Linux 6.18.66 |
| Build | **unchanged from rc1** — carried forward byte-for-byte |

| File | Size (bytes) | SHA256 |
|---|---|---|
| `images/robotics/Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `images/robotics/rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `images/robotics/rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

---

## 2. Build system versions

| Component | Version |
|---|---|
| Buildroot | 2026.02.3 |
| Linux kernel | 6.18.66 |
| BusyBox | 1.37.0 |
| glibc | 2.42 |
| Cross GCC | 14.3.0 |
| Binutils | 2.44 |
| Rust (host) | 1.100.1 (20ddd0171 2026-11-25) |
| Cargo | 1.100.1 (3acc79c0c 2026-11-05) |
| ROS 2 | Lyrical Luth (51 packages) |
| Fast DDS | 3.6.3 |
| Fast CDR | 2.3.8 |
| foonathan_memory | vendor-1.4.1 |
| RMW | `rmw_fastrtps_cpp` |

### 2.1 Corresponding source version

| Item | Value |
|---|---|
| BusyBox source | `0.1.0-rc2/source/busybox-1.37.0.tar.bz2` |
| Linux source | `0.1.0-rc2/source/linux-6.18.66.tar.xz` |
| BusyBox patches applied | 14 (all shipped) |
| Project source | `main` branch of the Private repository |

---

## 3. Build environment

| Field | Value |
|---|---|
| Host | WSL2 Ubuntu-20.04, x86_64 |
| Kernel | Linux 6.18.58.1-microsoft-standard-WSL2 |
| Workspace (Edge rc2) | `/root/aeos-006-rc2-edge` (native ext4) |
| Workspace (Robotics) | `/root/aeos-005-rc-robotics` (native ext4) |
| Build entry point | `scripts/build.sh --reconfigure` |
| Redaction | `aeos_run_redacted`, self-test PASS before each build |
| Network | pre-populated Buildroot download cache only |

---

## 4. Licence material index

| Item | Path | SHA256 |
|---|---|---|
| Project licence (Apache-2.0) | `LICENSE` | *see SHA256SUMS* |
| Attribution notice | `NOTICE` | *see SHA256SUMS* |
| Compliance statement | `LICENSE-COMPLIANCE.txt` | *see SHA256SUMS* |
| Edge licence tree | `licenses/edge/` | 11 files |
| Robotics licence tree | `licenses/robotics/` | 68 files (51 ROS packages) |
| Edge SPDX SBOM | `sbom/aether-edgeos-0.1.0-rc2-edge.spdx` | 11 packages |
| Robotics SPDX SBOM | `sbom/aether-edgeos-0.1.0-rc2-robotics.spdx` | 63 packages |
| GPL written offer | `SOURCE-OFFER.txt` | *see SHA256SUMS* |
| Source manifest | `SOURCE-MANIFEST.txt` | *see SHA256SUMS* |

---

## 5. Test report index

| Report | Location |
|---|---|
| RC decision (AEOS-005) | `docs/aeos-005/AEOS-005-BATCH2-RC-DECISION.md` |
| Test matrix (AEOS-005) | `docs/aeos-005/AEOS-005-BATCH2-test-matrix.md` |
| Build report (AEOS-005) | `docs/aeos-005/AEOS-005-BATCH2-build-report.md` |
| GPL source verification | `docs/aeos-005/AEOS-005-BATCH2-gpl-source-verification.md` |
| ERRATA-001 linkage | `docs/aeos-005/AEOS-005-BATCH2-errata-linkage.md` |
| **AEOS-006 verification (this batch)** | `docs/aeos-006/` |
| **Edge rc2 regression** | `work/aeos-006/evidence/D-edge-rc2-test.log` |

---

## 6. Relationship to rc1

`0.1.0-rc1` is **superseded and not releasable**. It is retained on disk for
audit purposes only.

| Defect found in rc1 | Detail |
|---|---|
| Edge shipped 11.1 MB of DDS libraries | `libfastdds`, `libfastcdr`, `libfoonathan_memory`, `libconsole_bridge`, `libtinyxml2` were present in the Edge image although nothing linked them |
| Those libraries were undeclared | Absent from the rc1 Edge SBOM and from the Edge NOTICE inside the image |
| Contradicted the edition boundary | Documentation states Edge has no ROS 2; DDS is part of the ROS 2 transport stack |

Resolution: the six package selections were removed from the Edge defconfig,
the Edge image was rebuilt (`0.1.0-rc2`), and the Edge SBOM was regenerated
from the actual image contents. Robotics was unaffected and is carried forward
byte-identically.

---

## 7. Freeze rules

After this manifest is committed:

- **The images must not be overwritten.** Any change requires a new RC number
  (`0.1.0-rc3`, …).
- The SHA256 values in this file and in `SHA256SUMS` are the authoritative
  identifiers of this release.
- `release/0.1.0-rc1/` and `release/0.1.0-rc2/` are both retained; neither is
  to be deleted or rewritten.
