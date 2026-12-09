# AEOS-007-ERRATA-001 — RELEASE PACKAGE VERIFICATION

| Field | Value |
|---|---|
| Errata | AEOS-007-ERRATA-001 |
| Date | 2026-12-09 |
| Package | `release/0.1.0/` |
| **Determination** | **PASS — package consistent and fully verified** |

---

## 1. What changed in the package

Only documents and checksums changed. **No image was touched.**

| Changed in `release/0.1.0/` | Why |
|---|---|
| `NOTICE` | copyright statement substituted |
| `README.md` | copyright line, plus the full unified statement in a Licence section |
| `RELEASE-NOTES.md` | copyright line and the stale "name pending" sentence |
| `sbom/aether-edgeos-0.1.0-edge.spdx` | `PackageSupplier` / `PackageCopyrightText` |
| `sbom/aether-edgeos-0.1.0-robotics.spdx` | same |
| `SHA256SUMS` | regenerated after the above |

| **NOT** changed | Evidence |
|---|---|
| `images/edge/*`, `images/robotics/*` (6 files) | byte-identical to frozen rc2, verified by `cmp` |
| `LICENSE` | unchanged, SHA256 `c71d239d…` |
| `licenses/` (79 files) | unchanged |
| `source/` (19 files, incl. 2 archives + 14 patches) | unchanged |
| `LICENSE-COMPLIANCE.txt`, `SOURCE-OFFER.txt`, `SOURCE-MANIFEST.txt`, `BUILD-MANIFEST.txt`, `KNOWN-LIMITATIONS.md` | unchanged |

---

## 2. Checksums

| Item | Value |
|---|---|
| Files in `SHA256SUMS` | **115** |
| Files on disk (excluding `SHA256SUMS`) | **115** |
| Verification | **115 OK / 0 failed** |
| `SHA256SUMS` own SHA256 | `0739b7bd98b90fd87f80220797d88116d0969679d3d33a62a8e6069ed3e42fff` |

Previous value before this errata was
`d4ce0e4f2eb0da92eb0bbbaf299e0b1d43c3f4fe9975e90231323bcd8c429409` — it changed
because five documents were edited, as expected.

---

## 3. Image integrity

The six images must remain the frozen rc2 binaries.

| Edition | File | SHA256 |
|---|---|---|
| Edge | `Image` | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| Edge | `rootfs.ext2` | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| Edge | `rootfs.tar` | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |
| Robotics | `Image` | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| Robotics | `rootfs.ext2` | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| Robotics | `rootfs.tar` | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

Identical to `release/0.1.0-rc2/images/`, verified by `cmp`.

---

## 4. SBOM consistency with the final attribution

| Check | Edge | Robotics |
|---|---|---|
| `PackageSupplier` | `Person: Lei Meng` | `Person: Lei Meng` |
| `PackageCopyrightText` on the project package | `Copyright © 2026 Lei Meng. All rights reserved.` | same |
| Third-party packages | `NOASSERTION` (unchanged) | `NOASSERTION` (unchanged) |
| Package count | 11 | 63 |
| Declares Cyclone DDS not shipped | ✅ | ✅ |
| SPDX version | 2.3 | 2.3 |

The project's own entry is attributed to Lei Meng; every third-party entry is
left as `NOASSERTION`, which is correct — their holders are given in `NOTICE`
and in the per-component licence texts.

---

## 5. GPL source material unchanged

| Item | Value | Status |
|---|---|---|
| `busybox-1.37.0.tar.bz2` | `3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4` | unchanged |
| `linux-6.18.66.tar.xz` | `ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9` | unchanged |
| BusyBox patches | **14** | unchanged |
| `busybox.config` / `linux.config` | unchanged | — |
| `SOURCE-OFFER.txt` / `SOURCE-MANIFEST.txt` | unchanged | — |

Hashes match the values recorded in `SOURCE-MANIFEST.txt`.

---

## 6. Mandatory disclaimers and limitations

| Item | Status |
|---|---|
| QEMU TCG disclaimer in all 7 hardware-relevant documents | ✅ asserted by gate C10 |
| Disclaimer in `README.md`, `README.zh-CN.md` | ✅ |
| Disclaimer in `INSTALL.md`, `BUILDING.md`, `ARCHITECTURE.md`, `SECURITY.md`, `CONTRIBUTING.md` | ✅ |
| Disclaimer in `release/0.1.0/README.md`, `RELEASE-NOTES.md`, `KNOWN-LIMITATIONS.md` | ✅ |
| R0–R8 present verbatim in `KNOWN-LIMITATIONS.md` | ✅ asserted by gate C11 |
| No limitation reworded as resolved | ✅ |

The mandatory statement, kept verbatim:

> This version has only been verified under QEMU ARM64 TCG software emulation.
> Physical ARM64 hardware acceptance has not been completed, and it does not
> represent that real SoC networking, storage, interrupt handling or hardware
> compatibility has been verified.

---

## 7. Frozen releases untouched

| Artefact | Files | Own `SHA256SUMS` | Hash snapshot |
|---|---|---|---|
| `release/0.1.0-rc1` | 113 | **113 OK** | identical |
| `release/0.1.0-rc2` | 117 | **117 OK** | identical |

Combined 232 files: hash multiset identical to the pre-change snapshot.

The rc2 SBOMs still carry `Copyright 2026 The Aether-EdgeOS Project`. That is the
**frozen historical state**, deliberately not changed, because rc2 is a frozen
artefact whose integrity record must keep verifying and is not published.

---

## 8. Package contents

```
release/0.1.0/
├── README.md                     package readme
├── RELEASE-NOTES.md              what is in 0.1.0
├── RELEASE-MANIFEST.md           frozen image list with SHA256
├── RELEASE-CHECKLIST.md          release gate record
├── FINAL-GO-NO-GO.md             release decision
├── KNOWN-LIMITATIONS.md          R0-R8
├── LICENSE                       Apache-2.0, unmodified
├── NOTICE                        attribution, Lei Meng + 13 third parties
├── LICENSE-COMPLIANCE.txt        per-obligation status
├── SOURCE-OFFER.txt              GPL-2.0 written offer
├── SOURCE-MANIFEST.txt           source + patch checksums
├── BUILD-MANIFEST.txt            toolchain and config hashes
├── SHA256SUMS                    115 files
├── images/edge/                  Image, rootfs.ext2, rootfs.tar
├── images/robotics/              Image, rootfs.ext2, rootfs.tar
├── licenses/edge/                11 files
├── licenses/robotics/            68 files
├── sbom/                         2 SPDX documents
└── source/                       19 files (archives, 14 patches, 2 configs)
```

---

## 9. Determination

| Check | Result |
|---|---|
| All files verify against `SHA256SUMS` | ✅ 115/115 |
| Images byte-identical to frozen rc2 | ✅ |
| Copyright statement consistent across package | ✅ |
| SBOMs consistent with final attribution | ✅ |
| GPL source and patches unchanged | ✅ |
| Disclaimers and R0–R8 intact | ✅ |
| Frozen rc1/rc2 untouched | ✅ |

### **Release package verification: PASS**
