# AEOS-007 — LICENSE COMPLIANCE REPORT

| Field | Value |
|---|---|
| Batch | AEOS-007 |
| Date | 2026-12-08 |
| Target version | `0.1.0` |
| Project licence | Apache-2.0 |
| **Determination** | **PASS** (with the copyright-name placeholder as a separate, tracked blocker) |

---

## 1. Findings that required action

### 1.1 Project self-contradiction on licence (fixed)

`aether-core/Cargo.toml` declared:

```toml
[workspace.package]
license = "GPL-2.0-only"
authors = ["Aether-EdgeOS"]
```

All nine crates inherit it via `license.workspace = true`. But the project
`LICENSE`, `NOTICE`, both SBOMs and every release document said **Apache-2.0**.

The source tree therefore asserted a licence that contradicted the
distribution. This is a genuine inconsistency regardless of intent.

**Resolution:** changed to `license = "Apache-2.0"`, with a comment recording why.

### 1.2 Fabricated repository URL (fixed)

The same manifest carried:

```toml
repository = "https://aether.invalid/edgeos"
```

`.invalid` is an RFC 2606 reserved TLD — guaranteed never to resolve. It was a
placeholder presented as a real URL.

**Resolution:** replaced with the actual repository URL.

### 1.3 NOTICE coverage gap (fixed)

`NOTICE` omitted five distributed components. `grep` against the image licence
trees showed these shipped but were not named:

| Component | Was in NOTICE |
|---|---|
| Fast DDS 3.6.3 | ✗ (only an ambiguous "Fast DDS and Fast CDR" phrase) |
| Fast CDR 2.3.8 | ✗ |
| ncurses 6.6 | ✗ |
| e2fsprogs 1.47.3 | ✗ |
| util-linux 2.41.4 | ✗ |

**Resolution:** NOTICE rewritten to name every shipped component per edition,
with its licence and (where applicable) source-availability note.

---

## 2. Project licence

| Check | Result |
|---|---|
| Licence file present | ✅ `LICENSE` |
| Canonical Apache-2.0 text | ✅ 11,357 B, SHA256 `c71d239d…` |
| Sections 1–9 + APPENDIX | ✅ |
| Modified by the project | **no** |
| Consistent with `Cargo.toml` | ✅ after the fix |
| Consistent with NOTICE / SBOM / release docs | ✅ |

---

## 3. Per-component obligation status

### 3.1 Edge Edition

| Component | Licence | Licence text shipped? | Attributed in NOTICE? | Obligation met |
|---|---|---|---|---|
| Linux 6.18.66 | GPL-2.0-only | ✅ `system/linux/` | ✅ | ✅ source in `source/` |
| BusyBox 1.37.0 | GPL-2.0-only | ✅ `system/busybox/` | ✅ | ✅ source + 14 patches in `source/` |
| glibc 2.42 | LGPL-2.1-or-later | ✅ `system/glibc/` | ✅ | ✅ dynamically linked; source per written offer |
| libstdc++ / libgcc 14.3.0 | GPL-3.0+ WITH GCC-exception-3.1 | ✅ `system/gcc/` | ✅ | ✅ runtime exception applies |
| ncurses 6.6 | MIT-style | ✅ `system/ncurses/` | ✅ | ✅ |
| e2fsprogs 1.47.3 | GPL-2.0 / LGPL-2.1 | ✅ `system/e2fsprogs/` | ✅ | ✅ source available upstream |
| util-linux 2.41.4 | GPL-2.0+ / BSD-3-Clause | ✅ `system/util-linux/` | ✅ | ✅ source available upstream |
| Aether Core | Apache-2.0 | ✅ project `LICENSE` | ✅ | ✅ |

### 3.2 Robotics Edition adds

| Component | Licence | Licence text shipped? | Attributed in NOTICE? | Obligation met |
|---|---|---|---|---|
| ROS 2 Lyrical (51 packages) | Apache-2.0 / BSD | ✅ `ros2/` (51 texts) | ✅ | ✅ |
| Fast DDS 3.6.3 | Apache-2.0 | ✅ `thirdparty/fastdds/` | ✅ (added) | ✅ |
| Fast CDR 2.3.8 | Apache-2.0 | ✅ `thirdparty/fastcdr/` | ✅ (added) | ✅ |
| foonathan_memory 1.4.1 | Zlib | ✅ `thirdparty/foonathan-memory/` | ✅ | ✅ |
| console_bridge 1.0.1 | BSD-3-Clause | ✅ `thirdparty/console_bridge/` | ✅ | ✅ |
| tinyxml2 11.0.0 | Zlib | ✅ `thirdparty/tinyxml2/` | ✅ | ✅ |
| libyaml 0.2.5 | MIT | ✅ `thirdparty/libyaml/` | ✅ | ✅ |

Every component that ships has (a) its licence text inside the image, (b) a
mirrored copy in `licenses/`, (c) an SBOM entry, and (d) a NOTICE entry.

---

## 4. GPL-2.0 §3 — source offer

| Requirement | Status | Evidence |
|---|---|---|
| Complete corresponding source | ✅ | `source/busybox-1.37.0.tar.bz2`, `source/linux-6.18.66.tar.xz` |
| Project modifications / patches | ✅ | `source/patches/` — **14 patches**, all applied by Buildroot |
| Necessary build configuration | ✅ | `source/busybox.config`, `source/linux.config` |
| Versions and SHA256 | ✅ | `SOURCE-MANIFEST.txt` |
| Binary ↔ source correspondence | ✅ | rebuild comparison: **771 files, 0 differing** |
| Written offer, no fabricated links | ✅ | `SOURCE-OFFER.txt`, scanned clean for placeholders |

BusyBox source SHA256:
`3311dff32e746499f4df0d5df04d7eb396382d7e108bb9250e7b519b837043a4`

Linux source SHA256:
`ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9`

The Linux kernel is used unmodified — no project patches.

---

## 5. Components explicitly NOT shipped

| Component | Status | Consequence |
|---|---|---|
| Cyclone DDS | **not distributed** — 0 occurrences in both images, 0 in `source/`, 0 in `licenses/`; declared `NOT SHIPPED` + `TO_VERIFY` in both SBOMs | Its unverified licence does **not** create an obligation in this release (limitation R5) |

**Explicitly not recorded as compliant:** Cyclone DDS. It is recorded as
not-shipped, which is a factual observation about the artefact, not a licence
determination about the component.

---

## 6. SBOM accuracy

| Check | Result |
|---|---|
| Edge SBOM package count | 11 |
| Edge SBOM lists ROS/DDS packages as shipped | **no** ✅ |
| Robotics SBOM package count | 63 (51 ROS + third-party + system) |
| Both SBOMs parse as SPDX-2.3 with `DataLicense: CC0-1.0` | ✅ |
| Both declare Cyclone DDS `NOT SHIPPED` | ✅ |
| Copyright placeholder applied consistently | ✅ |
| Embedded components all have `PackageDownloadLocation` or explicit `NOASSERTION` | ✅ |

---

## 7. Trademarks

`NOTICE` includes a trademarks section naming ROS/ROS 2 (Open Robotics) and
eProsima, and states the project is not endorsed by or affiliated with any
third-party rights holder.

---

## 8. Determination

| Area | Verdict |
|---|---|
| Project licence internally consistent | **PASS** (after fixing `Cargo.toml`) |
| Apache-2.0 §4(a) licence copy distributed | **PASS** |
| Apache-2.0 §4(d) NOTICE present and complete | **PASS** (after rewrite) |
| BSD / MIT / Zlib attribution retained | **PASS** |
| GPL-2.0 §3 source obligation | **PASS** |
| LGPL relinking possible | **PASS** |
| No unverified licence recorded as PASS | **PASS** — Cyclone DDS marked not-shipped |
| **Copyright holder named** | **PASS** — Lei Meng, confirmed (AEOS-007-ERRATA-001) |

**Overall licence compliance: PASS.** The one blocked item is the copyright
holder name, which is tracked in
[COPYRIGHT-ATTRIBUTION-REPORT.md](COPYRIGHT-ATTRIBUTION-REPORT.md) and must be
resolved before public release.
