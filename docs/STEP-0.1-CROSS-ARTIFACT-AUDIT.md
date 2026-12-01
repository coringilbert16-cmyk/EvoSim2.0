# Step 0.1 — Complete Cross-Artifact Consistency Audit

> **Status: IN PROGRESS — NOT A STEP 0.1 EXIT APPROVAL**
>
> This audit is a mandatory Step 0.1 completion gate. It verifies consistency among the live developmental board, decision register, roadmap/checklist, repository specifications and contracts, source code, tests, and CI evidence. A matching ID or hyperlink is necessary but is not proof of conformance.

**Active branch:** `implementation/step-0-foundation`  
**Board:** [EvoSim2.0 developmental board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)  
**Governing protocol:** [Traceability and Synchronization](TRACEABILITY-AND-SYNCHRONIZATION.md)  
**Decision register:** [Decision Status Register](DECISION-STATUS-REGISTER.md)  
**Roadmap:** [Development Roadmap](DEVELOPMENT-ROADMAP.md)

## 1. Audit objective

For every governing requirement and implementation task, a reader must be able to determine:

1. What the requirement means, including its scientific status: **ESTABLISHED**, **PROVISIONAL**, **UNDECIDED**, or **SUPERSEDED**.
2. Its origin: exact board page and card/shape, including approval or rationale where relevant.
3. Its stable decision ID(s), and the current register entry.
4. Its repository contract and responsible software owner.
5. Its implementation status and exact source path/API, or why implementation is not yet due.
6. Its verification evidence: test names/files, acceptance scenarios, and the CI run/commit that exercised them.
7. What remains open, including explicit blockers and dependencies.

Scientific status and implementation status must remain separate. An undecided mechanism may have an established constraint; a provisional abstraction may be implemented and tested without becoming a universal scientific rule.

## 2. Audit method and disposition vocabulary

Each item is checked board → decision register → roadmap → specification/architecture contract → source → tests → CI. Reverse checks are also required: every non-trivial checklist task, implementation module, and test group must point back to the contract and decision it serves.

- **CONSISTENT / VERIFIED** — all applicable artifacts agree and implementation evidence satisfies the contract.
- **CONSISTENT / INCOMPLETE** — artifacts agree, but implementation or verification is intentionally outstanding.
- **CONTRADICTORY** — artifacts make incompatible claims or statuses.
- **UNTRACEABLE** — a requirement, task, code path, or test lacks a reliable source/target link.
- **BOARD ACCESS PENDING** — repository evidence can be reviewed, but the authoritative board card could not yet be independently read in this audit session.

No item is closed by inference. Historical material is retained only when clearly marked historical/superseded and linked to the current authority.

## 3. Initial repository findings

| Finding | Artifact(s) | Observation | Required disposition | Status |
|---|---|---|---|---|
| AUD-001 | `STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md` | Older text presented implemented continuous position/footprint/occupancy work as future work. | Rewrote the stale sections to distinguish implemented spatial-state/path-sample validation from deferred physical movement/interpolation and transport mechanics. | RESOLVED — DOC UPDATED |
| AUD-002 | `STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md` | The status said CI verification was pending despite later full CI runs passing. | Updated the record to cite full CI run 46722792023 and its exact tested commit; explicitly limited the claim to the primitive contract layer. | RESOLVED — DOC UPDATED |
| AUD-003 | `TRACEABILITY-AND-SYNCHRONIZATION.md`, `DEVELOPMENT-ROADMAP.md` | The protocol requires every non-trivial checklist task to identify an exact board page/card, but many Step 0.1 tasks currently contain decision IDs and repository paths without an exact board anchor. | Step 0.1 decision IDs are now clickable links to Register §5, which supplies the exact board page/card shape IDs. Implementation-only tasks are identified through their contract links. The live board has now been read; the register supplies exact page/card IDs, and implementation-only tasks link to their governing contract sections. Former board discrepancies AUD-010 through AUD-013 have been corrected and read back; the full page/card-level scan remains under AUD-006. | RESOLVED — REGISTER CROSSWALK VERIFIED |
| AUD-004 | `TRACEABILITY-AND-SYNCHRONIZATION.md` | The compact module crosswalk omitted `lib.rs` from configuration/run-state ownership and did not clearly delimit the partial scope of existing modules. | Expanded the crosswalk to include `lib.rs`, distinguish configuration primitives from state/snapshot integration, and state explicitly which biological/transport systems are not yet implemented. | RESOLVED — DOC UPDATED |
| AUD-005 | Step 0.1 implementation records and roadmap | Several records cited historical CI runs and test counts without consistently distinguishing the tested commit from the current branch head. | Normalized the environment, quantity/material, configuration, reconciliation and roadmap records to distinguish historical evidence from the latest interim run and its exact tested commit. Final closing-commit CI remains a separate exit requirement. | RESOLVED — EVIDENCE SCOPED |
| AUD-010 | 05 — Environment · `shape:hex-organism-position-contract-04-proposal`; `environment.rs`; register §5 | The board card's status and formula contradicted the established register/contract/source; it also incorrectly defined position as the footprint centroid. | Updated the board card to APPROVED [EVO-SPAT-001], corrected the mapping to `X = X₀ + d(q + r/2)`, `Y = Y₀ + (√3/2)dr`, and stated that position, heading and explicit footprint are independent. Board read-back confirms the corrected formula and status. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-011 | 13 — MVS · `shape:mvs-initial-world-physical-configuration`; 14.11B · `shape:mvs-step-7-11-3h-initial-world-organism-integration`, `shape:mvs-step-7-11-3j-consolidated-initial-mvs-configuration`, `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3-initial-quantities`, `shape:mvs-step-7-11-3c-initial-mineral-spatial-distribution`, `shape:mvs-step-7-11-2b-dissolved-inventory`, `shape:mvs-step-7-11-3a-aqueous-volume-policy` | Older MVS cards interpreted 40×40 as a rectangular 1,600-patch world. | Updated all listed cards to the explicit finite axial-hex patch set; removed the 1,600-patch/rectangular commitment and marked old square-grid volumes as historical. Uniform dissolved initialization now applies to configured aqueous patches; mineral allocation uses the configured finite patch set. Actual patch-set size/radius remains unresolved. Board read-back confirms the updates. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-012 | 13 — MVS · `shape:mvs-initial-world-physical-configuration`; 14.11 — `shape:mvs-step7-11-4-environmental-physics-spatial-dynamics`; 14.11B · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3l-starting-cell-baseline`, `shape:mvs-step-7-11-3b-mineral-particle-physical-properties`, `shape:mvs-step-7-11-3k-calibration-execution-record-abc` | Legacy cards derived patch area/volume and organism occupancy from square 0.5 μm patches and a 4×2 envelope. | Marked square-patch area/volume calculations, legacy per-patch/world water-mass estimates, fixed square-grid concentration conversions and 4×2 patch mappings as historical/superseded. Retained the pure-water density reference but removed its obsolete square-grid volume-derived masses from current use. Current patch geometry is derived only from approved d/h relationships; the 3L physical cell dimensions/volume remain provisional profile anchors and do not define a patch footprint. Particle/cell-to-hex overlap and occupancy mapping remain unresolved. Board read-back confirms the updates. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-013 | 14.11 — `shape:mvs-step7-11-4-environmental-physics-spatial-dynamics` | The card instructed preservation of a finite 40×40 patch grid. | Replaced it with the finite explicit axial-hex patch-set contract; stated that reference count/radius and numerical d/h remain unresolved. Board read-back confirms the update. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-023 | 14.1–14.3 · `shape:recovered-step7-3-2`, `shape:recovered-step7-3-3`, `shape:recovered-step7-3-4`; Decision Register §5 | The RunConfiguration schema could be read as assigning initial organism placement to configuration, while placement-record ownership is explicitly undecided. The canonical world/configuration/organism schema cards were also not cross-referenced to their governing decision IDs. | Added explicit text that the RunConfiguration record does not settle placement ownership, tagged the run/config, world/environment and organism schema cards with EVO-CONFIG-001, EVO-WORLD-001/EVO-ENV-001 and EVO-SPAT-001/EVO-INFO-001 respectively, and added exact board anchors to the register. | RESOLVED — BOARD/REGISTER RECONCILED |
| AUD-022 | 14 — Canonical Data Contracts Index · `shape:canonical-contracts-step-index`; 14.1–14.3; 14.6–14.8; Step 0.1 configuration contracts | The canonical index lists Step 7.8 — Configuration & Parameters, but no standalone Step 7.8 specification card exists in the current 20-page board. Step 7.3.2 provides only a high-level RunConfiguration schema and is not clearly approved as a complete replacement. | Flagged the missing contract on the index card and added a decision-required Step 0.1 checklist item: recover the authoritative content or explicitly approve retirement/re-homing. Until resolved, do not claim the configuration contract/schema is complete. | OPEN — SCIENTIFIC/CONTRACT AUTHORITY REQUIRED |
| AUD-036 | Step 0.1 roadmap §0.1.D; `configuration.rs`; `lib.rs` | The open versioning checklist item could imply that exact version-pin mismatch rejection was not implemented, even though current tests cover it. The actual missing work is version evolution/migration policy and a compatibility matrix, not basic pinning or mismatch rejection. | Reworded the open task to distinguish implemented exact-version pinning/mismatch rejection from unimplemented version registry, migration policy and cross-version compatibility matrix. | RESOLVED — VERSIONING SCOPE CLARIFIED |
| AUD-035 | `SPECIFICATION-IMPLEMENTATION-MAP.md` system 2; `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md`; 00 Governance; MVS Step 6.6 and Step 7.3.2; EVO-CONFIG-001 | The specification map described environment configuration as owning versioned initial organism placement, while the approved board and roadmap leave the placement-record owner undecided. The configuration implementation record also risked conflating MVS placement inputs with the Rust RunConfiguration fields. | Removed the ownership assignment from the system map and clarified that MVS schema mentions placement inputs while the Rust RunConfiguration currently pins identity/version/profile/seed only. The configuration-versus-organism-profile boundary remains explicitly UNDECIDED. | RESOLVED — PLACEMENT OWNERSHIP PRESERVED AS UNDECIDED |
| AUD-034 | 13 — MVS · `shape:mvs-step6-1-unified-state-domains-ownership`, `shape:mvs-step6-2-world-environmental-patch-schema`; `environment.rs` · `SpatialOccupancy` and module traceability; Step 0.1 environment implementation record; Specification-to-Implementation Map | The code described `SpatialOccupancy` as an authoritative occupancy index while retaining organism position, heading and footprint. Without an explicit ownership note, this could be mistaken for a second authoritative organism-state store. | Clarified that the Environment index is authoritative only for occupancy membership and retains a validated spatial projection supplied by the organism owner; it is not the organism's authoritative biological/location record. Documented that integrated cross-owner changes require the atomic owner commit boundary. | RESOLVED — OWNERSHIP BOUNDARY EXPLICIT |
| AUD-033 | Step 0.1 roadmap §0.1.D; `environment.rs` `Patch::material_inventories`; `material.rs`; `configuration.rs`; test inventory | The roadmap grouped already-implemented patch-local material identity/version/quantity-basis storage and generic unresolved/provenance validation together with still-missing profile-specific initial-world schema work, making the implementation status appear less complete than it is. | Split the checklist: marked base patch-local inventory entries, generic unresolved-required blocking, and represented-field unit/provenance/profile/uniqueness validation complete with exact source/test anchors; retained profile-specific distribution parameters, catalog resolution, full-schema status coverage, approved ranges and cross-field checks as open. | RESOLVED — CHECKLIST GRANULARITY RECONCILED |
| AUD-032 | `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md`; `SPECIFICATION-IMPLEMENTATION-MAP.md`; Development Roadmap §0.1/§0.2 | The configuration implementation record and architecture map incorrectly made scheduler/RNG/event/ledger/checkpoint continuation a prerequisite before completing the initial-world schema, while the roadmap explicitly excludes those systems from Step 0.1 and places scheduler/checkpoint work in Step 0.2+. The configuration document also contained literal escaped newline markers in a heading. | Reordered the next implementation gates so Step 0.1 closes on the complete initial-world schema and cross-artifact audit; scheduler, RNG, events, ledgers and durable checkpoints are explicitly deferred to Step 0.2+. Corrected the escaped-newline formatting. | RESOLVED — MILESTONE BOUNDARY RECONCILED |
| AUD-031 | 14.11B · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`; AUD-012; EVO-WORLD-001 / EVO-CONFIG-001 | The legacy 2A card's square-grid assumptions were labeled superseded, but its derived water mass per patch/world and fixed-volume molarity conversion values remained under headings that could be read as current reference values. | Explicitly marked those derived water-mass and concentration-conversion figures as historical/superseded; retained only the 20 °C pure-water density reference and replaced the current conversion statement with actual local aqueous volume. Added decision tags and exact crosswalk references. Board read-back confirms the correction. | RESOLVED — LEGACY NUMERICAL VALUES DE-AMBIGUATED |
| AUD-030 | `crates/evosim-core/src/configuration.rs`; EVO-ENER-001; Decision Register §5 | The configuration module did not identify the approved energy-source configuration requirement in its source-level traceability header, despite the initial-world energy-source schema remaining an explicit open item. | Added EVO-ENER-001 to the module traceability header and explicitly stated that source-specific energy fields/defaults are not implemented or inferred. | RESOLVED — SOURCE TRACEABILITY UPDATED |
| AUD-029 | 13 — Minimum Viable Simulation · `shape:mvs-step6-1-unified-state-domains-ownership`, `shape:mvs-step6-3-organism-state-schema`, `shape:mvs-step6-6-reproducibility-configuration-schema`; 14.1–14.3 · `shape:mvs-step7-1-canonical-identifiers-reference-rules`, `shape:mvs-step7-2-canonical-units-quantities`; Decision Register §5 | Several Step 0.1-governing MVS/data-contract cards were updated to match approved hex/configuration/ownership rules but lacked explicit decision tags and complete register crosswalks. | Added governing decision IDs to the Step 6.1/6.3/6.6 and Step 7.1/7.2 cards, then expanded the Decision Status Register and synchronization crosswalk to include the exact card IDs. | RESOLVED — BOARD/REGISTER CROSSWALK EXPANDED |
| AUD-028 | 00 — Overview & Integrated Model · `shape:evosim-world`; Decision Register §5; Traceability Protocol §2 | The integrated overview still described the environment as a generic two-dimensional grid, without stating the approved axial-hex topology or distinguishing twelve organism headings from patch adjacency. | Replaced the generic grid wording with the finite pointy-top axial-hex patch set, six edge-sharing neighbors/no wraparound and twelve independent organism headings; added EVO-WORLD-001, EVO-MOVE-001, EVO-ENV-001 and EVO-CONFIG-001 tags and updated both repository crosswalks. Board read-back confirms the corrected wording. | RESOLVED — OVERVIEW/CROSSWALK RECONCILED |
| AUD-027 | Step 7.2 canonical units contract; `quantity.rs`; `environment.rs` `WorldGeometry` public API | `WorldGeometry` exposed derived physical lengths, patch area, volume and patch-center coordinates as bare `f64`/tuple values, despite Step 7.2 requiring SI dimensions and no unlabeled physical scalars. | Added `AreaSquareMetre`; changed derived lengths/area/volume to return typed SI quantities and patch-center mapping to return `WorldPosition`; added tests for the canonical area unit and dimensional return types. | RESOLVED — TYPED API AND TESTS ADDED |
| AUD-026 | `STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md`; 05 — Environment · `shape:hex-organism-position-contract-04-proposal`; AUD-010 | The environment implementation record still claimed the board's Spatial Contract 04 formula/status were stale, even after the live board card had been corrected and verified. | Updated the implementation record to state that the board, register, executable contract and tested `WorldGeometry::patch_center` formula now agree; corrected the test inventory's stale caveat. | RESOLVED — IMPLEMENTATION RECORD UPDATED |
| AUD-025 | 13 — Minimum Viable Simulation · `shape:mvs-step6-2-world-environmental-patch-schema`; 05 — Environment · Spatial Contracts 01–03; EVO-WORLD-001 | The approved MVS Step 6.2 patch schema still defined integer Cartesian x/y grid coordinates and rectangular patch width/height, contradicting the approved axial (q,r) hex patch identity and shared d/h-derived geometry. Step 6.1 and 6.6 also used generic grid wording that could be misread as rectangular. | Replaced the Step 6.2 patch coordinates with axial (q,r), made the explicit finite patch set authoritative, specified shared d/h geometry and derived regular-hex area/volume/center mapping, and reconciled Step 6.1/6.6 wording. Added explicit placement-owner undecided note to Step 6.6. Board read-back confirms the updates. | RESOLVED — BOARD SCHEMA RECONCILED |
| AUD-024 | Step 7.2 canonical units contract; `quantity.rs`; Step 0.1 roadmap | The approved unit contract covers a broader set of dimensions than the current quantity primitives. The initial-world schema is incomplete, so it is not yet clear which additional typed quantities (e.g. area, density, mass concentration, salinity basis) are actually required. | Added a Step 0.1 task to map every initial-world schema field to an existing typed quantity or explicit derivation before admitting it to configuration. Do not add wrappers speculatively; keep scheduler time/rates and transport kinetics in later milestones unless required by the approved Step 0.1 schema. | OPEN — QUANTITY SCHEMA COVERAGE REQUIRED |
| AUD-021 | 00 — Overview & Integrated Model · `shape:whole-board-consistency-audit-2026-12-01` | The earlier whole-board audit card correctly described its 19-page historical scope but did not point readers to the current Step 0.1 audit or its later spatial/MVS corrections. | Added a dated follow-up audit note, linked the card to the current Step 0.1 audit register, and explicitly stated that the earlier whole-board review is not a Step 0.1 closure declaration. Read-back confirms the link and text. | RESOLVED — BOARD LINKED |
| AUD-020 | Decision Status Register §5; Traceability Protocol §2; live board decision-bearing cards | The crosswalk contained one incorrect software-architecture shape ID and several broad page-only references where exact card IDs were available. | Corrected the EVO-SW-001 card ID and made EVO-ENER-001 and EVO-EVOL-001 point to exact authoritative cards; completed the EVO-SPAT-001 card list. Board decision-ID inventory was checked against all 20 pages. | RESOLVED — CROSSWALK CORRECTED |
| AUD-019 | 00 — Governance & Traceability · `shape:traceability-known-conflicts`; README; Development Roadmap | The governance page's existing watchlist did not directly link the dedicated Step 0.1 audit or state its mandatory exit-gate status. | Added the explicit Step 0.1 exit-gate status and current open finding IDs to the existing watchlist card, linked that card to this audit register, and verified by read-back. The README and roadmap link the same audit document. No separate audit-gate card is claimed. | RESOLVED — WATCHLIST/REPOSITORY LINKED |
| AUD-018 | 05 — Environment · `shape:environment-step1-spatial-rules`, `shape:environment-step4-initial-configuration`, `shape:evosim-initial-environment-approved`; 13 — MVS · `shape:mvs-scope-success-criteria` | Several older environment/MVS cards retained configurable eight-neighbor or rectangular-grid instructions beneath partial-supersession labels that did not fully explain the replacement. | Updated their supersession notes and relevant body text to state fixed six-neighbor axial-hex topology, twelve independent organism headings, explicit finite patch-set configuration, and unresolved placement ownership. Board read-back confirms the revised cards. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-017 | Master Charter, Specification-to-Implementation Map, Step 0.1 contract design, Decision Register, Configuration implementation and reconciliation record | Several repository documents still described the historical “40×40” notation as a reference count or grid, which could be read as a 1,600-patch commitment and conflict with the approved finite-hex extent contract. | Clarified across all affected repository documents that “40×40” is historical notation only; it does not establish 1,600 patches, rectangular geometry or a radius. The actual finite axial-hex patch set and reference-size migration remain unresolved. Live board cards were corrected and read back under AUD-011–AUD-013. | RESOLVED — REPOSITORY DOCS UPDATED |
| AUD-016 | `DEVELOPMENT-ROADMAP.md`, `DECISION-STATUS-REGISTER.md`, `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md` | Initial organism placement ownership was correctly marked undecided in the register/configuration record and board watchlist, but it did not have a dedicated decision-required checklist item. | Added a `[?]` Step 0.1 task requiring explicit resolution before any placement field/owner is implemented; linked it to EVO-CONFIG-001 and the integration contract. | RESOLVED — CHECKLIST UPDATED |
| AUD-015 | `environment.rs` spatial-state tests | Existing tests validated finite positions, distinct headings and explicit footprints separately, but did not directly assert the approved independence of all three fields within organism state. | Added `organism_position_heading_and_explicit_footprint_are_independent`, with independent position-only, heading-only and footprint-only changes. CI passed on commit `01f535f8766dbed2b26892f78c48f29157beeda5` in run [46732165194](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46732165194), with 75 Rust tests. | RESOLVED — TEST AND CI PASS |
| AUD-014 | 05 — Environment · `shape:hex-organism-position-contract-04-proposal`; `DECISION-STATUS-REGISTER.md` | The register's EVO-SPAT-001 crosswalk omitted the exact Spatial Contract 04 card that specifies continuous position and patch-center mapping. | Added the exact board page/card ID to the register and traceability crosswalk. The board card content was corrected and read back under AUD-010. | RESOLVED — CROSSWALK UPDATED |
| AUD-009 | Step 0.1 contract and Rust module headers | The executable contract's governing ID list omitted software/environment decisions, and the configuration/run-state source headers did not fully expose their traceability. | Added the missing governing IDs to the contract and source headers, including the explicit note that energy-source schema fields remain open. | RESOLVED — DOC UPDATED |
| AUD-008 | `SPECIFICATION-IMPLEMENTATION-MAP.md` | Several major system rows described governing requirements but did not name their stable decision IDs. | Added governing decision IDs to all 13 system rows, allowing each row to resolve through the register's board-card crosswalk. | RESOLVED — DOC UPDATED |
| AUD-007 | `STEP-0.1-RECONCILIATION-RECORD.md` | Its board inventory says 19 pages, while the current board inventory includes the later-added Governance & Traceability page (20 pages). | Clarified that the reconciliation record reviewed 19 technical pages at the time and that the current 20th governance page was added later. | RESOLVED — DOC UPDATED |
| AUD-006 | Live tldraw board | Inventory: 20 pages, 567 shapes, 260 geo cards and 187 status-bearing cards. All 13 stable decision IDs appear on the board; all 37 Decision Register and 36 Traceability shape references resolve to live shapes. Relevant spatial/MVS cards and known geometry conflicts were inspected and corrected. The semantic pass over all 187 status-bearing cards is not complete; the editor disconnected/timed out during the latest read pass. | Resume the semantic card-by-card scan when the editor connection is responsive; reconcile each remaining decision-bearing card against status, register, roadmap, contract, source and tests. Do not close Step 0.1 until complete. | IN PROGRESS — CONTENT AUDIT OPEN |

These are initial findings, not the complete audit result. AUD-006, AUD-022 and AUD-024 remain open: the complete 20-page card-level scan is not complete, the missing Step 7.8 configuration contract needs authority resolution, and Step 7.2 quantity coverage needs a schema-to-type matrix. AUD-010 through AUD-014, AUD-018, AUD-019 and AUD-025 were resolved through live board/read-back and crosswalk updates; AUD-026 resolved a stale implementation-record statement; AUD-027 resolved untyped physical geometry outputs; AUD-028 resolved the integrated overview's generic-grid wording; AUD-029 expanded MVS/data-contract card cross-references; AUD-030 completed configuration source traceability; AUD-031 removed residual legacy numerical ambiguity; AUD-032 reconciled the Step 0.1/0.2 boundary; AUD-033 reconciled implemented configuration primitives against remaining profile-schema work; AUD-034 clarified spatial occupancy ownership; AUD-035 preserved initial-placement ownership as undecided; AUD-036 clarified versioning/migration scope; AUD-014 and AUD-015 are resolved. AUD-009 was resolved by adding the missing decision references. AUD-007 was resolved by clarifying the historical page count. The specification map's system rows have since been given explicit governing decision IDs; that edit is recorded as AUD-008 below. Additional findings must be appended as the remaining specification, code, and test surfaces are checked.

## 3A. Live board inventory — inspected 2026-12-01

The connected board returned 20 pages. The following inventory is the live page list and shape count at inspection time; page/card IDs, not page titles alone, are used in the decision register.

| Board page | Page ID | Shape count |
|---|---|---:|
| 00 — Governance & Traceability | `page:l7PvNegLoUW1IjUIKjqn-` | 14 |
| 00 — Overview & Integrated Model | `page:page` | 53 |
| 01 — Project Charter & Core Principles | `page:jD1SRy5TgzvLCBaCRtill` | 33 |
| 02 — Shared Material System | `page:tWSXu_wIgB_4jFGI-6Gzg` | 3 |
| 03 — Reactions Foundation | `page:r4Q4nGjhl7slx2YnofSbS` | 112 |
| 04 — Structures & Information | `page:3YIMJzWqoRDHXBwGzB-xt` | 159 |
| 05 — Environment | `page:pfnCJ-TwEY-4bRZaOgBxz` | 27 |
| 06 — Growth | `page:FEVtyfYeUiwnY16_3x3Cj` | 7 |
| 07 — Reproduction | `page:DPYquPYDdGQANfDC8FzsE` | 7 |
| 08 — Viability & Maintenance | `page:L_M9AzLpnu28AipJG8aBH` | 6 |
| 09 — Death, Recycling & Population Dynamics | `page:mjAFUCpX6F895OPXl6Nou` | 6 |
| 12 — Software Architecture | `page:N3qtZBHeISg7E9gsaOInF` | 9 |
| 13 — Minimum Viable Simulation | `page:c2_M0DWAkGNgsEwJM_of1` | 17 |
| 14 — Canonical Data Contracts (Index) | `page:HHtyngQ-xa0aQqn7NHtjS` | 3 |
| 14.1–14.3 — Core Data Contracts & Entity Schemas | `page:Xkcr88FS1YX--HxwXQiJg` | 10 |
| 14.4–14.5 — Transformations & Processes | `page:V5d3SZx6bRCTviyJZvhlr` | 27 |
| 14.6–14.8 — Persistence, Validation & Configuration | `page:QmbLi6ts4hUFWm1yyx39c` | 17 |
| 14.9–14.10 — Events, Observability & Acceptance | `page:3YQNIXpIB1QOYKr0nsbGV` | 18 |
| 14.11 — Algorithms, Chemistry & Numerical Specifications | `page:GUa5RqwAabti_xHoWm_hG` | 16 |
| 14.11B — Initial World & Numerical Calibration | `page:ZC6TSbqidzOCXx3vQ1VPn` | 24 |

The inventory confirms the 20-page count. The Governance & Traceability page now also has a dedicated linked Step 0.1 audit exit-gate card (`shape:traceability-audit-gate`) pointing to this audit register. This does not itself close the card-by-card scientific status audit. The high-density Reactions and Structures pages, and the full MVS/calibration sequence, still require systematic card-level reconciliation.

### 3B. Live decision-ID and board-reference integrity — inspected 2026-12-01

A second live-board pass verified the current cross-reference layer:

- Board inventory: **20 pages, 567 total shapes, 260 geo cards**; 187 cards contain an explicit status term (APPROVED / ESTABLISHED / PROVISIONAL / UNDECIDED / SUPERSEDED / OPEN / PENDING / DRAFT).
- The Decision Status Register contains **13 unique stable decision IDs**. All 13 appear on the live board, and the board contains no unregistered decision IDs.
- The Decision Status Register contains **37 unique `shape:` references**; all 37 resolve to live shapes on the current board.
- The Traceability and Synchronization document contains **36 unique `shape:` references**; all 36 resolve to live shapes on the current board.

This proves reference integrity only. It does not prove that every one of the 187 status-bearing cards has been semantically reconciled with every linked decision, contract, source and test. That content-level pass remains open under AUD-006.

## 4. Audit coverage register

### Current Step 0.1 executable test inventory

The active Rust foundation currently contains 77 unit tests across the six implementation modules below. This is an inventory, not yet a claim that every approved requirement has complete test coverage.

| Source module | Test count | Current coverage represented | Known coverage boundary |
|---|---:|---|---|
| `identity.rs` | 6 | Typed ID separation, blank rejection, opaque-value preservation, schema-version distinction. | Does not establish lifecycle/creation semantics for domain entities not yet implemented. |
| `quantity.rs` | 15 | Finite/nonnegative SI values, zero/absence distinction, arithmetic overflow/underflow, temperature/concentration conversions, explicit material basis, typed square-metre area, joule energy separation, pH finite-only behavior. | Precision/serialization policy and unrepresented compound dimensions remain open. |
| `material.rs` | 5 | Versioned material identity, display-name validity, inventory identity/version/quantity-basis retention. | No catalog resolution, constituent ledger, R1–R10 pool mechanics or conservation ledger. |
| `environment.rs` | 27 | Finite axial-hex world, six-neighbor symmetry/no-wrap, typed physical geometry and patch-center positions, twelve headings, continuous position, explicit footprints, direct position/heading/footprint independence, occupancy/path validation and atomicity, patch inventory identity. | No physical movement/interpolation, position-to-footprint mapping, transport execution, boundary flux, condition provenance or material ledger. Spatial Contract 04's board formula/status were corrected and verified under AUD-010. |
| `configuration.rs` | 15 | Typed parameter status/value/provenance, unit compatibility, profile scope, immutable pins, unresolved required/optional behavior, initial-world reference. | Complete initial-world field schema, per-patch condition provenance/ranges, environmental energy-source records and initial placement ownership remain open. Reference world-size migration (40×40 phrase versus explicit finite hex patch set) is also unresolved; no 1,600-patch or square-area assumption is authorized. |
| `lib.rs` | 9 | Run initialization/tick shell, in-memory snapshot retention, version/pin mismatch rejection, tick overflow atomicity. | No scheduler, RNG stream, event/ledger history, durable serialization or restore-and-continue. |

### Step 0.1 requirement-to-test name matrix

The following names are the exact Rust unit tests in the active foundation. The decision IDs identify the governing requirement family; the test name is the verification anchor. Tests prove only the behavior they exercise, not broader scientific mechanisms.

| Module / decision IDs | Exact test names |
|---|---|
| `identity.rs` · EVO-SW-001 | `identifiers_reject_empty_and_whitespace_values`; `every_persistent_identifier_domain_rejects_blank_values`; `identifiers_preserve_nonblank_opaque_values_without_normalizing_them`; `identifiers_preserve_opaque_contents`; `different_id_domains_are_distinct_types`; `schema_version_is_not_an_entity_identifier` |
| `quantity.rs` · EVO-MAT-001, EVO-ENV-001, EVO-ENER-001, EVO-WORLD-001 | `rejects_negative_and_non_finite_si_values`; `every_si_quantity_wrapper_rejects_negative_and_non_finite_values`; `temperature_boundary_conversion_round_trips_without_changing_storage_unit`; `ph_is_finite_but_not_artificially_clamped_to_a_conventional_range`; `zero_is_valid_and_distinct_from_absence`; `material_quantity_basis_is_explicit`; `subtraction_distinguishes_underflow_from_incompatible_basis`; `count_is_integral_and_checked`; `concentration_conversion_rejects_non_finite_input_and_reports_conversion_overflow`; `concentration_conversion_uses_exact_canonical_scale`; `temperature_conversion_rejects_below_absolute_zero`; `checked_float_arithmetic_rejects_overflow_and_underflow_without_wrapping`; `floating_material_quantities_keep_zero_distinct_from_absence`; `energy_is_a_separate_si_quantity`; `area_uses_canonical_square_metre_unit` |
| `material.rs` · EVO-MAT-001 | `material_definition_requires_identity_version_and_name`; `definition_rejects_missing_name_or_zero_version`; `inventory_entry_retains_material_version_and_quantity_basis`; `inventory_entries_preserve_material_definition_versions_independently`; `inventory_entry_rejects_zero_definition_version` |
| `environment.rs` · EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001, EVO-ENV-001 | `geometry_rejects_positive_inputs_whose_derived_dimensions_underflow_to_zero`; `axial_neighbor_offsets_are_exactly_six_and_symmetric`; `finite_world_returns_only_present_neighbors_and_never_wraps`; `arbitrary_finite_sets_allow_holes_and_disconnected_components`; `rejects_empty_world_and_duplicate_ids_or_coordinates`; `pointy_top_physical_geometry_uses_one_independent_scale`; `geometry_outputs_preserve_dimensional_quantity_types`; `axial_physical_mapping_obeys_origin_and_pointy_top_orientation`; `all_six_axial_neighbors_are_exactly_one_center_spacing_apart`; `twelve_headings_are_distinct_and_independent_of_patch_neighbors`; `spatial_position_accepts_negative_world_coordinates_but_rejects_nonfinite`; `explicit_footprint_is_unique_nonempty_and_not_shape_inferred`; `organism_position_heading_and_explicit_footprint_are_independent`; `occupancy_registration_rejects_missing_patches_and_overlap`; `movement_checks_every_supplied_full_footprint_before_atomic_commit`; `occupancy_is_bound_to_the_world_where_it_was_created`; `failed_move_commit_preserves_all_organism_states_and_occupancy`; `movement_with_partial_footprint_overlap_updates_only_changed_patches`; `removing_an_organism_clears_only_its_occupied_patches`; `failed_registration_does_not_bind_or_mutate_occupancy`; `invalid_patch_in_a_later_movement_sample_leaves_occupancy_unchanged`; `movement_path_preserves_sample_order_and_allows_repeated_footprints`; `occupancy_index_remains_consistent_through_adversarial_operation_sequence`; `movement_path_must_start_at_registered_footprint`; `rejects_nonpositive_or_nonfinite_geometry`; `patch_inventory_keeps_material_identity_and_quantity_basis`; `duplicate_material_inventory_identity_is_rejected` |
| `configuration.rs` · EVO-CONFIG-001, EVO-WORLD-001, EVO-MAT-001, EVO-ENV-001, EVO-ENER-001 | `unresolved_parameters_remain_explicitly_without_values`; `optional_unresolved_parameters_do_not_block_run_configuration`; `resolved_parameter_statuses_require_values`; `rejects_values_on_unresolved_parameters_and_missing_resolved_values`; `parameter_value_type_must_match_declared_unit`; `provenance_requires_units_source_rationale_and_profile_scope`; `environment_configuration_pins_immutable_versions_and_world`; `run_configuration_pins_exact_environment_model_catalog_and_schema_versions`; `unresolved_required_parameter_blocks_run_initialization`; `run_configuration_rejects_each_changed_environment_version_pin`; `selected_profile_must_match_every_parameter_provenance_scope`; `vector_parameter_sets_reject_mixed_provenance_profiles`; `parameter_sets_reject_duplicate_parameter_ids`; `empty_parameter_sets_cannot_initialize_a_run`; `rejects_zero_schema_version` |
| `lib.rs` · EVO-SW-001, EVO-CONFIG-001 | `new_run_starts_at_zero_and_advances`; `snapshot_round_trip_preserves_run_pins_world_and_clock`; `snapshot_retains_the_exact_environment_configuration_and_profile`; `rejects_unknown_snapshot_schema`; `rejects_snapshot_with_mismatched_configuration_schema`; `rejects_snapshot_when_retained_configuration_does_not_match_run_pins`; `rejects_snapshot_from_another_engine_version`; `rejects_unsupported_environment_configuration_schema`; `rejects_tick_overflow_without_mutating_state` |

### Step 0.1 requirements with no complete test coverage yet

The following roadmap requirements are intentionally not counted as verified by the 77-test inventory. They either have no executable schema/API yet, depend on unresolved scientific authority, or have only partial foundation coverage.

| Step 0.1 requirement | Existing evidence | Test disposition / blocker |
|---|---|---|
| Python analysis checks | `analysis/` currently contains only its README; no executable Python package/test suite is present. | Conditional CI task is not yet due. Add Python checks when executable analysis tests exist. |
| Additional compound quantity types | Existing typed primitives cover current foundation dimensions; area is now typed. Mass concentration, mass density, salinity basis and water-availability semantics remain unresolved. | No tests for types that have not been approved/implemented. Resolve the initial-world schema and Step 7.8 authority first. |
| Numerical d/h and reference finite patch-set size/radius | `World` stores an explicit finite axial patch set; geometry validates d/h relationships. | No numeric calibration tests: d/h and reference-size/radius remain unresolved. Generic finite-set/geometry tests do not select a scientific default. |
| Complete initial-world field schema | Current `EnvironmentConfiguration` owns a validated `World` and typed parameter set. | No end-to-end schema test for energy-source records, per-patch condition provenance/ranges, complete material distributions or cross-field physical consistency; these fields are not implemented. |
| Initial organism placement ownership | Board and configuration schema now explicitly retain the undecided status. | No placement-owner API/test is permitted until the user resolves ownership. |
| Step 7.8 configuration and parameter contract | Canonical index lists Step 7.8, but no standalone detailed contract card was found. MVS Step 6.6 and reconstructed Step 7.3.2 provide partial configuration context, not an approved replacement. | Blocked on recovery or explicit retirement/re-homing of Step 7.8. Do not infer missing parameter rules. |
| Unit ranges, cross-field consistency and provenance for every initial-world field | Parameter constructors enforce exact unit-tag compatibility and provenance/profile scope for represented values. | Only represented-value tests exist. No complete range/cross-field tests until the authoritative field schema and allowed ranges are settled. |
| Configuration schema/model/catalog version evolution and migration | Immutable version pins and snapshot mismatch rejection are tested. | No version migration/compatibility matrix or evolution tests yet; exact migration policy remains unimplemented. |
| Durable persistence, scheduler/RNG continuation, event/ledger replay | In-memory snapshot retention and pin validation are tested. | Explicitly out of Step 0.1 or deferred to later milestones; the current snapshot is not a durable checkpoint and must not be described as one. |

### Step 7.2 quantity-to-implementation coverage

This is a gap inventory, not approval to add every wrapper immediately. The missing Step 7.8 configuration contract and incomplete initial-world schema must determine which dimensions are actually admitted in Step 0.1.

| Approved quantity domain | Current representation | Audit disposition |
|---|---|---|
| Length (m) | `LengthMetre`; `WorldGeometry` exposes side length, flat-to-flat/point-to-point diameters and shared edge length as typed values. Axial patch-center coordinates return `WorldPosition` with metre-labelled accessors. | Implemented for current geometry API. |
| Area (m²) | `AreaSquareMetre`; `WorldGeometry::patch_area()` returns the typed value. | Implemented for current geometry API; no independent area configuration field is introduced. |
| Volume (m³) | `VolumeCubicMetre`; `WorldGeometry::patch_volume()` returns the typed value. | Implemented for current geometry API. |
| Mass (kg) | `MassKg`; material inventory supports mass basis. | Implemented for current foundation. |
| Amount (mol) | `AmountOfSubstanceMol`; material inventory supports amount basis. | Implemented for current foundation. |
| Molar concentration (mol/m³) | `ConcentrationMolPerCubicMetre`, including mol/L boundary conversion. | Implemented for current foundation. |
| Mass concentration (kg/m³) | No dedicated wrapper. | Potential schema gap; decide if required for initial analytical totals/heterogeneous materials before configuration admission. |
| Mass density (kg/m³) | No dedicated wrapper. | Potential schema gap for mineral/particle volume derivation; determine milestone ownership and required profile fields. |
| Temperature (K) | `TemperatureKelvin`, with Celsius input conversion. | Implemented for current foundation. |
| Pressure (Pa) | `PressurePascal`. | Implemented for current foundation. |
| pH (dimensionless/logarithmic) | `PhValue`, finite-only and intentionally not clamped to a universal 0–14 range. | Implemented for current foundation. |
| Salinity | No dedicated semantic type or basis in the current schema. | Open; basis must be explicitly selected before the field is admitted. |
| Water availability | No dedicated semantic type; may be derived from accounted water and local conditions or represented as an explicitly defined dimensionless accessibility measure. | Open; do not duplicate water inventory. |
| Energy (J) | `EnergyJoule`, distinct from material quantity basis and ATP. | Implemented as a physical energy quantity; ATP reserve mechanics are not implemented in Step 0.1. |
| Time/rates/power | No dedicated wrappers in the current foundation. | Scheduler/process time and rate types belong to Step 0.2; transport kinetics belong to Step 0.3 unless an approved Step 0.1 configuration field requires them. |

No wrapper should be added merely because a unit appears in the general Step 7.2 vocabulary. Conversely, no configuration field may be admitted as an untyped scalar or arbitrary unit string when its dimensional/semantic contract requires a typed quantity. AUD-024 remains open until the final initial-world schema and Step 7.8 authority are reconciled.

**Interpretation limits:** The matrix verifies the current primitive contracts only. It does not claim a complete initial-world configuration schema, durable serialization, scheduler/RNG determinism, material/energy ledgers, environmental transport, physical movement/interpolation, position-to-footprint mapping, transaction execution, or biological behavior. Those are explicitly open or later-milestone work.

Latest interim CI run [46739711126](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46739711126) passed formatting, Clippy, all 77 workspace Rust tests and GUI build on commit `2441a896c8a880d39795961113601b955965c38c`. This includes the direct independence regression test added under AUD-015. The run is interim: later board/document reconciliation changes still require a final CI run on the exact closing commit.

| Surface | Required coverage | Status |
|---|---|---|
| Live tldraw board | 20-page inventory confirmed; decision-bearing cards and key spatial/MVS geometry cards inspected. Complete status/obsolete-statement scan and correction read-back remain open. | IN PROGRESS |
| Decision Status Register | Every decision ID; status; scope/boundary; board anchor; open questions; no missing or duplicate IDs. | IN PROGRESS |
| Development Roadmap | Every task and exit criterion; IDs; board/contract/source/test links; correct completion state; no orphan tasks. | IN PROGRESS |
| Scientific and architecture specifications | Master Charter, Architecture, Specification-to-Implementation Map, executable foundation contract, reconciliation record, configuration/environment/quantity implementation records. | IN PROGRESS |
| Rust implementation | All modules and public APIs; ownership; invariants; failure atomicity; no behavior beyond approved contracts. | NOT YET COMPLETE |
| Tests | Every Step 0.1 requirement has relevant positive, negative, boundary and failure-atomicity coverage where applicable; tests do not encode undecided biology. | NOT YET COMPLETE |
| CI and evidence | Exact branch head, commit, workflow run, required jobs and test counts; stale run claims corrected. | IN PROGRESS |
| GUI and analysis boundaries | GUI remains non-authoritative; preview adapter is explicit; analysis remains observer/validator; no duplicated simulation logic. | NOT YET COMPLETE |

## 5. Required audit passes

### Pass A — Scientific authority and board inventory
- Inventory every board page and decision-bearing card.
- Verify all stable IDs and exact page/card anchors.
- Verify established/provisional/undecided/superseded status against the approved board and subsequent explicit approvals.
- Find obsolete statements that remain visually current.
- Verify the board's governance page and status watchlist point to the correct current repository locations.

### Pass B — Register and roadmap completeness
- Reconcile every register decision against the board.
- Reconcile every non-trivial roadmap task against the register, board and contract.
- Verify each completed item has implementation/test evidence and each incomplete item has a clear completion condition.
- Check for orphan decisions, tasks, contracts, code and tests.

### Pass C — Contract and architecture correctness
- Audit all normative statements in the Master Charter, Architecture, Specification-to-Implementation Map, Step 0.1 contract design and implementation records.
- Verify ownership, inputs/outputs, invariants, units, provenance, error behavior and scope.
- Preserve unresolved scientific decisions as unresolved.
- Resolve contradictory historical wording without erasing decision history.

### Pass D — Source and test conformance
- Audit every Step 0.1 source module and public API against the contract.
- Map each invariant to tests, including invalid values, edge cases, failed operations and no-partial-mutation guarantees.
- Identify untested public APIs, dead/duplicated abstractions and code with no approved requirement.
- Run relevant tests and full CI only after source/document changes are reconciled.

### Pass E — Final closure
- Update the board, register, roadmap, contracts, code comments and test references in one coordinated pass.
- Record exact branch head, commit SHA, CI run URL and results.
- Close this audit only when all Step 0.1 requirements are verified or explicitly documented as out of scope/deferred by the approved milestone boundary.
- Do not use Step 0.1 closure to imply Step 0.2, 0.3 or biological mechanics are complete.

## 6. Step 0.1 exit rule

Step 0.1 cannot be marked complete while this audit is open. Audit closure requires:
- no unresolved contradiction or untraceable Step 0.1 requirement;
- all established Step 0.1 contracts implemented and verified;
- provisional implementation choices labelled and protected from universal interpretation;
- undecided science explicitly excluded from implementation;
- complete board/register/roadmap/contract/source/test cross-references;
- passing CI on the exact closing commit.

