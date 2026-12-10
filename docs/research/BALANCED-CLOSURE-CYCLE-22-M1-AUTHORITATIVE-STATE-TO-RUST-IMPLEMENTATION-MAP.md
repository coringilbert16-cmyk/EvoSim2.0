# Balanced Closure Cycle 22 — M1 Authoritative State to Rust Implementation Map

**Date:** 2026-12-04  
**Status:** M1 DEFAULT-BRANCH SOURCE MAP RECORDED; BRANCH SYNCHRONIZATION OPEN  
**Governing decisions:** AUD-078–AUD-089, AUD-096–AUD-103, AUD-122–AUD-131, BCC1–BCC21  
**Scope:** Map the approved coarse-grained M1 requirements to the actual Step 0.1 Rust foundation. This is an evidence map, not a new biological decision or viability claim.

## 1. Correct source baseline

**Authoritative M1 implementation repository:** `coringilbert16-cmyk/EvoSim2.0`  
**Active implementation branch:** `implementation/step-0-foundation`  
**Inspected exact head:** `9b506333863a97d6c3122f523edf527d80adf817` (2026-12-04)

Correction: the earlier BCC22 draft inspected the separate `EvoSim-` repository. That repository is a legacy simulator and is not the M1 implementation authority. Its source absence of `PatchPhaseVolumes` was therefore irrelevant to the BCC1 M1 source audit. The actual M1 branch contains `PatchPhaseVolumes`, as BCC1 reported. BCC3's statement that `SimulationState::step()` advances the clock only is also correct for this M1 branch.

**Branch synchronization:** GitHub comparison reports that `main` and `implementation/step-0-foundation` have diverged: main contains 33 commits not in the implementation branch; the implementation branch contains 1,341 commits not in main. The 33 main-only changes reported by comparison are documentation-only: BCC7–BCC20, the December 4 generalization/coarse-graining audits, EVO-WORLD-002 and related charter/reconciliation updates. Main's current tree is a documentation summary; the active implementation branch contains the Rust core and older BCC1–BCC7 records. No open PR for the active implementation branch was found. Do not merge histories wholesale without review; synchronize the documentation-only changes through a dedicated reviewable PR.

## 2. Current M1 implementation evidence

| Area | Existing implementation | Boundary |
|---|---|---|
| Run/configuration | `SimulationConfig`, `SimulationState`, `SimulationSnapshot`; typed run/config/schema/model/catalog/profile pins; in-memory snapshot/restore validation | `SimulationState::step()` increments the tick only. No environment or biological processes execute. |
| World/patch | Finite pointy-top axial hex world; stable `PatchId`; `PatchCoordinate(q,r)`; `WorldGeometry` with one uniform effective depth; explicit finite patch set; closed/open/reservoir boundary types | No vertical layer coordinate `k` or stacked-column membership in this branch. Initial single-layer M1 is still supported; layered world integration remains later work. |
| Phase volume | Optional patch-owned `PatchPhaseVolumes`: aqueous, mineral-solid, organic-particle, other occupied and optional unoccupied/non-liquid volume; represented sum checked against geometric patch capacity by `World::new` | Initial/configuration-time state only. No post-initialization update API, operation effect, or atomic commit with material/structure changes. |
| Spatial occupancy | Separate `SpatialOccupancy` index; organism ID, continuous position, 12-heading orientation and explicit patch footprint; registration, collision checks, path validation, movement replacement and removal | It is an environment-owned spatial projection, not authoritative organism biological state. Actual movement execution/interpolation and position-to-footprint mapping remain open. |
| Material | Versioned `MaterialDefinition`, `MaterialCatalog`, `MaterialInventoryEntry`, composition hierarchy, density provenance and explicit quantity basis | Patch-local material inventory only. No organism-owned aggregate R1–R10 pools or D4–D7 internal handoffs. |
| Quantities | Typed SI wrappers; material amount/mass/count bases; checked arithmetic; energy as a separate physical quantity | No ATP ledger, energy-generation operation or metabolic/maintenance energy effects. |
| Identity | Typed IDs for run/config/world/patch/organism/genome/capability/structure/material/energy source/transformation/process/request/evaluation/transaction/event/checkpoint/population | IDs do not constitute state records or execution behavior. No generic AUD-089 operation record hierarchy or coordinator is implemented. |

## 3. Nine-workstream disposition

| Workstream | Status | Evidence-based gap |
|---|---|---|
| 1. Environment/world | PARTIAL | Finite hex patches, uniform patch depth, conditions, local material inventories and initial phase-volume capacity checks exist. Runtime source/transport/redistribution and dynamic phase-volume effects are not implemented. Stacked layers are not represented; single-layer M1 remains sufficient. |
| 2. Material/constituent economy | PARTIAL | Versioned material catalog, composition, quantity basis and patch-local inventories exist. Aggregate organism-owned R1–R10 pools, T0 seed manifest and D4–D7 ownership handoffs are absent. |
| 3. Energy/metabolism | MISSING at M1 level | EnergyJoule and energy-source identity primitives exist. No ATP state owner, ATP balance, metabolic operations or maintenance-energy settlement exists. |
| 4. Structures/interfaces | MISSING at M1 level | Spatial footprints and occupancy exist. No organism structure, membrane, PG sacculus or functional machinery owner/condition/capacity exists. |
| 5. Information/genetics | MISSING at M1 level | Genome and version identifiers exist. No genome payload, opaque R10 state, expression/realizer linkage or copy/maintenance operation exists. |
| 6. Transformations/processes | MISSING at runtime level | Transformation/process/request/evaluation/transaction IDs exist. No canonical execution records, read-only evaluator, typed effect plan, atomic commit coordinator or D1–D10 runtime exists. |
| 7. Evolution/lifecycle | MISSING at M1 level | No organism biological state, capabilities, maintenance, repair, death, reproduction or inheritance runtime exists in this core. |
| 8. Spatial representation | PARTIAL | Hex topology, positions, headings, footprints, occupancy and movement-path validation exist. Movement execution, biological capability/cost, vertical layer relations and 3D footprints remain open. |
| 9. Executable architecture/validation | MISSING at M1 integration level | Simulation state/config/snapshot shell exists, but tick execution is clock-only. No environmental dynamics, biological execution, M1 acceptance suite or finite-horizon viability evidence exists. |

## 4. Reuse / adapt / build disposition

**Reuse:** typed identities; SI quantities and checked arithmetic; versioned material definitions/catalog; patch-local inventory references; hex geometry; world boundaries; spatial occupancy validation; immutable configuration/provenance; snapshot/version checks.

**Adapt behind M1-specific contracts:** patch-local phase-volume state (add operation-scoped dynamic effects); material inventory ownership (extend from patch-local environment into explicit organism-owned aggregate pools); spatial occupancy (connect to organism-owned state through the approved atomic cross-owner boundary); request/evaluation/transaction identity primitives (add canonical records and behavior).

**Build:** ATP owner/ledger; aggregate R1–R10 internal material economy; T0 composite seed/organism state; aggregate membrane/PG/machinery owners; opaque R10 information state; D1–D10 and supporting operation definitions; AUD-089 request/execution/transaction records and atomic coordinator; tick-phase execution; M1 acceptance tests.

This is not a request to create one subsystem per biological function or simulate every molecule. The shared state owners and operation coordinator must serve all nine workstreams.

## 5. Step 0.1 status — precise milestone boundary

Step 0.1 is **in progress**, with 48 checklist items complete, 15 open and 1 in progress in the inspected Development Roadmap. Its scope is deliberately limited to repository/toolchain foundations, canonical identities and quantities, material identity/catalog, world and initial spatial-state representation, and immutable configuration/run identity contracts.

The Step 0.1 contract explicitly excludes full deterministic scheduling, durable checkpoint/recovery, material ledgers, transaction execution, environmental redistribution, physical movement execution/interpolation, complete biological state, transformation mechanics and a production GUI. These belong to later milestones. Accordingly, `SimulationState::step()` advancing the clock only is the intended Step 0.1 foundation shell, not a Step 0.1 defect. The shared AUD-089 coordinator in BCC21 is a later runtime requirement (Step 0.2 and subsequent M1 integration), not an exit criterion for Step 0.1.

The 15 open Step 0.1 checklist items are: Python analysis CI when tests exist; any additional compound quantity types; remaining Step 7.8 profile/schema coverage; typed environmental energy-source configuration; approved range/cross-field validation; profile-specific initial material/distribution schema; complete field status/provenance; complete typed initial-world schema; version evolution/migration policy; adversarial foundation audit; public API invariant audit; contract-to-test coverage audit; unused/duplicated abstraction review; documentation/checklist synchronization; and full CI on the exact final Step 0.1 commit. One profile/schema item remains marked in progress. No runtime scheduler, operation engine or biological state should be pulled into Step 0.1 to close these gaps.

Current active-branch CI head #1310 failed the Rust and GUI jobs with empty step records and unavailable logs. This does not establish a specific code defect or a pass. The prior full CI pass recorded on commit `f3e89700b5cda004d7964decff86bed178280dca` is historical evidence, not verification of the current head.

## 6. Immediate route forward

1. Synchronize main's documentation-only BCC7–BCC20, generalization and EVO-WORLD-002 updates into the active implementation branch through a dedicated PR. Preserve the Decision Status Register, Transformation Matrix Register and Development Roadmap already on the implementation branch; reconcile them against the newer board decisions rather than replacing them.
2. Close the remaining Step 0.1 foundation and cross-artifact audit items, without pulling later runtime biology into Step 0.1.
3. Finalize the M1 authoritative state-owner schema (world/patch, aggregate material pools, ATP, structure/machinery, information, condition and spatial state).
4. Implement the shared AUD-089 operation coordinator using existing typed IDs and atomicity requirements.
5. Connect the smallest M1 execution slice across all nine workstreams; do not begin pathway-specific code before its complete material, ATP, realizer, structure, spatial and transaction effects are closed.
6. Demonstrate the finite-resource post-T0 maintenance loop before calling M1 viable.

No new route, species, quantity, coefficient, kinetic law, runtime order or biological requirement is approved here.


## Historical reconciliation addendum — 2026-12-10

This is a point-in-time source map, not a current implementation inventory. The inspected commit `9b506333863a97d6c3122f523edf527d80adf817` is the 2026-12-04 Step 0.1 baseline. The active implementation branch has since advanced through substantial runtime, transaction, founder, transformation, adaptive-resolution, and D1–D5 integration work.

Accordingly, the 2026-12-04 “missing” table and CI findings below are historical. In particular, later work has added organism-owned runtime state, atomic transformation staging/commit, request/execution/transaction records, and an integrated D1–D5 proof path. PR #68's exact-head CI passed, although that PR remains a separate open integration gate. Do not use this document's old baseline to infer that those capabilities are still absent.

This record is retained to preserve the reasoning and source-map method used at the time. For current implementation status, use the active branch's Development Roadmap, Decision Status Register, Adaptive-Resolution Foundation Plan, Transformation Matrix Register, current source/tests, and the live planning board. M1 viability remains not demonstrated.
