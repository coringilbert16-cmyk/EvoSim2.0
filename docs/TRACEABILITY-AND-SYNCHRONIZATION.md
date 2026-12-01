# EvoSim2.0 — Traceability and Synchronization Protocol

**Purpose:** Keep the scientific specification, tldraw board, decision register, development checklist, implementation and verification evidence mutually consistent and understandable.

**Board:** [EvoSim2.0 developmental board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)  
**Decision register:** [DECISION-STATUS-REGISTER.md](DECISION-STATUS-REGISTER.md)  
**Master checklist:** [DEVELOPMENT-ROADMAP.md](DEVELOPMENT-ROADMAP.md)  
**Architecture map:** [SPECIFICATION-IMPLEMENTATION-MAP.md](SPECIFICATION-IMPLEMENTATION-MAP.md)  
**Mandatory Step 0.1 audit:** [STEP-0.1-CROSS-ARTIFACT-AUDIT.md](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)  
**Active implementation branch:** `implementation/step-0-foundation`

## 1. One project, distinct authoritative roles

These artifacts are complementary, not competing copies:

| Artifact | Authority / responsibility | Must answer |
|---|---|---|
| tldraw developmental board | Scientific model authority: approved requirements, rationale, diagrams, scope and open scientific questions. | What is the model supposed to mean? |
| Decision Status Register | Version-controlled index of approved, provisional and undecided decisions. It points to the exact board page/card and records stable decision IDs. | What is the current status of each decision, and where was it approved? |
| Development Roadmap / checklist | Implementation progress authority. Each task links to decision IDs, specification location, code and verification evidence. | What are we building, what remains, and what proves completion? |
| Specification-to-Implementation Map and architecture docs | Translate scientific requirements into system responsibilities, inputs/outputs, ownership, invariants and test obligations. | Where does each requirement live in the software? |
| Source code | Executable implementation authority. It must implement the approved contract, not silently redefine it. | What does the software actually do? |
| Tests and CI | Verification evidence, not scientific authority. Tests establish conformance to specified rules; they do not approve the rules themselves. | What has been verified, and on which revision? |

No artifact may silently overrule another artifact's authority. If a conflict is found, stop the affected implementation, record the discrepancy, resolve it against the approved board/user decision, then update all affected references.

## 2. Stable decision IDs

Use stable IDs so references survive title edits and board rearrangement. Do not reuse an ID for a different decision.

| Decision ID | Subject | Current status | Board location |
|---|---|---|---|
| `EVO-ARCH-001` | Five integrated biological foundations | ESTABLISHED | 01 — Project Charter & Core Principles · `shape:unified-genome-configured-system-architecture`; 13 — MVS · `shape:mvs-step6-1-unified-state-domains-ownership` |
| `EVO-TRANS-001` | Seven functional transformation categories; one shared Transformation Engine | ESTABLISHED | 03 — Reactions Foundation · `shape:universal-transformation-specification-draft` |
| `EVO-MAT-001` | Ten internal functional resource types R1–R10; distinct from environmental compounds | ESTABLISHED | 02 — Shared Material System · `shape:materials-resource-families`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-ENER-001` | ATP as the single abstract intracellular spendable energy currency | ESTABLISHED | 00 — Overview & Integrated Model · `shape:evosim-energy`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-EVOL-001` | Evolutionary neutrality; validity does not imply benefit | ESTABLISHED | 03 — Reactions Foundation · `shape:reactions-principle-1`; 00 — Overview & Integrated Model · `shape:evosim-genome` |
| `EVO-WORLD-001` | Finite pointy-top hex patch topology, axial coordinates, approved physical geometry relationships, explicit finite extent, six edge-neighbors, no wraparound | ESTABLISHED | 00 — Overview & Integrated Model · `shape:evosim-world`; 05 — Environment · `shape:environment-hex-12-heading-approved-amendment`; `shape:hex-coordinate-contract-01-proposal`; `shape:hex-physical-scale-contract-02-proposal`; `shape:hex-world-extent-contract-03-proposal`; 13 — MVS · `shape:mvs-step6-1-unified-state-domains-ownership`, `shape:mvs-step6-2-world-environmental-patch-schema`; 14.11B · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3a-aqueous-volume-policy`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities`, `shape:recovered-step7-3-3` |
| `EVO-MOVE-001` | Twelve distinct organism headings at 30° intervals | ESTABLISHED | 05 — Environment · `shape:environment-hex-12-heading-approved-amendment` |
| `EVO-SPAT-001` | Independent Cartesian position, heading and explicit patch footprint; approved axial-to-physical patch-center mapping | ESTABLISHED | 05 — Environment · `shape:environment-hex-12-heading-approved-amendment`; `shape:hex-organism-position-contract-04-proposal` (approved and corrected; AUD-010 closed); `shape:environment-step3-organism-interaction`; 00 — Overview & Integrated Model · `shape:evosim-world`; 13 — MVS · `shape:mvs-scope-success-criteria`, `shape:mvs-step6-3-organism-state-schema`; 14.1–14.3 · `shape:recovered-step7-3-4` |
| `EVO-ENV-001` | Adjacent-patch-only environmental redistribution; transfer accounting and driving factors | ESTABLISHED constraint; detailed equations/rates remain UNDECIDED | 00 — Overview & Integrated Model · `shape:evosim-world`; 05 — Environment · `shape:environment-step2-redistribution`; `shape:environment-hex-12-heading-approved-amendment`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities` |
| `EVO-STRUCT-001` | Reference MVS selective membrane and external support; one-boundary software abstraction | Reference profile ESTABLISHED; one-boundary abstraction PROVISIONAL | 04 — Structures & Information · `shape:structures-foundation-approved`; 00 — Overview & Integrated Model · `shape:uAkBo7pN_5T3Aq359jGqq`; 14.11B · `shape:mvs-step-7-11-3n-minimum-viable-assembly-quantities` |
| `EVO-INFO-001` | Finite heritable information associated with its material carrier | Heritable role ESTABLISHED; functional/opaque abstraction ESTABLISHED for initial MVS; higher resolution in future profiles UNDECIDED | 04 — Structures & Information · `shape:information-foundation-approved`; 13 — MVS · `shape:mvs-step6-3-organism-state-schema`; 14.11B · `shape:mvs-step-7-11-3g-initial-organism-configuration`; 14.4–14.5 · `shape:mvs-tx-heritable-copy-inherit-offspring-v1` |
| `EVO-CONFIG-001` | Reproducible, versioned initial-world configuration with explicit unresolved values/provenance | ESTABLISHED architectural requirement; complete field schema IN PROGRESS | 14.11B — Initial World & Numerical Calibration · `shape:mvs-step-7-11-2a-physical-volume-quantity-baseline`, `shape:mvs-step-7-11-3a-aqueous-volume-policy`, `shape:mvs-step-7-11-3h-initial-world-organism-integration`; 00 — Governance & Traceability · `shape:traceability-known-conflicts` (placement ownership explicitly undecided); 13 — MVS · `shape:mvs-step6-6-reproducibility-configuration-schema`; 14.1–14.3 · `shape:mvs-step7-2-canonical-units-quantities`, `shape:recovered-step7-3-2`, `shape:recovered-step7-3-3`; 14.6–14.8 · `shape:mvs-step7-7-1-validation-model-rules` |
| `EVO-SW-001` | Rust simulation authority; GUI/analysis as non-authoritative clients; CI verification | ESTABLISHED | 12 — Software Architecture · `shape:architecture-organism-capabilities-transformation-boundary`; 14.1–14.3 · `shape:mvs-step7-1-canonical-identifiers-reference-rules`; repository CI workflow |

If a board decision is materially changed, create a new decision ID or explicitly supersede the old ID; retain the historical record.

## 2A. Current Rust module crosswalk

| Decision ID(s) | Authoritative implementation module | Current verification home |
|---|---|---|
| `EVO-SW-001` | `identity.rs` supplies typed persistent IDs; `lib.rs` supplies the current simulation-state/snapshot shell. Rust core remains the intended authority; GUI and analysis are clients. | Identifier and snapshot/version tests; workspace CI. The broader scheduler/runtime authority is not yet implemented. |
| `EVO-MAT-001` | `material.rs`, `quantity.rs` | Material-definition/inventory-identity and quantity-representation tests; workspace CI. These are primitives, not the R1–R10 biological pool system or a material ledger. |
| `EVO-WORLD-001`, `EVO-MOVE-001`, `EVO-SPAT-001` | `environment.rs` | Hex geometry and patch-center mapping; twelve headings; continuous position; explicit footprints; `organism_position_heading_and_explicit_footprint_are_independent`; occupancy and supplied-path validation/atomicity tests; workspace CI. Physical movement/interpolation and position-to-footprint mapping are not implemented. |
| `EVO-ENV-001` | `environment.rs` currently supplies patch/world representation, boundary types and local condition/material state only. | Spatial/world foundation tests; workspace CI. Adjacent-only redistribution constraints are specified, but transport execution, conservation ledger and per-material laws are not implemented. |
| `EVO-CONFIG-001` | `configuration.rs` defines typed parameters, immutable environment configuration and run pins; `lib.rs` retains the exact configuration in simulation state/snapshots and validates pin consistency. | Configuration/provenance/version-pin and in-memory snapshot tests; workspace CI. Complete initial-world schema and durable checkpoint serialization remain open. |
| `EVO-ARCH-001`, `EVO-TRANS-001`, `EVO-ENER-001`, `EVO-EVOL-001`, `EVO-STRUCT-001`, `EVO-INFO-001` | No corresponding biological foundation/transaction implementation module is due in Step 0.1. Their current implementation contracts are in the specification/architecture documents; implementation belongs to later milestones. | No Step 0.1 implementation test is claimed. Later milestone acceptance tests must be linked when those systems are implemented. |

The Rust module headers cite these IDs. The roadmap remains the detailed task-by-task progress record; this table is the compact module index, not evidence that future transport or biological mechanics have already been implemented.



## 3. Required cross-reference for every checklist task

Every non-trivial checklist item must identify:

1. **Decision ID(s):** one or more stable IDs from the register.
2. **Board location:** page name and card/shape title (or explicit open-question reference).
3. **Repository contract:** the specification, architecture or configuration document.
4. **Implementation location:** source path/module, or state clearly that implementation is not yet due.
5. **Verification:** test names/paths, acceptance scenario, or state clearly that verification is pending.
6. **Status:** not started, in progress, blocked/decision required, implemented, verified. Scientific status (established/provisional/undecided) is recorded separately.

A checklist item is not complete merely because code exists. Completion requires the approved contract, implementation, relevant tests, and updated links/evidence. A decision-only task may close when approval and all documentation cross-references are recorded; it must not be described as implemented.

## 4. Change synchronization protocol

The repository's [pull request template](../.github/PULL_REQUEST_TEMPLATE.md) requires the same decision IDs, board anchors, checklist updates, implementation paths and verification evidence before a PR is considered reconciled.

Any change to a scientific decision, architecture contract, checklist task, code behavior or test expectation triggers a traceability review.

**For a scientific decision change:**
1. Record the proposed change and rationale on the board.
2. Obtain explicit approval where required.
3. Update the board's status and mark any superseded cards visibly; preserve history rather than leaving obsolete instructions looking current.
4. Update the Decision Status Register and stable decision ID references.
5. Update affected architecture/specification documents and roadmap tasks.
6. Update implementation and tests only after the approved contract is clear.
7. Run relevant tests and CI; record the commit and run URL in the checklist.
8. Audit for stale wording, broken links, orphaned checklist tasks and unreferenced code.

**For an implementation-only change:** update code/tests and the roadmap evidence; verify that the scientific contract and board remain unchanged. If implementation reveals a missing or contradictory scientific rule, stop and raise a decision item rather than choosing a rule in code.

**For a board-only clarification:** add/update its stable ID and sync the register and repository contract in the same work session before calling the change reconciled.

## 5. Status vocabulary

Scientific status:
- **ESTABLISHED** — explicitly approved requirement.
- **PROVISIONAL** — useful reference choice or abstraction that must remain revisable.
- **UNDECIDED** — no approved complete rule; do not invent an implementation default.
- **SUPERSEDED** — retained for history but no longer governing; must link to the replacing decision.

Implementation status:
- **NOT STARTED**, **IN PROGRESS**, **BLOCKED / DECISION REQUIRED**, **IMPLEMENTED — UNVERIFIED**, **VERIFIED**.

Never merge these two status systems. For example, a provisional design can be implemented and tested without becoming an established scientific rule.

## 6. Review gates

Before starting a task:
- Confirm its decision IDs and board card.
- Confirm the register and repository contract agree with the board.
- Confirm the task is within the current milestone and has no unresolved prerequisite.

Before marking a task complete:
- Confirm implementation and tests match the approved contract.
- Update the checklist with source/test links and commit/CI evidence.
- Confirm no affected board card, decision ID or architecture map is stale.
- Confirm no provisional choice was accidentally promoted to a universal rule.

At each milestone boundary:
- Run a board-to-register-to-roadmap-to-code/test traceability audit.
- For Step 0.1, close [the complete cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) as a mandatory exit criterion; do not treat it as optional housekeeping.
- List discrepancies explicitly; do not hide them by editing one side only.
- Close the milestone only when all required items are either verified or explicitly accepted as deferred/out of scope.

## 7. Known reconciliation work at adoption

The board's Environment and MVS pages contain historical square/rectangular-grid and eight-directional patch-neighborhood statements. The old neighborhood/shape language is marked partially superseded in several cards, but the live audit found additional unmarked or incompletely superseded assumptions: the 40×40→1,600 patch interpretation, square 0.5 μm patch area/volume calculations, a 4×2 square-grid organism footprint, and a 40×40-grid preservation instruction in Step 7.11.4. These were tracked as AUD-011 through AUD-013 and have now been visibly reconciled on the affected board cards. The approved hex-world contract defines an explicit finite axial patch set; it does not approve a 1,600-patch count, a radius, or numerical d/h values. Those calibration questions remain open, but the obsolete square-grid assumptions are no longer governing. A separate MVS Step 6.2 schema audit found stale Cartesian x/y patch coordinates and rectangular width/height fields; these were replaced under AUD-025 with axial (q,r) identity and shared d/h-derived hex geometry. The transport design card establishes high-level drivers and conservation constraints; exact per-material laws/equations and numerical calibration remain open.

The initial MVS functional/opaque information representation is established for that profile: sequence decoding is not part of the MVS. This does not decide the resolution of every future organism profile. Any higher-resolution molecular/sequence representation requires a separate scientific decision; do not treat the MVS abstraction as a universal prohibition or silently broaden the MVS.

The one-boundary membrane representation is provisional. The reference MVS membrane plus external support layer is a profile-specific established choice; the general Structures system must remain capable of ordered multilayer structures.

Initial organism placement ownership remains unresolved until explicitly decided. Do not silently assign it to configuration or organism initialization. The canonical data-contract index lists Step 7.8 — Configuration & Parameters, but no standalone detailed 7.8 contract card is present; recover it or explicitly approve retirement/re-homing before claiming the configuration schema complete (AUD-022). Step 7.2 quantity-to-implementation coverage remains open until every admitted initial-world field maps to a typed quantity or explicit derivation (AUD-024).

## 9. Synchronization is not specification completion

Synchronization is complete when every artifact accurately records the current authority, status, scope, links and known gaps. It does **not** require resolving scientific questions, recovering missing specifications, completing schemas, implementing deferred behavior, or passing a milestone's implementation CI gate.

For an unresolved or missing source:
- retain the item as **UNDECIDED / SOURCE GAP** (or the applicable status);
- link the canonical index entry, affected contracts and audit finding;
- state exactly what is missing and what must not be inferred;
- keep the item in the specification-completion backlog;
- do not make it a synchronization blocker once all artifacts consistently describe it.

For implementation choices not explicitly approved as scientific rules, label them **PROVISIONAL — IMPLEMENTATION CHOICE**, identify the current code behavior and tests, and state that the choice does not govern the scientific model.

The synchronization audit checks traceability and consistency of statements. It does not certify the scientific completeness or correctness of the model, implementation, tests or CI.

## 8. Operating rule

**No project change is considered reconciled until every affected artifact has been checked and its cross-references updated.** The board, register, checklist, implementation and tests are reviewed as one connected project, while retaining their distinct authority and purpose.
