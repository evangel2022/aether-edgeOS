# Aether-EdgeOS 0.1.0-rc2 — Release Checklist

Version: `0.1.0-rc2`  ·  Frozen: 2026-12-08  ·  Batch: AEOS-006

Legend: ✅ done and verified · ⚠️ done with a stated reservation · ❌ not done

---

## A. Delivery artefacts

| # | Item | Status | Evidence |
|---|---|---|---|
| A1 | Edge image present (Image, rootfs.ext2, rootfs.tar) | ✅ | `RELEASE-MANIFEST.md` §1.1 |
| A2 | Robotics image present | ✅ | §1.2 |
| A3 | All SHA256 recomputed from actual files | ✅ | `SHA256SUMS` |
| A4 | GPL source archives present | ✅ | `source/busybox-1.37.0.tar.bz2`, `source/linux-6.18.66.tar.xz` |
| A5 | All 14 BusyBox patches present | ✅ | `source/patches/` |
| A6 | Source + patches reproduce the compiled tree | ✅ | 771 files compared, 0 differ |
| A7 | Build configurations shipped | ✅ | `source/busybox.config`, `source/linux.config` |
| A8 | LICENSE, NOTICE, LICENSE-COMPLIANCE | ✅ | root of this directory |
| A9 | SPDX SBOM per edition | ✅ | `sbom/` (11 Edge, 63 Robotics packages) |
| A10 | SOURCE-OFFER, SOURCE-MANIFEST, BUILD-MANIFEST | ✅ | this directory |
| A11 | No placeholder / fabricated URLs | ✅ | scan found 0 markers |
| A12 | SHA256SUMS covers every file | ✅ | entries == file count |

## B. Distribution boundary

| # | Item | Status | Evidence |
|---|---|---|---|
| B1 | Edge contains no ROS 2 | ✅ | 0 entries under `/opt/ros`, no `ros` user, no `ros-runtime` |
| B2 | Edge contains no DDS libraries | ✅ | 0 `fastdds`/`fastcdr`/`foonathan`/`console_bridge`/`tinyxml`/`libyaml` |
| B3 | Robotics ROS closure identified | ✅ | 51 packages, 100 libs |
| B4 | Cyclone DDS not distributed anywhere | ✅ | 0 occurrences in images, source, licences |
| B5 | Third-party licences match shipped content | ✅ | each shipped lib has its licence text; SBOM lists them |
| B6 | No unverified licence recorded as PASS | ✅ | Cyclone DDS marked `NOT SHIPPED` + `TO_VERIFY` |

## C. Security

| # | Item | Status | Evidence |
|---|---|---|---|
| C1 | No credentials in the delivery package | ✅ | path scan + content scan vs real password |
| C2 | No credentials in Git history | ✅ | every commit, every blob scanned |
| C3 | No passwords/keys/tokens inside the images | ✅ | `/etc/shadow` hashed; no plaintext |
| C4 | `.gitignore` blocks credentials and build caches | ✅ | `git check-ignore` verified |
| C5 | Build-log redaction still effective | ✅ | `root-credential.sh --selftest` PASS |
| C6 | No personal data (username/email/hostname) | ✅ | only workspace dir names, see R6 |
| C7 | Remote URL carries no credentials | ✅ | no `@` in URL |

## D. Version freeze

| # | Item | Status | Evidence |
|---|---|---|---|
| D1 | Version number fixed | ✅ | `0.1.0-rc2` |
| D2 | Per-edition file names | ✅ | `images/{edge,robotics}/` |
| D3 | Per-edition SHA256 and sizes | ✅ | `RELEASE-MANIFEST.md` |
| D4 | Source version recorded | ✅ | BusyBox 1.37.0 + 14 patches, Linux 6.18.66 |
| D5 | Buildroot / Linux / BusyBox / Rust / ROS versions | ✅ | §2 of manifest |
| D6 | Build environment recorded | ✅ | §3 of manifest |
| D7 | Licence material index | ✅ | §4 of manifest |
| D8 | Test report index | ✅ | §5 of manifest |
| D9 | Freeze rule stated (no overwrite; new RC on change) | ✅ | §7 of manifest |
| D10 | rc1 preserved, not deleted or modified | ✅ | rc1 `SHA256SUMS` still verifies |

## E. Testing

| # | Item | Status | Evidence |
|---|---|---|---|
| E1 | Edge rc2 boots and Core runs | ✅ | 25/25 in `D-edge-rc2-test.log` |
| E2 | Edge has no ROS/DDS | ✅ | same log, section B |
| E3 | Robotics matrices | ⚠️ | 47/48 + 3/3 re-test; 1 threshold defect documented |
| E4 | Non-root ROS pub/sub | ✅ | TX=5 RX=5 |
| E5 | Environment from framework, not script | ✅ | test script contains 0 `export` |
| E6 | CPU / memory / fault isolation | ✅ | throttling and accounting observed |
| E7 | Physical ARM64 validation | ❌ | **NOT DONE — limitation R0** |

## F. Git

| # | Item | Status |
|---|---|---|
| F1 | Repository Private and unchanged | ✅ |
| F2 | No force push / history rewrite | ✅ |
| F3 | No tags or branches deleted | ✅ |
| F4 | Commit and push recorded | ✅ |

---

## Result

- Delivery completeness: **PASS**
- Licence compliance: **PASS**
- Security scan: **PASS**
- Version freeze: **PASS**
- Git delivery: **PASS**
- Physical hardware validation: **NOT DONE (R0)**

Overall: **PASS_WITH_RESERVATIONS**
