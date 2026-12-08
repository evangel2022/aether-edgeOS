# AEOS-006 — FINAL DECISION RECORD

| Field | Value |
|---|---|
| Batch | **AEOS-006** (0.1.0-rc1 finalization) |
| Date | 2026-12-08 |
| Engine | DeepSeek Harness (Codex not used) |
| Baseline commit | `cfb1ae146b234a3440c8373983496b71bcb56829` |
| **Final commit** | **`614b2cf8b97f1e8dde0640d1b9adad2e471a35ee`** |
| Push | `cfb1ae14..614b2cf8  main -> main`, exit 0 |
| **Verdict** | **PASS_WITH_RESERVATIONS** |

---

## 1. Headline

AEOS-006 was tasked with freezing 0.1.0-rc1. Verification of that candidate
**found a real defect**, so rc1 was **withheld (NO-GO)** and replaced by
**0.1.0-rc2**, which is now frozen and pushed.

---

## 2. The defect found in rc1

### 2.1 What was wrong

The **Edge edition shipped 11.1 MB of DDS libraries** that it never used:

| File | Size |
|---|---|
| `usr/lib/libfastdds.so.3.6.3.0` | 11,000,192 B |
| `usr/lib/libfastcdr.so.2.3.8` | 96,120 B |
| `usr/lib/libfoonathan_memory-0.7.4.so` | 251,800 B |
| `usr/lib/libconsole_bridge.so.1.0` | — |
| `usr/lib/libtinyxml2.so.11.0.0` | — |

Three independent problems, each release-blocking on its own:

1. **Nothing in the Edge image links them.** `readelf -d` on `aetherd` and
   `aether-tui` shows only `libc.so.6` and `libgcc_s.so.1`.
2. **They were missing from the rc1 Edge SPDX SBOM**, which listed 6 packages
   and no DDS. An SBOM that does not describe the artefact is a delivery
   integrity failure.
3. **They contradict the documented edition boundary** ("Edge carries no ROS 2"),
   and were absent from the Edge NOTICE.

### 2.2 Root cause

Four package selections in the Edge defconfig, inherited from the AEOS-003
C1/C2 ROS work and never removed when the Edge edition was carved out:

```
BR2_PACKAGE_FOONATHAN_MEMORY=y
BR2_PACKAGE_FASTCDR=y
BR2_PACKAGE_CONSOLE_BRIDGE=y
BR2_PACKAGE_FASTDDS=y
```

plus two more inert leftovers (`BR2_PACKAGE_LIBYAML=y`, `BR2_PACKAGE_TINYXML2=y`)
and an orphaned `BR2_PACKAGE_ASIO=y`.

### 2.3 Why AEOS-005 didn't catch it

AEOS-005's Edge test matrix checked for the **absence of ROS 2** (`/opt/ros`,
the `ros` account, `ros-runtime`, `S46cgroupros`) — and all of those genuinely
were absent. It never checked for **DDS libraries at the top level of
`/usr/lib`**, and the Edge SBOM was carried over from an earlier batch rather
than regenerated from the image. Both gaps are closed in AEOS-006.

---

## 3. Second finding: inert busybox.config entries

`external/board/aether-edgeos/busybox.config` contained two entries that could
never take effect:

| Entry | Kconfig dependency | Conflicting setting |
|---|---|---|
| `CONFIG_FEATURE_PS_WIDE=y` | `(PS \|\| MINIPS) && !DESKTOP` | `CONFIG_DESKTOP=y` |
| `CONFIG_FEATURE_MODPROBE_BLACKLIST=y` | `MODPROBE && !MODPROBE_SMALL` | `CONFIG_MODPROBE_SMALL=y` |

**Proof they were inert** — rebuilt with both set to `n`:

```
BusyBox binary size : 1,055,176 B before and after (delta 0)
Differing bytes     : 4
rc2: BusyBox v1.37.0 (2026-12-08 21:25:10 CST)
rc3: BusyBox v1.37.0 (2026-12-08 21:47:05 CST)
```

The 4 differing bytes are the embedded version timestamp. The entries are now
annotated and set to `n`, so the shipped config honestly describes the build.

---

## 4. What was done

| Step | Result |
|---|---|
| Backed up Edge defconfig before editing | `evidence/edge_defconfig.pre-aeos006` |
| Removed 6 dead package selections + orphaned asio | diff recorded |
| Rebuilt Edge in fresh workspace `/root/aeos-006-rc2-edge` | SUCCESS, 18 min 3 s |
| Edge rc2 regression | **25/25** |
| Regenerated Edge SBOM from actual image | 11 packages, 0 ROS, 0 DDS |
| Carried Robotics forward byte-identically | SHA256 verified unchanged |
| Backed up and annotated busybox.config | rebuild proved 4-byte timestamp-only delta |
| Preserved rc1 (not deleted, not modified) | rc1 `SHA256SUMS` still 113/113 OK |

### 4.1 Size effect

| | rc1 Edge | rc2 Edge | Δ |
|---|---|---|---|
| `rootfs.tar` | 27,781,120 B | **15,994,880 B** | **−11,786,240 B (−42.4 %)** |

---

## 5. Frozen artefacts — 0.1.0-rc2

### 5.1 Edge

| File | Size (B) | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `a044b4b97c8bfabb200d072e1ed004283ed8a3a255d6c5363b89847b5d7f23f3` |
| `rootfs.ext2` | 134,217,728 | `02452514476c4634ebbbb88d5039892e7f5bd0c06396a4a84282439b0d1970fa` |
| `rootfs.tar` | 15,994,880 | `6896e7099e0252ebf670518415bf69776939b7169283b09673c83b653b4c7114` |

### 5.2 Robotics

| File | Size (B) | SHA256 |
|---|---|---|
| `Image` | 13,505,024 | `c67c4f95a4e4e8849435db51bfc068472b04f71b3fc62277f49341d129726616` |
| `rootfs.ext2` | 134,217,728 | `21abc267b16d9647c33945b683e2ecf7ee4c0cf0b461ef4642188ab7b5c2f078` |
| `rootfs.tar` | 44,072,960 | `596c169dc4b3f236a8fef5fa7da971746ed7e04437a8d7d1d29fcf88fa2b64cb` |

### 5.3 Delivery package

| Field | Value |
|---|---|
| Directory | `release/0.1.0-rc2/` |
| Files in `SHA256SUMS` | **117** |
| Verification | **117 OK / 0 failed** |
| `SHA256SUMS` own SHA256 | `698bd758c579ee2ab8ce53905fbe171e07f3d4de46a2b189dc55ab44df6729d6` |

All values recomputed from the actual files in AEOS-006 — none copied from a
task brief.

---

## 6. Verification results against the task brief

### A. Delivery artefacts

| # | Requirement | Result |
|---|---|---|
| A1 | Both editions' complete images | ✅ 6 files |
| A2 | GPL source, 14 patches, rebuild evidence | ✅ |
| A3 | Source + patches reproduce the compiled tree | ✅ **771 files compared, 0 differ** |
| A4 | LICENSE, NOTICE, SPDX SBOM | ✅ |
| A5 | SOURCE-OFFER / SOURCE-MANIFEST / BUILD-MANIFEST | ✅ |
| A6 | Recompute all SHA256 | ✅ 117 files |
| A7 | No gaps, no wrong references, no fabricated URLs | ✅ 0 placeholder markers |
| — | Release images == build workspace | ✅ `cmp` byte-identical |

### B. Distribution boundary

| # | Requirement | Result |
|---|---|---|
| B1 | Edge contains no ROS 2 | ✅ 0 `/opt/ros` entries |
| B2 | Robotics ROS closure identified | ✅ 51 packages, 100 libs |
| B3 | Cyclone DDS in no artefact | ✅ 0 in images, source, licences |
| B4 | Stop if Cyclone DDS found | ✅ N/A — not found, so release proceeded |
| B5 | Third-party licences match shipped content | ✅ |
| B6 | No unverified licence recorded as PASS | ✅ Cyclone DDS = `NOT SHIPPED` + `TO_VERIFY` |

### C. Security

| # | Requirement | Result |
|---|---|---|
| C1 | No credentials / personal data / build logs in package | ✅ 0 |
| C2 | Scan current commit and history for credentials | ✅ **31,981 blobs, 0 leaks** |
| C3 | `.gitignore` and source-package boundary | ✅ all verified with `check-ignore` |
| C4 | Build-log redaction still effective | ✅ self-test PASS |
| C5 | Never print/copy/output the credential | ✅ never emitted |

### D. Freeze

| # | Requirement | Result |
|---|---|---|
| D1–D9 | Version, editions, filenames, SHA256, sizes, source versions, toolchain, environment, licence index, test index | ✅ all in `RELEASE-MANIFEST.md` |
| D10 | Frozen images must not be overwritten; new RC on change | ✅ rule stated; rc1 preserved |

### E. Release materials

| File | Present |
|---|---|
| `RELEASE-NOTES.md` | ✅ |
| `RELEASE-CHECKLIST.md` | ✅ |
| `RELEASE-MANIFEST.md` | ✅ |
| `KNOWN-LIMITATIONS.md` | ✅ |
| `FINAL-GO-NO-GO.md` | ✅ |

### F. Limitations preserved

| ID | Preserved |
|---|---|
| R0 no physical ARM64 acceptance | ✅ stated as HIGH, repeated in 4 documents |
| R1 AEOS-004 pre-fix Robotics image overwritten | ✅ with what was salvaged |
| R2 `pids.max`/`memory.max` exceeding untested | ✅ |
| R3 no soak test | ✅ |
| R5 Cyclone DDS — not distributed, not a blocker | ✅ proved by inspection |

---

## 7. Final acceptance per area

| Area | Verdict |
|---|---|
| Delivery completeness | **PASS** |
| Licence compliance | **PASS** |
| Security scan | **PASS** |
| Version freeze | **PASS** |
| Git delivery | **PASS** |

**Overall: PASS_WITH_RESERVATIONS.**

---

## 8. Copyright holder — unconfirmed

Release documents carry `Copyright 2026 [COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]`.

**No authoritative evidence establishes the legal identity of the copyright
holder.** No registration, assignment or entity document exists in the
repository. This is recorded as an **open item requiring owner confirmation**;
it was not invented or guessed.

It does not block a Private RC (Apache-2.0 does not require a registered
entity), but it must be resolved before public distribution or any commercial
reliance on the licence.

---

## 9. Remaining limitations

| ID | Limitation | Severity | Blocks? |
|---|---|---|---|
| **R0** | **No physical ARM64 hardware acceptance** — all results are QEMU TCG | **HIGH** | No, but must accompany every description |
| R1 | AEOS-004 pre-fix Robotics image overwritten (source preserved, binary lost) | MEDIUM | No |
| R2 | `pids.max` / `memory.max` exceeding untested | MEDIUM | No |
| R3 | No long-duration soak | MEDIUM | No |
| R5 | Cyclone DDS `TO_VERIFY`; confirmed not distributed | LOW | No |
| R6 | Build-workspace paths in debug strings (no usernames or credentials) | LOW | No |
| R7 | TUI interaction not driven under automation | LOW | No |
| R8 | Edge matrix (25) smaller than Robotics (48) | LOW | No |

Required wording wherever this candidate is described:

> Aether-EdgeOS 0.1.0-rc2 passes its functional test matrix under QEMU ARM64
> `virt` with TCG software emulation. It has **not** been validated on physical
> ARM64 hardware.

---

## 10. Git delivery

| Item | Value |
|---|---|
| Commit | `614b2cf8b97f1e8dde0640d1b9adad2e471a35ee` |
| Message | `release: freeze Aether-EdgeOS 0.1.0-rc2` |
| Files in commit | 112 |
| Push | `cfb1ae14..614b2cf8  main -> main`, exit 0 |
| Remote ref | `614b2cf8…  refs/heads/main` |
| Local == remote | ✅ MATCH |
| Upstream | `origin/main` |
| Repository visibility | unchanged — unauthenticated API returns **404** (Private) |
| Force push / history rewrite | **not used** |
| Tags or branches deleted | **none** |

### 10.1 Incidents during Git delivery

Both were caught before any damage reached the remote.

| Incident | Handling |
|---|---|
| Git refused `/mnt/e` operations: "dubious ownership" (WSL root vs 9p files owned by `user`) | Added a `safe.directory` exception; no security policy weakened |
| **Windows git converted Buildroot's 212 symlinks into regular files** when staging, producing spurious `linux-headers.hash` modifications | Index reset; **all staging and commits redone with WSL git**, which records all 212 links as `mode 120000`. Verified 0 buildroot files wrongly staged. |
| Push failed with `GnuTLS recv error (-110)` | Git global config had `https.proxy=https://127.0.0.1:8080` but the proxy is `stunnel` speaking plain HTTP. Overrode **per-command** with `-c http.proxy=http://…`; the global config was **not** modified. |

---

## 11. Evidence index

| File | Contents |
|---|---|
| `evidence/A-delivery-verification.txt` | Section A: images, source, patches, licences, SBOM, checksums, URL scan |
| `evidence/A3-source-rebuild-proof.txt` | 771-file rebuild comparison |
| `evidence/B-distribution-boundary.txt` | Section B: edition boundary, Cyclone DDS, licence mapping |
| `evidence/B-edge-fastdds-investigation.txt` | The rc1 Edge DDS investigation |
| `evidence/C-security.txt` | Section C: credential scans, `.gitignore`, redaction |
| `evidence/C2-image-pii-scan.txt` | Embedded path / PII scan across four images |
| `evidence/D-edge-rc2-test.log` | Edge rc2 regression, 25/25 |
| `evidence/F-final-gate.txt` | Final publication gate |
| `evidence/git-add-wsl.err` | Git staging stderr (empty) |
| `evidence/edge_defconfig.pre-aeos006` | Backup of the defconfig before the fix |
| `evidence/busybox.config.pre-aeos006` | Backup of the busybox config before the fix |

---

*No Git force push, history rewrite, tag/branch deletion or repository
visibility change was performed.*
*All runtime results come from QEMU ARM64 TCG software emulation.*
