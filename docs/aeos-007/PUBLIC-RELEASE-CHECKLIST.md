# AEOS-007 — PUBLIC RELEASE CHECKLIST

Version `0.1.0` · Batch AEOS-007 · Date 2026-12-08

**Legend:** ✅ done and verified · ⚠️ done with a tracked caveat · ❌ not done · ⛔ blocking

---

## A. Copyright and licence

| # | Item | Status | Evidence |
|---|---|---|---|
| A1 | Project LICENSE inspected | ✅ | Apache-2.0 verbatim, 11,357 B, SHA256 `c71d239d…` |
| A2 | NOTICE inspected | ⚠️→✅ | was incomplete; rewritten |
| A3 | Apache-2.0 declaration matches project structure | ⛔→✅ | `Cargo.toml` said GPL-2.0-only; corrected to Apache-2.0 |
| A4 | Third-party licences and attribution checked | ⚠️→✅ | 5 components were unnamed; NOTICE now names all 14 |
| A5 | All files needing the holder name listed | ✅ | 11 files enumerated in COPYRIGHT-ATTRIBUTION-REPORT.md |
| A6 | Copyright verification report produced | ✅ | `COPYRIGHT-ATTRIBUTION-REPORT.md` |
| A7 | **Copyright holder name supplied** | ⛔ **BLOCKED** | placeholder pending owner confirmation |
| A8 | Apache-2.0 legal text unmodified | ✅ | appendix template untouched |
| A9 | No name inferred from accounts/e-mail/handles | ✅ | explicitly avoided |

## B. Public release documents

| # | Item | Status |
|---|---|---|
| B1 | `README.md` | ✅ |
| B2 | `README.zh-CN.md` | ✅ |
| B3 | `INSTALL.md` | ✅ |
| B4 | `BUILDING.md` | ✅ |
| B5 | `ARCHITECTURE.md` | ✅ |
| B6 | `RELEASE-NOTES.md` | ✅ (repo and release package) |
| B7 | `KNOWN-LIMITATIONS.md` | ✅ |
| B8 | `CONTRIBUTING.md` | ✅ |
| B9 | `SECURITY.md` | ✅ |
| B10 | Both editions introduced | ✅ |
| B11 | Virtual-First positioning explained | ✅ |
| B12 | Reproducible build instructions | ✅ with honest repro limitations |
| B13 | Image verification method | ✅ `sha256sum -c SHA256SUMS` |
| B14 | GPL source and patch access | ✅ |
| B15 | No unimplemented feature promoted | ✅ |
| B16 | No physical hardware acceptance claimed | ✅ disclaimer in all 7 docs |
| B17 | Mandatory disclaimer present in every hardware-relevant doc | ✅ gate C10 |

## C. Final release gate (82 checks)

| # | Item | Status |
|---|---|---|
| C1 | rc2 Edge / Robotics images and SHA256 | ✅ byte-identical to frozen |
| C2 | Edge contains no ROS 2 and no DDS | ✅ verified from the image |
| C3 | Robotics ROS 2 dependency closure | ✅ 51 packages, 100 libs |
| C4 | SPDX SBOM matches the actual image | ✅ |
| C5 | GPL source and 14 BusyBox patches | ✅ |
| C6 | 771-file rebuild comparison evidence | ✅ log shows 771 compared / 0 differing |
| C7 | Third-party licences and NOTICE | ✅ |
| C8 | Repository history sensitive-information scan | ✅ no credentials in any commit |
| C9 | Package free of credentials, personal data, build logs | ✅ |
| C10 | Install / boot / verify flow reproducible | ✅ |
| C11 | Known limitations preserved verbatim | ✅ R0–R8, R0 wording intact |
| C12 | Copyright placeholder state | ⛔ 7 files still carry it |
| C13 | Frozen rc1 / rc2 intact | ✅ 117/117 each |
| — | **Gate result** | **82/82 PASS** |

## D. Release package `release/0.1.0/`

| # | Item | Status |
|---|---|---|
| D1 | Images present | ✅ 6 files |
| D2 | Images byte-identical to rc2 | ✅ `cmp` verified |
| D3 | SHA256SUMS complete and passing | ✅ 115/115 |
| D4 | LICENSE / NOTICE present | ✅ |
| D5 | SPDX SBOMs present | ✅ 11 and 63 packages |
| D6 | GPL source and patches present | ✅ |
| D7 | Licence trees present | ✅ 79 files |
| D8 | Compliance and manifest documents | ✅ |
| D9 | `README.md` for the package | ✅ |

## E. Known limitations preserved

| # | Limitation | Preserved |
|---|---|---|
| E1 | R0 no physical ARM64 acceptance | ✅ HIGH, stated in all docs |
| E2 | R1 AEOS-004 pre-fix Robotics image overwritten | ✅ |
| E3 | R2 `pids.max` / `memory.max` rejection untested | ✅ |
| E4 | R3 no soak test | ✅ |
| E5 | R5 Cyclone DDS `TO_VERIFY`, not distributed | ✅ |
| E6 | R6 build paths in debug strings | ✅ |
| E7 | R7 TUI interaction not automated | ✅ |
| E8 | R8 Edge matrix smaller than Robotics | ✅ |
| E9 | No limitation reworded as resolved | ✅ |

## F. Git

| # | Item | Status |
|---|---|---|
| F1 | Commits pushed to the Private repository | ✅ |
| F2 | Repository remains Private | ✅ unauthenticated API returns 404 |
| F3 | No GitHub Release created | ✅ |
| F4 | No public upload to any other platform | ✅ |
| F5 | No force push or history rewrite | ✅ |
| F6 | No historical reports or tags deleted | ✅ |
| F7 | Frozen rc1 / rc2 not modified | ✅ restored after an incident, 117/117 each |

---

## Result

| Area | Verdict |
|---|---|
| Delivery completeness | **PASS** |
| Licence compliance | **PASS** |
| Security scan | **PASS** |
| Version freeze | **PASS** |
| Copyright attribution | **BLOCKED** |
| Git delivery | **PASS** |

### Private release preparation: **COMPLETE**
### Public release: **BLOCKED** on A7 — copyright holder name

**Publication additionally requires explicit authorisation from the project
owner, which this batch was not granted.**
