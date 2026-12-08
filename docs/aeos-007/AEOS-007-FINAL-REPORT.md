# AEOS-007 — FINAL REPORT

| Field | Value |
|---|---|
| Batch | **AEOS-007** — public release preparation |
| Date | 2026-12-08 |
| Engine | DeepSeek Harness (Codex not used) |
| Target version | **`0.1.0`** |
| Baseline commit | `ee5ab0846392d90ba8a2d423ee6b79c8f4479468` |
| Release package | `release/0.1.0/` — 115 files, 115/115 checksums OK |
| Public release gate | **82/82 PASS** |
| **Determination** | **PRIVATE RELEASE PREPARATION COMPLETE · PUBLIC RELEASE BLOCKED** |

---

## 1. Result in one paragraph

The public release material is finished and verified: nine documents written,
`release/0.1.0/` assembled from the frozen rc2 images (byte-identical, nothing
rebuilt), and an 82-check public release gate passing in full. Two genuine
licensing defects were found and fixed along the way — the source tree declared
GPL-2.0 while the project distributes under Apache-2.0, and NOTICE omitted five
shipped components. **Publication remains blocked by exactly one item: the
copyright holder's name is still a placeholder**, pending the owner's
confirmation. That is not a technical problem but it cannot be closed on the
agent's side.

---

## 2. Completed work packages

### WP-A — Copyright and licence ✅ (one item blocked)

| Output | File |
|---|---|
| Copyright verification report | `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` |
| Licence compliance report | `docs/aeos-007/LICENSE-COMPLIANCE-REPORT.md` |
| Corrected NOTICE | `NOTICE` (all 14 components named) |
| Corrected Cargo manifest | `aether-core/Cargo.toml` |

**Defects found and fixed:**

1. **Licence contradiction.** `aether-core/Cargo.toml` had
   `license = "GPL-2.0-only"`, inherited by all nine crates, while `LICENSE`,
   `NOTICE`, both SBOMs and every release document said Apache-2.0. Corrected to
   `Apache-2.0`.
2. **NOTICE coverage gap.** Five distributed components were unnamed — Fast DDS,
   Fast CDR, ncurses, e2fsprogs, util-linux. NOTICE rewritten.
3. **Fabricated URL.** `repository = "https://aether.invalid/edgeos"` (reserved
   `.invalid` TLD) replaced with the real repository.

**Copyright placeholder applied** to every current artefact. No name was
inferred from the GitHub account, any e-mail address, or any commit author field,
as instructed.

### WP-B — Public release documents ✅

Nine documents created at the repository root:

| Document | Focus |
|---|---|
| `README.md` | product overview, both editions, Virtual-First positioning |
| `README.zh-CN.md` | Chinese equivalent |
| `INSTALL.md` | boot procedure, per-flag rationale, troubleshooting table |
| `BUILDING.md` | reproducible build, offline cache, honest repro limits |
| `ARCHITECTURE.md` | layers, editions, IPC, the AT_SECURE fix, cgroups |
| `RELEASE-NOTES.md` | what is in 0.1.0 and what changed |
| `KNOWN-LIMITATIONS.md` | R0–R8, unedited |
| `CONTRIBUTING.md` | design constraints, evidence expectations |
| `SECURITY.md` | what is enforced, and what is explicitly not |

All seven hardware-relevant documents carry the mandatory TCG disclaimer, and
the gate asserts it.

### WP-C — Final release gate ✅ 82/82

Thirteen sections (C1–C13) covering images, edition boundaries, ROS closure,
SBOM accuracy, GPL source, rebuild evidence, licences, history scanning, package
hygiene, reproducible flow, limitation preservation, placeholder state and
frozen-release integrity.

Detail: `docs/aeos-007/RELEASE-READINESS.md` §2.

### WP-D — Release package ✅

`release/0.1.0/` — 115 files, ≈ 491 MB, `SHA256SUMS` 115/115 OK.

The six images are **byte-identical** to the frozen rc2 images; nothing was
rebuilt in this batch.

---

## 3. Release blockers

| # | Blocker | Owner action |
|---|---|---|
| **B1** | **Copyright holder name is a placeholder** in 7 files | Supply the confirmed legal name |

### 3.1 Exact locations

| File | Field |
|---|---|
| `NOTICE` | `Copyright 2026 [COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]` |
| `aether-core/Cargo.toml` | `authors = ["[COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]"]` |
| `release/0.1.0/NOTICE` | as NOTICE |
| `release/0.1.0/sbom/aether-edgeos-0.1.0-edge.spdx` | `PackageSupplier` + `PackageCopyrightText` |
| `release/0.1.0/sbom/aether-edgeos-0.1.0-robotics.spdx` | same |
| `README.md`, `README.zh-CN.md` | Copyright line |
| `release/0.1.0/README.md`, `release/0.1.0/RELEASE-NOTES.md` | Copyright line |

After substitution: regenerate `release/0.1.0/SHA256SUMS`, re-run the gate
(expect C12 to report zero remaining placeholders), commit and push.

---

## 4. Not completed (and why)

| Item | Reason |
|---|---|
| Copyright name substitution | owner has not supplied the name |
| Actual publication (making the repo public, creating a Release, uploading elsewhere) | **not authorised by this batch** — the brief permits committing and pushing to the existing Private repository only, and states publication awaits explicit authorisation |
| New runtime testing | explicitly out of scope: images are frozen and were already tested; rebuilding or retesting was forbidden |
| Closing R0 / R2 / R3 | would require physical hardware, limit-exceeding workloads, and long soak runs — out of scope and explicitly not to be expanded |

---

## 5. Incidents during this batch

Recorded because they affected the working tree, and were all caught before push.

| # | Incident | How caught | Resolution |
|---|---|---|---|
| 1 | **I edited frozen rc2 files** — applied the placeholder to rc2's two SBOMs and `FINAL-GO-NO-GO.md`, violating the freeze rule | gate C13 reported `rc2_still_intact -- 3 changed` | All three restored from git HEAD; rc2 back to 117/117 |
| 2 | `release/0.1.0/NOTICE` copied before the root NOTICE was rewritten, so it lacked 3 components | gate C7 reported three `notice_names_* absent` | re-copied; all 14 now named |
| 3 | Four gate checks were themselves wrong (substring path matching; counting a `NOT SHIPPED` SBOM entry as evidence of shipping) | investigation showed image contents contradicted the checks | checks corrected — the artefact was right, the test was wrong |
| 4 | `INSTALL.md` and `SECURITY.md` initially lacked the mandatory TCG disclaimer | gate C10 | disclaimers added to both |

### 5.1 Consequence of restoring rc2

Because rc2 was restored exactly, its SBOMs retain the earlier collective string
`The Aether-EdgeOS Project`, while the `0.1.0` SBOMs carry the placeholder.
This is deliberate: rc1 and rc2 are frozen historical artefacts whose
`SHA256SUMS` must keep verifying, and **neither is published**. `0.1.0` is the
artefact that would be published, and it carries the corrected attribution.

---

## 6. Verification status — mandatory statement

> **This version has only been verified under QEMU ARM64 TCG software
> emulation. Physical ARM64 hardware acceptance has not been completed, and it
> does not represent that real SoC networking, storage, interrupt handling or
> hardware compatibility has been verified.**

No new runtime testing was performed in AEOS-007. The images are unchanged from
the frozen rc2 release whose test results are recorded in `docs/aeos-005/` and
`docs/aeos-006/`.

---

## 7. Remaining limitations — unchanged

| ID | Limitation |
|---|---|
| **R0** | No physical ARM64 hardware acceptance (HIGH) |
| R1 | AEOS-004 pre-fix Robotics image overwritten; pre-fix source preserved, binary lost |
| R2 | `pids.max` / `memory.max` exceeding behaviour untested |
| R3 | No long-duration soak test |
| R5 | Cyclone DDS licence `TO_VERIFY`; confirmed not distributed |
| R6 | Build-workspace paths in debug strings (no credentials) |
| R7 | TUI interaction not driven under automation |
| R8 | Edge test matrix (25) smaller than Robotics (48) |

None reworded as resolved. `release/0.1.0/KNOWN-LIMITATIONS.md` carries all
eight verbatim; gate C11 asserts it.

---

## 8. Git

| Item | Value |
|---|---|
| Baseline | `ee5ab0846392d90ba8a2d423ee6b79c8f4479468` |
| Repository | `https://github.com/evangel2022/aether-edgeOS.git` |
| Visibility | **Private, unchanged** (unauthenticated API returns 404) |
| Force push / history rewrite | none |
| Tags or branches deleted | none |
| GitHub Release created | **none** |
| Public upload elsewhere | **none** |

Commit and push details are recorded at the end of this batch (§9).

---

## 9. Final state

| Field | Value |
|---|---|
| **Final commit** | *(appended below after push)* |
| **Push result** | *(appended below after push)* |
| **Remote ref** | *(appended below after push)* |

### Deliverables

| Path | Contents |
|---|---|
| `release/0.1.0/` | public release package (115 files) |
| `docs/aeos-007/AEOS-007-FINAL-REPORT.md` | this file |
| `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` | copyright status and locations |
| `docs/aeos-007/LICENSE-COMPLIANCE-REPORT.md` | licence determination |
| `docs/aeos-007/PUBLIC-RELEASE-CHECKLIST.md` | gate record |
| `docs/aeos-007/RELEASE-READINESS.md` | readiness assessment |
| `README.md`, `README.zh-CN.md`, `INSTALL.md`, `BUILDING.md`, `ARCHITECTURE.md`, `RELEASE-NOTES.md`, `KNOWN-LIMITATIONS.md`, `CONTRIBUTING.md`, `SECURITY.md` | public documents |
| `NOTICE`, `aether-core/Cargo.toml` | corrected licensing |

---

## 10. Determination

### Private release preparation — **COMPLETE**
### Public release — **BLOCKED** on the copyright holder's name

Everything except one confirmed name is done, verified, and committed. Once the
owner supplies that name, substitution plus a checksum regeneration plus one gate
run completes the package. **Publishing still requires explicit authorisation,
which was not granted in this batch.**
