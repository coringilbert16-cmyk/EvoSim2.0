# EvoSim2.0 — Cross-Artifact Synchronization Audit

> **Current reconciliation status: D1–D10 and shared process/request/transaction contracts AUD-067–AUD-087 reconciled across the relevant GitHub records and live board cards, with read-back verified on 2026-12-03. Open: cross-attempt retry provenance, Indeterminate/no-commit disposition and concrete transaction reconciliation protocol. Other historical audit findings (including AUD-042 and environment-board synchronization items) remain separately scoped; this does not close Step 0.1 or certify implementation/tests/CI.**
>
> This audit verifies that the live developmental board, decision register, roadmap/checklist, repository specifications and implementation contracts use consistent wording/statuses and cross-reference their governing sources. It records missing or conflicting material without resolving scientific questions. It does not certify model completeness, code correctness, test sufficiency, or milestone completion. Those remain separate workstreams.

**Active branch:** `implementation/step-0-foundation`  
**Board:** [EvoSim2.0 developmental board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)  
**Governing protocol:** [Traceability and Synchronization](TRACEABILITY-AND-SYNCHRONIZATION.md)  
**Decision register:** [Decision Status Register](DECISION-STATUS-REGISTER.md)  
**Roadmap:** [Development Roadmap](DEVELOPMENT-ROADMAP.md)

## 1. Audit objective

For every governing decision and non-trivial checklist/contract item, a reader must be able to determine:

1. What the requirement means, including its scientific status: **ESTABLISHED**, **PROVISIONAL**, **UNDECIDED**, or **SUPERSEDED**.
2. Its origin: exact board page and card/shape, including approval or rationale where relevant.
3. Its stable decision ID(s), and the current register entry.
4. Its repository contract and responsible software owner.
5. Its implementation status and exact source path/API, or why implementation is not yet due.
6. Its verification reference (test/source/CI location) where applicable, without treating that evidence as scientific authority.
7. What remains open, including explicit source gaps, conflicts and dependencies.

Scientific status and implementation status must remain separate. An undecided mechanism may have an established constraint; a provisional abstraction may be implemented and tested without becoming a universal scientific rule.

## 2. Audit method and disposition vocabulary

Each item is checked board → decision register → roadmap → specification/architecture contract. Where source, tests and CI exist, their references are checked for traceability only. Reverse checks confirm that every non-trivial checklist task and implementation contract points back to its governing decision/source; code correctness and test sufficiency are separate audits.

- **CONSISTENT / VERIFIED** — all applicable artifacts agree and implementation evidence satisfies the contract.
- **CONSISTENT / INCOMPLETE** — artifacts agree, but implementation or verification is intentionally outstanding.
- **CONTRADICTORY** — artifacts make incompatible claims or statuses.
- **UNTRACEABLE** — a requirement, task, code path, or test lacks a reliable source/target link.
- **BOARD ACCESS PENDING** — repository evidence can be reviewed, but the authoritative board card could not yet be independently read in this audit session.
- **SPECIFICATION GAP — TRACKED** — the source or rule is missing/undecided, but all artifacts consistently preserve that gap; it is not a synchronization blocker.

No item is closed by inference. Historical material is retained only when clearly marked historical/superseded and linked to the current authority.

## 3. Initial repository findings

| Finding | Artifact(s) | Observation | Required disposition | Status |
|---|---|---|---|---|
| AUD-001 | `STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md` | Older text presented implemented continuous position/footprint/occupancy work as future work. | Rewrote the stale sections to distinguish implemented spatial-state/path-sample validation from deferred physical movement/interpolation and transport mechanics. | RESOLVED — DOC UPDATED |
| AUD-002 | `STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md` | The status said CI verification was pending despite later full CI runs passing. | Updated the record to cite full CI run 46722792023 and its exact tested commit; explicitly limited the claim to the primitive contract layer. | RESOLVED — DOC UPDATED |
| AUD-003 | `TRACEABILITY-AND-SYNCHRONIZATION.md`, `DEVELOPMENT-ROADMAP.md` | The protocol requires every non-trivial checklist task to identify an exact board page/card, but many Step 0.1 tasks currently contain decision IDs and repository paths without an exact board anchor. | Step 0.1 decision IDs are now clickable links to Register §5, which supplies the exact board page/card shape IDs. Implementation-only tasks are identified through their contract links. The live board has now been read; the register supplies exact page/card IDs, and implementation-only tasks link to their governing contract sections. Former board discrepancies AUD-010 through AUD-013 have been corrected and read back; the full page/card-level semantic scan and cross-artifact read-back were completed under AUD-006. | RESOLVED — REGISTER CROSSWALK VERIFIED |
| AUD-004 | `TRACEABILITY-AND-SYNCHRONIZATION.md` | The compact module crosswalk omitted `lib.rs` from configuration/run-state ownership and did not clearly delimit the partial scope of existing modules. | Expanded the crosswalk to include `lib.rs`, distinguish configuration primitives from state/snapshot integration, and state explicitly which biological/transport systems are not yet implemented. | RESOLVED — DOC UPDATED |
| AUD-005 | Step 0.1 implementation records and roadmap | Several records cited historical CI runs and test counts without consistently distinguishing the tested commit from the current branch head. | Normalized the environment, quantity/material, configuration, reconciliation and roadmap records to distinguish historical evidence from the latest interim run and its exact tested commit. Final closing-commit CI remains a separate exit requirement. | RESOLVED — EVIDENCE SCOPED |
| AUD-010 | 05 — Environment · `shape:hex-organism-position-contract-04-proposal`; `environment.rs`; register §5 | The board card's status and formula contradicted the established register/contract/source; it also incorrectly defined position as the footprint centroid. | Updated the board card to APPROVED [EVO-SPAT-001], corrected the mapping to `X = X₀ + d(q + r/2)`, `Y = Y₀ + (√3/2)dr`, and stated that position, heading and explicit footprint are independent. Board read-back confirms the corrected formula and status. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-011 | 13 — MVS · `shape:mvs-initial-world-physical-configuration`; 14.11B · `shape:mvs-step-7-11-3h-initial-world-organism-integration`, `shape:mvs-step-7-11-3j-consolidated-initial-mvs-configuration`, `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3-initial-quantities`, `shape:mvs-step-7-11-3c-initial-mineral-spatial-distribution`, `shape:mvs-step-7-11-2b-dissolved-inventory`, `shape:mvs-step-7-11-3a-aqueous-volume-policy` | Older MVS cards interpreted 40×40 as a rectangular 1,600-patch world. | Updated all listed cards to the explicit finite axial-hex patch set; removed the 1,600-patch/rectangular commitment and marked old square-grid volumes as historical. Uniform dissolved initialization now applies to configured aqueous patches; mineral allocation uses the configured finite patch set. Actual patch-set size/radius remains unresolved. Board read-back confirms the updates. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-012 | 13 — MVS · `shape:mvs-initial-world-physical-configuration`; 14.11 — `shape:mvs-step7-11-4-environmental-physics-spatial-dynamics`; 14.11B · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3l-starting-cell-baseline`, `shape:mvs-step-7-11-3b-mineral-particle-physical-properties`, `shape:mvs-step-7-11-3k-calibration-execution-record-abc` | Legacy cards derived patch area/volume and organism occupancy from square 0.5 μm patches and a 4×2 envelope. | Marked square-patch area/volume calculations, legacy per-patch/world water-mass estimates, fixed square-grid concentration conversions and 4×2 patch mappings as historical/superseded. Retained the pure-water density reference but removed its obsolete square-grid volume-derived masses from current use. Current patch geometry is derived only from approved d/h relationships; the 3L physical cell dimensions/volume remain provisional profile anchors and do not define a patch footprint. Particle/cell-to-hex overlap and occupancy mapping remain unresolved. Board read-back confirms the updates. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-013 | 14.11 — `shape:mvs-step7-11-4-environmental-physics-spatial-dynamics` | The card instructed preservation of a finite 40×40 patch grid. | Replaced it with the finite explicit axial-hex patch-set contract; stated that reference count/radius and numerical d/h remain unresolved. Board read-back confirms the update. | RESOLVED — BOARD UPDATED AND VERIFIED |
| AUD-023 | 14.1–14.3 · `shape:recovered-step7-3-2`, `shape:recovered-step7-3-3`, `shape:recovered-step7-3-4`; Decision Register §5 | The RunConfiguration schema could be read as assigning initial organism placement to configuration, while placement-record ownership is explicitly undecided. The canonical world/configuration/organism schema cards were also not cross-referenced to their governing decision IDs. | Added explicit text that the RunConfiguration record does not settle placement ownership, tagged the run/config, world/environment and organism schema cards with EVO-CONFIG-001, EVO-WORLD-001/EVO-ENV-001 and EVO-SPAT-001/EVO-INFO-001 respectively, and added exact board anchors to the register. | RESOLVED — BOARD/REGISTER RECONCILED |
| AUD-022 | 14 — Canonical Data Contracts Index · `shape:canonical-contracts-step-index`; 14.1–14.3; 14.6–14.8; Step 0.1 configuration contracts | The canonical index listed Step 7.8 — Configuration & Parameters, but no standalone detailed 7.8 card or repository contract survived. Step 7.3.2 was only a partial RunConfiguration schema. | **Disposition resolved by explicit user approval (2026-12-01):** reconstructed and re-homed one consolidated contract at [STEP-7.8-CONFIGURATION-AND-PARAMETERS.md](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), with general configuration requirements separated from the initial-MVS profile overlay. Added board card `shape:step-7-8-configuration-and-parameters` on 14.6–14.8; updated the canonical index and recovery card; cross-referenced the decision register, roadmap, implementation record, specification map and traceability protocol. The original wording remains unrecovered. This resolves the missing-contract disposition, not the field-level schema or profile readiness. | RESOLVED — CONTRACT RE-HOMED; FIELD SCHEMA INCOMPLETE |
| AUD-037 | `STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md`; Development Roadmap §§0.1–0.3; audit exit gate | The executable-foundation contract design contains target contracts for scheduler, transaction execution, ledgers, events and durable checkpoints under a Step 0.1 filename. Without an explicit staging note, these sections could be mistaken for Step 0.1 exit requirements, contradicting the roadmap's later milestone allocation. | Added a milestone-scope statement: this document describes the project-wide target contract, while the roadmap controls implementation sequencing; later execution/ledger/event/checkpoint contracts do not expand the Step 0.1 exit gate. | RESOLVED — CONTRACT SCOPE CLARIFIED |
| AUD-039 | `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md`, `DECISION-STATUS-REGISTER.md`, Step 7.2 quantity matrix | A statement that salinity and water availability must be derived from dissolved material/solvent/physical state was not supported by an explicit approved decision in the current register. | Reclassified both semantic definitions and their representation/derivation rules as UNDECIDED. The absence of independent fields in the current schema is described only as implementation status, not scientific authority. | RESOLVED — STATUS WORDING CORRECTED |
| AUD-038 | `configuration.rs`, `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md`, `DECISION-STATUS-REGISTER.md` | The current constructor rejects empty parameter sets, but this was written as if every run-ready scientific profile must contain a parameter record. | Classified empty-set rejection as a PROVISIONAL implementation constraint only. It is not an established scientific or universal profile requirement; code behavior remains documented as current implementation. | RESOLVED — IMPLEMENTATION CHOICE SCOPED |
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
| AUD-024 | Step 7.2 canonical units contract; Step 7.11B.2A/3A/3J; recovered Step 7.8; `quantity.rs`, `material.rs`, `configuration.rs` | The broader canonical unit vocabulary had not been mapped field-by-field to the approved initial-world schema, leaving potential gaps and later-milestone dimensions mixed together. | Completed the initial-MVS quantity-to-schema matrix. It maps each currently approved field domain to its canonical basis/unit or explicit derivation, identifies existing primitives and conditional missing semantic types, reconciles molecular molar versus heterogeneous mass accounting using the later Step 7.11B.2A rule, and preserves unresolved salinity/water-availability choices and later-milestone rates. Remaining schema-field admission/calibration is tracked separately and is not implied complete. | RESOLVED — MATRIX COMPLETED; REMAINING SCHEMA GAPS TRACKED SEPARATELY |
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
| AUD-006 | Live tldraw board | Fresh live read-back completed 2026-12-01: 20 pages, 318 shapes, 260 geo cards and 163 status-bearing cards (cards containing the explicit status vocabulary APPROVED, ESTABLISHED, PROVISIONAL, UNDECIDED, SUPERSEDED, OPEN, PENDING, DRAFT or CLOSED). All 13 stable decision IDs are represented; all 36 decision-bearing cards have authoritative status wording and a Decision Status Register link. All 37 unique crosswalk shape references resolve to live cards; the governance watchlist correctly links to this audit. The semantic status/scope pass reviewed all 163 status-bearing cards. Mixed-scope cards were clarified; 35 board cards received status-scope or cross-reference corrections, including explicit SUPERSEDED status for the legacy square-grid baseline. | Completed the semantic status/source pass, corrected the identified mixed-scope and crosswalk omissions, and verified board↔register↔roadmap links by read-back. No scientific decisions, equations, mechanisms or numerical values were added or changed. This remains separate from Step 0.1 implementation/specification completion. | RESOLVED — BOARD SEMANTIC AUDIT AND CROSS-ARTIFACT READ-BACK VERIFIED |

AUD-006 is resolved: the live board semantic status/scope pass and cross-artifact read-back are complete. AUD-022 is resolved by recovery/re-homing of the Step 7.8 contract; its field-level schema/profile coverage remains incomplete. AUD-024's quantity-to-schema matrix is now complete for the currently approved initial-MVS field domains; the remaining field-level schema and semantic choices remain separate specification-completion work, not a synchronization blocker. AUD-010 through AUD-014, AUD-018, AUD-019 and AUD-025 were resolved through live board/read-back and crosswalk updates; AUD-026 resolved a stale implementation-record statement; AUD-027 resolved untyped physical geometry outputs; AUD-028 resolved the integrated overview's generic-grid wording; AUD-029 expanded MVS/data-contract card cross-references; AUD-030 completed configuration source traceability; AUD-031 removed residual legacy numerical ambiguity; AUD-032 reconciled the Step 0.1/0.2 boundary; AUD-033 reconciled implemented configuration primitives against remaining profile-schema work; AUD-034 clarified spatial occupancy ownership; AUD-035 records the earlier undecided placement-ownership state, which was superseded by the 2026-12-02 approval; current ownership is established and board-card read-back remains open under AUD-042; AUD-036 clarified versioning/migration scope; AUD-037 clarified target-contract versus Step 0.1 scope; AUD-014 and AUD-015 are resolved. AUD-009 was resolved by adding the missing decision references. AUD-007 was resolved by clarifying the historical page count. The specification map's system rows have since been given explicit governing decision IDs; that edit is recorded as AUD-008 below. Additional findings must be appended as the remaining specification, code, and test surfaces are checked.


| AUD-040 | `DEVELOPMENT-ROADMAP.md` | The roadmap had overbroad governing-decision lists (including all 13 IDs on unrelated tasks), generic ALL-IDs placeholders, and 87 checklist items whose links did not distinguish decision-register, governing-contract/board, implementation-location and verification-evidence roles. | Narrowed 48 overbroad mappings to task-relevant stable IDs; replaced all eight generic ALL-IDs placeholders; classified the 87 affected links by role and added 53 missing governing-contract links. Post-update read-back verified 276/276 checklist items have a decision-register link and an explicit governing contract/source, with no remaining 10+ ID lists or generic decision placeholders. | RESOLVED — ROADMAP LINKS AND SCOPE VERIFIED |
| AUD-041 | `DEVELOPMENT-ROADMAP.md`, `TRACEABILITY-AND-SYNCHRONIZATION.md`, `STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md`, `ARCHITECTURE.md`, and Step 0.1 implementation records | Several documents blurred the project-wide synchronization audit with Step 0.1 exit criteria; the empty-parameter constructor behavior was phrased as a universal run-readiness rule; and architecture wording could imply settled derivation semantics for water availability/salinity. | Removed the synchronization audit from Step 0.1 exit criteria in the roadmap, protocol and executable contract; retained it as a separate project-wide workstream. Reclassified empty-parameter rejection as a provisional current implementation choice, clarified water-availability/salinity semantics remain undecided, and separated the spatial API correctness audit from synchronization. CI references are labelled as last-recorded evidence, not current-head verification. | RESOLVED — STATUS/SCOPE WORDING RECONCILED |

## 3A. Live board inventory — refreshed 2026-12-01

A fresh page/shape read-back after the patch-condition implementation card and its traceability arrow returned **20 pages and 331 shapes**. The page counts below are current at this read-back. This count refresh is not a repeat of the earlier full semantic status/crosswalk audit; the previously recorded 163 status-bearing-card review and 36 decision-bearing-card crosswalk review remain evidence from that earlier pass. The matrix and patch-condition implementation cards and their cross-reference were individually read back.

| Board page | Page ID | Current shape count |
|---|---|---:|
| 00 — Governance & Traceability | `page:l7PvNegLoUW1IjUIKjqn-` | 13 |
| 00 — Overview & Integrated Model | `page:page` | 50 |
| 01 — Project Charter & Core Principles | `page:jD1SRy5TgzvLCBaCRtill` | 33 |
| 02 — Shared Material System | `page:tWSXu_wIgB_4jFGI-6Gzg` | 3 |
| 03 — Reactions Foundation | `page:r4Q4nGjhl7slx2YnofSbS` | 8 |
| 04 — Structures & Information | `page:3YIMJzWqoRDHXBwGzB-xt` | 29 |
| 05 — Environment | `page:pfnCJ-TwEY-4bRZaOgBxz` | 15 |
| 06 — Growth | `page:FEVtyfYeUiwnY16_3x3Cj` | 7 |
| 07 — Reproduction | `page:DPYquPYDdGQANfDC8FzsE` | 7 |
| 08 — Viability & Maintenance | `page:L_M9AzLpnu28AipJG8aBH` | 6 |
| 09 — Death, Recycling & Population Dynamics | `page:mjAFUCpX6F895OPXl6Nou` | 6 |
| 12 — Software Architecture | `page:N3qtZBHeISg7E9gsaOInF` | 9 |
| 13 — Minimum Viable Simulation | `page:c2_M0DWAkGNgsEwJM_of1` | 17 |
| 14 — Canonical Data Contracts (Index) | `page:HHtyngQ-xa0aQqn7NHtjS` | 3 |
| 14.1–14.3 — Core Data Contracts & Entity Schemas | `page:Xkcr88FS1YX--HxwXQiJg` | 21 |
| 14.4–14.5 — Transformations & Processes | `page:V5d3SZx6bRCTviyJZvhlr` | 27 |
| 14.6–14.8 — Persistence, Validation & Configuration | `page:QmbLi6ts4hUFWm1yyx39c` | 18 |
| 14.9–14.10 — Events, Observability & Acceptance | `page:3YQNIXpIB1QOYKr0nsbGV` | 18 |
| 14.11 — Algorithms, Chemistry & Numerical Specifications | `page:GUa5RqwAabti_xHoWm_hG` | 16 |
| 14.11B — Initial World & Numerical Calibration | `page:ZC6TSbqidzOCXx3vQ1VPn` | 25 |

The Step 7.2 source card `shape:mvs-step7-2-canonical-units-quantities` is paired with the companion matrix card `shape:step72-initial-world-quantity-matrix`, phase-volume implementation card `shape:phase-volume-ledger-step01-implementation`, material-density property card `shape:material-density-property-step01-implementation`, and versioned material-catalog card `shape:material-catalog-resolution-step01-implementation` on page 14.1–14.3. All five companion cards, including the patch-condition and phase-volume status/provenance cards, were read back after creation. The Governance & Traceability watchlist card `shape:traceability-known-conflicts` now marks AUD-024 resolved and records the remaining field-level schema work separately.
### 3B. Live decision-ID and board-reference integrity — inspected 2026-12-01

The last successful live-board pass verified the cross-reference layer:

- Last full semantic inventory baseline (2026-12-01, before the current matrix-card update): **20 pages, 318 total shapes, 260 geo cards**; 163 cards contained at least one explicit status term (APPROVED / ESTABLISHED / PROVISIONAL / UNDECIDED / SUPERSEDED / OPEN / PENDING / DRAFT / CLOSED), and all 163 were reviewed for status scope and contradictory wording. The refreshed page/shape count is now 20 pages and 322 shapes; the current pass did not repeat the full 163-card semantic review.
- The Decision Status Register contains **13 unique stable decision IDs**. All 13 appear on the live board, and the board contains no unregistered decision IDs.
- The Decision Status Register contains **37 unique `shape:` references**; all 37 resolve to live shapes on the current board.
- The protocol no longer duplicates the decision/status crosswalk; it points to the register as the single status authority.
- All **36 decision-bearing board cards** now display the register's authoritative status wording and link to the exact Decision Status Register crosswalk section. Read-back found no missing decision-card status prefix or register link (the governance watchlist links to the synchronization audit).

The earlier full semantic read-back verified decision-ID and link integrity for all 36 decision-bearing cards and scoped wording across the 163 status-bearing cards. This pass separately read back the new Step 7.2 matrix companion card and the updated governance watchlist. The current count refresh is not a new full-board semantic certification; synchronization/traceability does not certify scientific completeness, code correctness, test sufficiency or milestone completion.

## 4. Audit coverage register

### Current Step 0.1 executable test inventory

The current source/test inventory at code commit `d2150a17790563724b047b3e0afeb1881953fa48` contains 106 unit tests across the six implementation modules below. Full CI passed on that exact code commit: [run 46781684746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46781684746). This is a test count, not a claim that every approved requirement has complete test coverage.

| Source module | Test count | Current coverage represented | Known coverage boundary |
|---|---:|---|---|
| `identity.rs` | 6 | Typed ID separation, blank rejection, opaque-value preservation, schema-version distinction. | Does not establish lifecycle/creation semantics for domain entities not yet implemented. |
| `quantity.rs` | 16 | Finite/nonnegative SI values, zero/absence distinction, arithmetic overflow/underflow, temperature/concentration conversions, explicit material basis, typed square-metre area, joule energy separation, pH finite-only behavior. | Precision/serialization policy and unrepresented compound dimensions remain open. |
| `material.rs` | 13 | Versioned material identity, display-name validity, inventory identity/version/quantity-basis retention, density basis/phase/reference/source/uncertainty metadata, immutable catalog exact-version resolution and density-property referential integrity. | No constituent composition ledger, R1–R10 pool mechanics or conservation ledger. |
| `environment.rs` | 31 | Finite axial-hex world, six-neighbor symmetry/no-wrap, typed physical geometry and patch-center positions, twelve headings, continuous position, explicit footprints, direct position/heading/footprint independence, occupancy/path validation and atomicity, patch inventory identity. | No physical movement/interpolation, position-to-footprint mapping, transport execution, boundary flux, condition provenance or material ledger. Spatial Contract 04's board formula/status were corrected and verified under AUD-010. |
| `configuration.rs` | 31 | Typed parameter status/value/provenance, unit compatibility, profile scope, immutable pins, unresolved required/optional behavior, patch/field-keyed status/provenance for represented temperature/pH/pressure and all five phase-volume categories, absent-versus-zero preservation, exact material catalog pin and patch-inventory reference validation. | Complete initial-world field schema, condition operating ranges/cross-field rules, material inventory/composition/distribution status coverage, environmental energy-source records remain open; initial placement ownership is established, while the historical board-card read-back remains open under AUD-042. Reference world-size migration (40×40 phrase versus explicit finite hex patch set) is also unresolved; no 1,600-patch or square-area assumption is authorized. |
| `lib.rs` | 9 | Run initialization/tick shell, in-memory snapshot retention, version/pin mismatch rejection, tick overflow atomicity. | No scheduler, RNG stream, event/ledger history, durable serialization or restore-and-continue. |

### Step 0.1 requirement-to-test name matrix

The following names are the exact Rust unit tests in the active foundation. The decision IDs identify the governing requirement family; the test name is the verification anchor. Tests prove only the behavior they exercise, not broader scientific mechanisms.

| Module / decision IDs | Exact test names |
|---|---|| `identity.rs` · EVO-SW-001 | `identifiers_reject_empty_and_whitespace_values`; `every_persistent_identifier_domain_rejects_blank_values`; `identifiers_preserve_nonblank_opaque_values_without_normalizing_them`; `identifiers_preserve_opaque_contents`; `different_id_domains_are_distinct_types`; `schema_version_is_not_an_entity_identifier` |
| `quantity.rs` · EVO-MAT-001, EVO-ENV-001, EVO-ENER-001, EVO-WORLD-001 | `rejects_negative_and_non_finite_si_values`; `every_si_quantity_wrapper_rejects_negative_and_non_finite_values`; `temperature_boundary_conversion_round_trips_without_changing_storage_unit`; `ph_is_finite_but_not_artificially_clamped_to_a_conventional_range`; `zero_is_valid_and_distinct_from_absence`; `material_quantity_basis_is_explicit`; `subtraction_distinguishes_underflow_from_incompatible_basis`; `count_is_integral_and_checked`; `concentration_conversion_rejects_non_finite_input_and_reports_conversion_overflow`; `concentration_conversion_uses_exact_canonical_scale`; `temperature_conversion_rejects_below_absolute_zero`; `checked_float_arithmetic_rejects_overflow_and_underflow_without_wrapping`; `floating_material_quantities_keep_zero_distinct_from_absence`; `energy_is_a_separate_si_quantity`; `area_uses_canonical_square_metre_unit` |
| `material.rs` · EVO-MAT-001 | `material_definition_requires_identity_version_and_name`; `definition_rejects_missing_name_or_zero_version`; `inventory_entry_retains_material_version_and_quantity_basis`; `inventory_entries_preserve_material_definition_versions_independently`; `inventory_entry_rejects_zero_definition_version` |
| `environment.rs` · EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001, EVO-ENV-001 | `geometry_rejects_positive_inputs_whose_derived_dimensions_underflow_to_zero`; `axial_neighbor_offsets_are_exactly_six_and_symmetric`; `finite_world_returns_only_present_neighbors_and_never_wraps`; `arbitrary_finite_sets_allow_holes_and_disconnected_components`; `rejects_empty_world_and_duplicate_ids_or_coordinates`; `pointy_top_physical_geometry_uses_one_independent_scale`; `geometry_outputs_preserve_dimensional_quantity_types`; `axial_physical_mapping_obeys_origin_and_pointy_top_orientation`; `all_six_axial_neighbors_are_exactly_one_center_spacing_apart`; `twelve_headings_are_distinct_and_independent_of_patch_neighbors`; `spatial_position_accepts_negative_world_coordinates_but_rejects_nonfinite`; `explicit_footprint_is_unique_nonempty_and_not_shape_inferred`; `organism_position_heading_and_explicit_footprint_are_independent`; `occupancy_registration_rejects_missing_patches_and_overlap`; `movement_checks_every_supplied_full_footprint_before_atomic_commit`; `occupancy_is_bound_to_the_world_where_it_was_created`; `failed_move_commit_preserves_all_organism_states_and_occupancy`; `movement_with_partial_footprint_overlap_updates_only_changed_patches`; `removing_an_organism_clears_only_its_occupied_patches`; `failed_registration_does_not_bind_or_mutate_occupancy`; `invalid_patch_in_a_later_movement_sample_leaves_occupancy_unchanged`; `movement_path_preserves_sample_order_and_allows_repeated_footprints`; `occupancy_index_remains_consistent_through_adversarial_operation_sequence`; `movement_path_must_start_at_registered_footprint`; `rejects_nonpositive_or_nonfinite_geometry`; `patch_inventory_keeps_material_identity_and_quantity_basis`; `duplicate_material_inventory_identity_is_rejected` |
| `configuration.rs` · EVO-CONFIG-001, EVO-WORLD-001, EVO-MAT-001, EVO-ENV-001, EVO-ENER-001 | `absent_phase_volume_ledger_is_distinct_from_explicit_zero_ledger`; `explicit_zero_unoccupied_volume_is_not_treated_as_absent`; `required_unresolved_phase_volume_blocks_run_configuration`; `phase_volume_metadata_rejects_missing_and_duplicate_patch_fields`; `phase_volume_metadata_rejects_wrong_unit_and_profile_scope`; `phase_volume_status_must_match_value_presence`; `unresolved_parameters_remain_explicitly_without_values`; `optional_unresolved_parameters_do_not_block_run_configuration`; `resolved_parameter_statuses_require_values`; `rejects_values_on_unresolved_parameters_and_missing_resolved_values`; `parameter_value_type_must_match_declared_unit`; `provenance_requires_units_source_rationale_and_profile_scope`; `environment_configuration_pins_immutable_versions_and_world`; `run_configuration_pins_exact_environment_model_catalog_and_schema_versions`; `unresolved_required_parameter_blocks_run_initialization`; `run_configuration_rejects_each_changed_environment_version_pin`; `selected_profile_must_match_every_parameter_provenance_scope`; `vector_parameter_sets_reject_mixed_provenance_profiles`; `parameter_sets_reject_duplicate_parameter_ids`; `empty_parameter_sets_cannot_initialize_a_run`; `rejects_zero_schema_version`; `run_configuration_requires_status_and_provenance_for_each_patch_condition`; `patch_condition_metadata_rejects_duplicate_patch_field_records`; `patch_condition_metadata_must_match_configuration_profile`; `optional_unresolved_patch_condition_is_allowed_when_value_is_absent`; `required_unresolved_patch_condition_blocks_run_configuration`; `patch_condition_status_must_match_value_presence`; `patch_condition_metadata_rejects_wrong_units` |
| `lib.rs` · EVO-SW-001, EVO-CONFIG-001 | `new_run_starts_at_zero_and_advances`; `snapshot_round_trip_preserves_run_pins_world_and_clock`; `snapshot_retains_the_exact_environment_configuration_and_profile`; `rejects_unknown_snapshot_schema`; `rejects_snapshot_with_mismatched_configuration_schema`; `rejects_snapshot_when_retained_configuration_does_not_match_run_pins`; `rejects_snapshot_from_another_engine_version`; `rejects_unsupported_environment_configuration_schema`; `rejects_tick_overflow_without_mutating_state` |

### Step 0.1 requirements with no complete test coverage yet

The following roadmap requirements are intentionally not counted as verified by the current 106-test inventory. They either have no executable schema/API yet, depend on unresolved scientific authority, or have only partial foundation coverage. This table records specification/implementation gaps, not synchronization blockers when those gaps are consistently cross-referenced.

| Step 0.1 requirement | Existing evidence | Test disposition / blocker |
|---|---|---|
| Python analysis checks | `analysis/` currently contains only its README; no executable Python package/test suite is present. | Conditional CI task is not yet due. Add Python checks when executable analysis tests exist. |
| Additional compound quantity types | Existing typed primitives cover current foundation dimensions; area is now typed. Mass concentration and mass density remain conditional on admitted profile fields. Salinity representation and water-availability representation policies are ESTABLISHED; exact salinity derivation and organism capability mechanics remain open. | No tests for types that have not been approved/implemented. Resolve the initial-world schema against the recovered Step 7.8 authority; its field-level coverage remains incomplete. |
| Numerical d/h and reference finite patch-set size/radius | `World` stores an explicit finite axial patch set; geometry validates d/h relationships. | No numeric calibration tests: d/h and reference-size/radius remain unresolved. Generic finite-set/geometry tests do not select a scientific default. |
| Complete initial-world field schema | Current `EnvironmentConfiguration` owns a validated `World`, typed parameter set, and patch/field-keyed status/provenance sidecars for represented temperature, pH and pressure plus all five phase-volume categories. The latter preserves absent ledger versus explicit zero and validates requiredness supplied by the profile. | No end-to-end schema test for energy-source records, condition operating ranges/cross-field rules, material inventory status coverage, or complete material composition/distribution profiles; these remain incomplete. |
| Initial organism placement ownership | User approved immutable run configuration ownership of initial placement inputs; organism initialization materializes initial biological/spatial state; Environment maintains occupancy/collision indexing. | Implement/test this boundary without duplicating live state or inventing placement values. |
| Step 7.8 configuration and parameter contract | The missing standalone contract was reconstructed and re-homed with approval as `STEP-7.8-CONFIGURATION-AND-PARAMETERS.md` and board card `shape:step-7-8-configuration-and-parameters`; original wording remains unrecovered. | Recovery disposition RESOLVED. Field-level schema/profile coverage remains open; do not infer missing parameter rules. |
| Unit ranges, cross-field consistency and provenance for every initial-world field | Parameter constructors enforce exact unit-tag compatibility and provenance/profile scope for represented values. | Only represented-value tests exist. No complete range/cross-field tests until the authoritative field schema and allowed ranges are settled. |
| Configuration schema/model/catalog version evolution and migration | Immutable version pins and snapshot mismatch rejection are tested. | No version migration/compatibility matrix or evolution tests yet; exact migration policy remains unimplemented. |
| Durable persistence, scheduler/RNG continuation, event/ledger replay | In-memory snapshot retention and pin validation are tested. | Explicitly out of Step 0.1 or deferred to later milestones; the current snapshot is not a durable checkpoint and must not be described as one. |

### Step 7.2 quantity-to-schema matrix — initial-world profile

**Matrix status: COMPLETE FOR THE FIELDS AND FIELD DOMAINS CURRENTLY REQUIRED BY THE APPROVED INITIAL-MVS CONTRACTS.** This maps the requirements in the approved Step 7.2 canonical-units card, the Step 7.11B initial-world cards, and the recovered Step 7.8 configuration contract to their quantity semantics, derivations, current Rust representation and remaining schema decisions. It does not claim that every profile field or numerical value has been finalized.

**Authority and interpretation**
- General measurement rules: board card `shape:mvs-step7-2-canonical-units-quantities` (Step 7.2).
- Initial-world material/phase accounting: `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline` (current canonical accounting rules; the historical square-grid volume calculations on that card are superseded).
- Initial aqueous/phase volumes: `shape:mvs-step-7-11-3a-aqueous-volume-policy`.
- Initial-MVS integration and parameter status: `shape:mvs-step-7-11-3j-consolidated-initial-mvs-configuration` and `shape:mvs-step-7-11-3h-initial-world-organism-integration`.
- Configuration/provenance and field-status rules: [recovered Step 7.8 contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), especially §§2–4 and 6.
- Rust evidence: [quantity.rs](../crates/evosim-core/src/quantity.rs), [material.rs](../crates/evosim-core/src/material.rs), [environment.rs](../crates/evosim-core/src/environment.rs), and [configuration.rs](../crates/evosim-core/src/configuration.rs).

The Step 7.11B.2A canonical accounting rule resolves the older generic “mass-based environmental accounting” wording: use **amount (mol) for defined molecular compounds**; derive mass from amount and versioned molar-mass data where applicable; use **mass (kg) plus an explicit conserved constituent/composition basis for heterogeneous or non-molecular materials**; use an integral count only where the material definition explicitly requires discrete count. Never mix bases or infer conversions without the required material properties.

| Initial-world field/domain | Approved quantity semantics and derivation | Canonical representation required | Current Rust representation | Status / schema disposition |
|---|---|---|---|---|
| Finite world and patch membership | Explicit finite axial patch set; `(q,r)` are discrete coordinates, not lengths. Patch identity/order is not a physical quantity. | Stable patch IDs and integer axial coordinates. | `World`, `PatchCoordinate`, typed IDs. | ESTABLISHED and implemented. Historical “40×40” does not define patch count, rectangle or radius. |
| Patch centre spacing `d`, effective depth `h`, physical origin and organism position | Length in metres. Hex patch area is derived as A = sqrt(3)/2 * d^2; nominal geometric volume as V = A * h. Cartesian positions use metres and remain independent of axial coordinates. | `LengthMetre`; area/volume are derived typed values, not duplicated free scalars. | `LengthMetre`, `AreaSquareMetre`, `VolumeCubicMetre`, `WorldPosition`, `WorldGeometry`. | ESTABLISHED geometry relationships and implemented typed outputs. Numerical d, h, origin and reference patch-set extent remain UNRESOLVED; no legacy square-grid values. |
| Patch nominal capacity and phase volumes | Distinguish nominal geometric volume, aqueous volume, mineral-solid volume, organic-particle volume, other represented occupied volume, and any explicitly modeled unoccupied/non-liquid space. Mutually exclusive represented categories must not exceed nominal capacity. Aqueous volume is not assumed equal to nominal volume. | Each represented volume is m³. Aqueous volume is the denominator for molarity; solvent-water mass is the denominator for molality. | `WorldGeometry::patch_volume()` supplies nominal capacity; optional `PatchPhaseVolumes` records the five categories and `World::new` validates their represented sum against capacity. Missing ledger remains explicit. | Volume semantics ESTABLISHED and resolved-ledger representation implemented. Numerical aqueous fraction, phase allocation, initial-MVS ledger requiredness and per-patch values remain UNRESOLVED. Per-field status/provenance is implemented as a sidecar: absent ledger is represented by unresolved optional records; explicit zero is resolved; any requiredness is supplied by the selected profile. No density or mass-to-volume derivation is inferred. |
| Environmental material inventory per patch | Finite, independently identified material quantities. Molecular compounds use mol; heterogeneous/non-molecular materials use kg and explicit constituent/composition basis; discrete count only where defined. Mass/amount conversions require versioned material properties. | `MaterialQuantity` with explicit basis; stable material ID and definition version. | `MaterialQuantity::{Amount,Mass,Count}`; `MaterialInventoryEntry` retains identity, version and basis; `MaterialCatalog` resolves exact definition versions and validates density-property references, and `EnvironmentConfiguration::validate_against_catalog` validates the pinned catalog against patch inventories. Complete composition metadata and profile inventory/distribution fields are not implemented. | Base representation ESTABLISHED and implemented. Exact material set, per-material authoritative basis/properties, initial totals and distributions remain profile/schema work. |
| Dissolved molecular concentration | Canonical molarity is mol/m³ of the explicitly declared local aqueous volume. n(i,p) = C(i,p) × V_aqueous(p). mol/L is input/output conversion only. | `ConcentrationMolPerCubicMetre` plus explicit reference-volume identity/meaning. | `ConcentrationMolPerCubicMetre`; mol/L boundary conversion implemented; the optional patch phase ledger can now hold actual aqueous volume, but the concentration/inventory schema does not yet bind each concentration to that denominator. | Unit contract ESTABLISHED and primitive implemented. Numerical concentration and total amount remain UNRESOLVED until aqueous volumes and inventory are calibrated. |
| Mass concentration | kg/m³ where a profile/material requires concentration on a mass basis. It is not interchangeable with molar concentration. | Distinct mass-concentration semantic type, or an explicitly typed quantity field with the same dimensional unit and unambiguous meaning. | No dedicated mass-concentration wrapper. | CONDITIONAL GAP: add only if an admitted initial-world field actually requires mass concentration; do not add speculatively or substitute an untyped scalar. |
| Material/phase mass density | Mass density is kg/m³ and is distinct semantically from mass concentration, even though the dimensions match. Required when a selected solid/particle material's mass/composition is converted to occupied volume. Pure-substance reference density is distinct from particulate bulk density, packing fraction and mixture/solution density. | Positive finite `MassDensityKgPerCubicMetre` primitive plus a versioned property record carrying material identity, physical phase, explicit density/volume basis, reference temperature/pressure, source and uncertainty/range. | `MassDensityKgPerCubicMetre` primitive and `MaterialDensityProperty` record implemented. The immutable version-pinned `MaterialCatalog` stores these properties and validates each against an exact material ID/version definition; `EnvironmentConfiguration::validate_against_catalog` checks the configuration's catalog pin and all patch inventory references. | CONDITIONAL REQUIRED PROFILE PROPERTY when a selected material's quantity is converted to occupied volume. Typed value, version-pinned metadata and catalog referential integrity are implemented; profile selection/status, composition linkage, and mass-to-volume conversion remain open. No universal or arbitrary density; crystal density cannot stand in for particulate/effective aggregate density. |
| Temperature | Kelvin internally; Celsius is an input/display conversion only. Initial-MVS reference is 293.15 K (20 °C). | `TemperatureKelvin` and profile-scoped parameter status/provenance. | `TemperatureKelvin`, Celsius conversion; patch condition storage exists. | Unit and reference value ESTABLISHED for initial MVS; field-level status/provenance and operating-range validation remain incomplete. |
| Pressure | Absolute pressure in Pa. Initial-MVS reference is 101,325 Pa. | `PressurePascal` and profile-scoped parameter status/provenance. | `PressurePascal`; optional patch condition. | Unit and reference value ESTABLISHED; complete schema/status/provenance coverage remains incomplete. |
| pH | Dimensionless logarithmic quantity; not a material pool or conserved amount. Reference initial value is 7.2. pH must not be used as a proxy for alkalinity or hydrogen-ion inventory. | Dedicated pH semantic type, not a generic ratio or concentration. | `PhValue`, finite-only; deliberately no universal 0–14 clamp. | Type and reference value ESTABLISHED. Approved profile-specific operating ranges and chemical consistency checks remain incomplete. |
| Salinity | Salinity is derived from dissolved material composition; do not maintain a competing independent salinity value. | Derived quantity with traceable dissolved-composition inputs and derivation version; each profile declares its metric/basis. Initial reference-profile metric is undecided pending reference-chemistry finalization. | No salinity field/type currently. | Representation policy ESTABLISHED 2026-12-02; exact derivation algorithm, numeric value and any required chemistry inputs remain open. |
| Water material, solvent mass and aqueous availability | Water is a finite environmental material. Aqueous volume is a distinct phase volume. Water availability is represented by physical water quantity only; organism capabilities govern accessibility. No separate environmental accessibility measure is introduced. Molality uses actual solvent-water mass. | Water inventory uses its material's explicit conserved basis; aqueous volume uses m³; accessibility semantics belong to organism capability contracts, not an environmental scalar. | Material inventory basis and volume primitives exist; complete water/phase-volume profile coverage remains open. | Representation policy ESTABLISHED 2026-12-02; exact aqueous fraction/volume and organism capability mechanics remain open. |
| Alkalinity and optional high-resolution aqueous chemistry | If selected, alkalinity is an equivalent concentration/solution property, not a chemical species and not pH. Species concentrations use their explicit molar basis; charge balance/speciation are coupled validations. Step 7.11B.3J makes high-resolution chemistry optional where it does not affect active behavior. | A separately defined equivalent-concentration semantic type and explicit species/charge model if this resolution is enabled. | No equivalent-concentration or aqueous-speciation model in Step 0.1 primitives. | OPTIONAL profile-resolution path, not a universal Step 0.1 blocker. Reference chemistry targets remain provisional/pending validation; do not add a type until the selected schema resolution requires it. |
| Environmental energy-source availability | Physical energy is J; area-normalized availability may be J/m² over a stated interval/area; power is W only when a rate is modeled. Chemical energy in substrates remains represented by material inventories, not a second spendable reserve. | Optional general source records may be supplied by profile and matter only when used by a valid biological transformation; source identity, amount, spatial scope and temporal/area basis must be specified if admitted. Do not duplicate substrate energy as ATP. | `EnergyJoule` exists; source-record schema and any power/rate type remain incomplete. | Policy ESTABLISHED 2026-12-02. Static availability and optional temporal profiles are supported; external supply/input is distinct from environmental consumption/depletion. No fixed source categories, identities, values, schedules, consumption mechanism or universal external input are implied. |
| Organism ATP reserve and internal R1–R10 pools | ATP reserve is amount of ATP in mol (or a separately approved consistent ATP-equivalent amount); R1–R10 pools use their own explicit material quantity basis. ATP is not joules and is not a second substrate store. | `AmountOfSubstanceMol` for ATP; `MaterialQuantity` for internal material pools; structure composition is separately accounted. | Quantity primitives exist; organism state/ATP/resource-pool implementation is outside Step 0.1 configuration coverage. | Scientific distinction ESTABLISHED; starting ATP and internal reserve values UNRESOLVED and jointly calibrated. |
| Initial spatial distributions | Per-patch finite quantities; supported configuration intent includes uniform, clustered and gradient-based allocation. Seed and all outcome-relevant distribution inputs are provenance-pinned. Recipes contribute additively; the resulting world total is calculated afterward as the sum of patch quantities, with no predetermined target and no automatic normalization/scaling. The calculated aggregate is preserved through generation and subsequent allocation. A gradient's units depend on the quantity being differentiated and its spatial basis. | Structured distribution specification plus typed per-patch quantities; any explicit gradient must state units and spatial scale. | Patch inventories and run seed pin exist; full distribution parameter/provenance schema is incomplete. | Reproducible configurable distribution, additive contributions, post-generation world-total calculation and preservation of that calculated aggregate ESTABLISHED; exact distribution parameters, patch allocations and gradients UNRESOLVED. Optional world-total limits UNDECIDED. Do not introduce transport coefficients or kinetic wrappers here. |
| Time, rates and power | Step 7.2 canonical units are seconds; rates must declare numerator and denominator dimensions (e.g. mol/s, kg/s, m/s, J/s, s⁻¹); power is W. | Typed dimensional quantities if/when the corresponding process/scheduler fields are admitted. | No time/rate/power wrappers in the current Step 0.1 quantity layer. | Explicitly later-milestone work (scheduler/process timing Step 0.2; transport kinetics Step 0.3) unless an approved Step 0.1 field demonstrably requires one. |

**Cross-cutting schema rules**
1. Every parameter uses Step 7.8's typed value, canonical unit/basis, required/optional and absent/null/zero semantics, profile scope, source/derivation, rationale, authoring provenance, APPROVED/DERIVED/PROVISIONAL/UNRESOLVED status, and applicable constraints. Current Rust parameter primitives enforce represented-field unit/provenance/profile/status invariants, not completeness of this field list.
2. Derived quantities must identify inputs and derivation version. Do not store a derived value as a competing independently mutable quantity. In particular: area/nominal volume derive from (d,h); concentration derives from amount and the actual denominator volume when appropriate; mass derives from molar amount and material-specific molar mass; phase volume derives from mass/composition and validated material properties only where selected.
3. Distinguish missing, null, zero, not applicable and unresolved. Unresolved required fields block initialization; unresolved optional/profile-inactive fields do not silently become zero.
4. Implement the approved initial-placement ownership split: configuration owns immutable placement inputs; organism initialization creates initial state; Environment maintains occupancy indexing. This matrix maps spatial quantities but does not authorize a configuration-owned placement record.
5. Do not add wrappers merely because Step 7.2 names a dimension. Add a distinct typed representation when an approved initial-world field requires it. In particular, mass concentration, density, salinity, water availability and alkalinity are not interchangeable merely because some share dimensions or can be expressed as numbers.

**Matrix completion boundary:** This mapping closes the Step 7.2 quantity-to-schema analysis for the currently approved initial-MVS field domains. It does not close the remaining Step 7.8/Step 0.1 schema: complete material composition/inventory profiles, density/phase-volume admission where selected, aqueous-volume allocation, energy-source records, condition ranges and cross-field checks (status/provenance for represented temperature/pH/pressure and all five phase-volume categories is implemented), salinity and water-availability choices and distribution records remain open. Initial placement ownership is established; its implementation values and algorithms are separate open work. Exact material catalog version/reference validation is implemented. No numerical calibration, scientific mechanism or new quantity wrapper is approved by this matrix.

**Interpretation limits:** The matrix verifies the current primitive contracts only. It does not claim a complete initial-world configuration schema, durable serialization, scheduler/RNG determinism, material/energy ledgers, environmental transport, physical movement/interpolation, position-to-footprint mapping, transaction execution, or biological behavior. Those are explicitly open or later-milestone work.

Last recorded interim CI run [46739711126](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46739711126) passed formatting, Clippy, all 77 workspace Rust tests and GUI build on commit `2441a896c8a880d39795961113601b955965c38c`. This includes the direct independence regression test added under AUD-015. The run is interim: later board/document reconciliation changes still require a final CI run on the exact closing commit.

| Surface | Required coverage | Status |
|---|---|---|
| Live tldraw board | Fresh 20-page/318-shape inventory; 163 status-bearing cards reviewed; 13 stable IDs represented; all 36 decision-bearing cards have authoritative status/register links; all 37 crosswalk references resolve. Mixed-scope and superseded-card wording corrected and read back. | COMPLETE — BOARD SEMANTIC AUDIT / CROSSWALK VERIFIED |
| Decision Status Register | All 13 stable IDs, canonical status/scope and exact board-card crosswalk; single status authority with no duplicated status table in the protocol. | CONSISTENT — REFERENCE PASS |
| Development Roadmap | All 276 checklist items carry a decision-register link and an explicitly labelled governing contract/source link. Overbroad 13-ID mappings were narrowed; generic ALL-IDs placeholders were replaced with scoped IDs. | CONSISTENT — LINK/SCOPE PASS; task semantics remain subject to normal project review |
| Scientific and architecture specifications | Master Charter, Architecture, Specification-to-Implementation Map, executable foundation contract, reconciliation record, configuration/environment/quantity implementation records reviewed for status/scope alignment. Known missing or undecided scientific content remains linked as specification work. | CONSISTENT — REFERENCE/SCOPE PASS; SCIENTIFIC GAPS TRACKED |
| Rust implementation | Source-module references and current implementation status are linked from contracts; correctness and API conformance are outside this synchronization audit. | REFERENCE ALIGNMENT ONLY |
| Tests | Test references are linked where available; coverage sufficiency and scientific correctness are separate verification work. | REFERENCE ALIGNMENT ONLY |
| CI and evidence | Existing evidence links remain attached to the revisions they actually tested; a new CI run is not required to close synchronization. | REFERENCE ALIGNMENT ONLY |
| GUI and analysis boundaries | Architecture and roadmap references point to the governing software-authority contract; implementation completion remains separate. | REFERENCE ALIGNMENT ONLY |

## 5. Required synchronization passes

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

### Pass D — Implementation/test reference alignment
- Check that each implementation contract names the source modules and relevant test/CI evidence where they exist.
- Check that source/module headers point back to governing contracts and decision IDs.
- Record missing implementation or test coverage as separate development work; do not expand this synchronization audit into a code-correctness or test-design audit.
- CI is not a synchronization exit requirement.

### Pass E — Synchronization closure
- Update the board, register, roadmap, contracts and implementation/test references so all affected artifacts agree.
- Record exact branch head and commit SHA for the documentation synchronization changes.
- Close this audit when every in-scope artifact has consistent wording/status and governing links, and every missing/conflicting item is explicitly tracked with no invented resolution.
- Do not require the scientific specification, initial-world schema, implementation, tests, CI, Step 0.1, Step 0.2, Step 0.3 or biological mechanics to be complete.

## 6. Synchronization exit rule (not a Step 0.1 exit rule)

Synchronization closure requires:
- every established decision has one authoritative register entry/status and consistent wording in linked artifacts;
- provisional and undecided items are labeled consistently and scoped correctly;
- every relevant checklist item, implementation contract and board decision card links to its governing source through the stable decision-ID crosswalk;
- missing or conflicting material is explicitly recorded, linked and left unresolved where authority is absent;
- no assistant-selected implementation choice is represented as a scientific decision;
- no scientific decision is silently invented, inferred or forced to closure.

This audit's closure does not imply that any specification gap, Step 0.1 implementation gate, code/test gate or CI gate is complete.


## 2026-12-01 approval reconciliation — material composition, distribution and energy

The user explicitly approved: (a) separate material identity, composition and inventory allocation; (b) no universal material-level usability fraction, with organism accessibility governed by actual capabilities and valid transformations; (c) multiple environmental distribution recipe kinds with GUI-supported customization and explicit reproducible per-patch outputs, additive recipe contributions, post-generation calculation of the resulting world total, and preservation of that calculated aggregate; and (d) environmental energy-source records distinct from substrate inventories and ATP, with no implicit external energy input in the closed initial MVS.

Historical note: this paragraph predates the subsequent 2026-12-01 approval that established the material composition representation and five distribution recipe families. It is superseded by the approval reconciliation recorded in `DECISION-STATUS-REGISTER.md` §8 and the current `STEP-0.1-CONFIGURATION-IMPLEMENTATION.md`. The remaining undecided items are family parameters, contribution formulas, blending, allocation algorithms, stochastic semantics, whether an optional user-defined world-total limit is needed and its semantics, profile-specific composition values/provenance, and general-profile energy-source types. No numerical values or source types are authorized.


## 2026-12-01 approval reconciliation — customizable quantities and aquatic preset scope

The user approved fully customizable environmental recipe quantities, without imposing a single quantity-entry mode. The initial suggested biome-layout presets are limited to small water-based environments (lakebed, puddle, tide pool and deep-sea hydrothermal vent). Presets are editable starting configurations, not ecological constraints. Terrestrial biome presets (including forests, deserts and tundra) are out of scope for this initial set. This approval does not establish preset-specific quantities, material lists, environmental values, recipe formulas, family parameters or allocation algorithms; those remain undecided. The five recipe families, additive layering, post-generation world-total calculation and no-normalization rule remain unchanged.


## 2026-12-02 approval reconciliation — initial organism placement ownership

The user approved this split: immutable run configuration owns the initial placement record (world location, initial position, heading and explicit footprint); organism initialization consumes it to create initial biological and spatial state; the organism owns live state; Environment maintains occupancy/collision indexing. This resolves ownership only. Placement values, biomass, structural proportions and initialization algorithms remain separate and are not set by this approval.


## 2026-12-02 approved configuration refinements — audit implications

- **Salinity:** the schema must carry a profile-declared derived metric and basis, with traceability to dissolved-composition inputs and derivation version. There is no universal metric/basis. Audit chemical-species accounting for double-counting. No salinity field or derivation implementation is currently implied by this policy alone.
- **Environmental energy sources:** schema coverage must accommodate static initial availability and optional temporal availability/input profiles. Temporal records are opt-in; source identities, values, schedule semantics, external boundary behavior and runtime consumers remain open. Keep environmental sources distinct from substrate inventories and organism ATP.
- **Initial environmental conditions:** schema must support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides. Test all representations and preserve definition/patch/field provenance. No gradient, interpolation, stochastic assignment or preset values are established by this approval.
These policies expand schema coverage requirements; they do not mark the schema or Step 0.1 complete.


## 2026-12-02 approval refinement — reference salinity, source accounting and spatial assignment

The user approved these refinements:

- **Initial reference-profile salinity metric — UNDECIDED (D):** do not select a metric or basis for the initial reference profile until its reference chemistry is finalized. The previously established general rule remains: salinity is derived from dissolved material composition, and each environment profile declares its own metric and basis. No universal metric/basis is imposed; species accounting must avoid double-counting. This refinement does not reverse the general representation policy; it explicitly leaves the reference profile's concrete choice open.
- **Environmental energy-source profiles — ESTABLISHED (C):** support static initial availability and optional temporal profiles, and represent external supply/input separately from environmental consumption/depletion. These are distinct accounting/process concepts and must not be collapsed into one undifferentiated time-varying availability curve. Temporal profiles remain opt-in. This does not establish any source identities, categories, values, schedule, consumption mechanism, boundary behavior, or runtime coupling.
- **Initial-condition spatial assignment — ESTABLISHED (C):** support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides. The schema must preserve the distinction between a reusable assignment definition and the resulting patch values, with field/patch provenance. No gradient formula, interpolation, localized-deposit shape, stochastic assignment, precedence beyond explicit patch overrides of the uniform default, or profile values are approved.

These decisions refine configuration representation only. They do not complete the initial-world schema or authorize runtime environmental energy dynamics.


## 2026-12-02 approval reconciliation — reference chemistry

The approved reference-chemistry representation establishes the following audit requirements:

- The authoritative dissolved composition is an explicit inventory of identified chemical species and quantities.
- Optional bulk analytical measurements/totals are distinct observations and must not be added again to the species inventory or double-counted.
- Explicitly absent, explicitly zero and unresolved/not-yet-characterized constituents are distinct states; omission cannot silently stand for any one of them.
- The specified initial composition is retained as configuration input. A speciation-validation result is separate; no equilibrium solver is required or implied by this decision.

Implementation audit must verify typed representation, field-level status/provenance, consistency between species inventory and any recorded analytical totals, and negative tests for ambiguous omissions and double-counting. No species list, concentrations, analytical method, equilibrium constants, solver, algorithm or tolerances were approved. The initial reference-profile salinity metric remains undecided until the reference chemistry is finalized.

## 2026-12-02 approval reconciliation — reference chemistry scope and uncertainty

Add the following to the configuration and cross-artifact audit:

- **Hybrid representation:** selected dissolved species have explicit quantities; bulk analytical measurements may be recorded separately and must not be counted again as species inventory.
- **Major/trace distinction:** specify major constituents in the initial profile; trace constituents remain unresolved unless later required. Test that unresolved is not silently interpreted as absent or zero.
- **Empirical basis:** the representative natural freshwater profile must be grounded in published measurements, without binding the project to one specific water body. Capture source provenance and limitations.
- **Uncertainty:** nominal values may have optional uncertainty metadata (e.g. ranges or reported measurement uncertainty). Verify that metadata does not implicitly cause runtime random sampling.

Audit the typed representation, provenance, no-double-counting invariants, unresolved-state handling and deterministic behavior. No species, quantities, analytical methods, publications, uncertainty values or reference-profile salinity metric/basis have been selected. The latter remains undecided pending final chemistry selection.

## 2026-12-02 approval reconciliation — reference freshwater data selection

Audit the reference-profile evidence contract against these approved requirements:

- Target population: inland surface waters, specifically lakes and rivers.
- Nominal values: aggregate measurements from multiple comparable published datasets. Aggregation method and comparability criteria remain undecided.
- Temporal scope: static initial condition; seasonal/dynamic chemistry is not required.
- Conflicts: preserve conflicting measurements and document the rationale for nominal-value selection; do not silently discard disagreements.

Audit must check source provenance, sampling context, dataset comparability, retained observations/conflicts and traceability from source observations to selected nominal values. Do not invent publications, data, statistical methods or thresholds. The concrete reference-profile salinity metric/basis remains undecided until chemistry is finalized.

## 2026-12-02 approval reconciliation — reference freshwater dataset comparability

Audit requirements:
- Preserve geographic and climate context across multiple regions.
- Require documented sampling conditions; define and document reliability criteria before excluding uninterpretable measurements.
- Support constituent-specific nominal-value aggregation methods without hardcoding a universal statistic.
- Retain observations by default; exclusions require documented measurement or data-quality justification. Natural extremes alone are insufficient.

Verify source-observation provenance, contextual metadata, traceability of exclusions, constituent-specific aggregation rationale, and retention of conflicting and unusual-but-valid observations. Specific datasets, statistical estimators, minimum metadata, reliability thresholds and exclusion tests remain undecided.


## 2026-12-02 approval reconciliation — reference chemistry constituent scope

Audit the configuration contract, register and board against these **ESTABLISHED** requirements:

1. Initial reference-chemistry scope includes major dissolved ions, dissolved inorganic carbon and dissolved nutrients.
2. Dissolved CO2, bicarbonate and carbonate are separately identified species; the aggregate dissolved-inorganic-carbon total is separately derived and is not an additional inventory contribution.
3. Dissolved oxygen is supported as an optional profile constituent, not a universal requirement.
4. Characterized nutrients are individual dissolved species; aggregate analytical nutrient measurements are separately recorded observations.

Required checks: species inventory versus analytical-observation separation; aggregate derivation traceability; no double counting; explicit absent/zero/unresolved/omitted semantics; optional-field behavior; field-level provenance/status; and negative tests for inconsistent aggregate accounting. Do not treat this approval as selecting a full species list, concentrations, analytical methods, chemical equilibrium solver, constants or tolerances. The initial reference-profile salinity metric/basis remains undecided.

## 2026-12-02 approval reconciliation — reference freshwater data admissibility

Audit the evidence workflow for these **ESTABLISHED** requirements:
1. Prefer direct measurements; admit derived values only when method, inputs and uncertainty are documented.
2. Preserve lake/river context; pool observations only with constituent-specific comparability justification.
3. Preserve sampling dates and seasonal context and use them in comparability assessment; do not infer a seasonal runtime model from this requirement.
4. Permit peer-reviewed publications, government monitoring datasets and other documented scientific datasets that satisfy the evidence requirements.

Verify traceability from source observation through transformations/derivations, source type, waterbody class, sampling context, uncertainty, pooling rationale and exclusion rationale. No particular dataset, estimator, temporal window or numerical admissibility threshold is approved.


## 2026-12-02 — evidence research cross-reference

Use [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md) as the current candidate-source inventory. Audit subsequent sample-level work against the approved evidence requirements; source selection, parameter mapping, comparability thresholds, estimators and nominal values remain undecided.


## 2026-12-02 — cross-artifact evidence mapping audit

Reconcile the approved reference chemistry/evidence contract against [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md). In particular, ensure that GLORICH's censored half-detection-limit convention is not mistaken for an ordinary direct measurement; calculated alkalinity and oxygen saturation are traceable; aggregate and species quantities are not double-counted; pCO2 is not treated as dissolved CO2 concentration; lake surface/epilimnetic observations are not generalized to whole-water-column conditions; and overlapping GRQA/source records are not treated as independent without duplicate/lineage checks. No raw sample rows or concentrations have yet been analysed.


## 2026-12-02 post-audit delta — environmental specification and placement ownership

### Environmental specification contract

Added [Step 0.1 — Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) as the consolidated repository contract for the approved environmental model and configuration-time generation framework. Linked it from the Development Roadmap, configuration implementation record, specification-to-implementation map and Decision Status Register. The document distinguishes established requirements, provisional abstractions, undecided values/algorithms, and later runtime-dynamics scope. It does not claim a complete numerical lake chemistry profile or implemented recipe generator.

### AUD-042 — initial placement ownership board read-back

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-042 | Decision Status Register `EVO-CONFIG-001`; Development Roadmap §0.1.D; board 00 `shape:traceability-known-conflicts`; board 13 `shape:mvs-step6-6-reproducibility-configuration-schema` | The 2026-12-02 approval establishes that immutable run configuration owns the initial placement record, but the register's board crosswalk identifies two cards whose earlier wording described placement ownership as undecided. The roadmap had also retained the earlier undecided checklist item. | Updated the roadmap to reflect the approval; updated the register to identify the historical board wording and explicitly retain board read-back as open. Do not claim full synchronization until both board cards are inspected, corrected if needed, and read back. | **OPEN — BOARD READ-BACK REQUIRED** |

The tldraw board could not be read back in this pass because the editor view did not finish opening. No board edits are claimed. This is a narrow synchronization follow-up and does not invalidate the repository record of the explicit 2026-12-02 approval.


| AUD-043 | New Step 0.1 environmental model/generation specification; Decision Status Register; Step 7.8 §4.1; Step 0.1 configuration implementation | The first reconciliation pass found that the new specification left out approved detail: explicit patch values override uniform defaults; the five-category phase-volume ledger and its status/provenance behavior are already implemented; and the MVS overlay includes approved hex geometry relationships, provisional depth scope, closed-boundary constraints and oxygen/aqueous-volume qualifications beyond the four headline condition values. The draft also needed to preserve the newer lake-like reference clarification without erasing the earlier river-comparability decision. | Updated the environmental specification to carry forward the exact approved assignment precedence, distinguish implemented phase-volume capability from unresolved profile semantics, preserve the complete MVS overlay as profile-scoped, and clarify the lake-like evidence population: lakes primary, reservoirs contributing as a distinct stratum with retained context, rivers comparative and not silently pooled. Corrected stale roadmap statements about placement ownership, salinity and water representation. No numerical profile values, recipe algorithms, scientific equations beyond already approved geometry relationships, or runtime transport laws were selected. | RESOLVED — DOCUMENTARY RECONCILIATION; REMAINING SPECIFICATION ITEMS OPEN |


| AUD-044 | Decision Status Register §7; Specification-to-Implementation Map environmental dynamics; new Step 0.1 environmental specification | A second reconciliation pass found stale statements that still listed initial-placement ownership as a decision to resolve and described salinity/water representation as wholly undecided. It also found that the environmental specification's unresolved register overstated the phase-volume schema gap and assignment-precedence gap, and its evidence text did not state the lake-primary/reservoir-contributor/river-comparator distinction explicitly. | Updated the register's immediate design work to reflect the approved placement-ownership decision while retaining the outstanding board read-back; corrected the architecture-map wording for composition-derived salinity and physical-water-only availability; refined ENV-SPEC-005 and ENV-SPEC-007 to isolate only unresolved profile semantics/merge behavior; clarified lake-like evidence population and acceptance wording. Corrected formula delimiters. No new scientific decision, profile value, or algorithm was introduced. | RESOLVED — DOCUMENTARY RECONCILIATION; AUD-042 BOARD READ-BACK REMAINS OPEN |


| AUD-045 | Decision Status Register 2026-12-02 lake-like approval; environmental model/generation specification §4; freshwater profile methodology; dataset research/coverage/extraction records | A wording pass found that the approved “reservoir contributes to lake-like reference” decision had been softened into optional eligibility in several downstream documents. | Aligned all affected documents: reservoir observations contribute as a distinct, traceable stratum in the lake-like evidence base; lake observations remain primary; reservoir identity/origin/context remain visible; exact weighting and constituent-specific comparability rules remain open; rivers remain comparative and are not silently pooled. No reservoir weights or numerical chemistry were selected. | RESOLVED — DOCUMENTARY ALIGNMENT; BOARD READ-BACK AUD-042 REMAINS OPEN |


### AUD-046 — per-patch bathymetry and connected-water equalization

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-046 | Environment-First Blueprint §3; Environmental Model and Generation Specification §3; Decision Status Register; existing WorldGeometry and PatchPhaseVolumes implementation | The approved 2D patch world already has a world-geometry nominal effective depth h used for regular-hex capacity V=A h, and a per-patch aqueous phase-volume ledger. Neither is a per-patch bathymetry field or a water-flow/equalization model. The user has approved one aggregated water column per patch, nonuniform patch-specific depth, model-configured bathymetry (no exact real-lake depth dataset required), and connected-water equalization by water-surface elevation. | Recorded the new behavior separately from global geometry h and the phase-volume ledger. Clarified that bed elevation plus local depth determines water-surface elevation; recorded nonuniform, model-configured patch bathymetry and approved equal-surface-elevation equalization. Internal transfers conserve total water. Exact schema, model-relative datum, selected depth ranges, flow law, rates, wetting/drying and numerical mechanics remain open; runtime implementation remains outside Step 0.1. | **RESOLVED — DOCUMENTARY RECONCILIATION; PHYSICAL/ALGORITHMIC SPECIFICATION OPEN** |


### AUD-047 — approved environmental material catalogue and composition framework (Levels 1–11)

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-047 | Environment-First Blueprint; Step 0.1 Environmental Model and Generation Specification; Decision Status Register; Development Roadmap; tldraw developmental board | Levels 1–11 were explicitly approved in the project conversation. Earlier repository artifacts covered some underlying concepts, but did not capture the full ordered catalogue, composites, formations, patch coexistence model, accounting descriptors, recipe library, assignment methods, patch profiles, transition principles, generation order and requirement categories as one traceable approval. | Record the complete approved framework in the Blueprint and Step 0.1 specification; record approval scope and limits in the Decision Status Register; add approval/checklist entries to the Development Roadmap. Preserve numerical composition, detailed mechanisms and implementation as open. Record that the board is not yet synchronized and must be updated/read back when access is restored. | **REPOSITORY DOCUMENTATION UPDATED; BOARD SYNCHRONIZATION PENDING; NUMERICAL RESEARCH OPEN** |

The repository record confirms the conceptual approvals only. It does not claim numerical recipe calibration, field-level schema completion, runtime process implementation, tests for new behavior, or tldraw synchronization.


### AUD-048 — Level 12 recipe approvals and evolutionary-origin constraint

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-048 | Environment-First Blueprint; Step 0.1 Environmental Model and Generation Specification; Decision Status Register; Development Roadmap; tldraw developmental board | User approved Level 12 conceptual structures for Recipes 1–5 and revised Recipe 6. User further approved a governing constraint that biological organic matter must originate within the simulated evolutionary tree, not from an assumed external/pre-existing ecosystem. This changes the treatment of biological particulates in Recipe 3, organic components in Recipe 5, and Recipe 6. | Record the approved recipe structures and limits across repository documents; reframe Recipe 6 as an emergent formation rather than a seeded initial recipe; prohibit external/pre-existing biological biomass, detritus, biological waste and biological deposits in the initial environment; retain scientifically justified abiotic organic compounds as a distinct category; require provenance for biological material generated and transformed within the evolutionary tree. Update checklist and retain Recipe 7/8, numerical calibration, runtime mechanics and board synchronization as open. | **REPOSITORY DOCUMENTATION UPDATED; BOARD SYNCHRONIZATION PENDING; NUMERICAL RESEARCH OPEN** |

This approval does not establish a numerical composition, require organic material in every patch, introduce an external ecosystem, or authorize spontaneous biological-organic replenishment. No tldraw update is claimed.



### AUD-049 — Level 12 shoreline and carbonate sediment recipe approvals

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-049 | Environment-First Blueprint; Step 0.1 Environmental Model and Generation Specification; Decision Status Register; Development Roadmap; tldraw developmental board | User approved Recipe 7 (shoreline substrate) and Recipe 8 (carbonate-rich sediment), completing conceptual approval of all eight Level 12 recipe assessments. | Record Recipe 7's four mineral substrate components and shoreline state/erosion/transport/deposition principles. Record Recipe 8's four carbonate/mineral-mixture components, conditional occurrence of aragonite and dolomite, distinction between geological/abiotic and biological carbonate, and no-double-counting rule for mineral versus dissolved inventories. Apply the existing evolutionary-origin constraint to biological carbonate. Mark both recipes approved in the roadmap; retain numerical calibration and board synchronization/read-back as pending. | **REPOSITORY DOCUMENTATION UPDATED; BOARD SYNCHRONIZATION PENDING; NUMERICAL RESEARCH OPEN** |

This approval completes the conceptual Level 12 recipe assessments only. It does not establish numerical composition, proportions, precipitation/dissolution rates, runtime mechanics or implementation. No tldraw update is claimed.


### AUD-050 — post-Level-12 research-status and evidence-scope reconciliation
| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-050 | Step 0.1 Environmental Model and Generation Specification; Decision Status Register; Reference Freshwater Dataset Research Register; freshwater profile methodology review; Development Roadmap; raw-data extraction log | After Recipe 7 and Recipe 8 were approved, two narrative passages still described Level 12 recipe assessment as future work. The freshwater research register's introductory scope also retained the earlier lakes-and-rivers population wording and claimed no raw sample rows had been extracted, despite the later documented partial AWQDFGL extraction and the approved lake-primary/reservoir-distinct/river-comparative target. The methodology review's introductory scope similarly predated the approved lake-like target and the separate raw extraction log. | Updated the Step 0.1 specification and Decision Status Register to identify numerical composition research/calibration as the next activity. Updated the freshwater research register to reflect the approved reference population and accurately distinguish limited AWQDFGL extraction from the still-outstanding cross-source harmonization and numerical baseline. Clarified that the methodology review is not itself a sample-level analysis and points to the separate extraction record. | **DOCUMENTARY RECONCILIATION COMPLETED; NUMERICAL RESEARCH AND BOARD SYNCHRONIZATION REMAIN OPEN** |

This audit corrects status/scope wording only. It does not approve a dataset as the exclusive authority, a statistical estimator, source weights, numerical concentrations, or a calibrated environmental profile.


**AUD-050 addendum — workflow and CI status**

A further read-through found that the Environment-First Blueprint still described numerical research as not started and made all remaining structural gates prerequisites to evidence gathering. This no longer matched the approved Level 12 framework and the partial AWQDFGL extraction. The blueprint now distinguishes remaining gates that constrain final profile selection from source-level evidence gathering that can proceed in parallel. The roadmap's environment-first approval note was aligned with that workflow.

The roadmap's “Current project position” also cited an older full-CI run (106 tests) despite the configuration implementation record documenting a later successful run on code commit `42ad5650b603794d2f9c2d1d93404cdcb31bda1d` (run 46788551436; 117 workspace Rust tests, formatting, Clippy and GUI build). The roadmap now cites that latest known run and explicitly retains a full CI run on the exact Step 0.1 closing commit as an exit requirement. Documentation commits after the tested code commit have not yet been rerun through CI.


### AUD-051 — preliminary initial organism–environment dependency audit

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-051 | Master Charter; Step 7.8 Configuration and Parameters; Step 0.1 Environmental Model and Generation Specification; Decision Status Register; Environment-First Blueprint; new initial organism–environment dependency audit | The approved initial MVS profile establishes a heterotrophic prokaryote with glucose fermentation and capability intent for acquisition, biosynthesis/assembly, maintenance/repair, movement, optional growth, conditional reproduction, turnover and recycling. The environmental profile must supply water, accessible glucose-based fermentable substrate, nitrogen and phosphorus sources, sulfur where required by configured biomass, and any additional constituents required by the configured biomass and active transformations. The exact genome/capability inventory, biomass composition, chemical forms and uptake mechanisms are not yet reconciled at definition level. The supplied foundations establish seven functional categories but do not enumerate individual transformation definitions. | Record a preliminary dependency matrix that distinguishes environmental inputs from internal R1–R10 resources; preserve the closed-MVS/no-implicit-oxygen-or-external-energy rule and evolutionary-origin constraint. Next reconcile the approved genome/capability records and inventory actual individual transformation definitions from the authoritative specification. Then crosswalk their inputs/outputs, elemental constituents, ATP effects, conditions and lifecycle relevance before finalizing required environmental variables. | **PRELIMINARY AUDIT DOCUMENTED; DEFINITION-LEVEL CROSSWALK OPEN; NO NEW BIOLOGICAL OR NUMERICAL DECISIONS APPROVED** |

The audit does not approve specific molecular species, transporter mechanisms, fermentation equations/yields, biomass ratios, environmental concentrations, or additional capabilities. It does not establish that every R-type must exist as a free environmental inventory.


### AUD-052 — preliminary transformation-category / R1–R10 relationship and equation framework

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-052 | Master Charter; Decision Status Register; Step 7.8 Configuration and Parameters; R1–R10 material key; relationship/equation audit | The established architecture requires one shared Transformation Engine across seven functional categories, with R1–R10, structures/information, environmental inventories and ATP separately accounted. The source available at the time did not enumerate individual transformation definitions or establish a fixed count. | Record common state domains and signed state-change equations; distinguish stoichiometry from kinetics; establish ATP and constituent conservation; require capability/condition/machinery/capacity feasibility and atomic commit. Inventory only actual individual definitions from the authoritative specification before definition-level mapping. | **COMMON ACCOUNTING FRAMEWORK DOCUMENTED; INDIVIDUAL-DEFINITION INVENTORY OPEN** |

The framework document does not assign meanings to invented identifiers, approve any new pathway, or select coefficients, rate laws, numerical parameters or arbitration algorithms. This entry is superseded where it implied a ten-definition D catalogue; no fixed individual-rule count is established.


### AUD-053 — historical source-retrieval retry based on an unverified D1–D10 assumption

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-053 | Canonical EvoSim2.0 tldraw board; relationship/equation audit; repository search | A source-retrieval attempt was made while the work was incorrectly framed around an assumed D1–D10 catalogue. The editor did not connect, and the searches did not locate individual transformation records. This did not establish that such a catalogue existed. | Withdraw the assumed D1–D10 retrieval target. Retain the category-level relationship framework and inventory only actual individual definitions when their authoritative source is available. | **HISTORICAL RETRIEVAL ATTEMPT; SUPERSEDED BY AUD-057** |

This historical retry did not establish a D1–D10 catalogue. The R1–R10 functional identities and common accounting framework are recorded in the supplied canonical foundations; individual-rule inventory remains open.


### AUD-054 — 2026-12-02 session-wide decision and documentation reconciliation

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-054 | Live EvoSim2.0 tldraw board; active GitHub branch; Master Charter; Decision Status Register; Development Roadmap; Environment-First Blueprint; Step 0.1 Environmental Model and Generation Specification; research audits | Reviewed the current project record against the decisions and approvals made during the 2026-12-02 research sessions. The active branch already records the lake-like reference profile, reservoir/river evidence distinctions, high-productivity/mixed-domain/essential-scope choices, aggregated 2D water column, per-patch depth and water-surface equalization, environmental material Levels 1–11, all eight Level 12 recipe assessments, and the evolutionary-origin restriction for biological organic matter. It also contains the preliminary organism–environment dependency audit and category-level R1–R10 accounting framework. The live board was located and open requests were issued, but the editor did not connect; the board remained absent/loading in the open-board listing and board execution reported that it was not open. No live board content was read or edited. The default main branch is materially behind the active implementation branch and contains only README plus two documents; the active branch contains the current roadmap, register, cross-artifact audit, environmental specification and research records. | Preserve the active branch as the working documentation baseline. Record today's reviewed approvals and their existing authoritative document locations; do not duplicate or reinterpret them as new decisions. Keep the board synchronization item open until the canonical board can be read, reconciled card-by-card and verified by read-back. Keep main-branch divergence visible; do not merge or replace branches without authorization. Retain individual transformation-definition inventory and definition-specific mapping as open; do not assume D1–D10 identifiers or a fixed count. | **REPOSITORY DOCUMENT REVIEW COMPLETED; ACTIVE-BRANCH DOCUMENTATION ALREADY CAPTURES THE APPROVALS; LIVE BOARD SYNCHRONIZATION BLOCKED; MAIN BRANCH DIVERGENCE IDENTIFIED** |

#### Reconciliation scope and disposition

1. **Already documented — no rewrite required:** The approved lake-like scenario and evidence population, high-productivity reference character, mixed environmental domains, essential research scope, aggregated water column, nonuniform per-patch depth, connected-water surface-elevation equalization, and the Levels 1–12 environmental material/recipe framework are already represented in the Decision Status Register, Environment-First Blueprint, Step 0.1 Environmental Model and Generation Specification, and Development Roadmap.
2. **Evolutionary-origin constraint:** The initial environment must not contain biological biomass, detritus, biological waste or biological deposits imported from an assumed external/pre-existing ecosystem. Biological organic matter must originate within the simulated evolutionary tree. Scientifically justified abiotic organic compounds remain a distinct permitted category. Recipe 6 is emergent, not a seeded initial recipe. This is already recorded in the environmental specification and register.
3. **Transformation-category / R1–R10 relationship work:** The common signed state-change and accounting framework is a research framework, not a completed definition-specific model or newly approved pathway. No D1–D10 catalogue or 10×10 matrix is established. Map category-level relationships only until actual individual transformation definitions are identified.
4. **Checklist semantics:** Approval/documentation checkmarks for Levels 1–12 do not mean numerical calibration, field-level schema completion, runtime implementation, tests or scientific validation are complete.
5. **Board:** The board remains the scientific authority. Repository documentation is not a substitute for board read-back. No board synchronization is claimed in this audit.

#### Immediate next work

- Restore access to the canonical tldraw board and capture the exact page/card IDs and current text for the approved transformation categories and R1–R10 foundations.
- Verify the exact R1–R10 identities against the canonical material cards.
- Populate the transformation/resource matrix one transformation at a time: inputs, outputs, environmental sources/sinks, ATP, constituent accounting, structures/information, capabilities, conditions and lifecycle relevance.
- Separate stoichiometric/state-transition equations from kinetic/rate laws and unresolved numerical parameters.
- Derive the final initial-organism environmental dependency list only after the definition-level crosswalk is complete.
- Continue numerical research for the eight approved environmental recipes without presenting uncalibrated values as decisions.
- After board access returns, update the board and verify board↔register↔roadmap↔specification consistency by read-back.

This audit records the state of the artifacts and access available in this session. It does not close board synchronization, approve new biological mechanisms, or mark implementation tasks complete.


### AUD-055 — stale initial-placement ownership wording after the 2026-12-02 approval

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-055 | Development Roadmap; Specification-to-Implementation Map; Step 0.1 Executable Foundation Contract Design; Step 0.1 Reconciliation Record; Traceability and Synchronization Protocol; Step 0.1 Cross-Artifact Audit; Decision Status Register; Step 7.8 contract | The 2026-12-02 decision register and Step 7.8 contract establish initial-placement ownership: immutable run configuration owns the initial placement record (world location, position, heading and explicit footprint); organism initialization materializes initial biological/spatial state; the organism owns live state; Environment owns occupancy/collision indexing. Several older normative passages still described ownership as undecided, including the implementation map, executable contract, reconciliation record, traceability protocol and a Step 1.1 roadmap task. Historical audit rows accurately describe the earlier decision state but the current-status summary and configuration test-coverage boundary also retained stale wording. | Updated the current normative passages to reflect the established ownership split while retaining placement-value, initialization-algorithm and implementation work as open. Preserved historical AUD-016/AUD-023/AUD-035 findings as history and clarified that the 2026-12-02 approval supersedes their former undecided status. Retained AUD-042 as an open board-card read-back/correction task; no claim of board synchronization is made. | **DOCUMENTATION CORRECTION COMPLETED; BOARD READ-BACK STILL OPEN; IMPLEMENTATION WORK REMAINS PENDING** |

The approval settles ownership only. It does not select placement values, biomass, structural proportions, footprint shape, initialization algorithms or numerical calibration. The correction does not implement placement records or close the Step 7.8 field-level schema.


### AUD-056 — canonical Reactions foundation extract supplied and reconciled

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-054 | User-supplied canonical Reactions board extract (`turn17file0`); Transformation-category and R1–R10 Relationship and Equation Audit; Reactions foundation / EVO-TRANS-001 | The supplied canonical extract provides the approved universal transformation contract, all seven category-level functional rules, the four Category 1 transport strategies and multi-layer boundary clarification, the Category 2/3 distinctions, the R1–R10 key, ATP as separate currency E, material/energy accounting, evolvable versioned organism-specific rules, and the separation of validity from evolutionary advantage. It does not enumerate a fixed set or count of individual transformation definitions. | Reconcile the relationship/equation audit to the supplied canonical extract; verify the R1–R10 identities and category-level principles; explicitly distinguish category-level examples from D-specific mappings. Do not create a D1–D10 catalogue. Inventory only the actual named individual rules present in the authoritative specification, then map those rules to the seven categories and R1–R10. | **CATEGORY ARCHITECTURE AND RESOURCE KEY SOURCE-VERIFIED; ACTUAL INDIVIDUAL RULE INVENTORY OPEN** |

This source extract supersedes the earlier claim that no canonical Reactions material was available. It does not establish a fixed number or D-style identifiers for individual transformation rules. Category-level examples must not be assigned invented rule identifiers. No tldraw edit or direct editor read-back is claimed.


### AUD-057 — correction of assumed D1–D10 transformation catalogue

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-056 | User clarification about authoritative tldraw board; Transformation-category and R1–R10 Relationship and Equation Audit; Decision Status Register; AUD-054 | The user clarified that the tldraw board contains no items labelled D1–D10. The earlier relationship audit and parts of the register/roadmap incorrectly treated D1–D10 as an established ten-definition catalogue. This was an unsupported assumption. | Withdraw the D1–D10 catalogue framing and its proposed ten-row matrix. Retain the seven approved functional categories, ten R-type identities, universal definition contract and general accounting equations. Map category-level examples only at category level. Inventory and map actual individual rules using only their real identifiers/source locations when the authoritative specification can be read. | **REPOSITORY CORRECTION RECORDED; ACTUAL INDIVIDUAL-RULE INVENTORY OPEN** |

The correction is based on the user's direct clarification and the supplied canonical Reactions foundation extract. The tldraw editor did not connect during this session, so no direct board read-back or board edit is claimed. No biological rule, pathway, coefficient or kinetic parameter is newly approved by this correction.

### AUD-058 — consolidated material and transformation architecture documentation

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-057 | User-supplied complete consolidated foundations page; EVO-MAT-001; EVO-STRUCT-001; EVO-INFO-001; Step 7.4 overview; Shared Material and Transformation Architecture — Consolidated Record; Decision Status Register; relationship/equation audit | The user clarified that the consolidated page already supplied in the conversation was the complete source and that no additional page content was missing. The source contains the four material-accounting locations; packet/interface distinction; R1–R10 identities and separate ATP currency; environmental-material identity/composition/usability distinctions; shared Transformation Engine and seven functional categories; Category 1 transport strategies and multilayer crossing rules; category-level principles for Categories 2–7; universal transformation contract; Step 7.4 transaction boundary; Structures and Information foundations; evolutionary mutability; and conservation, validity, atomicity and evolutionary-neutrality invariants. | Create a consolidated source-grounded architecture document and link it from this register. Preserve the source's abstraction level. Correct stale references that imply a separate missing page or an established D1–D10 catalogue. Retain definition-specific equations, coefficients, ATP effects, kinetics and capacities as open unless present in an actual individual definition. Do not invent identifiers, rule counts or pathways. | **CONSOLIDATED ARCHITECTURE DOCUMENTED; DEFINITION-SPECIFIC DETAIL REMAINS OPEN** |

The source's mention of “all ten initial-profile transformation definitions” within the Step 7.4 overview is not accompanied by ten definition records in the supplied material. It does not establish a D1–D10 catalogue. The seven category numbers are functional classifications only. This audit records the supplied source and repository documentation; it does not claim a direct tldraw editor read-back or board synchronization.


## Audit-log maintenance note — 2026-12-02

This file is a chronological audit log. Earlier entries may preserve superseded assumptions for traceability, but their current status must be read alongside the later correction entries. In particular, AUD-052 and AUD-053 are historical records of work undertaken under an incorrect D1–D10 assumption; AUD-057 withdraws that assumption. AUD-056 records the canonical Reactions extract, and AUD-058 records the consolidated material/transformation architecture. The current relationship framework is category-level; no D1–D10 catalogue, ten-row transformation register or fixed individual-rule count is established.

The authoritative current category/resource relationship document is [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md). The source-grounded architecture is [Shared Material and Transformation Architecture — Consolidated Record](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md).


### AUD-059 — repository documentation structure and consistency cleanup

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-059 | Repository documentation tree; root README; new documentation guide; Decision Status Register; Development Roadmap; Master Charter; Specification-to-Implementation Map; Step 0.1 contracts and reconciliation records; transformation/resource research records | The documentation set had no central navigation index, several documents retained the unsupported D1–D10 catalogue assumption, the relationship/equation audit filename overstated its scope, the audit log reused AUD-054, and the traceability protocol's final section numbers were out of order. | Add a documentation guide and link it from the root README. Rename the relationship audit to reflect its category-level scope and update references. Correct unsupported catalogue claims in the roadmap, charter, specification map, executable contract, dependency audit, reconciliation record and register. Preserve earlier incorrect assumptions only as clearly superseded audit history. Make audit IDs unique and sequential, correct section numbering, and remove redundant dividers. | **DOCUMENTATION STRUCTURE CLEANED; LINK AND HEADING CHECKS PASSED** |

Verification performed on `implementation/step-0-foundation`: all Markdown documents in the current documentation set were checked for duplicate headings and relative file-link targets. No duplicate headings or broken local file links were found. The renamed audit exists and the obsolete filename has been removed. This was a documentation review only; it does not certify scientific completeness, implementation correctness, full anchor-fragment validity, CI status, or tldraw synchronization.


### AUD-060 — 2026-12-03 transformation hierarchy, definition inventory and organic provenance synchronization

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-060 | Live board pages 02, 03, 14.4–14.5; Decision Status Register; Master Charter; Shared Material and Transformation Architecture; category/resource relationship audit; Development Roadmap | Board became accessible for direct read-back. User approved the three-level hierarchy. Board contains ten named initial-MVS transformation-definition cards, but they are canonical mvs.* definitions, not D1–D10. Existing category-level R1–R10 relationship audit must remain distinct from a named-definition matrix. User-approved environmental organic provenance rule affects the initial organic inventory. | Record EVO-TRANS-HIER-001 and EVO-MAT-002 on board/register/charter/architecture docs/checklist; create linked matrix register with the ten named definitions; correct prior wording that implied the source had no definition records; preserve unresolved hierarchy classification, per-definition resource links, dependencies, equations and kinetics as open; mark initial organic material candidates as conditional on evolutionary-tree provenance. | **DECISIONS AND MATRIX STRUCTURE RECORDED; DEFINITION-LEVEL MATRIX AND INVENTORY PROVENANCE RECONCILIATION IN PROGRESS** |

Board read-back: **02 — Shared Material System** (shape:shared-material-transformation-architecture, shape:materials-resource-families, shape:evosim-material-provenance-002); **03 — Reactions Foundation** (shape:universal-transformation-specification-draft, shape:reaction-resource-matrix-draft, shape:evosim-transformation-hierarchy-001, shape:evosim-transformation-hierarchy-contract-001); **14.4–14.5 — Transformations & Processes** (Step 7.4.1–7.4.8, Step 7.5.1–7.5.8 and ten named initial-MVS transformation cards). The board's new hierarchy and provenance cards were committed successfully. The three initial-organic-inventory cards still require detailed text-level reconciliation so the provenance condition is visible directly at each affected source card.


### AUD-061 — direct board confirmation of D1–D10 initial-profile transformation definitions

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-061 | Board Step 7.10.9, Step 7.11B.3O and Step 7.11B.3P; Transformation Matrix Register; Decision Status Register; Master Charter; Shared Material and Transformation Architecture; Development Roadmap; Step 0.1 reconciliation record | Full board read-back confirms D1–D10 are the ten initial-profile transformation identifiers, mapped to canonical versioned mvs.* definitions. They are not dependency-type labels. Earlier repository correction that no D1–D10 register exists was based on an incomplete page/source view and is superseded. | Correct the matrix crosswalk to D1–D10 ↔ canonical mvs.* IDs; preserve seven functional categories as a separate classification; correct all current documentation summaries and checklists; retain earlier mistaken correction only as dated history marked superseded. | **D1–D10 IDENTIFIER CROSSWALK SYNCHRONIZED; DEFINITION-LEVEL R1–R10/DEPENDENCY/EQUATION POPULATION REMAINS OPEN** |

Board read-back sources: **14.9–14.10 — Events, Observability & Acceptance**, shape:mvs-step7-10-9-initial-profile-transformation-test-matrix; **14.11B — Initial World & Numerical Calibration**, shape:mvs-step-7-11-3o-minimum-active-workload-machinery-capacity and shape:mvs-step-7-11-3p-numerical-calibration-readiness-gate. The board explicitly maps D1–D10 to ten canonical initial-profile definitions and provides workload roles/dependencies. The canonical mvs.* IDs remain the definition identities.


### AUD-062 — EVO-MAT-002 scope precision: biological versus abiotic organic material

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-062 | Board 02, 13 and 14.11B; environmental model/generation specification; Environment-First Blueprint; Decision Status Register; Transformation Matrix Register; Step 0.1 reconciliation record | The initial synchronization wording described the provenance rule too broadly as applying to all environmental organic matter, which could be read to exclude abiotic organic compounds. The governing environmental specification distinguishes biological organic matter from abiotic organic compounds and explicitly permits the latter when scientifically justified and relevant. | Clarify EVO-MAT-002 as a provenance rule for **biological organic matter**: it must originate within the modeled evolutionary tree. Exclude external/pre-existing biological biomass, dead organisms, biological waste, biological detritus and biogenic deposits. Preserve the conditional allowance for scientifically justified abiotic organic compounds, explicitly distinguished from biological material. Update the board's inventory notes and all current repository summaries accordingly. | **SCOPE CLARIFIED AND SYNCHRONIZED; INITIAL PROFILE ORGANIC MATERIAL SELECTION STILL REQUIRES SOURCE JUSTIFICATION/PROVENANCE** |

This correction supersedes the broader wording in AUD-060 and the first draft of the 2026-12-03 EVO-MAT-002 synchronization note. It does not change the approved rule that biological organic matter must originate within the modeled evolutionary tree.


### AUD-063 — initial-profile hierarchy classification and TransformationDefinition/ProcessDefinition boundary

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-063 | Board 14.4–14.5 D1–D10 definition cards; Step 7.4.1 Transformation Definition Contract; Step 7.5.1 Process Definition Contract; EVO-TRANS-HIER-001; Transformation Matrix Register; Development Roadmap | The approved three-level hierarchy is not yet reflected in the initial-profile register. D8 (maintenance/repair/turnover), D9 (copy/inheritance/offspring establishment) and D10 (conditional growth) each describe higher-level functions coordinating multiple operations over time or across lifecycle stages. Their purposes and structure align more closely with Step 7.5 ProcessDefinition than with one atomic TransformationDefinition. D1–D4 are single acquisition/release/transfer or reaction operations. D5–D7 are generic operation contracts whose concrete source/route or target instances must be separately specified. | Keep all source D-identifiers and versions stable for traceability. Seek explicit approval to classify D8–D10 as biological ProcessDefinitions and D1–D7 as fundamental transformation definitions at the current MVS abstraction. Treat D2 as a single aggregate fundamental operation unless internal reaction stages are explicitly represented; only create composite definitions where multiple fundamental operations are coordinated with intermediate accounting. Do not change canonical IDs or schema types before approval. | **SOURCE AUDIT COMPLETE; RECLASSIFICATION DECISION PENDING** |

This is a proposed classification, not an approved migration. See the decision card `shape:hierarchy-audit-decision-pending` on board page 14.4–14.5 and [Transformation Matrix Register §10](research/TRANSFORMATION-MATRIX-REGISTER.md#10-hierarchy-classification-audit--decision-pending).


### AUD-064 — user approval and synchronization of initial-profile hierarchy classification

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-064 | User approval dated 2026-12-03; board 14.4–14.5 D1–D10 cards; Step 7.4 TransformationDefinition and Step 7.5 ProcessDefinition contracts; Transformation Matrix Register; Decision Status Register; Development Roadmap | The user approved the classification proposed in AUD-063: D1–D7 are fundamental transformation definitions at the current MVS abstraction; D8–D10 are biological ProcessDefinitions coordinating underlying transformation requests. | Replace the pending proposal with the approved classification across the matrix, decision register and roadmap. Preserve D1–D10 source identifiers, canonical mvs.* source identities and version history. Do not invent ProcessDefinition IDs or perform a schema/code migration until the Step 7.5 identity/versioning and migration contract is specified. Keep D5–D7 concrete route/target instances, D2's aggregate abstraction boundary, and composite creation criteria explicit. Update the board decision card and verify read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; CARD READ-BACK VERIFIED** |

The approval changes the scientific classification, not the material recipes or runtime schema. ProcessDefinitions coordinate requests; they do not own material state or replace the shared Transformation Engine. Core Simulation Engine scheduling remains governed by Step 7.5. The detailed D1–D10 R-pool mappings, typed dependencies, equations, kinetics and capacities remain open.



### AUD-065 — D8 four-mode ProcessDefinition boundary approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-065 | D8 source card; Step 7.5 ProcessDefinition contract; Transformation Matrix Register §10.2; Decision Status Register; Development Roadmap; user approval dated 2026-12-03 | User approved retaining D8 as one biological ProcessDefinition with four configurable modes: baseline maintenance, condition-triggered repair, component replacement, and turnover/dismantling. | Record the single-process/four-mode boundary. Each activated mode requests underlying fundamental transformations through the shared Transformation Engine. Do not create separate process IDs unless later evidence establishes independent lifecycle, activation or scheduling contracts and a separate decision approves the split. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision does not determine the exact fundamental transformation sequence, material recipe, trigger thresholds, repair extent, recovery fractions, ATP coupling or kinetics for each D8 mode.


### AUD-066 — D5 constituent-processing family structure approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-066 | User approval dated 2026-12-03; D5 source definition card; Transformation Matrix Register; Decision Status Register; Development Roadmap; environmental dependency audit | The user approved organizing D5 into three independently configurable constituent-processing families: nitrogen, phosphorus and sulfur. Each family may contain multiple source-specific routes where compatible inherited capabilities support them. Sulfur is required only where present in configured biomass or functional machinery. | Record the family structure without selecting source chemical forms, pathways, product identities, R-pool mappings, stoichiometry, recovery fractions, ATP effects or kinetics. Preserve separate constituent accounting and the distinction between D5 processing and D6 functional-material synthesis. Update the D5 source card and verify board read-back. | **USER APPROVAL RECORDED; REPOSITORY SYNCHRONIZED; BOARD READ-BACK VERIFIED; CONSISTENCY RE-AUDIT COMPLETED** |

This approval establishes D5's conceptual organization only. It does not establish that nitrate, ammonium, phosphate, sulfate, sulfide or any other particular environmental form is usable by the initial organism. Environmental presence is not evidence of organismal accessibility or compatibility.


### AUD-067 — abstract transaction-first design and candidate nitrogen classes approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-067 | User approval dated 2026-12-03; D1–D10 initial-profile definitions; Transformation Matrix Register; Decision Status Register; Development Roadmap; environmental dependency audit | User approved the five candidate environmental nitrogen classes for later compatibility assessment and directed that all transactions first be defined and reconciled abstractly, before assigning specific materials to them. | Record the five candidate classes without implying organismal accessibility or compatibility. Prioritize a complete abstract D1–D10 transaction-flow pass covering inputs/outputs, inventory ownership and debit/credit, constituent conservation, unchanged material, structural/information effects, energy interface, typed prerequisites, failure/incomplete outcomes and dependencies/order. Verify end-to-end handoffs and conservation before material-specific mapping. | **DECISION RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED; ABSTRACT TRANSACTION AUDIT RECORDED IN AUD-077; OPERATION-COVERAGE GAPS CLOSED ABSTRACTLY IN AUD-081** |

This decision establishes work order and modelling abstraction only. It does not approve additional source chemistry, specific routes, uptake mechanisms, stoichiometry, coefficients, ATP effects, rates, capacities or runtime behaviour. The approved nitrogen classes are ammonium/ammonia, nitrate, nitrite, dissolved organic nitrogen, and particulate/bound nitrogen; compatibility remains unassessed. Existing approved and source-supported D1/D2 transaction details are retained.

### AUD-068 — D4 single-inventory accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-068 | User approval dated 2026-12-03; Transformation Matrix Register §10.5; D4/D5 definitions; shared material accounting architecture | User approved one authoritative acquired-material inventory for D4, with constituent identities and quantities held as metadata/accounting attributes rather than duplicate independently spendable pools. | D4 credits the acquired material once. Constituent-level views must not create physical inventory. D5 debits that source material and accounts for every constituent in products, intermediates, retained material or residuals. | **APPROVED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |


### AUD-069 — D2 organism-associated product inventory approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-069 | User approval dated 2026-12-03; D2/D3 abstract transaction flow; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved explicit organism-associated product inventory accounting for D2, separate from R1–R10, with D3 debiting the same inventory on release. | Record D2 product credit and D3 product debit as linked but separate atomic transactions; retain product inside organism-associated inventory until D3 commits release; treat accumulated product as state that may constrain D2 through validated prerequisites. Do not infer a numerical capacity threshold or D3 energy coupling. Synchronize board and verify read-back. | **APPROVED; REPOSITORY AND BOARD SYNCHRONIZED; CARD READ-BACK VERIFIED** |

This decision resolves product location and inventory continuity only. It does not set product capacity, transport mechanism, D3 ATP coupling, kinetics or any additional chemistry.


### AUD-070 — D5 complete source-constituent accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-070 | User approval dated 2026-12-03; D4/D5 abstract transaction flow; Transformation Matrix Register §10.5.1–§10.5.3; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved complete accounting of every constituent in D5-debited acquired source material, including constituents not used by the selected route. | D5 debits the authoritative source material once. Route-used constituents are credited to declared products/intermediates; unused constituents remain in retained material or explicitly accounted coproduct/residual inventories. Preserve conservation without duplicate stocks. Keep chemistry and quantitative recovery unresolved. Synchronize board and verify read-back. | **APPROVED; REPOSITORY AND BOARD SYNCHRONIZED; CARD READ-BACK VERIFIED** |

This decision establishes an abstract conservation rule only. It does not select source compounds, pathways, output identities, stoichiometry, recovery fractions or ATP effects.



### AUD-071 — D6 consumed-input and complete-product accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-071 | User approval dated 2026-12-03; D6 abstract synthesis transaction; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved the D6 rule that only actually consumed inputs are debited, the complete synthesized product is credited on successful completion, coproducts/residuals are explicitly accounted, and unused inputs remain in their original inventories. Incomplete synthesis must not be represented as a completed product. | Record the consumed-versus-available input distinction; preserve complete coproduct/residual accounting; enforce the shared atomic-commit boundary so unsuccessful/incomplete synthesis produces no partial authoritative debit or completed-product credit. Synchronize repository and board and verify board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This is an abstract transaction-accounting decision only. It does not approve target recipes, material identities, stoichiometry, coefficients, recovery fractions, ATP costs/yields, kinetics or partial-progress semantics.



### AUD-072 — D7 incomplete assembly and construction accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-072 | User approval dated 2026-12-03; D7 abstract assembly transaction; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved feasibility-before-commit, atomic debit/credit for successful assembly, no partial authoritative changes on failed/rejected/deferred assembly, retention of unused inputs, and explicit accounting for any valid intermediate structure. | Record the successful and unsuccessful transaction boundaries; allow intermediate structures only where explicitly defined as valid independently accounted states; require later assembly to account for existing structure and incorporated material without double-counting. Synchronize repository and board and verify board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This is an abstract accounting decision only. It does not select assembly recipes, material identities, structure types, sequences, quantities, ATP effects, kinetics or require every partial structure to be represented.



### AUD-073 — D8 multi-operation maintenance process accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-073 | User approval dated 2026-12-03; D8 maintenance ProcessDefinition; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved per-operation atomicity without automatic process-wide atomicity, preservation of committed work, state re-evaluation after failure, explicit operation status and no implicit rollback. | Record the process-level transaction boundary and synchronize repository and board. Preserve open questions about operation sequencing, retries, scheduling and genome control. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision defines process accounting only. It does not establish operation sequences, retry policies, scheduling details or genome-control architecture.



### AUD-074 — Genome configuration and regulation architecture approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-074 | User approval dated 2026-12-03; genome and ProcessDefinition control hierarchy; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved the conceptual genome → D8/D9/D10 → D1–D7 architecture, with the Core Simulation Engine retaining universal execution and transaction responsibilities. | Record the distinction between genomic biological configuration, process-level coordination, fundamental transformations and engine-level execution/commitment. Synchronize repository and board. Preserve detailed genome schema and regulatory implementation as open work. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision does not define a complete genome schema, gene-to-process mapping, regulatory-network representation, execution schedule or detailed D8–D10 algorithms.



### AUD-075 — D9 replication and offspring-establishment accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-075 | User approval dated 2026-12-03; D9 replication/establishment ProcessDefinition; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved per-operation atomicity without automatic process-wide atomicity, explicit progress states, preservation of committed work, no implicit rollback/discard, and successful-offspring credit only after declared establishment requirements are met. | Record D9-specific process accounting and synchronize repository and board. Preserve open questions about mechanisms, ratios, operation order, viability criteria, retry policies and state representation. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision does not define replication mechanisms, genome-copying chemistry, allocation ratios, operation order, offspring viability criteria, retry policies or detailed state representation.



### AUD-076 — D10 net-growth accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-076 | User approval dated 2026-12-03; D10 net-growth ProcessDefinition; Transformation Matrix Register §10.5; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved net increase in valid functioning structure as the growth criterion, per-operation atomicity without automatic process-wide atomicity, single debit of incorporated materials, separation of maintenance from growth, explicit intermediate-state accounting and re-evaluation after commits. | Record D10 process accounting and synchronize repository and board. Preserve open questions about quantitative growth metrics, validity criteria, biomass convention, rates, operation sequences and partial-construction representation. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision does not define a quantitative growth metric, structure-specific validity criteria, biomass convention, growth rate, operation sequence or detailed partial-construction representation.



### AUD-077 — D1–D10 cross-transaction consistency audit

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-077 | Transformation Matrix Register §§1–11; Shared Material and Transformation Architecture; R1–R10 relationship/equation audit; approved decisions D4, D2, D5, D6, D7, D8, genome control, D9 and D10; tldraw Transformations & Processes board | The abstract rules are consistent on inventory ownership, transfer/conversion, constituent conservation, transaction/process separation, atomicity and genome/engine responsibilities. The operation set has unresolved coverage gaps for D9 heritable-information copying/variation, D8 structural deconstruction/recovery and D10 structural-loss/degradation accounting. Additional open contracts concern D9 parent/candidate-offspring ownership, process execution-state semantics, unspecified ATP effects and genome mapping. | Record confirmed consistency and distinguish operation-coverage gaps from contradictions. Resolve the three missing operation mappings before claiming the abstract architecture is complete or assigning material-specific equations. Synchronize the board and verify read-back. | **HISTORICAL AUDIT FINDING; OPERATION-COVERAGE GAPS CLOSED ABSTRACTLY BY AUD-081; LATER CONTRACTS RECORDED THROUGH AUD-087** |

No new operation identity, chemistry, material pathway, equation, coefficient, ATP effect, capacity or kinetic behavior is approved by this audit.



### AUD-078 — D9 heritable-information copying operation approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-078 | User approval dated 2026-12-03; D9 ProcessDefinition; Transformation Matrix Register §10.6; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved an explicit, independently defined atomic information-copying transformation requested by D9. It reads a valid heritable template, produces a separately accounted copied heritable state, distinguishes information copying from physical-material synthesis, allows variation only through explicit configuration, and commits atomically. D9 may coordinate but may not directly mutate authoritative heritable state or bypass the shared transformation mechanism. | Record the operation contract without inventing an identifier or mechanism. Preserve the distinction between information state and its physical carrier/material. Keep variation implementation, copying chemistry, fidelity, physical synthesis, allocation, ordering, ATP effects and runtime schema open. Synchronize repository and board and verify board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This closes the specific D9 information-copying operation-coverage gap at the abstract contract level. It does not close the overall operation architecture: D8 deconstruction/recovery and D10 structural-loss/degradation accounting remain unresolved. No chemistry, coefficients, mutation rates or new operation identity are approved.


### AUD-078 — Consolidated decision restatement and synchronization record

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-078 | User approval dated 2026-12-03; D9 ProcessDefinition; shared transformation mechanism; Transformation Matrix Register; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved an explicit, independently defined atomic information-copying transformation requested by D9. It reads a valid heritable template, creates a separately accounted copied heritable state, separates information copying from physical-material synthesis, permits variation only through explicit configured rules, and commits the information-state change atomically. D9 does not directly mutate authoritative heritable state or bypass the shared transformation mechanism. | Record the approved abstract operation requirement and synchronize repository and board. Keep operation identity, molecular mechanism, sequence representation, mutation model, physical carrier requirements and parent/offspring ownership open. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This decision does not define a new operation identifier, molecular copying chemistry, sequence representation, mutation model, error rate, physical material requirements, allocation policy, parent/offspring ownership model or quantitative parameters.



### AUD-079 — D8 structural deconstruction and recovery operation approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-079 | User approval dated 2026-12-03; D8 ProcessDefinition; Transformation Matrix Register §10.6; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved a distinct atomic structural-deconstruction transformation requested by D8. It removes an eligible incorporated structure/component from valid structural state, removes its material from structural accounting exactly once, explicitly accounts for recovered material and unrecovered residuals, and commits structural/material changes atomically. D8 coordinates but does not directly mutate state. Deconstruction is not assumed to be D7 in reverse. | Record the abstract operation contract without inventing an identifier or material-specific behavior. Preserve open questions about whether spontaneous degradation/loss for D10 is covered. Synchronize repository and board and verify read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This closes the D8 dismantling/deconstruction coverage gap at the abstract contract level. D10 structural-loss/degradation coverage remains open until its relationship to this operation is explicitly decided. No new operation identity, chemistry, recovery fraction, ATP effect or kinetic behavior is approved.


### AUD-080 — D10 structural-loss accounting approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-080 | User approval dated 2026-12-03; D10 ProcessDefinition; Transformation Matrix Register §10.6–§10.9; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved an explicit, independently accounted atomic structural-loss operation for every reduction in valid, functioning biological structure. The operation identifies affected structure/component, atomically updates structural state, accounts for resulting material disposition and supplies D10 with loss information for net-growth evaluation. D8 deconstruction may serve where semantics fit; deliberate deconstruction and spontaneous degradation/other loss are not presumed identical. | Record the abstract operation/accounting contract, distinguish deconstruction from other loss pathways where required, and synchronize repository and board. Preserve all material-specific and quantitative details as open. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

This closes the identified D10 structural-loss coverage gap at the abstract contract level. It does not define operation identity, chemistry, triggers, recovery fractions, material identities, ATP effects, kinetics or quantitative growth metrics. Re-audit D1–D10 interactions before proceeding to material-specific equations.


### AUD-081 — D1–D10 operation-coverage closure re-audit

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-081 | Transformation Matrix Register §§10.6–10.10; Decision Status Register; Development Roadmap; audits AUD-077–AUD-080; tldraw Transformations & Processes board | Following the D9, D8 and D10 approvals, all three operation-coverage gaps previously identified are closed at the abstract contract level. The decisions remain compatible with the shared atomic transaction boundary, authoritative inventory ownership and genome-configured D8–D10 ProcessDefinitions. Processes coordinate requests; underlying operations commit authoritative state. D10 can evaluate net structural change only when both additions and every valid-structure loss are represented. | Record closure as abstract-only; preserve remaining contracts and material-specific/quantitative unknowns. Reconcile the historical §10.6 gap statement with this later closure result. Do not mark Step 0.1 or the full matrix complete. | **RE-AUDIT RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

**Remaining open work:** D9 parent/offspring information and inventory ownership; Core Simulation Engine process execution-state, interruption/resumption and retry semantics; ATP effects beyond established D1/D2 facts; detailed genome mapping; canonical operation identities; material-specific pathways, stoichiometry, recovery fractions, capacities, kinetics and quantitative growth metrics. Continue abstract contract review before material-specific equations or implementation details.
### AUD-082 — D9 parent/offspring information and inventory ownership

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-082 | User approval dated 2026-12-03; D9 ProcessDefinition and information-copying contract; D4 single-inventory rule; D2 organism-associated product inventory; Transformation Matrix Register §§10.5.8, 10.7 and 10.11; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved separate authoritative ownership/accounting for parent and candidate-offspring state. The parent remains authoritative; copied information and candidate structures/materials are separately accounted for; physical material is not duplicated by information copying; candidate establishment is explicit; and failure preserves committed transaction history. | Record the ownership boundary across the repository and board. Re-audit against single-inventory accounting, product-inventory ownership, atomic information copying, per-operation atomicity and D9's non-atomic multi-operation process semantics. Preserve mechanism, quantity, viability and schema questions as open. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

**Consistency finding:** The decision preserves one authoritative inventory per owner and does not create shadow spendable inventories. Transfers between parent and candidate inventories require explicit source debit and destination credit in one valid atomic transaction. Information copying creates a distinct information state, not physical matter. Candidate state is not counted as an established organism until its establishment transition is satisfied. A failed process cannot erase already committed transactions. No change is made to the shared transaction engine or the rule that D9's multi-operation process is not automatically atomic.

**Remaining open work:** Core Simulation Engine process execution-state, interruption/resumption and retry semantics; ATP effects beyond established D1/D2 facts; detailed genome mapping; canonical operation identities; material-specific pathways, stoichiometry, recovery fractions, capacities, kinetics and quantitative growth metrics. Step 0.1 and the full transformation matrix remain incomplete.
### AUD-083 — Core Simulation Engine process execution lifecycle approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-083 | User approval dated 2026-12-03; D8–D10 ProcessDefinitions; shared transaction contract; Transformation Matrix Register §10.12; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved seven abstract process-execution states: Pending, Evaluating, In progress, Deferred, Interrupted, Completed and Failed. Process orchestration state is distinct from underlying atomic transaction state. Committed effects persist across later deferral, interruption or failure; resumption/retry must inspect actual state and must not repeat committed effects. | Record lifecycle and invariants across repository and board. Re-audit against per-operation atomicity, non-atomic D8–D10 multi-operation processes, D9 committed parent/candidate accounting and D10 structural-loss accounting. Keep implementation-specific transition and scheduling semantics open. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

**Consistency finding:** The lifecycle does not introduce process-wide atomicity or implicit rollback. It preserves the shared transaction engine as the only route for authoritative state changes. Process records describe orchestration progress; they do not become shadow material/structural inventories. A deferred, interrupted or failed process cannot erase committed transactions. A resumed attempt evaluates current authoritative state before continuing, preventing duplicate execution of already committed effects.

**Remaining open work:** Concrete state-transition graph and triggers; scheduling and persistence; timeout and cancellation semantics; retry limits/backoff; failure taxonomy; concurrency/locking; process identity; detailed genome mapping; ATP effects beyond established D1/D2 facts; canonical operation identities; material-specific pathways and quantitative parameters. Step 0.1 and the full transformation matrix remain incomplete.


### AUD-084 — Core Simulation Engine abstract process-state transitions approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-084 | User approval dated 2026-12-03; process lifecycle in Transformation Matrix Register §§10.12–10.13; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved the abstract transition graph: Pending → Evaluating; Evaluating → In progress / Deferred / Completed / Failed; In progress → Evaluating / Deferred / Interrupted / Completed / Failed; Deferred → Evaluating; Interrupted → Evaluating; Failed → a new execution attempt subject to re-evaluation; Completed terminal for that execution record. | Record permitted transitions and invariants across repository and board. Preserve failed-attempt history, distinguish execution-record completion from future independent invocations, and re-audit against shared atomicity, D8–D10 process semantics, D9 ownership and D10 loss accounting. Keep triggers and implementation details open. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZED; READ-BACK VERIFIED** |

**Consistency finding:** The graph changes orchestration state only. It does not mutate authoritative biological state, create process-wide atomicity or permit rollback. Every underlying operation remains subject to the shared atomic-commit contract. Committed effects persist after deferral, interruption or failure. Deferred/interrupted work and new attempts require re-evaluation against current authoritative state; a new attempt preserves the previous failed attempt and its committed history. Completed is terminal only for that execution record.

**Remaining open work:** Transition triggers, scheduling, persistence schema, timeout/cancellation semantics, retry limits/backoff, failure taxonomy, concurrency/locking and process-attempt identity. No execution algorithm, implementation or CI verification is established. Step 0.1 and the full transformation matrix remain incomplete.


### AUD-085 — ProcessDefinition, ProcessExecution and ExecutionAttempt identity approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-085 | User approval dated 2026-12-03; Transformation Matrix Register §§10.12–10.14; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved separate identities for the versioned ProcessDefinition, each ProcessExecution invocation and each ExecutionAttempt. The seven lifecycle states apply to attempts; retries create new attempts under the same invocation while preserving failed-attempt and committed-operation history. | Record the identity hierarchy, version pinning, retry/continuation rules and operation-to-attempt traceability across repository and board. Reconcile the lifecycle/transition model so attempt states are not confused with parent invocation identity. Preserve persistence and implementation details as open. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZATION VERIFIED** |

**Consistency finding:** The model is compatible with the approved seven-state lifecycle and transition graph, D9 parent/candidate ownership, the shared atomic transaction boundary and D8–D10 process-level non-atomicity. Process records remain orchestration metadata and do not create shadow inventories or mutate authoritative biological state. A ProcessExecution pins the exact ProcessDefinition version/configuration used at invocation; later changes do not rewrite historical execution context. Deferred/interrupted work retains its attempt identity; failure preserves the failed attempt and retry creates a new attempt under the same invocation. Committed operations remain traceable to their originating attempt and transaction record.

**Remaining open work:** persistence representation, identity encoding, scheduling, triggers, cancellation/timeouts, retry limits/backoff, failure taxonomy, concurrency/locking and concrete schema. This decision does not establish implementation or CI verification. Step 0.1 and the full transformation matrix remain incomplete.


**Synchronization verification:** AUD-085's identity contract is present in Transformation Matrix Register §10.14, this audit, Decision Status Register and Development Roadmap. The tldraw board's Transformations & Processes working shape was updated with all six decision paragraphs and read back successfully. The repository files were fetched again after their commits; the new sections and decision text were verified. This verifies documentation synchronization only, not implementation or CI.


### AUD-086 — Operation-request identity, transaction identity and idempotency approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-086 | User approval dated 2026-12-03; Transformation Matrix Register §10.15; Decision Status Register; Development Roadmap; tldraw Transformations & Processes board | User approved unique stable identities for operation requests, separate transaction/commit identities, immutable request semantics and idempotent handling of duplicate delivery. | Record request/transaction distinction, process-attempt traceability, duplicate and concurrent-delivery safeguards, changed-request identity rules and open implementation details across repository and board. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZATION VERIFIED** |

**Consistency finding:** The decision is consistent with the ProcessDefinition → ProcessExecution → ExecutionAttempt hierarchy (AUD-085), the shared request → evaluation → proposal → validation/arbitration → atomic commit mechanism, and the approved per-operation atomicity/process-level non-atomicity distinction. Request identity is not transaction identity and does not imply a commit. Every successful commit links to one request; repeated delivery of that request cannot create a second committed effect. Concurrent duplicates must be prevented from both committing by treating duplicate detection and commit as one atomic correctness boundary. Semantic request content is immutable; materially changed requests require new identities. Unchanged deferred/interrupted requests retain identity. A new attempt consults authoritative request/transaction history rather than blindly replaying prior requests.

**Remaining open work:** ID generation/encoding, payload canonicalization/fingerprinting, deduplication horizon, concurrency mechanism/locking, transaction-log schema, crash recovery, indeterminate commit acknowledgements, external side effects and concrete retry policies. This decision does not establish implementation or CI verification. Step 0.1 and the full transformation matrix remain incomplete.


**Synchronization verification:** AUD-086's operation-request identity, transaction identity and idempotency contract is present in Transformation Matrix Register §10.15, this audit, Decision Status Register and Development Roadmap. The tldraw Transformations & Processes working shape was updated with all six decision paragraphs and read back successfully. The four repository documents were fetched again after their updates; their AUD-086 entries were verified. This verifies documentation synchronization only, not implementation or CI.


### AUD-087 — Authoritative operation-request outcomes approved

| Audit ID | Artifacts | Finding | Required disposition | Status |
|---|---|---|---|---|
| AUD-087 | User approval dated 2026-12-03; Transformation Matrix Register §10.16; Decision Status Register; Development Roadmap; Shared Material & Transformation Architecture §6; tldraw Transformations & Processes board | User approved five request outcomes—Committed, Rejected, Deferred, Failed and Indeterminate—and separation of OperationRequest, OperationExecution and Transaction/Commit. | Record outcome meanings, no-partial-effect guarantees, retry/reconciliation rules and cross-artifact consistency with AUD-084–086 and the shared transaction contract. Verify repository and board read-back. | **USER APPROVAL RECORDED; REPOSITORY AND BOARD SYNCHRONIZATION VERIFIED** |

**Consistency audit:**
- **AUD-084 (attempt lifecycle/transitions):** Failed request handling does not replace the ExecutionAttempt lifecycle. A failed attempt is preserved; retry creates a new attempt under the same ProcessExecution. Deferred/interrupted attempts may be reevaluated as already approved. Request-level Deferred and Failed outcomes are distinct from parent/attempt lifecycle states.
- **AUD-085 (process/attempt identity):** OperationExecution history is linked to the request and, for process-originated work, its originating attempt. A new attempt does not imply automatic request replay. Committed operations retain their transaction links.
- **AUD-086 (request identity/idempotency):** Same unchanged request identity is retained for permitted deferral/retry. A materially corrected rejected request is new and links to the prior request. Duplicate delivery of a committed request returns the existing transaction. Indeterminate status blocks blind replay and therefore strengthens—not weakens—the duplicate-effect safeguard.
- **Shared transaction architecture / Step 7.4:** A feasible evaluation or proposal is not a commit. The Core Simulation Engine retains validation, arbitration and atomic commit responsibility. The Transformation Engine does not mutate authoritative state. Rejected, Deferred and Failed outcomes have no partial state effects; Indeterminate is explicitly unresolved and must be reconciled before further execution.
- **D1–D7 and D8–D10:** The five outcomes apply uniformly to underlying operation requests. Atomicity remains per underlying operation; D8–D10 processes remain non-atomic across multiple operations, so earlier committed operations persist if later requests do not commit. No shadow inventories or process-owned biological state are introduced.

**Clarification preventing a category conflict:** The shared architecture's existing “evaluation error” is an OperationExecution diagnostic, not a sixth authoritative request outcome. It maps to Failed only when absence of commit is established; uncertainty about commit maps to Indeterminate. “Feasible proposal” is a pre-commit execution result, not an authoritative request disposition. Execution diagnostics/history are retained rather than overwritten when the request is reevaluated.

**Open work:** Failure/diagnostic taxonomy, retry limits/backoff/scheduling, cancellation/timeouts, transaction-log schema, commit-reconciliation and crash-recovery protocol, acknowledgement handling, concurrency/locking, persistence and implementation. This audit establishes documentation-level consistency only, not implementation or CI. Step 0.1 and the full transformation matrix remain incomplete.


**AUD-086/AUD-087 synchronization re-verification (2026-12-03):** The Step 0.1 audit status rows are corrected to reflect completed synchronization. The five repository artifacts were fetched after their updates and their approved sections verified. The tldraw board page “14.4–14.5 — Transformations & Processes” was opened; its working shape was read back and verified to contain AUD-086 and AUD-087, including the five outcome categories and the separation of OperationRequest, OperationExecution and Transaction/Commit. This confirms synchronization of these decisions across the reviewed artifacts only; it does not certify every historical project artifact as text-identical, nor implementation or CI.


## Whole-board decision reconciliation — AUD-078 through AUD-087 — 2026-12-03

**Scope:** Reconcile the approved abstract D1–D10 decisions and the process/request contracts against the GitHub decision records, roadmap, shared architecture and the live 20-page tldraw board. This is a documentation synchronization and consistency audit only; it does not establish implementation, tests or CI.

**Decision-history synchronization:** The Transformation Matrix Register §§10.7–10.17, Decision Status Register, Development Roadmap and this audit were fetched after their updates. The Transformations & Processes board working shape was read back after update. It now contains the approved decision summaries for AUD-078 through AUD-087, including the previously absent AUD-080, AUD-081, AUD-082 and AUD-083. AUD-084 and AUD-085 are also present; AUD-086 and AUD-087 remain present with their full request/transaction contract summaries. The board retains the explicit working-draft/not-final status.

**Failure/recovery reconciliation:** Step 7.7.4's older rejection/failure wording is now scoped to AUD-087: permanent invalidity/ineligibility is Rejected; temporary unavailability for an otherwise valid request is Deferred; Failed requires established non-commit; uncertainty is Indeterminate. Step 7.6.6/7.7.8 recovery must reconcile request, execution and transaction identities against authoritative transaction history before resuming an Indeterminate request. A missing acknowledgement or partial event view is not proof of non-commit. If evidence remains insufficient, remain Indeterminate and fail closed; concrete recovery/reconciliation protocol remains open.


**Canonical entity-schema reconciliation:** The older Step 7.3.6/7.5.2 ProcessInstance maps to the canonical ProcessExecution invocation record, with separately identified ExecutionAttempts beneath it; it is not a fourth identity layer. The generic request maps to OperationRequest. TransformationEvaluation is evaluation/proposal detail in OperationExecution history, not a competing request or commit identity. A Transaction/Commit exists only for a successful atomic state change and links to exactly one OperationRequest. The Step 7.4.7 idempotency reference is reconciled to the stable OperationRequest identity; Transaction/Commit identity remains distinct, not a second independent request identity. Step 7.3.7 may retain diagnostic/disposition events, but only a committed-outcome event links to a successful Transaction/Commit and describes authoritative state change.


**Runtime-schema reconciliation:** The older MVS Step 6.5 Active Execution State Schema describes a scheduled process instance and queue-level request status values. Its scheduled process instance is reconciled as one ProcessExecution invocation containing separately identified ExecutionAttempts. The seven approved states apply to ExecutionAttempt, not the parent invocation. “Accepted for execution” is pre-commit, not Committed; “cancelled” is not an approved OperationRequest outcome, and cancellation semantics remain open. The request status list is not a second authoritative outcome enumeration. The board's Step 6.5 card and executable-foundation design crosswalk now state this explicitly.


**Legacy contract reconciliation:** The board's Step 7.5.7 process-lifecycle card previously listed Pending, Eligible, Running, Blocked, Paused, Completed, Failed, Cancelled and Terminated without distinguishing scheduler labels from execution states. This could be misread as conflicting with the later approved seven-state ExecutionAttempt lifecycle. A scope clarification has been appended: AUD-084's seven states and transitions govern ExecutionAttempt; ProcessDefinition → ProcessExecution → ExecutionAttempt is the identity hierarchy under AUD-085; the older labels do not add lifecycle states/transitions. They may describe scheduling/eligibility conditions or event vocabulary only where compatible. Cancellation/timeout and any additional states remain open.

The Step 7.4.6 card's validationStatus/evaluationOutcome fields are now explicitly distinguished from the five authoritative OperationRequest outcomes in AUD-087. Feasible/proposed remains pre-commit; evaluation_error remains an OperationExecution diagnostic, not a sixth request outcome; Failed requires authoritative evidence of no commit, otherwise the request is Indeterminate. The Step 7.5.8 event card is clarified so event labels do not authorize new ExecutionAttempt states or transitions.

**Historical audit snapshots:** Earlier open-work statements in AUD-077–AUD-086 are preserved as dated historical findings, not current unresolved status where later approvals supersede them. AUD-078–080 close the three operation-coverage gaps; AUD-081 records abstract coverage closure; AUD-082 establishes parent/candidate ownership; AUD-083 establishes the lifecycle; AUD-084 establishes transitions; AUD-085 establishes process/attempt identity; AUD-086 establishes request identity/idempotency; AUD-087 establishes request outcomes. Matrix §10.17 records the crosswalk and the remaining open boundaries.

**Cross-artifact findings:** The reviewed current contracts agree on:
- one authoritative inventory per owner; constituent conservation; transfer versus conversion; and no duplicate spendable accounting;
- fundamental transformation operations versus composite transformations and genome-configured ProcessDefinitions;
- D8–D10 as coordinating processes that request underlying operations, not direct state mutators;
- per-operation atomic commits with process-level non-atomicity and persistence of earlier committed operations;
- D9 parent/candidate-offspring ownership and explicit establishment;
- D10 net structural change accounting, including independently accounted structural loss;
- ProcessDefinition → ProcessExecution → ExecutionAttempt → OperationRequest → OperationExecution history / authoritative outcome → Transaction/Commit traceability;
- separation of evaluation results, request disposition, execution history and committed transaction existence.

**Additional open consistency item:** AUD-085 creates a new ExecutionAttempt after a failed attempt, while AUD-087 permits retry of a Failed OperationRequest under the same identity once no commit is confirmed. AUD-086 records the request's originating attempt, but no approved rule yet specifies how later OperationExecution history for that same request is linked to the new ExecutionAttempt without overwriting original provenance. The disposition after an Indeterminate request is reconciled to have no commit is also not fully specified. Keep both points open for a later explicit contract; do not infer a replay or identity-reassignment rule.


**Remaining open:** Authoritative transaction reconciliation/recovery protocol for Indeterminate requests; crash recovery and acknowledgement handling; cancellation/timeouts; retry limits/backoff/scheduling; failure/diagnostic taxonomy; concurrency/locking; persistence and implementation schemas; concrete operation IDs where not yet assigned; material-specific pathways, stoichiometry, recovery fractions, capacities, kinetics, ATP effects beyond established D1/D2 facts, numerical calibration and test/CI evidence. Step 0.1 and the full transformation matrix remain incomplete.

**Verification boundary:** Board read-back and repository re-fetch verify documentation synchronization for the reviewed decisions and affected contracts. They do not establish byte-for-byte identity of every board card and GitHub file, full scientific closure of every page, implementation conformance, test execution or CI success.


## Additional canonical-schema and recovery reconciliation — 2026-12-03

The live board's Step 7.3.6, 7.3.7, 7.5.2, 7.4.7, 7.7.4, 7.6.6 and 7.7.8 cards were read against AUD-084–AUD-087 and reconciled with explicit scope notes on the relevant board cards and this register.

- Legacy ProcessInstance maps to ProcessExecution; ExecutionAttempt remains a distinct child effort.
- Generic request maps to OperationRequest; TransformationEvaluation is evaluation/proposal detail within OperationExecution, not a competing identity.
- Transaction/Commit exists only for a successful atomic state change and links to exactly one OperationRequest. OperationRequest identity is the stable idempotency identity; Transaction/Commit identity is separate.
- Permanent invalidity/ineligibility is Rejected; temporary unavailability for a valid request is Deferred; Failed requires established non-commit; uncertain commit existence is Indeterminate.
- An Indeterminate request cannot be re-executed until authoritative transaction history is reconciled. Missing acknowledgement or incomplete event view alone does not prove non-commit. If evidence remains insufficient, retain Indeterminate and fail closed.
- Historical event/ledger/checkpoint records remain records and evidence, not competing owners of current biological state.

The governance/traceability page now carries this cross-page reconciliation and the remaining open traceability/recovery items. The older Step 7.5.7 lifecycle labels, Step 6.5 queue status vocabulary, Step 7.4.6 evaluation outcomes and Step 7.7.4 error language are explicitly subordinate to the later approved contracts.

**Remaining open items:** the exact relationship between a same-identity Failed OperationRequest retry and a new ExecutionAttempt under the same ProcessExecution; the request disposition after an Indeterminate request is reconciled and no commit is found; and the concrete transaction-history reconciliation/recovery protocol. These require a subsequent explicit contract decision. No new lifecycle state, request outcome or transaction protocol is inferred here.


## Current status — transformation and execution contract reconciliation

The AUD-067–AUD-087 sequence is now reconciled in the Transformation Matrix Register, the affected architecture/executable-foundation/roadmap/decision/audit records, and the live tldraw cards on 14.4–14.5, 14.1–14.3, 14.6–14.8, 13 — Minimum Viable Simulation and 00 — Governance & Traceability. Fresh read-back verifies AUD-067 through AUD-087 summaries in the transformation working shape and the legacy process/request/evaluation/transaction/recovery clarifications on their source cards. The old AUD-077 operation-coverage gap conclusion is retained as historical and explicitly superseded by AUD-078–081.

This reconciliation is limited to the transformation/material/process/request/transaction contracts and their directly connected legacy schemas. It does not claim byte-for-byte parity of all 20 board pages or completion of every historical board-synchronization finding. In particular, historical environment-page pending flags AUD-047–049 have not been re-audited in this pass. Step 0.1 remains in progress; no implementation, tests or CI were run by this documentation reconciliation.


## AUD-088 reconciliation update — 2026-12-03

The three previously open transaction/retry edges are now resolved at the abstract contract level and recorded in Transformation Matrix Register §10.18 and the Decision Status Register. The authoritative Transaction/Commit record establishes successful commit; incomplete or unrecovered absence is not proof of non-commit. Indeterminate requests are frozen from re-execution until authoritative reconciliation. Same-identity retries create a new ExecutionAttempt under the same ProcessExecution, with additive OperationExecution linkage and preserved original provenance. If recovery proves no commit, the request resolves to Failed for established execution failure or Deferred for temporary unavailability; reevaluation may retain the unchanged OperationRequest identity. Inconclusive evidence remains Indeterminate.

The five AUD-087 outcomes remain authoritative. This closes the three identified abstract contract gaps, not the concrete recovery implementation. Transaction-log/storage format, durability, locking/concurrency, recovery algorithm, acknowledgements, retry policy/scheduling and external-side-effect handling remain open. Step 0.1 remains in progress. No implementation, tests, CI, or full-board parity is claimed by this update.



## AUD-089 cross-artifact reconciliation — 2026-12-03

AUD-089 is approved and recorded in Transformation Matrix Register §10.19 and the Decision Status Register. The abstract contract distinguishes immutable OperationRequest, per-handling OperationExecution and successful authoritative Transaction/Commit, supported by append-only history. It specifies request/execution/transaction fields, traceability links, complete state-change and conservation accounting, and cross-record invariants.

The approved transaction boundary is one successful transaction per OperationRequest, with all effects of that atomic operation in that transaction. The transaction also records both authoritative state basis and resulting state reference. D8–D10 remain process-level non-atomic: multiple underlying requests yield multiple transactions, and prior commits survive later process failure or interruption. AUD-086–088 identity, idempotency, five-outcome and recovery rules are preserved.

The update is an abstract contract reconciliation only. Serialization, IDs, persistence, transaction-log durability/recovery, locking/concurrency, evidence implementation, retention, precision and tolerances remain open. This update does not claim implementation, tests, CI or full-board parity. Step 0.1 remains in progress.


## AUD-090 cross-artifact reconciliation — 2026-12-03

AUD-090 establishes a model-wide design principle: maximize biologically plausible mutability and evolutionary routes while preserving universal physical, conservation, accounting and execution invariants. Each variable is assessed for genetic, regulatory, developmental, physiological and environmental variation, and evolutionary consequence. The mechanisms remain distinct; unsupported mechanisms are not assumed.

The architecture separates inherited/genome-configured traits, expressed/developmental phenotype, current physiological state, environmental conditions and realized outcomes. For capacity-limited operations, inherited capacity, current expressed capacity, environmental feasibility, requested extent and committed extent remain distinct. The genome configures biological capability but does not bypass universal constraints or directly mutate authoritative state.

D1's glucose-uptake upper capacity is genome-configurable and evolvable; actual uptake is constrained by expressed capacity, membrane/transport condition, environmental supply and inward gradient. D1's equal environmental debit/R6 credit, no-conversion rule and zero ATP delta remain unchanged. The full principle and D1 application are in Transformation Matrix Register §10.20.

This is an abstract biological-model design rule and audit criterion, not an implementation decision. Genetic encoding, mutation operators, inheritance, regulatory architecture, development, plasticity, quantitative-trait architecture and D1 numerical kinetics remain open. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity is claimed.


## AUD-091 cross-artifact reconciliation — D1 variable audit (2026-12-03)

D1 v1 was audited under AUD-090. The approved passive-transfer boundary and material/ATP accounting remain intact. The audit identifies multiple biologically plausible variation routes in transporter sequence, affinity, turnover, specificity, abundance, regulation, membrane composition/condition, localization and organism surface area. Effective capacity should preferably emerge from these traits rather than one opaque independent maximum.

Two important consistency constraints were identified. First, passive gradient evaluation requires glucose-specific internal free activity/concentration, not unqualified total R6 if R6 aggregates multiple carbohydrate species; its representation and volume basis remain open. Second, D1's older "not already reserved" source wording must not imply request-level inventory reservation, which AUD-086/AUD-089 prohibit. Competing requests are arbitrated against authoritative state and atomic commit prevents double debit.

Passive glucose facilitation is experimentally documented, including the Glf facilitator of Zymomonas mobilis, but is not the dominant glucose uptake strategy across bacteria. D1 v1 is a profile-specific route and needs a compatible lineage justification, not a universal prokaryote assumption.

Full findings/open questions are in Transformation Matrix Register §10.21 and Decision Status Register AUD-091. No kinetic law, numerical calibration, genetic encoding, lineage or implementation is approved by this audit. Step 0.1 remains in progress.


AUD-092 resolves a potential overrestriction in the D1 audit: the passive-uptake boundary applies only to D1 v1, not to evolution as a whole. Alternative biologically plausible uptake strategies must remain evolvable and use correctly defined mechanisms and energy/material accounting. No arbitrary switching or violation of universal constraints is permitted. See Transformation Matrix Register §10.22.


## AUD-093 cross-artifact reconciliation — D2 variable audit (2026-12-03)

D2 v1's strict homolactic pathway remains scoped to its approved net stoichiometry: one glucose-equivalent to two lactate-equivalents and +2 abstract ATP, with no CO₂ and no oxygen input. Redox recycling is implicit in the aggregate capability; lactate inventory and D3 export remain separate; material and ATP changes commit atomically.

The audit applies AUD-090 and the universal evolvable-transformation contract without turning D2 v1 into a universal metabolic rule. Pathway architecture, substrate range, enzyme properties/abundance, regulation, redox management, coupling, product profile/tolerance and realized capacity are candidate variable traits. Alternative valid fermentation and energy-conversion rules remain evolvable, but require their own complete material, redox and ATP accounting. D2 v1's exact yield and product profile are version-specific.

Detailed findings, scientific sources and unresolved parameters are in Transformation Matrix Register §10.23 and Decision Status Register AUD-093. No kinetic law, numerical calibration, reference lineage, genetic encoding or implementation is approved. Step 0.1 remains in progress.


## AUD-094 cross-artifact reconciliation — D3 variable audit (2026-12-03)

D3 v1 remains a conserved location transfer from organism-associated lactate product inventory to the local environmental inventory, with source debit and destination credit committed atomically. No conversion, hidden sink, implicit ATP neutrality or implicit ATP cost is permitted. D3 remains separate from D2; export changes later D2 feasibility through authoritative state but is not automatically invoked by fermentation.

The audit identifies candidate variation in export architecture, transporter properties and expression, substrate/species specificity, coupling, directionality, membrane and geometry, pH/speciation response, gradient sensitivity, acid tolerance and environmental regulation. Alternative biologically plausible routes remain evolvable as versioned rules with complete material and energetic accounting. Proton/ion-gradient effects must not be mistaken for direct ATP credits; the representation of such energetic state remains open.

Full findings, sources and unresolved design questions are in Transformation Matrix Register §10.24. No reference lineage, mechanism, kinetic law, coupling coefficient, numerical calibration, genetic encoding or implementation is approved. Step 0.1 remains in progress.


## AUD-095 cross-artifact reconciliation — D4 constituent acquisition audit (2026-12-03)

D4's acquisition-only behavior is consistent with the shared architecture only when it transfers source material with all represented co-constituents into the single authoritative acquired-material inventory. N/P/S identities and quantities remain composition/accounting metadata, not separate spendable inventories. D4 does not perform fixation, reduction, hydrolysis, chemical separation or synthesis; those require separate transformations. D4 and D5 remain distinct.

Candidate evolvable traits include source repertoire, transport architecture/specificity, kinetics, expression/regulation, coupling, envelope/geometry, nutrient sensing and environmental response. N/P/S transport mechanisms are diverse and lineage-dependent. Source presence is not bioavailability; organic sources remain subject to provenance restrictions. Alternative routes require complete material/energy accounting and versioned definitions.

Full findings and unresolved design work: Transformation Matrix Register §10.25 and Decision Status Register AUD-095. No lineage, source catalogue, transporter, kinetic law, numerical calibration or implementation is approved. Step 0.1 remains in progress.

## AUD-096 — D1–D7 transaction-contract reconciliation (approved 2026-12-03)

Cross-artifact decision: D4 has one authoritative acquired-material inventory; N/P/S are constituent metadata, not independent spendable inventories. Source material and all represented co-constituents transfer together; D5 remains the distinct processing step. D7 incomplete assembly commits only when explicitly valid and independently accounted as an authoritative intermediate; otherwise it has no partial commit. Continuation of a committed intermediate requires a new request and transaction.

The shared AUD-089 request/execution/transaction record contract applies to every D1–D7 operation. Complete state changes, accounting, state basis/result references and commit evidence must remain traceable. See Transformation Matrix Register §10.26 for operation-by-operation reconciliation. No implementation, test, CI or full-board parity completion is claimed; Step 0.1 remains in progress.

## AUD-097 — D8–D10 process-level transaction reconciliation (APPROVED 2026-12-03)

The audit confirms that D8–D10 do not own or directly mutate authoritative material, ATP, structural or heritable-information inventories. Each underlying OperationRequest and its atomic Transaction/Commit owns its complete state effects. A process may coordinate multiple commits without process-wide atomicity; prior commits survive later failure, deferral or interruption. Process lifecycle, request outcome, operation execution diagnostics and transaction existence remain distinct layers.

D8's four modes, D9's separate parent/candidate accounting and explicit establishment boundary, and D10's net-functioning-structure accounting are consistent with the shared AUD-089 contract. All process progress and underlying request/transaction references must be preserved and reevaluated against current state.

**Approved decision A — supporting atomic definitions:** Required supporting atomic operations beyond D1–D7, including heritable-information copying, structural deconstruction/recovery and structural-loss handling, must be first-class, canonical, versioned Fundamental Transformation definitions unless an existing definition is demonstrated to fit their semantics. Each must define its inputs, outputs, conservation/accounting and AUD-089 transaction behavior. D8–D10 request these operations; they do not perform their state changes. D1–D7 remain the current initial-profile definitions, not a closed universal catalogue. Deconstruction/recovery may cover a structural-loss case only where semantics match; otherwise define a distinct operation.

**Approved decision B — bounded ProcessExecution:** Each ProcessExecution pins its exact ProcessDefinition version and selected configuration/mode, and declares an objective plus evaluation baseline/context. It completes only when its objective predicate is satisfied. Recurring D8 baseline maintenance runs as bounded executions, with each later invocation creating a new ProcessExecution. D9 completes only when declared offspring-establishment criteria are met. D10 evaluates net change in valid, functioning structure against its declared baseline, including relevant additions and losses. These rules do not make process execution atomic.

No specific canonical IDs, detailed molecular recipes, numerical thresholds, kinetic laws, sequencing policy, retry schedule or implementation mechanism is selected by these approvals. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.
## AUD-098 — supporting atomic-transformation inventory (APPROVED 2026-12-03)

The inventory and all three boundary recommendations are approved. The required supporting atomic definitions are heritable-information copying, deliberate structural deconstruction/recovery, and structural loss/degradation. Deconstruction and structural loss remain distinct unless a specific pathway has genuinely identical semantics; they share applicable structural/material accounting invariants and the AUD-089 transaction contract. Copying remains separate from physical information-bearing carrier synthesis. Heritable-state modification/recombination occurring independently of copying requires its own atomic definition if modeled. Candidate-offspring establishment is derived from committed candidate state by default; any necessary non-derivable authoritative identity/ownership/registry transition must be an explicit atomic operation, never an implicit D9 side effect.

Each required operation must be a first-class, canonical, versioned Fundamental Transformation unless an existing definition is demonstrated to fit its complete semantics. D8–D10 coordinate requests and do not directly mutate authoritative state. D1–D7 remain the current initial-profile definitions, not a closed catalogue. No D11+ numbering is introduced.

No canonical IDs or detailed mechanisms have been selected. See Transformation Matrix Register §10.28 for the full approved contract and remaining boundaries. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.


## AUD-099 — canonical identities and abstract supporting-operation contracts (APPROVED 2026-12-03)

Approved three separately versioned Fundamental Transformation definitions: `mvs.heritable_state.template_copy` (new separately accounted information-state copy; source remains intact; physical carrier synthesis is separate); `mvs.functional_structure.deconstruction_recovery` (deliberate eligible removal with recovered material and unrecovered residuals fully accounted); and `mvs.functional_structure.loss_degradation` (actual loss of valid/functioning structural status with resulting material dispositions accounted). Deconstruction/recovery remains distinct from structural loss/degradation unless a specific pathway genuinely shares semantics. Copying may include only explicitly configured template-to-copy variation; independent modification/recombination remains a separate definition if modeled. Candidate-offspring establishment is derived from committed candidate state by default; any required non-derivable identity/ownership/registry transition must be explicit, never an implicit D9 effect.

All three use AUD-086–AUD-089 request identity, idempotency, outcome, provenance and atomic Transaction/Commit invariants. No D11+ numbering, detailed chemistry, rates, recovery fractions, thresholds, sequencing, ATP effects or implementation schema are selected. Full contracts: Transformation Matrix Register §10.29. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.


## AUD-123 — EVO-WORLD-002 uniform-depth stacked-layer reconciliation — 2026-12-04

**Scope:** Live developmental board, Decision Status Register, Master Charter, Step 0.1 reconciliation, Environment-First Blueprint, Environmental Model and Generation Specification, Specification-to-Implementation Map, Development Roadmap, MVS spatial contracts, and the current Rust World/Patch schema.

**Finding:** The previously approved world description used a 2D axial-hex patch tessellation with one global nominal depth h, while the 2026-12-02 lake-like environment decision introduced a separate continuous nonuniform per-patch bathymetric depth and 2D aggregated water column. The new user approval requires every individual patch to have uniform invariant depth and represents local vertical extent by stacking uniform-depth patches. This supersedes the 2D-only and continuous nonuniform per-patch depth representation.

**Resolution:** Establish EVO-WORLD-002. Patch identity extends to (q,r,k). Each patch has volume V=A·h; vertical column extent is represented by explicit stack count, which may differ between horizontal columns. The initial single-cell MVS uses one patch depth. Six lateral axial-hex neighbors remain within a layer; vertical neighbors exist only when explicitly present. Vertical adjacency does not imply automatic transfer. The prior water-surface equalization target is retained as a high-level behavior pending reconciliation to discrete columns.

**Required follow-up:** Update canonical board contracts; Decision Status Register; Master Charter; environment blueprint/specification; MVS and implementation map; Roadmap; typed configuration/World/Patch/checkpoint contracts; visualization; and tests. Numerical geometry, stack-footprint/gap rules, water-surface/bed datum, partial top-patch fill, inter-layer physics, movement, barriers/boundaries, dynamic layer changes, persistence and computational scaling remain open.

**Implementation status:** Documentation synchronized in the implementation branch and main-branch summary documents. Rust code and tests are not changed by this decision yet. The authoritative tldraw board update was attempted, but the board editor timed out and the result could not be verified; do not claim board synchronization until read-back succeeds.


## AUD-124 — Step 0.1 environment-schema closure reconciliation — 2026-12-04

**STATUS: APPROVED SCOPE DECOMPOSED; IMPLEMENTATION OPEN**

### Finding

The existing Rust foundation covers versioned material identity/composition primitives, patch-local inventory entries, exact catalog references, generic typed configuration/provenance, represented condition/phase-volume metadata and recipe-family/layer identifiers. It does not yet cover the complete approved initial-world configuration schema.

The Step 7.8 and environmental specifications contain additional approved requirements that were not separately visible in the Step 0.1 checklist: material inventory/composition status and provenance; identified dissolved-species inventory; separate bulk analytical observations; derived aggregates and speciation-validation results; optional environmental energy-source records; reusable initial-condition spatial assignments; and family-parameter/provenance records for material recipe layers.

### Scope reconciliation

The new [Step 0.1 Environment Schema Closure](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md) consolidates these requirements and preserves the approved distinctions:

- Material inventory, composition and biological accessibility remain separate.
- Dissolved species inventories, analytical observations and derived aggregates remain separate; analytical totals and derived aggregates are never added again as matter.
- Initial species composition can be represented without an equilibrium solver.
- Major dissolved ions, dissolved inorganic carbon species and dissolved nutrients are within the approved initial reference-profile scope; dissolved oxygen is optional; trace constituents remain unresolved unless required.
- Salinity derives from dissolved composition; its reference metric/basis remains unresolved.
- Optional energy sources are distinct from substrate inventories and ATP; static availability and optional temporal profiles are representable, but no source categories, identities, values or universal input are selected.
- Uniform initial defaults, reusable spatial assignments and explicit patch overrides remain distinct from additive material recipe layers. Explicit patch overrides supersede uniform defaults; recipe contributions accumulate. Overlapping reusable assignment conflict rules and recipe algorithms remain open.
- Only universal physical validity and other established schema invariants are enforced. No preferred biological ranges, ecological thresholds, guessed chemical equations or unsupported cross-field constraints are introduced.

### Implementation disposition

The roadmap now decomposes the schema gaps into separate tasks. The configuration implementation record links the closure contract and distinguishes existing code from work still open. No Rust schema implementation is claimed by this reconciliation entry.

### Required next evidence

Implement the approved typed records and configuration integration in balanced increments; test exact references, field coverage, profile scope, unit/basis, status/provenance, absent/zero/unresolved distinctions, non-double-counting and atomic validation. Then reconcile tests and source links, perform the adversarial Step 0.1 audit and run full CI on the exact closing commit.

**No numerical chemistry, salinity metric, source identity/value, recipe equation, stochastic distribution, biological accessibility rule or new ecological range is approved by this audit.**


## AUD-125 — first material inventory metadata implementation increment — 2026-12-04

**STATUS: CODE WRITTEN; TEST/CI RESULT UNVERIFIED**

The active Step 0.1 branch now contains `PatchMaterialInventoryMetadata` and `MaterialInventoryState` in `crates/evosim-core/src/configuration.rs`. This increment adds patch/material/version-keyed quantity-basis, status, provenance and requiredness metadata; distinguishes Present, ExplicitlyAbsent and Unresolved; validates state/status, unit/basis, patch and profile scope, duplicate/missing metadata, inventory presence and exact catalog references. Patch-owned quantities remain authoritative; explicit zero is represented by a present entry with zero quantity.

The roadmap marks the inventory metadata task IN PROGRESS, not complete. Composition characterization metadata and broader profile coverage remain open.

Push CI run [47441377925](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47441377925) on code commit `5ac8b8becdbac6a10ccac14577d72e98859360a0` reports Rust engine and GUI jobs failed, but both returned empty step records and unavailable logs. Cause is undetermined. No tests/build are claimed as passing. Obtain diagnostics or independently run the build before classifying this increment as verified.


**AUD-125 CI retry:** The failed jobs in run 47441377925 were rerun; both failed again with empty step records and unavailable logs. The failure cause remains undetermined. No local Rust toolchain was available in the current execution environment, so no independent cargo build/test result is available. Preserve this increment as implemented-but-unverified.


## AUD-126 — T0 founder manifest field-to-gate reconciliation (BCC31, 2026-12-04)

[BCC31](research/BALANCED-CLOSURE-CYCLE-31-T0-FOUNDER-MANIFEST-FIELD-AUDIT.md) audits the existing BCC3 founder-manifest checklist against the active Step 0.1 configuration implementation and BCC30's first-operation gate. It distinguishes immutable configuration (version pins, finite environment/patch inventory, catalog/composition primitives, conditions and initial-placement contract), founder-owned biological runtime state (R1–R10, acquired-material inventory, ATP, aggregate structures/machinery, information payload/carrier and seeded realizers), and post-T0 operations (D1/D2 and D8-coordinated maintenance).

The existing founder manifest is not a populated or executable manifest. Environmental/profile inventory and composition provenance and end-to-end placement materialization remain partial. No organism-owned aggregate biological state or operation runtime is implemented. D1/D2 prerequisites remain unresolved as detailed in BCC30/BCC31. No values/routes are selected and no checklist item is marked complete.

### CI follow-up — BCC31 synchronization commit (2026-12-04)

Push run [47453009407](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47453009407) for the BCC31 synchronization commit `6604f53a921ec168a3f8a2776fac0278f89896ae` completed with failure in both Rust engine and GUI typecheck/build jobs. Both job-step queries returned empty arrays; log retrieval returned BlobNotFound. The failing command and whether any command began remain unknown. No passing build/test claim is made; CI observability remains an independent blocker.

## AUD-132 — BCC32 founder-state ownership and initialization boundary (2026-12-04)

[BCC32](research/BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) establishes the later runtime contract that consumes Step 0.1 configuration without expanding Step 0.1 scope. Environment remains owner of patch inventories, conditions, boundaries and occupancy projection; organism owns biological pools, ATP, structures, machinery, information, condition and authoritative spatial state. SimulationState aggregates both; cross-owner effects require the BCC21/AUD-089 coordinator. T0 founder initialization consumes existing configuration plus seed declarations, validates and stages all founders/occupancy, then publishes all-or-none with no hidden biological effects. D1 credits R6 directly; no shadow acquired-material pool. This is specification only; Step 0.1 remains unchanged.

## AUD-133 — BCC33 source-level implementation boundary (2026-12-04)

[BCC33](research/BALANCED-CLOSURE-CYCLE-33-SOURCE-LEVEL-FOUNDER-STATE-IMPLEMENTATION-MAP.md) confirms Step 0.1 already supplies reusable World, patch, configuration, typed identity, material quantity and spatial primitives. Organism state and founder initialization are later runtime work, not Step 0.1 scope. Snapshot schema is currently coupled to environment configuration schema and must be separated/compatibly governed before persisting organism roots. No Step 0.1 source or checklist status changed.

## AUD-133 — BCC34 independent schema and founder manifest audit — 2026-12-04
BCC34 confirms a source-level coupling: SimulationConfig compares environment schema to STATE_SCHEMA_VERSION; RunConfiguration copies environment schema; restore compares that pin directly to snapshot schema. Contract correction: independent environment-configuration and snapshot schema constants/checks; RunConfiguration field explicitly names environment schema; restore checks environment support and run/environment pin agreement separately. Founder manifest sections are reconciled with BCC31/BCC3; exact R1–R10 types/bases and ATP semantics remain unresolved. This is a contract/audit record only; no source changes or tests executed.


BCC34 SOURCE IMPLEMENTATION UPDATE — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Initial Rust correction now separates `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` from `SIMULATION_SNAPSHOT_SCHEMA_VERSION`; `SimulationConfig` validates the former, snapshot initialization/restore validate the latter, and `RunConfiguration::environment_schema_version()` retains only the environment pin. Restore now checks run/environment pin agreement without equating it to snapshot schema. Regression test explicitly retains a supported snapshot schema while testing a mismatched environment pin. CI push run #47456169145 was queued for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`; outcome pending and no tests are claimed passed. Founder R1–R10 type/basis trace and biological state/initializer remain open. This supersedes any earlier BCC34 note saying no source changes; no checklist completion or M1 viability status changes.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


BCC34 RESOURCE IDENTITY CROSSWALK CORRECTION — 2026-12-04
Direct read-back of the authoritative Materials — Resource Families & Accounting board card closes the R1–R10 functional identity mapping. R1 water; R2 amino-acid building blocks; R3 functional proteins; R4 lipid precursors; R5 functional lipids; R6 usable carbohydrates; R7 stored carbohydrates; R8 structural carbohydrates; R9 information-material precursors; R10 heritable information-bearing material/state. ATP remains separate. BCC25's proteinogenic L-amino-acid demand is input demand for R3 machinery and is supplied by R2; it does not redefine R3. R6 and R7 are distinct; R8 is not automatically PG; R9 precursors and R10 physical carrier remain distinct from opaque heritable information content. Functional identities are closed; exact profile-specific quantity bases, typed representations and present/absent/unresolved field semantics remain open. Canonical detail: BCC34 §4.1. This corrects earlier BCC34 synchronization notes that said the remaining pool identities still required source tracing.


CI LOG RETRIEVAL FOLLOW-UP — BCC34 — 2026-12-04: Direct job-log retrieval for both jobs in runs #47456169145 and #47456246015 returned HTTP 404 BlobNotFound for all four jobs. Step lists and job log URLs remain null. No failing command, test outcome or cause can be established; CI observability remains blocked.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.


BCC35 CI FOLLOW-UP — 2026-12-04: Push run #47457271047, triggered by the new organism resource/ATP module and lib export, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began are unknown; no passing test/build or source defect is established. CI observability remains blocked. Canonical BCC35 record §9. No checklist completion or M1 viability status change.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.


BCC36 CI FOLLOW-UP — 2026-12-04: Push run #47457612392, triggered by the OrganismResourceState aggregate/ownership implementation, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began remain unknown; no passing test/build or source defect established. CI observability remains blocked. Canonical BCC36 §6. No checklist completion or M1 viability status change.


## BCC37 — source reconciliation after founder-state implementation — 2026-12-04

**STATUS: SOURCE/DOCUMENTATION RECONCILIATION COMPLETE; RUST VERIFICATION BLOCKED BY UNAVAILABLE CI LOGS**

### Current source facts

- `lib.rs` exports `organism` and `founder`; it still owns the configuration/world/tick shell. `SimulationState::step()` advances the tick only.
- `organism.rs` defines the ten functional R1–R10 category identities, per-category contents/status, molar ATP reserve and the fixed `OrganismResourceState` aggregate.
- `OrganismResourceState::new` enforces exactly one of each R1–R10 category, canonical order, no duplicate material ID/version within or across R-pools, and one required ATP reserve. It does not yet validate material-to-category compatibility or uniqueness against acquired-material/structure owners that are not implemented.
- `founder.rs` defines a run/profile-pinned `FounderSeedEnvelope` composing typed organism identity, existing spatial state and `OrganismResourceState`. `assess_founder_batch` checks run/profile pins, duplicate IDs and occupancy registration using a cloned projection.
- The assessment always reports four required domains unresolved: Structures, EssentialMachinery, HeritableInformationAndCarrier, BiologicalCondition. Consequently no batch is publishable. The staged occupancy clone is discarded; no organism or occupancy state is published.
- No complete organism root, `SimulationState` integration, snapshot/restore integration, transaction coordinator, biological process executor or post-T0 maintenance operation exists in this source baseline.

### Discrepancies corrected

1. BCC33's original source inventory predates BCC34–BCC36 and must not be used as a current statement that organism/founder modules are absent.
2. The traceability module crosswalk now records the partial `organism.rs` and `founder.rs` implementation while retaining the explicit later-runtime boundary.
3. The master Development Roadmap remains the sole checklist. No item is newly marked complete: source existence without executed verification and integrated behavior is insufficient.

### Verification finding

Run #47457612392 reports Rust engine and GUI jobs as failed, but both job records contain null step lists/log URLs. Direct retrieval of both job logs returned `BlobNotFound`. The failure cause and whether build/test commands ran are unknown. The current execution container has no `rustc` or `cargo`, and external GitHub clone access is unavailable; no independent build/test could be performed. Do not rerun the same opaque CI attempt as if it were diagnosis. A usable CI/logging path or a Rust-enabled execution environment is required.

### Next implementation boundary

Continue the approved founder completion sequence without inventing biological values or expanding molecular resolution:

1. Define the minimum aggregate structure state against the approved one-membrane/one-PG-sacculus architecture and AUD-129/AUD-131; preserve structure-owned composition and condition.
2. Define aggregate essential machinery/realizer state by functional class, not protein-by-protein inventory. A capability is available only when its realizer and dependencies are represented.
3. Define opaque information payload reference/state separately from physical R10 carrier and the minimum carrier accounting states.
4. Define biological condition/lifecycle state only to the degree needed to gate operation, damage, impairment and maintenance; do not embed scheduler timing.
5. Compose these with the existing resource aggregate in a complete organism root and validate single ownership across pools, structures, carrier and any acquired-material owner.
6. Add focused founder validation tests and then an all-or-none initializer/snapshot integration plan; only publish state when all required domains and spatial occupancy validate.

These state types must remain profile-scoped and coarse-grained. Exact composition, quantities, energy costs, chemistry and route selection remain unresolved unless separately approved and required by the selected M1 profile.

**No checklist completion, passing CI, executable biological process, sustained maintenance or M1 viability is claimed.**


## BCC38 — acquired-material inventory and founder ownership integration — 2026-12-04

**STATUS: SOURCE STRUCTURAL IMPLEMENTATION ADDED; CI VERIFICATION UNAVAILABLE**

Added `AcquiredMaterialContents` (Present, ExplicitlyAbsent, Unresolved), `AcquiredMaterialInventory`, and `OrganismMaterialState` to `organism.rs`. A present inventory must contain entries; duplicate material ID/version entries are rejected. `OrganismMaterialState` groups the existing R1–R10 plus ATP aggregate with the single separate acquired-material inventory and rejects duplicate material ownership across those domains. This implements the approved distinction between free functional pools and the T0 composite acquired-material stock; it does not select any material identity, quantity, composition or provenance.

Updated `FounderSeedEnvelope` to compose `OrganismMaterialState`. Founder readiness now names acquired-material profile compatibility/provenance as an additional unresolved domain alongside structures, essential machinery, heritable information/carrier and biological condition. The acquired-material container is represented, but source provenance, catalog/profile compatibility and selected-profile requiredness remain unvalidated. Founder publication remains blocked.

A static source review also found and removed an unused `MaterialDefinitionId` import from `organism.rs`, a likely Clippy warning under the configured `-D warnings` gate. This is a source hygiene correction, not a verified CI fix.

Push run [#47468341649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47468341649) for the founder update reports Rust and GUI jobs failed; both job-step lists/log URLs are null and direct log retrieval returns `BlobNotFound`. The failure cause remains unknown. No tests/build are claimed as passing; local `rustc`/`cargo` remain unavailable.

No checklist item is marked complete. No M1 viability, executable operation or founder publication is claimed.


## BCC39 — aggregate structure state and peptidoglycan carrier accounting — 2026-12-04

**STATUS: COARSE-GRAINED SOURCE TYPES AND INVARIANTS ADDED; CI VERIFICATION UNAVAILABLE**

Added `StructureKind`, `StructureComposition`, `StructuralIntegrity`, `StructuralFunction`, `StructureState`, `OrganismStructureContents`, `PeptidoglycanCarrierPool`, `PeptidoglycanCarrierContents`, and `OrganismStructureState` to `organism.rs`.

The representation uses aggregate structure classes (cytoplasmic membrane, PG sacculus, internal assembly, accessory), structure-owned material composition, separate integrity and functional-condition axes, and explicit unresolved composition. It does not add molecular agents, numeric geometry, permeability, mechanical coefficients or capacity values. Profile validation must still establish the selected M1 membrane and PG structure requirements.

The PG carrier is a distinct aggregate owner, not R10 and not part of the PG sacculus composition. It uses the AUD-129 available, engaged and recovery/recycling partitions under one material ID/version and one shared quantity basis. Total carrier quantity is derived from the partitions; checked arithmetic rejects incompatible bases or overflow.

`OrganismStructureState::new` validates nonempty present structure sets, unique structure IDs, and no duplicate material ID/version ownership across R1–R10, acquired material, structure compositions and the PG carrier. `is_fully_resolved` checks that structure compositions and PG carrier state are represented; it does not establish profile-required structure presence or biological viability.

Focused tests were authored for empty/duplicate structure composition, PG carrier basis and conservation, duplicate material ownership against resource pools, and duplicate structure IDs. Tests are not verified. CI run [#47468827647](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47468827647) reports both Rust and GUI jobs failed; job steps/log URLs are null and direct log retrieval returns `BlobNotFound`. The cause remains unknown; no build/test pass or source defect is claimed.

The new structure aggregate is not yet included in `FounderSeedEnvelope`; founder readiness continues to mark Structures unresolved. No complete organism root, founder publication, snapshot integration, transaction runtime, checklist completion or M1 viability is claimed.


**BCC39 source follow-up:** `StructureState` now includes a nonzero structure-definition version, and the local composition/carrier completeness helper is named `is_locally_resolved` to avoid implying M1 profile validation. Push run [#47468992321](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47468992321) again reports both jobs failed with null step/log records; direct job-log retrieval returns `BlobNotFound`. No Rust build/test pass is claimed.


## BCC40 — aggregate machinery, opaque information and lifecycle condition — 2026-12-04

**STATUS: REMAINING COARSE-GRAINED FOUNDER DOMAINS ADDED; PROFILE GATES AND ROOT PUBLICATION OPEN; CI NOT AVAILABLE FOR CURRENT REVISION**

Added functional realizer classes FM-01–FM-13, realizer condition, host StructureId and capability/structure dependency references. Dependency references are checked for existence, duplicates and self-dependency; cycles remain available for separate bootstrap analysis. Machinery material remains structure-owned.

Added opaque heritable information state using GenomeId/GenomeVersionId and exact R10 material ID/version references. Information state does not duplicate carrier quantities or model sequences. Each referenced R10 material must exist and have positive quantity. Added lifecycle condition state (Developing/Living/Dead) with death-event consistency; viability remains derived, not a stored score.

Updated `FounderSeedEnvelope` to compose material, structure, machinery, information, condition and spatial/identity state. Its constructor revalidates structure-to-material ownership, machinery-to-structure references and information-to-R10 references. Readiness now dynamically marks locally unresolved state domains and always retains two profile gates: acquired-material compatibility/provenance and profile-requiredness/bootstrap feasibility. Founder publication remains blocked.

Focused tests were authored for machinery host references, positive R10 carrier binding and lifecycle/death-record consistency. Tests are not executed/passed. The latest observed CI run #47468992321 belongs to the preceding structure revision and is opaque/failed; no CI result is available yet for the current BCC40 source revision. The current environment has no Rust compiler/Cargo. No verification claim is made.

No complete OrganismStateRoot, SimulationState/snapshot integration, all-or-none initializer, executable biological process, profile bootstrap proof, M1 viability or checklist completion is claimed.


## BCC41 — authoritative organism state aggregate and founder envelope — 2026-12-04

**STATUS: ONE M1 BIOLOGICAL STATE AGGREGATE ADDED; PROFILE GATES, PUBLICATION AND VERIFICATION OPEN**

Added `OrganismStateAggregate` as the single authoritative M1 organism state aggregate. It owns organism identity, explicit spatial state, material/energy state, structures/PG carrier, functional machinery, opaque heritable information and lifecycle condition. Its constructor revalidates cross-domain material uniqueness, machinery host/dependency references and positive R10 carrier references.

Changed `FounderSeedEnvelope` to wrap one `OrganismStateAggregate` plus run/profile pins. It no longer stores independent copies of the organism's subdomains. Batch assessment reads state through the aggregate and still stages spatial occupancy on a private clone without publishing.

The two remaining readiness gates are acquired-material catalog/profile compatibility and abiotic provenance, plus selected-profile requiredness/bootstrap feasibility. Local state representation is not viability. No live SimulationState integration, snapshot/restore, transaction runtime or M1 acceptance pass is present.

Added a focused test for cross-domain material double ownership at aggregate construction. Tests remain unexecuted. CI run [#47469696722](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47469696722) reports Rust and GUI jobs failed with empty step lists, `BlobNotFound` job logs and no diagnostic artifacts, despite the new capture-artifact workflow. The command-level cause is unknown; no Rust build/test pass is claimed.

No checklist completion or M1 viability is claimed.


## BCC42 — qualitative M1 founder requirement validator — 2026-12-04

**STATUS: APPROVED QUALITATIVE REQUIREDNESS ENCODED; QUANTITATIVE/PROVENANCE GATES OPEN; TESTS UNVERIFIED**

Added `M1BaselineRequirements`, bound to the active ProfileId. The validator checks exactly one cytoplasmic membrane and one PG sacculus, positive structure composition, intact/functional structure condition, positive PG carrier, at least one functional realizer for each FM-01–FM-13 class with a valid and functional host structure, intact heritable information with positive exact R10 carrier references, Living T0 lifecycle, and a Present/positive T0 acquired-material inventory.

Readiness now distinguishes Resolved, Unresolved and Blocked. Known requirement failures are reported as blockers rather than unknowns. The assessment requires the baseline requirement profile pin to match the active run profile and still stages all footprints on a cloned occupancy projection without publishing.

Two gates remain unresolved: acquired-material source provenance/catalog/profile compatibility; and quantitative resource/energy sufficiency plus enabled-route/bootstrap/first-action feasibility. No universal positive R1–R10 list, founder amounts, ATP reserve, reaction cost or numeric viability horizon is invented.

Focused tests were authored for missing PG, absent PG carrier, missing FM classes, lifecycle pass and profile pinning. They have not been executed. CI run #47470247574 reports both jobs failed with empty steps, `BlobNotFound` logs and no artifacts; no command-level cause is known. No build/test pass or M1 viability is claimed.


## BCC55 — D1 passive-uptake evidence contract — 2026-12-05

BCC55 converts the BCC54 source-level physical-feasibility findings into an explicit minimum evidence contract. The approved D1 route remains selective passive uptake. A physical evaluation requires catalog-pinned glucose identity, accessible source phase and external free-glucose activity/concentration, a distinct internal free-glucose state (not aggregate R6), compatible compartment/volume basis, membrane effective area and selectivity, functional FM-02 realizer expression/abundance and sourced affinity/turnover/response, comparable inward gradient, supported conditions and an explicit evaluation interval. Uptake is derived from a sourced passive transport law; stock/headroom are accounting bounds, not an independent capacity guess.

The next runtime increment is a read-only evaluator returning Eligible/Blocked/Unresolved against one pinned SimulationState revision. It must not mutate or commit. Eligible output is then revalidated and passed to BCC53 staging plus the BCC51/BCC52 transaction publication path, with free-glucose and phase-volume state reconciled. Current code does not contain these physical evidence fields; no evaluator or D1 execution is claimed. No M1 checklist item or viability status changes. See [BCC55](research/BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md).


## BCC56–BCC66 synchronization reconciliation — 2026-12-05

The following closure-cycle records post-date the previous BCC55 cutoff above. They are now cross-referenced here so the audit's current baseline is not mistaken for BCC55:

| Record | Governing result | Implementation / verification boundary |
|---|---|---|
| [BCC56 — Bacterial Passive-Glucose Facilitator Evidence Screen](research/BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md) | *Zymomonas mobilis* Glf is a literature-backed passive whole-glucose facilitator precedent only. It does not select an M1 species, transporter, selectivity claim, parameter or rate law. | Evidence screen only; D1 remains blocked pending profile-backed physical evidence. |
| [BCC57 — M1 Reference Profile and D1 Realizer Abstraction](research/BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md) | M1 remains a generalized, genome-configured heterotrophic-prokaryote reference profile; no named species is selected. D1 realizer abstraction remains profile-configured. | Reconciliation of the profile/realizer boundary; not evidence that D1 is executable or that M1 is viable. |
| [BCC58 — D1 Realizer Trait Ownership Source Map](research/BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md) | Identifies missing reusable capability/realizer definition, dynamic expression state, distinct external/internal free-glucose state, and a D1 evaluation context/result. Trait ownership should be reusable rather than duplicated as D1-only fields across functional-machinery classes. | Source map/design gap; the evaluator, evidence fields and integrated D1 route remain unimplemented. |
| [BCC59 — Approved Project Direction and Pre-Evolution Acceptance](research/BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md) | Governs milestone order and acceptance: M1 sustained founder viability, then M2 reproduction/inheritance/offspring viability, then M3 evolution. Finite environment and finite founder bootstrap; no implicit replenishment. | Direction is approved and synchronized; no milestone is thereby passed. CI/build/test verification remains separately required. |
| [BCC65 — Exact-Version Organism Profile Catalog](research/BALANCED-CLOSURE-CYCLE-65-EXACT-VERSION-ORGANISM-PROFILE-CATALOG.md) | Adds immutable profile definitions and exact profile/capability version resolution, reusing the existing MaterialCatalog and capability schema. | Catalog is implemented as a source layer; founder/run/snapshot profile-version pinning remains open. Tests are authored, not verified. |
| [BCC66 — Founder Profile Catalog Validation](research/BALANCED-CLOSURE-CYCLE-66-FOUNDER-PROFILE-CATALOG-VALIDATION.md) | Adds read-only founder validation against exact profile and capability versions and checks the supplied catalog against the expected catalog-version pin. | Validator is not yet wired into run-pinned founder initialization; tests/CI are unverified. No M1 acceptance. |

**Current synchronization disposition:** BCC56–BCC66 are now represented in this audit. This does not close Step 0.1, certify the D1 implementation, establish a passing CI baseline, or demonstrate M1 viability. The source and verification gaps above remain open.


## BCC60 source implementation cross-reference — 2026-12-05

[BCC60 — Profile-Pinned Capability/Realizer Definition Foundation](research/BALANCED-CLOSURE-CYCLE-60-PROFILE-PINNED-CAPABILITY-REALIZER-DEFINITION-FOUNDATION.md) records the first reusable capability-definition source increment in `capability.rs`. The module is exported, but its instance state is not yet integrated into OrganismStateAggregate. Free-glucose state, D1 evaluation context/result/evaluator and transaction integration remain open. Tests are authored, not verified; CI run #47519405380 initially surfaced no job steps or artifacts and retry attempt 2 is pending read-back. This does not close any checklist item or demonstrate M1 viability.


## BCC61 source implementation cross-reference — 2026-12-05

[BCC61](research/BALANCED-CLOSURE-CYCLE-61-ORGANISM-CAPABILITY-BINDING-AND-FREE-SUBSTRATE-STATE.md) integrates optional typed capability instances into OrganismMachineryState, validates identity/class/host against existing functional realizers, and preserves the binding through OrganismStateAggregate revalidation. It also adds distinct external-aqueous/internal-cytosol free-substrate state with explicit material identity/version, amount, volume and provenance. It does not yet derive those observations from patch/organism inventories, validate against a genome profile owner, supply chemical activity/transport law, or implement the D1 evaluator. Tests are authored, not verified; CI runner allocation remains blocked. No D1/M1 acceptance is claimed.


## BCC62 source implementation cross-reference — 2026-12-05

[BCC62](research/BALANCED-CLOSURE-CYCLE-62-REVISION-PINNED-D1-FEASIBILITY-EVALUATION-FOUNDATION.md) adds exact capability substrate identity/version references, profile-pinned chemical-activity evidence, and a read-only D1 feasibility evaluator pinned to a runtime revision. The evaluator requires Approved/Derived evidence and classifies Eligible/Blocked/Unresolved; Eligible is not a transport rate or transaction. The executable response law, source-derived external/internal glucose observations, membrane-area model, end-to-end tests and BCC53/BCC51/BCC52 integration remain open. CI has not executed steps; no source verification or M1 acceptance is claimed.


## BCC63 source implementation cross-reference — 2026-12-05

[BCC63](research/BALANCED-CLOSURE-CYCLE-63-FOUNDER-GENOME-PROFILE-BINDING.md) adds explicit genome ID/version to profile ID binding in OrganismInformationState. OrganismStateAggregate preserves the binding and validates typed capability-instance profile ownership against it; missing binding or mismatched genome identity is rejected. This closes the previously identified profile-owner gap at the source-schema level, but does not provide profile-catalog resolution or prove capability definitions exist in a selected catalog version. D1 evidence derivation, response law, accounting integration and M1 viability remain open. Tests are authored, not verified.


## BCC64 source implementation cross-reference — 2026-12-05

[BCC64](research/BALANCED-CLOSURE-CYCLE-64-D1-EVALUATOR-BINDING-AND-EXACT-VERSION-GUARD.md) strengthens the D1 evaluator to consume the authoritative FunctionalRealizerState, validate ID/definition-version/profile/class/host, and derive its condition from the realizer. Free-substrate state must match the capability profile; exact accepted material identity/version is enforced. A mismatched-version blocking test is authored, not verified. Source inventory derivation, response law, membrane-area model and transaction integration remain open.


## BCC65 source implementation cross-reference — 2026-12-05

[BCC65](research/BALANCED-CLOSURE-CYCLE-65-EXACT-VERSION-ORGANISM-PROFILE-CATALOG.md) adds an exact-version ProfileCatalog and ProfileDefinition in `crates/evosim-core/src/profile.rs`, exported from `lib.rs`. It validates nonzero versions, duplicate profile versions, capability/profile scope and duplicate capability-definition versions; lookups have no latest-version fallback. The existing MaterialCatalog remains the sole material catalog. Founder/run configuration and snapshot provenance do not yet retain the ProfileCatalog or profile version, so genome/profile binding is not yet catalog-resolved at initialization. Tests are authored but unverified; no compile/test pass or M1 acceptance is claimed.


## BCC66 source implementation cross-reference — 2026-12-05

[BCC66](research/BALANCED-CLOSURE-CYCLE-66-FOUNDER-PROFILE-CATALOG-VALIDATION.md) adds a read-only founder profile validator in `crates/evosim-core/src/founder_profile.rs`. It first checks the supplied catalog's CatalogVersionId against the expected run pin, then resolves an exact profile version, requires a matching genome/profile binding, and resolves each typed capability instance by exact ID/version within that profile. It is not yet wired to the catalog version pinned in immutable run configuration/snapshots; no end-to-end initialization test or M1 acceptance is claimed. Tests and compilation remain unverified.


## BCC67 source implementation cross-reference — 2026-12-05

[BCC67](research/BALANCED-CLOSURE-CYCLE-67-RUN-PINNED-PROFILE-CATALOG-AND-FOUNDER-VALIDATION.md) adds an optional exact profile-version pin to immutable environment/run configuration and carries it through environment matching and snapshots. SimulationConfig accepts only a ProfileCatalog whose CatalogVersionId and exact profile ID/version match the run pins; SimulationState/Snapshot retain it and restore revalidates it. A SimulationState method validates founders against only the run-owned catalog and pins. Legacy unpinned configurations remain supported but cannot use this gate. Founder required-capability completeness and publication integration remain open; tests/compile unverified.


## BCC68 source implementation cross-reference — 2026-12-05

[BCC68](research/BALANCED-CLOSURE-CYCLE-68-PROFILE-REQUIRED-CAPABILITIES-AND-FOUNDER-COMPLETENESS.md) adds exact capability ID/version requirements to ProfileDefinition and enforces their presence in run-bound founder validation. Requirements are validated against profile definitions and duplicate/zero versions are rejected. The generalized M1 profile's actual required typed-capability list remains unpopulated pending reconciliation with the approved M1 baseline and D1–D8 matrix. Presence is not functionality or viability; CI/tests unverified.


### BCC69 — Profile requirement representation

The M1 founder baseline's 13 required machinery classes are distinct from typed capability IDs. Profile definitions now have a separate optional required-machinery-class list, and the run-pinned founder validator checks presence in organism-owned machinery. This is not yet a populated M1 profile, nor a proof of M1 process completeness or viability. Canonical record: `research/BALANCED-CLOSURE-CYCLE-69-PROFILE-MACHINERY-CLASS-RECONCILIATION.md`.


### BCC70 — D1 environmental material phase accounting

A patch may now retain an optional, complete phase-material partition reconciled exactly to aggregate material ID/version and typed quantity basis. D1 can read explicitly aqueous-allocated stock without inferring from total patch inventory. This does not yet establish free glucose, activity, or transportability. Canonical record: `research/BALANCED-CLOSURE-CYCLE-70-PHASE-PARTITIONED-PATCH-MATERIAL-INVENTORIES.md`.


## BCC71 source implementation cross-reference — 2026-12-06

[BCC71](research/BALANCED-CLOSURE-CYCLE-71-FINITE-FREE-SUBSTRATE-CONCENTRATION-GUARDS.md) prevents finite amount/volume inputs from yielding a non-finite derived molar concentration in the D1 evidence layer. The concentration and gradient accessors now return no value for non-finite derived results, with regression tests authored. This is a numerical-safety increment only: BCC70 aqueous allocation is not treated as free substrate, and organism R6/acquired-material ownership is not treated as a free-cytosol amount. Dedicated authoritative external-free and internal-cytosol source mappings, volume semantics, evaluator/runtime integration and execution evidence remain open. Tests are authored but not locally verified.


## BCC76 — Current board / documentation / source reconciliation — 2026-12-06

The board was read back on pages **00 — Governance & Traceability**, **14.4–14.5 — Transformations & Processes**, and **14.9–14.10 — Events, Observability & Acceptance**. The current implementation head is `4646b5f37b1d2750800571d1354e6965be6c6427` on `implementation/step-0-foundation`. This supersedes stale historical statements in earlier audit sections that describe the runtime/transaction coordinator as absent; retain those statements as history, not current status.

**Architecture reconciliation:** Five integrated foundations; seven functional categories use one shared Transformation Engine and universal transformation contract. D1–D7 are the initial-profile fundamental transformation definitions; D8–D10 are coordinating ProcessDefinitions. Categories 1–7 are orthogonal classifications. AUD-089 applies to every concrete state-changing operation. ProcessDefinitions coordinate child operations; they do not own direct material/ATP ledgers and do not make a multi-step process one atomic transaction. This is an existing board decision, not a new architecture proposal.

**Source status:** BCC70 phase-partitioned patch inventory; BCC71 finite free-substrate guards; BCC72 public D1 SimulationState atomic commit; BCC73 stale-proposal regression; BCC74 end-to-end test fixture contract only; BCC75 membrane-host functionality guard with focused regression. BCC75 CI run #47688836506 passed Rust engine and GUI typecheck/build. The BCC74 public-entry-point end-to-end success and failure tests remain open. No D1 transport kinetics/physical feasibility or M1 viability is established.

**D1–D3 approved abstract accounting:** D1 environment glucose −g / R6 +g / ATP 0; D2 R6 −ξ / lactate-equivalent +2ξ / ATP +2ξ; D3 organism lactate −λ / local environment lactate +λ / ATP effect unresolved. These are separate commits. D3 export is conditional, not a prerequisite for D2. Do not promote abstract closure to kinetic, constituent, energy or viability closure.

**Next:** implement and verify the BCC74 public D1 end-to-end test contract; then resume AUD-131 balanced closure. The checklist remains the single roadmap; no parallel map or checklist is created. See [BCC76](research/BALANCED-CLOSURE-CYCLE-76-BOARD-DOCUMENTATION-SOURCE-RECONCILIATION.md).
\n\n### BCC82–BCC85 — shared transformation execution, phase allocation and volume-gap reconciliation (2026-12-07)\n\nBCC82 implemented and CI-verified the run-pinned generic public transformation evaluation/commit entry point. BCC83 implemented and CI-verified explicit environmental material phase locations with aggregate inventory and phase allocation staged atomically. BCC84 added a verified synthetic D3-shaped public product-to-environment phase transfer regression. These do not complete D1–D8 biological routes or select D3 destination phase.\n\nBCC85 source inspection identified a separate remaining gap under the already-approved BCC2-VOL-DEC-01: TransformationProposal has no phase-volume effect/disposition, and runtime material staging preserves existing PatchPhaseVolumes unchanged. Material phase allocation is not physical occupancy accounting. The required typed signed-volume effect, explicit supported no-effect/unresolved semantics, fixed-capacity checks and same-AUD-089 atomicity are documented in docs/research/BALANCED-CLOSURE-CYCLE-85-PHASE-VOLUME-RUNTIME-INTEGRATION-AUDIT.md. No implementation or test completion is claimed for BCC85.\n

### BCC85 implementation follow-through — 2026-12-07

The first dynamic phase-volume runtime slice is implemented and CI verified. Typed supported/no-effect/unresolved effects are carried in TransformationProposal and applied to an isolated candidate; checked arithmetic, absent/unresolved-ledger rejection, category underflow and fixed geometric capacity are enforced. AUD-089 now requires the PhaseVolume state-change domain and affected environment scope. Three runtime regressions pass. CI #2160 passed 275 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `16baf8bca9724dfc87c5900e3cb936934d1f056e`. This does not yet close BCC2: public paired material+volume transaction proof, exact state-change record mapping, durable causal provenance, multi-patch/phase-transition/retry and structure non-overlap tests remain open. No biological volume delta is selected.


### BCC85 public-path verification follow-through — 2026-12-07

A public success regression now verifies organism product debit, environmental material/phase credit and a supported synthetic phase-volume effect in one AUD-089 commit. A public over-capacity regression verifies complete rollback across both owners, volume, request outcome and revision. CI #2168 passed 276 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `4af64301cc55df7504ec0177ffed2ac985249566`. Remaining gaps: exact per-patch effect/state-change mapping, durable causal physical-basis/provenance history, multi-patch/phase-transition/retry acceptance and structure/environment occupancy non-overlap. No D1–D8 physical volume rule selected.


### BCC86 — D1–D8 execution coverage reconciliation — 2026-12-07

Source-level coverage is reconciled in docs/research/BALANCED-CLOSURE-CYCLE-86-D1-D8-EXECUTION-COVERAGE-AUDIT.md. D1 has a specialized evaluator/commit; D2 a narrow abstract R6-to-product path; D3 a synthetic generic public release regression; D4 generic acquired-material transfer; D5/D6 no complete executable routes; D7 lower-level structure incorporation but no complete assembly; D8 process/attempt foundations but no complete child-operation coordination or post-T0 maintenance. The shared generic engine is infrastructure, not proof of route completion. D9 remains M2 and D10 optional/phase-dependent. No scientific decision or milestone state changed.


### BCC85 multi-patch phase-volume staging — 2026-12-07

A two-patch regression now verifies phase-volume effect sets stage all-or-none: a valid first patch increase is discarded when a later patch's increase exceeds capacity. CI #2185 passed 278 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `67a0a55998fbd2f3b32e31cd5e79bd83894efc5d`. Public multi-patch material-plus-volume transfer, phase transition, retry/idempotency, durable causal records and structure/environment occupancy non-overlap remain open.


### BCC85 phase-transition and replay verification — 2026-12-07

The phase-volume path now has a synthetic explicit phase-transition regression and a public duplicate/replay regression that rejects the second application. CI #2193 passed 279 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `528898a39138632ab95d8a7e0e2990d6e6dd5fc8`. Remaining: public multi-patch material-plus-volume transfer, durable causal effect records, and structure/environment occupancy non-overlap. No biological volume rule inferred from the synthetic test.


### BCC85 transaction-history payload retention — 2026-12-07

The AUD-089 Transaction now retains the complete typed phase-volume effect payload and public commit requires exact equality with the evaluated proposal. Regression verifies the record in TransactionRegistry history. CI #2205 passed 279 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `184650e1b4b7ef0fb31a9b3dbc96a5445008cb75`. This is in-memory snapshot history, not an external durable store. Remaining: public multi-patch material-plus-volume transfer, D1/specialized path reconciliation, structure/environment occupancy non-overlap and external persistence.


### BCC87 multi-patch atomicity verification — 2026-12-07

The public generic transformation path now verifies material and phase-volume changes across two distinct environmental patch owners in one AUD-089 transaction, plus rollback of all owners when the later patch exceeds capacity. CI #2223 passed 281 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66`. See BCC87. Specialized D1 volume reconciliation, occupancy non-overlap and external persistence remain open.


### BCC88 D1 volume fail-closed + occupancy audit — 2026-12-07

D1's specialized commit now rejects supplied phase-volume effects until an approved physical contract exists; no volume is inferred from molar substrate transfer. Regression verifies rejection is side-effect free. CI #2233 passed 282 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `99ec2e8a9a49be4d88cec20e653201896675fc96`. SpatialOccupancy only indexes organism patch membership/collisions; it does not establish structure/organism volumetric allocations in patch phase volumes. This remains open pending explicit owner/geometry semantics. See BCC88.


### BCC89 D1 response-law boundary — 2026-12-07

Audit found D1 eligibility is a prerequisite/evidence gate, not a quantitative transport calculation. The response-law reference stores identity/version/domain metadata; proposal amount is separately supplied and only bounded by external free substrate. No proof ties it to a kinetic law, gradient, membrane area, time or capacity. D1's atomic accounting remains valid for the proposed amount, but predictive physical feasibility remains open pending an approved executable response-law contract. See BCC89.


### BCC90 D2 specialized adapter boundary — 2026-12-07

The specialized intracellular D2 adapter rejects environmental phase-volume effects on proposal or transaction until it can stage them under an explicit owner/physical contract. Side-effect-free rejection is tested; the existing valid R6-to-product conversion still passes. CI #2248 passed 282 tests and GUI checks. See BCC90.


### BCC91 phase-explicit acquired-material source — 2026-12-07

Generic public environment-to-acquired transfer now declares the aqueous source phase explicitly and verifies both aggregate and phase allocation debit with identity-preserving acquired-inventory credit. CI #2255 passed Rust engine and GUI checks. The synthetic regression does not close biological D4 source selection or capability evaluation. See BCC91.


### BCC92 D5 constituent accounting audit — 2026-12-07

Shared elemental constituent validation is implemented across input/output ports, but current executable basis is limited to molar quantities with chemically defined elemental stoichiometry. Mass/count and heterogeneous mass-fraction material compositions fail closed. This boundary must be resolved for selected D5 material families without implicit conversions or a duplicate ledger. See BCC92.



### BCC93 shared heterogeneous mass-fraction accounting — 2026-12-07

The shared conversion validator now supports complete heterogeneous compositions represented by mass fractions and mass quantities. It derives constituent masses from the version-pinned constituent material IDs/versions, balances them across all input/output ports, and checks the declared constituent ledger. Molar elemental accounting remains unchanged. Partial composition, mixed quantity bases, count quantities and implicit mass↔mole conversion remain fail-closed. CI #47846843802 passed formatting, Clippy, 283 workspace tests and GUI typecheck/build on cb876bae5380bc8a8b20fbff35aeb993475f8038. This is mass-fraction constituent accounting, not proof of elemental balance for arbitrary chemistry and not a completed biological D5 route. See BCC93.



### BCC94 D5 source-chemistry/accounting boundary — 2026-12-07

Checked BCC93 against approved source directions: staged-hybrid nitrogen (glutamine/glutamate candidates, optional ammonium assimilation), orthophosphate-primary phosphorus, cysteine-primary reduced sulfur, selective amino-acid supply, and finite T0 composite stock. BCC93 supports complete heterogeneous mass-fraction constituent accounting only. It does not provide elemental reaction balancing or mass↔mole conversion for chemically defined source species. Added fail-closed regression guards for identity-changing chemical conversions, mixed mass/molar ledgers and uncharacterized leaves; chemically defined leaves are accepted only as unchanged identity-bearing constituents. Exact source material definitions/forms, elemental composition, sourced molar-mass basis where required, selected founder demand and complete route effects are still prerequisites. No D5 route/M1 viability claim. See BCC94.


BCC94 verification update — CI #47848276075 passed on c7b59624cd5763ead56aadb6567279525a82f6f8: `cargo fmt`, Clippy with warnings denied, 284 workspace Rust tests, GUI typecheck/build. This verifies the negative-path guards only; exact source chemistry and D5 route closure remain open. BCC95 clarifies that chemically defined leaves may be mass-balanced only when their exact identity is preserved.



### BCC95 hierarchical heterogeneous mass-fraction accounting — 2026-12-07

The shared mass-fraction validator now recursively expands nested complete heterogeneous compositions to chemically defined leaf identities, so a composite can be physically partitioned directly into exact version-pinned constituent materials. Chemical leaves are conserved by identity and mass only; no elemental mass inference or chemical identity change is permitted. Partial compositions, uncharacterized leaves and mixed mass/molar ledgers remain fail-closed. CI #47849346808 passed formatting, Clippy, 284 Rust tests and GUI typecheck/build. Chemical D5 pathways remain open. See BCC95.


### BCC100 — target-demand completeness contract — 2026-12-07

Added `TargetDemandSlot`, `TargetDemandCompleteness` and `assess_completeness_against` in `target_demand.rs`. A declaration is checked against an external required-slot list; missing and unresolved slots remain distinct. This prevents a partial declaration with only resolved entries from being mistaken for a complete target. It does not supply the requirement manifest or any biological values. AUD-113 already establishes a synthetic unicellular phenotype without a fixed species; BCC98's former species-selection question is superseded. Code commit `2dbd543e6ed15325f8b17e1dbafba8e6846df346`; tests authored but no CI run/status was returned. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


**BCC100 verification update — 2026-12-07:** CI #2332 / run #47858054214 passed `cargo fmt`, Clippy with warnings denied, **296 workspace tests**, and GUI typecheck/build on code commit `454b5fac5e620aa46e2f52d72c0b37bf60a63ca1`. The API distinguishes missing required target slots from present-but-unresolved slots against an independent manifest. The manifest itself and biological target values remain open. AUD-113's approved synthetic unicellular phenotype remains the governing M1 scope; no fixed species is selected. See [BCC100](research/BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


### BCC101 — profile-owned target requirements and founder preflight — 2026-12-07

ProfileDefinition now owns an optional required target-demand slot manifest. Integrated founder preflight validates a configured manifest against the declaration and rejects absent declarations, missing required slots or unresolved required slots. The existing exact material reference validation remains active. No concrete M1 manifest, target values, biological source recipe or pathway is inferred. CI #2342 / run #47858660209 passed formatting, Clippy with warnings denied, 299 Rust tests and GUI typecheck/build on `9236a35055100a0d028540b00f0ac9d15fd961fc`. See [BCC101](research/BALANCED-CLOSURE-CYCLE-101-PROFILE-OWNED-TARGET-REQUIREMENTS-AND-FOUNDER-GATE.md).


### BCC102 — shared elemental mass-basis accounting — 2026-12-07

Added optional complete elemental mass composition to chemically defined material records and extended the shared transformation validator to balance elemental mass across mass-basis conversions. Complete heterogeneous compositions are recursively expanded. If any chemical leaf lacks this representation, the existing identity-and-mass fallback remains and does not permit chemical identity changes. No atomic weights, molecular weights, formula-derived mass fractions or mass↔mole conversions are assumed. CI #2350 / run #47859505764 passed formatting, Clippy with warnings denied, 301 workspace tests and GUI typecheck/build on `ca4ec07b930d5b2b37b6d65dee5535798e6aa2d9`. Actual D5 source chemistry and energy accounting remain open. See [BCC102](research/BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 provenance/verification update — 2026-12-07:** Elemental mass composition now requires and retains a non-empty source reference and evidence context. These fields support traceability but do not establish scientific adequacy or uncertainty bounds. CI #2362 / run #47860376211 passed formatting, Clippy with warnings denied, 301 Rust tests and GUI typecheck/build on final code commit `a87d2b6057f8695a8843222c2f3e358fde90f17b`. See [BCC102](research/BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 public-engine verification — 2026-12-07:** The mass-basis elemental ledger is exercised through the public Transformation Engine, including acceptance of conserved C/H/O mass and rejection of an unbalanced product. CI #2371 / run #47860964980 passed formatting, Clippy, 301 workspace tests and GUI typecheck/build on `6d731b5991cf1270e2c4d8c3b976496a088da283`.
