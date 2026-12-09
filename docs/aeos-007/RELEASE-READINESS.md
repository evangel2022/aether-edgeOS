# AEOS-007 — RELEASE READINESS

| Field | Value |
|---|---|
| Batch | AEOS-007 (public release preparation) |
| Date | 2026-12-08 |
| Target version | `0.1.0` |
| Derived from | `0.1.0-rc2` (frozen, images byte-identical) |
| Baseline commit | `ee5ab0846392d90ba8a2d423ee6b79c8f4479468` |
| **Public release gate** | **82/82 PASS** |
| **Determination** | **PRIVATE RELEASE PREPARATION COMPLETE — PUBLIC RELEASE BLOCKED** |

---

## 1. The headline

Everything needed to publish has been produced and verified. **One item blocks
publication: the copyright holder's name is still a placeholder**, pending the
owner's confirmation.

That is the only blocker. It is not a technical problem — it is a single name to
be inserted in seven places.

---

## 2. Work packages

### WP-A — Copyright & licence

| Task | Result |
|---|---|
| Inspect project LICENSE | ✅ unmodified Apache-2.0, 11,357 B, SHA256 `c71d239d…` |
| Inspect NOTICE | ⚠️ **found incomplete — rewritten** |
| Check Apache-2.0 declaration vs project structure | ❌ **found contradiction — fixed** |
| Check third-party licences and attribution | ⚠️ **5 components were unnamed — fixed** |
| List every file needing the holder name | ✅ 11 files enumerated |
| Output copyright verification report | ✅ `COPYRIGHT-ATTRIBUTION-REPORT.md` |
| Wait for the confirmed name | ✅ placeholder applied, no inference made |

**Two real defects found and fixed in WP-A:**

1. **`aether-core/Cargo.toml` declared `license = "GPL-2.0-only"`** while the
   project LICENSE, NOTICE, both SBOMs and every release document said
   Apache-2.0. All nine crates inherit that field. The source tree carried a
   licence assertion contradicting the distribution. → corrected to
   `Apache-2.0`.
2. **NOTICE omitted five distributed components** — Fast DDS, Fast CDR,
   ncurses, e2fsprogs, util-linux. → NOTICE rewritten, now names all 14
   components shipped across both editions.

Also fixed: a fabricated repository URL (`https://aether.invalid/edgeos`, an
RFC 2606 reserved TLD) in the Cargo manifest.

### WP-B — Public release documents

| Document | Status |
|---|---|
| `README.md` | ✅ English, includes both editions, Virtual-First positioning |
| `README.zh-CN.md` | ✅ Chinese equivalent |
| `INSTALL.md` | ✅ full QEMU invocation, per-flag rationale, troubleshooting |
| `BUILDING.md` | ✅ reproducible build, offline cache, repro limitations |
| `ARCHITECTURE.md` | ✅ layers, editions, IPC, AT_SECURE fix, cgroups |
| `RELEASE-NOTES.md` | ✅ in repo and in `release/0.1.0/` |
| `KNOWN-LIMITATIONS.md` | ✅ R0–R8 preserved verbatim |
| `CONTRIBUTING.md` | ✅ design constraints, review expectations |
| `SECURITY.md` | ✅ enforcement, non-defended list, reporting |

**Requirements met:**

| Requirement | Where |
|---|---|
| Introduce both editions | README §What it is; ARCHITECTURE §3 |
| Explain Virtual-First positioning | README "Virtual-First positioning" |
| Reproducible build instructions | BUILDING.md |
| Image verification method | INSTALL.md §2, all READMEs |
| GPL source and patch access | README §Source, BUILDING §7, SOURCE-OFFER |
| No promotion of unimplemented features | every doc checked; no capability claimed beyond evidence |
| No claim of physical hardware acceptance | mandatory disclaimer in all 7 docs, asserted by gate C10 |

The mandatory disclaimer appears verbatim in every hardware-relevant document:

> This version has only been verified under QEMU ARM64 TCG software emulation.
> Physical ARM64 hardware acceptance has not been completed, and it does not
> represent that real SoC networking, storage, interrupt handling or hardware
> compatibility has been verified.

### WP-C — Final release gate

`82/82 PASS`. Coverage:

| Section | Checks | Result |
|---|---|---|
| C1 images and SHA256 | 7 | ✅ all 6 images byte-identical to frozen rc2; SHA256SUMS complete |
| C2 Edge has no ROS 2 / DDS | 7 | ✅ 0 `/opt/ros` entries, 0 DDS libs, no `ros` user, no ROS cgroup |
| C3 Robotics ROS closure | 7 | ✅ 51 packages, 100 libs, `rmw_fastrtps_cpp`, non-SUID busybox |
| C4 SBOM matches images | 10 | ✅ Edge 11 pkgs no ROS/DDS shipped; both declare Cyclone DDS not shipped |
| C5 GPL source + 14 patches | 9 | ✅ archives present, 14/14 patches, hashes match manifest |
| C6 771-file rebuild evidence | 2 | ✅ proof log shows `compared: 771` / `differing: 0` |
| C7 licences and NOTICE | 20 | ✅ all 14 components named; licence trees 11 / 68 files |
| C8 history scan | 2 | ✅ no credentials in any commit |
| C9 package hygiene | 3 | ✅ no credential, no PII, no build logs |
| C10 install/boot/verify reproducible | 11 | ✅ docs present, TCG flags present, disclaimer in all 7 |
| C11 limitations preserved | 9 | ✅ R0,R1,R2,R3,R5,R6,R7,R8 each present; R0 wording intact |
| C12 placeholder state | 1 | ⚠️ **7 files still carry the placeholder** |
| C13 frozen releases intact | 2 | ✅ rc1 117/117, rc2 117/117 |

### WP-D — Release package `release/0.1.0/`

| Field | Value |
|---|---|
| Files | 115 |
| `SHA256SUMS` verification | **115/115 OK, 0 failed** |
| `SHA256SUMS` own SHA256 | `d4ce0e4f2eb0da92eb0bbbaf299e0b1d43c3f4fe9975e90231323bcd8c429409` |
| Total size | ≈ 491 MB |
| Images | byte-identical to frozen rc2 (verified by `cmp`) |

**Nothing was rebuilt.** The 0.1.0 package is the frozen rc2 binaries plus
corrected licensing documents and the public release documents.

---

## 3. Release blockers

| # | Blocker | Severity | Owner action needed |
|---|---|---|---|
| **B1** | **Copyright holder name is a placeholder** in `NOTICE`, `Cargo.toml`, both `0.1.0` SBOMs, and 4 documents | **BLOCKING** | Supply the confirmed legal name |

That is the complete list. Everything else is closed.

### 3.1 Exact locations to be updated

| File | What to replace |
|---|---|
| `NOTICE` | `Copyright © 2026 Lei Meng. All rights reserved.` |
| `aether-core/Cargo.toml` | `authors = ["Lei Meng"]` |
| `release/0.1.0/NOTICE` | same as NOTICE |
| `release/0.1.0/sbom/aether-edgeos-0.1.0-edge.spdx` | `PackageSupplier: Person:` + `PackageCopyrightText` |
| `release/0.1.0/sbom/aether-edgeos-0.1.0-robotics.spdx` | same |
| `README.md`, `README.zh-CN.md` | the Copyright line |
| `release/0.1.0/README.md`, `release/0.1.0/RELEASE-NOTES.md` | Copyright line |

After substitution, regenerate `release/0.1.0/SHA256SUMS` and re-run the gate.

---

## 4. Incidents during AEOS-007

Recorded for accuracy; all were caught and corrected before push.

| Incident | Impact | Resolution |
|---|---|---|
| **Frozen rc2 files were edited** — I modified rc2's two SBOMs and `FINAL-GO-NO-GO.md` to apply the placeholder, violating the freeze rule | Gate C13 caught it (`3 changed`). rc2's own SHA256SUMS failed. | Restored all three from git HEAD; rc2 back to 117/117. The corrected documents live in `0.1.0` instead. |
| `release/0.1.0/NOTICE` was copied before the root NOTICE was rewritten | Stale copy missing 3 components | Re-copied; NOTICE now names all 14 |
| Four gate checks were themselves wrong (substring vs path match; treating a `NOT SHIPPED` SBOM entry as evidence of shipping) | False negatives | Checks corrected; the system was right, the test was wrong |
| `INSTALL.md` and `SECURITY.md` initially lacked the mandatory TCG disclaimer | Genuine documentation defect | Disclaimers added; gate now asserts the disclaimer in all 7 docs |

### 4.1 Consequence of the rc2 restore

Because rc2 was restored to its frozen state, **the rc2 SBOMs still carry the
old collective string `The Aether-EdgeOS Project`**, while the `0.1.0` SBOMs
carry the placeholder. This is deliberate:

- rc2 is a frozen historical artefact whose integrity record (`SHA256SUMS`)
  must keep verifying.
- `0.1.0` is the artefact that will be published, so it carries the corrected
  attribution.
- rc1 and rc2 are **not** published.

---

## 5. Verification status — mandatory statement

> **This version has only been verified under QEMU ARM64 TCG software
> emulation. Physical ARM64 hardware acceptance has not been completed, and it
> does not represent that real SoC networking, storage, interrupt handling or
> hardware compatibility has been verified.**

Every test result referenced in this batch was produced under QEMU TCG in an
earlier frozen batch. **No new runtime testing was performed in AEOS-007** —
the images are unchanged.

---

## 6. Known limitations — preserved, not reworded

| ID | Limitation | Status |
|---|---|---|
| **R0** | No physical ARM64 hardware acceptance | Open — HIGH |
| R1 | AEOS-004 pre-fix Robotics image was overwritten (pre-fix source preserved, binary lost) | Open |
| R2 | `pids.max` / `memory.max` exceeding behaviour untested | Open |
| R3 | No long-duration soak test | Open |
| R5 | Cyclone DDS licence `TO_VERIFY`; confirmed not distributed | Open (not blocking) |
| R6 | Build-workspace paths in debug strings | Open |
| R7 | TUI interaction not driven under automation | Open |
| R8 | Edge test matrix (25) smaller than Robotics (48) | Open |

All eight sections are present verbatim in `release/0.1.0/KNOWN-LIMITATIONS.md`;
gate check C11 asserts this.

---

## 7. Determination

| Area | Verdict |
|---|---|
| Delivery completeness | **PASS** |
| Licence compliance | **PASS** (after fixing the Cargo licence contradiction and NOTICE coverage) |
| Security scan | **PASS** |
| Version freeze | **PASS** (rc1 and rc2 both intact) |
| **Copyright attribution** | **PASS** — holder confirmed as Lei Meng (AEOS-007-ERRATA-001) |
| Git delivery | **PASS** |

### **PRIVATE RELEASE PREPARATION: COMPLETE**
### **PUBLIC RELEASE PREPARATION: COMPLETE** (closed by AEOS-007-ERRATA-001)
### **PUBLIC RELEASE: NOT YET AUTHORISED**

> **Updated by AEOS-007-ERRATA-001 (2026-12-09).** The copyright holder has
> been confirmed by the project owner as an individual: **Lei Meng**. The
> placeholder described in this section has been replaced everywhere, and the
> unified statement is now used:
>
>     Copyright © 2026 Lei Meng. All rights reserved.
>
> This section is kept as the record of what the state was *before* that
> confirmation. The current determination is in
> `docs/aeos-007/COPYRIGHT-FINAL-VERIFICATION.md` and
> `docs/aeos-007/FINAL-GO-NO-GO.md`.

At the time this document was written the project could not be published, because
a placeholder stood in NOTICE and the SBOMs. **That condition no longer
applies.** Publication still requires explicit authorisation from the owner.

---

## 8. What happens once the name is supplied

1. Substitute the confirmed name in the 8 locations listed in §3.1
2. Regenerate `release/0.1.0/SHA256SUMS`
3. Re-run the public release gate (expect 82/82 with `C12` reporting 0 files)
4. Commit and push
5. **Await explicit owner authorisation to publish** — publication itself is
   outside what this batch was authorised to do
