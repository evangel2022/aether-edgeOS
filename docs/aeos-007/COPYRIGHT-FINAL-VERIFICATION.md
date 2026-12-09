# AEOS-007-ERRATA-001 — COPYRIGHT FINAL VERIFICATION

| Field | Value |
|---|---|
| Errata | AEOS-007-ERRATA-001 |
| Date | 2026-12-09 |
| Project | Aether-EdgeOS |
| **Copyright holder** | **Lei Meng** (individual) |
| **Unified statement** | `Copyright © 2026 Lei Meng. All rights reserved.` |
| **Determination** | **PASS — copyright finalized** |

---

## 1. Owner's decision (recorded)

| Question | Answer |
|---|---|
| Holder type | Individual |
| Name | **Lei Meng** |
| Statement form | `Copyright © 2026 Lei Meng. All rights reserved.` |

The name was **supplied by the owner**. It was **not** inferred from the GitHub
account (`evangel2022`), any e-mail address, any commit author field, or any
other project attribution.

---

## 2. Correction to the previous report

The AEOS-007 final report stated **"7 files carry the placeholder"**. That count
was wrong. An exhaustive re-scan found:

| Metric | Reported in AEOS-007 | Actual |
|---|---|---|
| Files containing the placeholder | 7 | **12** |
| Occurrences | (not stated) | **22** |

The scan was performed before any edit, with `grep -rIl` over the whole working
tree excluding `.git` and `work/`. No count in this document is assumed — every
figure below comes from that scan and the post-change verification.

---

## 3. Exact pre-change inventory (12 files, 22 occurrences)

| # | File | Occurrences |
|---|---|---|
| 1 | `NOTICE` | 2 |
| 2 | `README.md` | 2 |
| 3 | `aether-core/Cargo.toml` | 1 |
| 4 | `docs/aeos-006/AEOS-006-FINAL-DECISION.md` | 1 |
| 5 | `docs/aeos-007/AEOS-007-FINAL-REPORT.md` | 2 |
| 6 | `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` | 3 |
| 7 | `docs/aeos-007/RELEASE-READINESS.md` | 3 |
| 8 | `release/0.1.0/NOTICE` | 2 |
| 9 | `release/0.1.0/README.md` | 1 |
| 10 | `release/0.1.0/RELEASE-NOTES.md` | 1 |
| 11 | `release/0.1.0/sbom/aether-edgeos-0.1.0-edge.spdx` | 2 |
| 12 | `release/0.1.0/sbom/aether-edgeos-0.1.0-robotics.spdx` | 2 |
| | **Total** | **22** |

### 3.1 A file the task brief listed that did NOT need changing

`README.zh-CN.md` was named in the brief. It contained **no English
placeholder** — it used a Chinese-language form meaning "copyright holder name —
awaiting user confirmation", which the
English-pattern scan does not match.

That Chinese placeholder **was** found and replaced. The scan was therefore run
twice: once against the English placeholder pattern, once against the Chinese one.

---

## 4. Post-change state

### 4.1 Placeholder count

| Pattern | Files remaining |
|---|---|
| English placeholder pattern | **0 files** |
| Chinese placeholder pattern | **0 files** |
| stale "pending confirmation" wording, English and Chinese | **0 files** |

### 4.2 Files now naming the holder — 15

| # | File |
|---|---|
| 1 | `NOTICE` |
| 2 | `README.md` |
| 3 | `README.zh-CN.md` |
| 4 | `aether-core/Cargo.toml` |
| 5 | `docs/aeos-006/AEOS-006-FINAL-DECISION.md` |
| 6 | `docs/aeos-007/AEOS-007-FINAL-REPORT.md` |
| 7 | `docs/aeos-007/COPYRIGHT-ATTRIBUTION-REPORT.md` |
| 8 | `docs/aeos-007/LICENSE-COMPLIANCE-REPORT.md` |
| 9 | `docs/aeos-007/PUBLIC-RELEASE-CHECKLIST.md` |
| 10 | `docs/aeos-007/RELEASE-READINESS.md` |
| 11 | `release/0.1.0/NOTICE` |
| 12 | `release/0.1.0/README.md` |
| 13 | `release/0.1.0/RELEASE-NOTES.md` |
| 14 | `release/0.1.0/sbom/aether-edgeos-0.1.0-edge.spdx` |
| 15 | `release/0.1.0/sbom/aether-edgeos-0.1.0-robotics.spdx` |

---

## 5. What the unified statement replaced

### 5.1 In NOTICE — two occurrences, both correctly scoped

```
Line 2:   Copyright © 2026 Lei Meng. All rights reserved.           <- document header

Line 31:  Aether Core (aetherd, aether-tui)
Line 32:      Copyright © 2026 Lei Meng. All rights reserved.       <- the project's own component
Line 33:      Apache License 2.0
```

Both refer to **the project's own work**. Neither touches a third-party entry.

### 5.2 In the SBOMs

```
PackageSupplier: Person: Lei Meng
PackageCopyrightText: Copyright © 2026 Lei Meng. All rights reserved.
```

Only on the `Aether-EdgeOS` PackageName entry. All other packages keep
`PackageCopyrightText: NOASSERTION`.

### 5.3 In `Cargo.toml`

```toml
license = "Apache-2.0"
authors = ["Lei Meng"]
repository = "https://github.com/evangel2022/aether-edgeOS"
```

The licence metadata remains **Apache-2.0**. No GPL string remains in the
metadata (the one `grep` hit for "GPL" is the explanatory comment recording why
it was changed from `GPL-2.0-only`).

---

## 6. Constraints — verified one by one

| # | Constraint | Result |
|---|---|---|
| 1 | Replace placeholder with Lei Meng | ✅ 22/22 occurrences, 12 files |
| 2 | Do **not** modify the Apache-2.0 licence text | ✅ `LICENSE` SHA256 unchanged: `c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4` |
| 3 | Do **not** overwrite third-party copyright notices | ✅ all 14 component notices verbatim |
| 4 | Do **not** attribute third-party components to Lei Meng | ✅ see §7 |
| 5 | Keep `Cargo.toml` Apache-2.0 metadata correct | ✅ `license = "Apache-2.0"` |
| 6 | NOTICE consistent with actually distributed components | ✅ 14/14 named, per edition |
| 7 | Both 0.1.0 SBOMs consistent with the final attribution | ✅ `Person: Lei Meng` |

---

## 7. Third-party attribution audit

Every component in `NOTICE` keeps its **own** copyright holder. None was
rewritten to Lei Meng:

| Component | Holder in NOTICE |
|---|---|
| Aether Core | Copyright © 2026 Lei Meng. All rights reserved. ← **the project's own work** |
| BusyBox 1.37.0 | Copyright Erik Andersen and others |
| Linux kernel 6.18.66 | Copyright Linus Torvalds and contributors |
| glibc 2.42 | Copyright Free Software Foundation, Inc. and contributors |
| libstdc++ / libgcc 14.3.0 | Copyright Free Software Foundation, Inc. |
| ncurses 6.6 | Copyright Free Software Foundation, Inc. and contributors |
| e2fsprogs 1.47.3 | Copyright Theodore Ts'o and contributors |
| util-linux 2.41.4 | Copyright util-linux contributors |
| ROS 2 (51 packages) | Copyright Open Robotics and the ROS 2 contributors |
| Fast DDS 3.6.3 | Copyright eProsima |
| Fast CDR 2.3.8 | Copyright eProsima |
| foonathan_memory 1.4.1 | Copyright 2015-2023 Jonathan Muller and foonathan/memory contributors |
| console_bridge 1.0.1 | Copyright the Open Source Robotics Foundation |
| tinyxml2 11.0.0 | Copyright Lee Thomason |
| libyaml 0.2.5 | Copyright Kirill Simonov |

**13 of 14 components carry a third-party holder; only Aether Core carries
Lei Meng.** Nothing was misappropriated.

---

## 8. Frozen boundary — verified untouched

| Artefact | Pre-change | Post-change |
|---|---|---|
| `release/0.1.0-rc1` — own `SHA256SUMS` | 113 OK | **113 OK** |
| `release/0.1.0-rc2` — own `SHA256SUMS` | 117 OK | **117 OK** |
| 232 frozen files, hash multiset | snapshot | **identical** |

The rc2 SBOMs **still carry** `Copyright 2026 The Aether-EdgeOS Project`. That is
the frozen historical state and was deliberately left alone — rc2 is a frozen
artefact whose integrity record must keep verifying, and it is not published.
`0.1.0` is the artefact that will be published and it carries Lei Meng.

> **Correction recorded:** an intermediate run reported "FROZEN FILES CHANGED".
> That was a **defect in my comparison script** — the two snapshots used
> different path prefixes (`release/...` vs `/mnt/e/.../release/...`), so every
> line differed. Comparing the hash columns only, the 232 files are identical,
> and both releases verify against their own `SHA256SUMS`.

---

## 9. Determination

| Item | Status |
|---|---|
| Copyright holder identified | ✅ Lei Meng |
| Placeholder eliminated | ✅ 0 remaining, both languages |
| Unified statement applied | ✅ `Copyright © 2026 Lei Meng. All rights reserved.` |
| Apache-2.0 text untouched | ✅ |
| Third-party attribution intact | ✅ |
| Frozen releases untouched | ✅ |
| SBOM attribution consistent | ✅ |

### **Copyright finalization: PASS**
