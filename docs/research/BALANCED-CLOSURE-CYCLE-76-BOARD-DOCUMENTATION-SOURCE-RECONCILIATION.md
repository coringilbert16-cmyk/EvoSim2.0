# BCC76 — Board, checklist and source reconciliation

**Date:** 2026-12-06  
**Status:** Documentation/source reconciliation recorded; no new scientific decision or implementation claim.

## Authority and scope

The live EvoSim2.0 tldraw board remains the scientific and architectural authority. The Development Roadmap remains the single implementation checklist. The repository source branch is the implementation authority. This record reconciles the current board and source evidence; it does not create a parallel roadmap, alter approved abstractions, or mark biological routes complete.

**Read-back locations:**
- 00 — Governance & Traceability: AUD-131, BCC6-FM-D1-D10-XREF-01, BCC70–BCC75, the single authoritative checklist.
- 14.4–14.5 — Transformations & Processes: universal transformation definition, D1–D10, hierarchy, shared accounting and AUD-089 boundaries.
- 14.9–14.10 — Events, Observability & Acceptance: end-to-end verification strategy and definition-level D1–D10 test matrix.

## Preserved architecture (no redesign)

1. Five integrated biological foundations: Materials, Reactions, Structures, Energy and Information.
2. Seven functional transformation categories are classifications executed by one shared Transformation Engine.
3. The Universal Transformation Specification is the common contract for every transformation definition.
4. D1–D7 are the seven initial-profile fundamental transformation definitions. D8–D10 are three coordinating biological ProcessDefinitions. They are not ten independent engines.
5. Functional categories 1–7 are orthogonal to the D-number hierarchy.
6. AUD-089 applies to every concrete state-changing operation. ProcessDefinitions coordinate child operations; they do not own direct material/ATP ledgers. Each child operation has its own validated atomic commit. A multi-step process is not implicitly one process-wide atomic transaction; already committed valid child operations are not rolled back by a later child failure.
7. R1–R10 remain the canonical internal functional resource types; ATP remains the separate intracellular spendable energy currency.
8. AUD-131 balanced closure advances all nine workstreams together. The existing Development Roadmap is the sole checklist.

## D1–D3 abstract accounting already approved on the board

| Definition | Existing abstract effects | Boundary |
|---|---|---|
| D1 selective passive glucose uptake | Environmental glucose −g; organism R6 +g; ATP 0 | Transport law, kinetics, free-substrate evidence and physical feasibility are separate questions. |
| D2 homolactic fermentation | R6 −ξ; lactate-equivalent product +2ξ; ATP +2ξ | Approved aggregate pathway/net stoichiometry; detailed constituent/energy closure and executable kinetics remain open. |
| D3 lactate release/export | Organism lactate −λ; local environment lactate +λ; ATP effect ε3(λ) unresolved | Conserved material-location transfer; release is conditional and not a prerequisite for D2. |

D1, D2 and D3 are distinct operations and commits. The equations above are not evidence of complete chemical/constituent balance, calibrated energy physics, transport feasibility, or sustained M1 viability.

## Source implementation reconciliation

**Branch:** `implementation/step-0-foundation`  
**Inspected head:** `4646b5f37b1d2750800571d1354e6965be6c6427`

| Record | Current evidence | Still not established |
|---|---|---|
| BCC70 | Explicit phase-partitioned patch material inventory; allocations reconcile to aggregate stock | Free/unbound substrate, activity or transportability |
| BCC71 | Finite free-substrate/concentration guards | Source-derived uptake law or D1 feasibility |
| BCC72 | Public `SimulationState::commit_d1_acquisition`; run-pinned profile/capability/substrate/response-law checks; state, request, execution and transaction publish atomically | Full public-entry-point end-to-end proof |
| BCC73 | Stale-proposal candidate-stage rejection regression | Full public-entry-point atomic failure proof |
| BCC74 | Exact coherent fixture and success/failure test contract documented | Test implementation and execution |
| BCC75 | Exact host must be an intact, functional cytoplasmic membrane; focused regression | Full BCC74 test, transport feasibility, sustained acquisition |

BCC75 source and focused regression passed GitHub Actions run [#47688836506](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47688836506), including Rust engine and GUI typecheck/build. Do not generalize that pass to BCC74 or M1 acceptance.

## BCC77 — Source-to-contract implementation audit

The branch head at the time of this audit is `ba90d253bd5bed10fff70578a24316a31a5ad757`. The Rust core contains authoritative representations for R1–R10, ATP, acquired materials, structures, PG carrier, machinery, information, cytosol, environmental phase inventories and spatial occupancy. It contains a generic AUD-089 commit coordinator and a partial D1 evaluation/proposal/staging/public-commit path. It does **not** contain the executable shared Transformation Engine or executable D2–D8 pathways/process coordination. D9/D10 remain outside the M1 baseline gate. The simulation step currently advances the clock only. The exact source-to-contract crosswalk and ordered implementation boundary are recorded in the existing Transformation Matrix Register under BCC77.

This corrects the earlier BCC76 source snapshot: BCC76's cited `4646b5f` head preceded the BCC74 audit-only commit `c53a518`; the source status conclusions are unchanged by that documentation commit.

## Current next work

1. Implement BCC74's public `SimulationState::commit_d1_acquisition` success-path regression using the fully coherent run-pinned fixture.
2. Implement the specified stale-basis and profile/definition mismatch failure cases and assert no partial publication of world/organism state, snapshot revision, request outcome, execution history or transaction registry.
3. Run formatting, Clippy, workspace tests and GUI checks; record exact commit and CI evidence before changing checklist status.
4. Continue AUD-131 balanced closure across all nine workstreams. Preserve existing contracts and attach cross-system dependencies; do not redesign or replace them.

## Explicit non-claims

No D1 physical feasibility or sustained flux; no full D1–D3 kinetic or constituent/energy closure; no complete D4/D5 source-to-precursor route; no complete D6/D7 synthesis/assembly route; no post-T0 maintenance loop; no finite-horizon M1 viability. M1 remains not demonstrated. M2 reproduction/offspring establishment and M3 evolution retain their existing milestone boundaries.

## Synchronization performed

This BCC76 record is cross-referenced from the existing Development Roadmap, Step 0.1 Cross-Artifact Audit, Transformation Matrix Register, Decision Status Register and Traceability Protocol. The Development Roadmap remains the sole checklist; no completion counts or milestone states are changed.


## BCC78 — Public D1 integration tests implemented and verified — 2026-12-06

The BCC74 public-entry-point test gap is closed. Commit `ca4e121f8867a55c7be33c4a3bd74ad6dcdb47a9` adds crate-local `d1_integration_tests.rs` with seven public `SimulationState::commit_d1_acquisition` regressions: successful balanced source/R6/cytosol transfer with unchanged ATP; stale proposal; atomic commit failure after candidate staging; active profile mismatch; absent retained profile catalog; missing D1 definition in the pinned profile; and substrate-evidence mismatch. [CI #47698577543](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47698577543) passed formatting, Clippy, all 229 workspace tests and GUI typecheck/build.

This closes only BCC74's integration-test scope. It does not establish D1 physical feasibility or sustained flux, implement the shared Transformation Engine or D2–D8 pathways, or demonstrate M1 viability. The next implementation work remains the established universal Transformation Engine and connected operation pathways; no new matrix, checklist, architecture or scientific decision is introduced.
