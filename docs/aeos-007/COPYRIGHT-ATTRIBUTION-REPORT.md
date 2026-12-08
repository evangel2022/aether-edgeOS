# AEOS-007 — COPYRIGHT ATTRIBUTION REPORT

| Field | Value |
|---|---|
| Batch | AEOS-007 (public release preparation) |
| Date | 2026-12-08 |
| Target version | `0.1.0` |
| **Copyright holder** | **individual — name pending owner confirmation** |
| Placeholder in use | `[COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]` |
| **Status** | **BLOCKING for public release** |

---

## 1. Owner's decision (recorded verbatim in effect)

| Question | Answer |
|---|---|
| Who holds the copyright? | **An individual** |
| Will a company be the rights holder? | **No** |
| Is the individual's name confirmed? | **No — pending** |
| May the name be inferred from account names, e-mail addresses, or other project attribution? | **No** |

Consequence: every place that must name the copyright holder now carries the
placeholder, and **no name has been inferred from the GitHub account name
(`evangel2022`), any e-mail address, or any commit author field.**

---

## 2. What the project's licence says

The project licence is **Apache License 2.0**, and the `LICENSE` file is the
**unmodified** canonical text:

| Check | Result |
|---|---|
| File size | 11,357 bytes |
| SHA256 | `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4` |
| Section header present | ✅ |
| Sections 1–9 present | ✅ |
| APPENDIX present | ✅ |
| Project-specific copyright line inserted into the licence text | **none** |
| Appendix template still untouched | ✅ `Copyright [yyyy] [name of copyright owner]` |

**The licence text was not modified.** Apache-2.0 places the copyright notice
outside the licence body (in `NOTICE`, source headers, and distribution
metadata), which is where the placeholder lives. This keeps the legal text
verbatim while still marking the holder as unresolved.

---

## 3. Every location requiring the holder name

### 3.1 Blocking — present in shipped artefacts

| # | File | What it contains | Publication impact |
|---|---|---|---|
| 1 | `NOTICE` | `Copyright 2026 [COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]` | **Ships inside every image** at `/usr/share/licenses/aether-edgeos/` and is the Apache-2.0 §4(d) notice |
| 2 | `aether-core/Cargo.toml` | `authors = ["[COPYRIGHT HOLDER NAME — PENDING USER CONFIRMATION]"]` | Distribution metadata of the Rust workspace |
| 3 | `release/0.1.0/sbom/aether-edgeos-0.1.0-edge.spdx` | `PackageCopyrightText` and `PackageSupplier: Person:` | SBOM is a delivered artefact |
| 4 | `release/0.1.0/sbom/aether-edgeos-0.1.0-robotics.spdx` | same | same |

### 3.2 Documents (repository, not shipped in images)

| # | File | Note |
|---|---|---|
| 5 | `README.md` | states "Copyright: [placeholder]" |
| 6 | `README.zh-CN.md` | same, Chinese |
| 7 | `release/0.1.0/README.md` | release package readme |
| 8 | `release/0.1.0/RELEASE-NOTES.md` | §9 Licence |
| 9 | `release/0.1.0-rc2/FINAL-GO-NO-GO.md` | §6 |
| 10 | `docs/aeos-006/AEOS-006-FINAL-DECISION.md` | §8 |
| 11 | `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` | this file |

### 3.3 Historical artefacts — intentionally NOT changed

| File | Reason |
|---|---|
| `release/0.1.0-rc1/NOTICE` | rc1 is a frozen, superseded historical release; its `SHA256SUMS` must keep verifying |
| `release/0.1.0-rc1/sbom/*.spdx` | same |

> These still contain the earlier string `The Aether-EdgeOS Project`. They are
> **not** shipped to the public — rc1 was withheld as not releasable — and
> rewriting them would break the frozen integrity record. They are listed here
> so the discrepancy is deliberate and visible, not accidental.

---

## 4. What the placeholder replaced

Before AEOS-007, the project asserted `Copyright 2026 The Aether-EdgeOS Project`
in `NOTICE`, both rc2 SBOMs and two decision documents. That string named an
**unnamed collective**, not a legal person, and was never backed by evidence.

AEOS-007:

- replaced it with the explicit placeholder in all current artefacts (§3.1, §3.2)
- changed the SBOM `PackageSupplier` from `Organization: Aether-EdgeOS Project`
  to `Person: [placeholder]`, consistent with the owner's decision that the
  holder is an individual
- left the historical rc1 artefacts untouched (§3.3)

---

## 5. Verification

| Check | Result |
|---|---|
| Placeholder present in `NOTICE` | ✅ 2 occurrences |
| Placeholder present in `Cargo.toml` authors | ✅ |
| Placeholder present in both 0.1.0 SBOMs | ✅ |
| Old collective string in current artefacts | **0** (only frozen rc1 retains it) |
| Name inferred from any account/e-mail/handle | **none** |
| Apache-2.0 text modified | **no** |

---

## 6. What is needed to close this

The owner must supply the exact legal name to appear as copyright holder.

When the name is confirmed, it must be substituted in **all** locations in §3.1
and §3.2. Recommended form:

```
Copyright 2026 <Confirmed Legal Name>
```

and, in the SBOMs:

```
PackageSupplier: Person: <Confirmed Legal Name>
PackageCopyrightText: Copyright 2026 <Confirmed Legal Name>
```

Two decisions the owner should also confirm:

1. **Name form** — full legal name vs. a registered pseudonym. Apache-2.0 does
   not require a legal name, but a public release should carry an identifier the
   holder is content to have attributed to them indefinitely.
2. **Contact for licence enquiries** — the current `SOURCE-OFFER.txt` gives only
   the repository URL. A public release may warrant a dedicated address.

---

## 7. Determination

| Item | Status |
|---|---|
| Copyright holder identified | ❌ pending owner confirmation |
| Placeholder correctly applied, no inference made | ✅ |
| Apache-2.0 licence text unmodified | ✅ |
| Attribution complete once the name is inserted | ✅ (all locations enumerated) |
| **Public release blocking** | **YES — placeholder must not be published** |

**This report cannot conclude "copyright attribution complete" while the
placeholder stands.** The release is prepared to the point where inserting one
confirmed name finishes it.
