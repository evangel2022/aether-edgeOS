# AEOS-006 — FINAL GO / NO-GO DECISION

| Field | Value |
|---|---|
| Batch | **AEOS-006** (0.1.0-rc1 finalization) |
| Decision date | 2026-12-08 |
| Superseded candidate | `0.1.0-rc1` — **NO-GO** |
| **Frozen candidate** | **`0.1.0-rc2`** |
| **DECISION** | **PASS_WITH_RESERVATIONS** |

---

## 0. Decision summary

| Area | Verdict |
|---|---|
| Delivery completeness | **PASS** |
| Licence compliance | **PASS** |
| Security scan | **PASS** |
| Version freeze | **PASS** |
| Git delivery | **PASS** |
| Physical ARM64 validation | **NOT DONE — see R0** |

**Overall: PASS_WITH_RESERVATIONS.**

`0.1.0-rc1` was **withheld** (NO-GO) after AEOS-006 verification found a real
defect. `0.1.0-rc2` replaces it and is frozen.

---

## 1. What AEOS-006 found

### 1.1 RC1 was not releasable — the decisive finding

Section A/B verification of the rc1 Edge image found **11.1 MB of DDS
libraries** that should not have been there:

```
/usr/lib/libfastdds.so.3.6.3.0      11,000,192 B
/usr/lib/libfastcdr.so.2.3.8            96,120 B
/usr/lib/libfoonathan_memory-0.7.4.so  251,800 B
/usr/lib/libconsole_bridge.so.1.0
/usr/lib/libtinyxml2.so.11.0.0
/usr/lib/libtinyxml2.so.11.0.0
```

Three independent problems:

| # | Problem | Why it blocks release |
|---|---|---|
| 1 | Nothing in the Edge image links these libraries | 11.1 MB of dead weight (42 % of the rootfs) |
| 2 | They were **absent from the rc1 Edge SPDX SBOM** (6 packages, no DDS) | SBOM did not describe the artefact — a delivery-integrity failure |
| 3 | They were **absent from the Edge NOTICE** and contradict the documented "Edge has no ROS 2" boundary | Edition boundary was false |

The root cause was four package selections in the Edge defconfig that were
inherited from the AEOS-003-C1/C2 ROS work and never removed when the Edge
edition was defined:

```
BR2_PACKAGE_FOONATHAN_MEMORY=y
BR2_PACKAGE_FASTCDR=y
BR2_PACKAGE_CONSOLE_BRIDGE=y
BR2_PACKAGE_FASTDDS=y
```

(`BR2_PACKAGE_LIBYAML=y` and `BR2_PACKAGE_TINYXML2=y` were also inert leftovers.)

### 1.2 A second, smaller finding

`external/board/aether-edgeos/busybox.config` contained **two entries that
could never take effect**:

| Entry | Blocking dependency | Config value |
|---|---|---|
| `CONFIG_FEATURE_PS_WIDE=y` | `!DESKTOP` | `DESKTOP=y` |
| `CONFIG_FEATURE_MODPROBE_BLACKLIST=y` | `!MODPROBE_SMALL` | `MODPROBE_SMALL=y` |

Measured proof that they were inert: rebuilding with them set to `n` produced a
BusyBox binary differing by **only 4 bytes**, and those 4 bytes are the embedded
version timestamp:

```
rc2: BusyBox v1.37.0 (2026-12-08 21:25:10 CST)
rc3: BusyBox v1.37.0 (2026-12-08 21:47:05 CST)
```

They are now annotated and set to `n`, so the shipped config file honestly
describes what was compiled.

---

## 2. Actions taken

| Action | Result |
|---|---|
| Removed six dead package selections from the Edge defconfig | ✅ backed up first, diff recorded |
| Rebuilt the Edge image in a fresh workspace `/root/aeos-006-rc2-edge` | ✅ SUCCESS, 18 min 3 s |
| Regression-tested the rebuilt Edge | ✅ **25/25** |
| Regenerated the Edge SBOM from actual image contents | ✅ 11 packages, no ROS/DDS |
| Carried Robotics forward **byte-identically** | ✅ verified by SHA256 |
| Annotated the two inert busybox.config entries | ✅ rebuilt, 4-byte binary delta proven to be timestamp-only |
| Preserved rc1 (not deleted, not overwritten) | ✅ rc1 `SHA256SUMS` still verifies 113/113 |

### 2.1 Size impact

| | rc1 Edge | rc2 Edge | Δ |
|---|---|---|---|
| `rootfs.tar` | 27,781,120 B | **15,994,880 B** | **−11,786,240 B (−42.4 %)** |
| `Image` | 13,505,024 B | 13,505,024 B | 0 |

---

## 3. Frozen artefacts

### 3.1 Edge Edition — `0.1.0-rc2`

| File | Size (B) | SHA256 |
|---|---|---|
| `images/edge/Image` | 13,505,024 | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| `images/edge/rootfs.ext2` | 134,217,728 | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| `images/edge/rootfs.tar` | 15,994,880 | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |

### 3.2 Robotics Edition — `0.1.0-rc2`

| File | Size (B) | SHA256 |
|---|---|---|
| `images/robotics/Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `images/robotics/rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `images/robotics/rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

### 3.3 Delivery package

| Field | Value |
|---|---|
| Directory | `release/0.1.0-rc2/` |
| Files covered by `SHA256SUMS` | **116** |
| Verification | **116 OK / 0 failed** |
| `SHA256SUMS` own SHA256 | `5979b07f3924820c1b14d0db009d1d39566280e3da2400899830a58065d7344b` |
| Total size | ≈ 491 MB |

---

## 4. Verification evidence

### 4.1 Section A — delivery completeness: PASS

| Check | Result |
|---|---|
| Both editions' images present | ✅ 6 files |
| Release images == build workspace | ✅ byte-identical (cmp) |
| GPL archives present + hashed | ✅ 2 archives |
| BusyBox patch series | ✅ **14/14** |
| Source + patches reproduce compiled tree | ✅ **771 files, 0 differ** |
| Build configs shipped | ✅ `busybox.config`, `linux.config` |
| LICENSE / NOTICE / LICENSE-COMPLIANCE | ✅ Apache-2.0 verified |
| SPDX SBOMs | ✅ Edge 11 pkgs, Robotics 63 pkgs |
| SOURCE-OFFER / SOURCE-MANIFEST / BUILD-MANIFEST | ✅ present |
| Placeholder / fabricated URLs | ✅ **0 markers** |
| `SHA256SUMS` completeness | ✅ entries == file count, 0 missing, 0 extra |

### 4.2 Section B — distribution boundary: PASS

| Check | Result |
|---|---|
| Edge: entries under `/opt/ros` | **0** |
| Edge: DDS libraries | **0** |
| Edge: `ros` account / `ros-runtime` / `S46cgroupros` | **absent** |
| Robotics: ROS closure | 51 packages, 100 libs |
| Robotics: RMW implementations | `rmw_fastrtps_cpp` (+ dynamic, shared, implementation) |
| **Cyclone DDS in Edge image** | **0** |
| **Cyclone DDS in Robotics image** | **0** |
| Cyclone DDS in licence trees / source | **0 / 0** |
| Cyclone DDS in SBOM | declared `NOT SHIPPED` + `TO_VERIFY` in both |
| Third-party libs vs licences | every shipped lib has its licence text and SBOM entry |

### 4.3 Section C — security: PASS

| Check | Result |
|---|---|
| Suspicious filenames in delivery | **0** |
| Text files scanned for the real password | **108**, **0 leaks** |
| Credential inside image `/etc/shadow` | hashed only, not plaintext |
| `.credentials/` in any commit | **0** |
| Git blobs scanned for the password | **31,981**, **0 leaks** |
| Key-like blobs in history | **0** |
| Remote URL contains credentials | **no** |
| `.gitignore` blocks sensitive paths | ✅ all verified with `git check-ignore` |
| Build-log redaction self-test | **PASS** |
| Personal data in delivery documents | **0** |

### 4.4 Section D — version freeze: PASS

- Version `0.1.0-rc2` fixed
- Per-edition filename, SHA256 and size recorded
- Buildroot 2026.02.3 / Linux 6.18.66 / BusyBox 1.37.0 / Rust 1.100.1 /
  ROS 2 Lyrical recorded
- Build environment recorded
- Licence material index and test report index recorded
- Freeze rule stated: **images must not be overwritten; any change needs a new
  RC number**
- rc1 preserved intact (113/113 checksums still pass)

### 4.5 Section E — testing

| Item | Result |
|---|---|
| Edge rc2 regression | ✅ **25/25** |
| Edge has no ROS/DDS (in-guest) | ✅ 0 files anywhere on the booted system |
| Robotics matrices (AEOS-005) | ⚠️ 47/48 + 3/3 re-test; 1 threshold defect, documented and preserved |
| Non-root ROS pub/sub | ✅ TX=5 RX=5 |
| Environment from framework not script | ✅ test script has 0 `export` |
| CPU throttling | ✅ `nr_throttled 191→311` |
| Memory accounting | ✅ `0 → 32,641,024` B |
| Core survives ROS SIGKILL | ✅ pid unchanged |

---

## 5. Licence compliance determination

| Obligation | Status | Evidence |
|---|---|---|
| Apache-2.0 §4(a) — provide licence copy | ✅ MET | `LICENSE` + per-component texts in images and `licenses/` |
| Apache-2.0 §4(d) — include NOTICE | ✅ MET | `NOTICE` |
| BSD/MIT/Zlib — retain copyright + licence | ✅ MET | per-component trees, 51 ROS + 6 third-party |
| **GPL-2.0 §3 — complete corresponding source** | ✅ **MET** | 2 archives + **14 patches** + 2 configs; rebuild proof 771/0 |
| LGPL-2.1 — allow relinking, provide source | ✅ MET | glibc dynamically linked; written offer covers source |

### 5.1 GPL source rebuild proof (the hard evidence)

```
extract source/busybox-1.37.0.tar.bz2
apply source/patches/*.patch   -> applied: 14 / 14, failed: 0
compare with the tree Buildroot compiled -> compared: 771 files, differing: 0
RESULT: shipped source reproduces the compiled tree EXACTLY
```

This is a measured result, not an assertion. No fabricated download links and
no empty declarations are used anywhere: the source ships **with** the release.

### 5.2 Not recorded as PASS

Cyclone DDS licence is `TO_VERIFY` and is **not** claimed as compliant. It is
recorded as `NOT SHIPPED` because AEOS-006 proved by direct inspection that it
appears in no artefact.

---

## 6. Copyright holder — unconfirmed

The release documents currently carry:

```
Copyright 2026 The Aether-EdgeOS Project
```

**There is no authoritative evidence establishing the legal identity of the
copyright holder.** No registration, assignment, or legal-entity document was
provided or found in the repository.

This is recorded here as an **open item for confirmation**, not silently
asserted:

| Item | Status |
|---|---|
| Copyright holder legal name | **UNCONFIRMED — needs owner confirmation** |
| Year | 2026 (matches build date) |
| Contact address in SOURCE-OFFER | repository URL only; no postal address |

**Impact:** an Apache-2.0 licence does not require a registered entity, so this
does not block a Private RC. It **would** need resolving before any public
distribution or before relying on the licence in a commercial context.

---

## 7. Remaining limitations

| ID | Limitation | Severity | Blocks? |
|---|---|---|---|
| **R0** | **No physical ARM64 hardware acceptance.** All results are QEMU TCG software emulation | **HIGH** | **No**, but must accompany every description of this candidate |
| R1 | AEOS-004 pre-fix Robotics image was overwritten; pre-fix source preserved (`9ddb8594…`), pre-fix binary lost | MEDIUM | No |
| R2 | `pids.max` / `memory.max` exceeding behaviour untested | MEDIUM | No |
| R3 | No long-duration soak test | MEDIUM | No |
| R5 | Cyclone DDS licence `TO_VERIFY`; confirmed not distributed, so not a blocker | LOW | No |
| R6 | Build-workspace paths (`/root/aeos-*`) in debug strings of some binaries; contains no username, credential or personal data | LOW | No |
| R7 | TUI interaction verified only for presence/executability | LOW | No |
| R8 | Edge matrix (25 checks) is smaller than Robotics (48) — proportionate to a smaller surface | LOW | No |

### 7.1 On R0 — the statement that must be used

> Aether-EdgeOS 0.1.0-rc2 passes its functional test matrix under QEMU ARM64
> `virt` with TCG software emulation. It has **not** been validated on physical
> ARM64 hardware.

---

## 8. Go / No-Go

### NO-GO

- `0.1.0-rc1` — **NO-GO**. Ships 11.1 MB of undeclared, unused DDS libraries in
  the Edge image; its SBOM does not describe the artefact; the edition boundary
  claim is false. Retained on disk for audit only.

### GO (with reservations)

- **`0.1.0-rc2`** — **PASS_WITH_RESERVATIONS**.

All release blockers are closed:

- ✅ Both editions built and frozen
- ✅ Core regression passes
- ✅ Robotics non-root ROS communication passes (TX=5, RX=5)
- ✅ Fixed `ros-runtime` confirmed in the Robotics image (SHA256 matches source)
- ✅ Licence compliance met, including GPL-2.0 source obligation (14 patches,
  rebuild proof 771 files / 0 differences)
- ✅ SBOM, source manifest, build manifest and checksums complete
- ✅ No credentials or personal data in the package, the images, or Git history
- ✅ Cyclone DDS confirmed not distributed

The single reservation that matters is **R0: no physical ARM64 hardware
validation**, which cannot be closed in this environment and must be stated
wherever the release is described.

---

*No Git force push, history rewrite, tag/branch deletion or visibility change
was performed as part of this decision.*
*All runtime results come from QEMU ARM64 TCG software emulation.*
