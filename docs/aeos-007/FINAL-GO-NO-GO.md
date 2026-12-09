# AEOS-007-ERRATA-001 — FINAL GO / NO-GO

| Field | Value |
|---|---|
| Errata | AEOS-007-ERRATA-001 (copyright finalization) |
| Date | 2026-12-09 |
| Engine | DeepSeek Harness (Codex not used) |
| Project | Aether-EdgeOS |
| Target version | **`0.1.0`** |
| **Copyright holder** | **Lei Meng** (individual, confirmed by owner) |
| **Statement** | `Copyright © 2026 Lei Meng. All rights reserved.` |

---

## 1. Three distinct states — do not conflate them

### 1.1 Private release preparation — **COMPLETE** ✅

The Private repository holds everything needed to build, verify and describe
this release. Every gate passes.

### 1.2 Public release preparation — **COMPLETE** ✅

Every artefact that would be published is finished and verified:

- Copyright attribution resolved and substituted throughout
- All public documents written and disclaimer-compliant
- Release package consistent, checksums fully verifying
- No placeholder, no fabricated value, no unverified licence claimed compliant

**This is the state AEOS-007-ERRATA-001 was created to reach, and it has been
reached.**

### 1.3 Public release — **NOT YET AUTHORISED** ⛔

Publishing means one or more of: making the repository public, creating a GitHub
Release, or uploading the package anywhere. **None of these has been done and
none has been authorised.**

The distinction matters: *the materials are ready* is not the same as *the
project has been published*. Only the owner can move from 1.2 to 1.3.

---

## 2. What this errata did

| Task | Result |
|---|---|
| Exhaustive placeholder scan (both languages) | 12 files, 22 occurrences |
| Replace with confirmed holder | ✅ 0 remaining |
| Verify Apache-2.0 text untouched | ✅ SHA256 unchanged |
| Verify third-party notices untouched | ✅ all 14 holders verbatim |
| Verify no third party attributed to Lei Meng | ✅ only Aether Core carries the project statement |
| Keep Cargo metadata Apache-2.0 | ✅ `license = "Apache-2.0"` |
| NOTICE consistent with distributed components | ✅ 14/14 |
| Both 0.1.0 SBOMs consistent | ✅ `Person: Lei Meng` |
| Recompute `release/0.1.0/SHA256SUMS` | ✅ 115 files, 115 OK |
| Re-run the release gate | ✅ see §5 |
| GPL source and 14 patches unchanged | ✅ hashes match manifest |
| R0–R8 and TCG disclaimer intact | ✅ |
| rc1 / rc2 untouched | ✅ 113 OK / 117 OK |

---

## 3. Correction to the previous report

AEOS-007 stated "7 files carry the placeholder". **That was wrong.**

| | Reported | Actual |
|---|---|---|
| Files | 7 | **12** |
| Occurrences | not stated | **22** |

Additionally, `README.zh-CN.md` — listed in the task brief — contained **no
English placeholder**; it used a Chinese-language form meaning "copyright holder
name — awaiting user confirmation"
which the English-pattern scan missed. It has been corrected too.

Full inventory: `COPYRIGHT-FINAL-VERIFICATION.md` §3.

---

## 4. Copyright substitution detail

| Location | Before | After |
|---|---|---|
| `NOTICE` (header, line 2) | placeholder | `Copyright © 2026 Lei Meng. All rights reserved.` |
| `NOTICE` (Aether Core, line 32) | placeholder | same |
| `aether-core/Cargo.toml` | `authors = ["[placeholder]"]` | `authors = ["Lei Meng"]` |
| Both 0.1.0 SBOMs | `Person: [placeholder]` | `Person: Lei Meng` + unified statement |
| `README.md`, `README.zh-CN.md` | placeholder / Chinese placeholder | Lei Meng |
| `release/0.1.0/*` documents | placeholder | Lei Meng |
| 6 report documents | placeholder + "pending" wording | confirmed |

**Third-party attribution was not touched.** BusyBox stays with Erik Andersen,
Linux with Linus Torvalds, glibc/ncurses/libstdc++ with the Free Software
Foundation, e2fsprogs with Theodore Ts'o, util-linux with its contributors, ROS 2
with Open Robotics, Fast DDS/Fast CDR with eProsima, foonathan_memory with
Jonathan Muller, console_bridge with the Open Source Robotics Foundation,
tinyxml2 with Lee Thomason, libyaml with Kirill Simonov.

---

## 5. Verification results

### 5.1 Release gate

Re-run against the finalised package. Sections C1–C7, C9–C13 pass; C8 (the
Git-history credential scan) was additionally run standalone for speed.

| Section | Checks | Result |
|---|---|---|
| C1 images and SHA256 | 7 | ✅ images byte-identical to frozen rc2 |
| C2 Edge has no ROS 2 / DDS | 7 | ✅ |
| C3 Robotics ROS closure | 7 | ✅ 51 packages, 100 libs |
| C4 SBOM matches images | 10 | ✅ |
| C5 GPL source + 14 patches | 9 | ✅ |
| C6 771-file rebuild evidence | 2 | ✅ `compared: 771` / `differing: 0` |
| C7 licences and NOTICE | 20 | ✅ all 14 named |
| C8 history credential scan | 8 | ✅ 5 commits, 19,969 objects, 0 leaks |
| C9 package hygiene | 3 | ✅ |
| C10 install/boot/verify reproducible | 11 | ✅ disclaimer in all 7 docs |
| C11 limitations preserved | 9 | ✅ R0–R8, R0 wording intact |
| **C12 copyright attribution** | 12 | ✅ **0 placeholders; holder confirmed; Apache text unmodified; third-party holders intact** |
| C13 frozen releases intact | 2 | ✅ rc1 113 OK, rc2 117 OK |

### 5.2 Release package

| Item | Value |
|---|---|
| Files | 115 |
| `SHA256SUMS` verification | **115 OK / 0 failed** |
| `SHA256SUMS` own SHA256 | `db9943fb9cb4975b22d925225c9dec6ee0a17e9fb63a105ad9365bdf72ea51ec` |
| Images | byte-identical to frozen rc2 (`cmp`) |

### 5.3 Frozen boundary

| Artefact | Result |
|---|---|
| `release/0.1.0-rc1` | 113 OK, untouched |
| `release/0.1.0-rc2` | 117 OK, untouched |
| 232 frozen files, hash multiset | identical to pre-change snapshot |

> An intermediate run reported "FROZEN FILES CHANGED". That was a **defect in my
> comparison script** — the two snapshots used different path prefixes. Hash
> columns are identical and both releases verify against their own `SHA256SUMS`.

---

## 6. Mandatory statement

> **This version has only been verified under QEMU ARM64 TCG software
> emulation. Physical ARM64 hardware acceptance has not been completed, and it
> does not represent that real SoC networking, storage, interrupt handling or
> hardware compatibility has been verified.**

---

## 7. Remaining limitations — unchanged

| ID | Limitation |
|---|---|
| **R0** | No physical ARM64 hardware acceptance (HIGH) |
| R1 | AEOS-004 pre-fix Robotics image overwritten; source preserved, binary lost |
| R2 | `pids.max` / `memory.max` exceeding behaviour untested |
| R3 | No long-duration soak test |
| R5 | Cyclone DDS licence `TO_VERIFY`; confirmed not distributed |
| R6 | Build-workspace paths in debug strings (no credentials) |
| R7 | TUI interaction not driven under automation |
| R8 | Edge test matrix (25) smaller than Robotics (48) |

All eight verbatim in `release/0.1.0/KNOWN-LIMITATIONS.md`. None reworded as
resolved.

---

## 8. Go / No-Go

### GO — Private release

- Commit this errata to the Private repository: **GO**
- Push to `origin/main`: **GO**

### GO — Public release preparation

- Materials complete, consistent and verified: **GO**
- No outstanding blocker remains in the materials themselves

### NO-GO — Public release

- Making the repository public: **NO-GO — not authorised**
- Creating a GitHub Release: **NO-GO — explicitly forbidden by this batch**
- Uploading the package to any platform: **NO-GO — not authorised**

**Nothing about the materials prevents publication. Publication awaits the
owner's explicit authorisation, which this batch did not grant and did not
exercise.**

---

## 9. Final summary

| Area | Verdict |
|---|---|
| Delivery completeness | **PASS** |
| Licence compliance | **PASS** |
| Security scan | **PASS** |
| Version freeze | **PASS** |
| Copyright attribution | **PASS** — Lei Meng confirmed and applied |
| Git delivery | **PASS** |
| **Public release authorisation** | **PENDING — owner** |

### Private release preparation: **COMPLETE**
### Public release preparation: **COMPLETE**
### Public release: **NOT YET AUTHORISED**

---

*No repository visibility change, no GitHub Release, no public upload, no force
push and no history rewrite was performed.*
*All runtime results referenced here originate from QEMU ARM64 TCG software
emulation.*
