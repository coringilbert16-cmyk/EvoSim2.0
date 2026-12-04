# Step 0.1 — Specification-to-Architecture Reconciliation Record

**Date:** 2026-12-01  
**Repository:** `coringilbert16-cmyk/EvoSim2.0`  
**Branch:** `implementation/step-0-foundation`  
**Specification authority:** Live EvoSim2.0 developmental board, 19 pages; particularly 05 Environment, 12 Software Architecture, 13 Minimum Viable Simulation and 14 Canonical Data Contracts.

## Scope and method

Inspected the live board page inventory and the relevant approved environment, architecture, MVS, entity-schema, transformation, persistence/configuration, event/observability and acceptance contracts. Compared those decisions with the repository Master Charter, Architecture note and Specification-to-Implementation Map. This was an architecture/contract reconciliation, not a re-audit of every biochemical equation or numerical calibration.

## Findings and resolutions

**Energy-source reconciliation:** The approved initial MVS energy contract (Steps 7.11B.3F, 3H and 3J) defines finite chemical energy as associated with locally available fermentable-substrate material. That substrate remains solely in the material inventory; it is not copied into a second independently spendable environmental-energy quantity or treated as ATP. The organism's ATP reserve is a separate, configurable internal state, and changes only through valid energy-yielding or energy-consuming transformations. No continuous external energy input is assumed for the closed initial scenario. The broader architecture may represent other explicitly configured environmental energy sources/gradients when an approved scenario requires them, but this does not authorize duplicate accounting for chemical energy already represented by material inventories. ATP quantity, substrate loading, yields, costs and dissipation remain uncalibrated.

**Canonical quantity and patch-condition correction:** Step 7.2 specifies mol/m³ as the internal concentration unit; `ConcentrationMolPerCubicMetre` now stores that unit and mol/L is boundary-only. Celsius input is explicitly converted to canonical kelvin. Patch state now carries typed local temperature, pH and optional pressure. The initial MVS reference fixture uses the board-approved 20 °C, pH 7.2 and 101.325 kPa conditions. pH is finite and dimensionless but is not assigned an invented numeric validity range. Per-patch condition status/provenance, derived salinity/water availability, and physical consistency validation remain incomplete. The unresolved glucose concentration and its actual local reference volume remain uncalibrated.

| ID | Finding in repository wording / omission | Governing board decision | Resolution for implementation |
|---|---|---|---|
| R01 | Repository Master Charter described six capability domains and omitted the integrated five-foundation architecture. | Five genome-governed foundations: Materials, Reactions, Structures, Energy, Information; seven shared reaction categories. | Reconciled Master Charter to five foundations and seven categories; cross-cutting functions are not extra foundations. |
| R02 | Mapping did not clearly distinguish the Simulation Engine from the Transformation Engine or define state ownership. | Organism and Environment own their state; Transformation Engine evaluates; Simulation Engine coordinates time, scheduling, conflict resolution and atomic commits. | Explicitly separated owners and both engines in the mapping and architecture note. |
| R03 | Environmental energy sources/gradients were not sufficiently represented in the map. | Chemical energy remains associated with finite substrate material; ATP is the single internal energy currency. Other environmental sources/gradients require explicit configuration and valid capture transformations. | Clarified source-dependent energy accounting while prohibiting a duplicate spendable chemical-energy pool; the initial closed MVS has no continuous external input. |
| R04 | Spatial movement and multi-patch footprint were not explicit in the map. | Movement and footprint are required in first working simulation; local patch access; full path/destination validation; no overlap or automatic pooling. | Added spatial footprint, occupancy, movement, path, barrier and local-access requirements. |
| R05 | Environment mapping underrepresented local dynamics and condition consistency. | Local material redistribution, energy gradients, condition changes and explicit replenishment; closed/open/reservoir semantics; condition variables tied to represented processes. | Added environmental dynamics and physical/chemical consistency constraints. |
| R06 | Single membrane/support wording could be misread as a universal one-layer limit. | Initial MVS profile has one selective membrane plus external support; general Structures allows ordered multilayer envelopes. | Clarified profile-specific baseline versus extensible structural model. |
| R07 | Information mapping omitted its R10 material-carrier relationship. | Opaque finite information-bearing payload associated with R10; not sequence/instruction-count encoding or a second inventory. | Added carrier and opacity requirements; separated integrity maintenance from copying/inheritance. |
| R08 | Mapping did not fully state the initial profile and its status. | Initial MVS is a single heterotrophic prokaryote in finite freshwater world; reference 40×40 grid; initial D1–D10 register. | Clarified reference-profile scope and prevented profile values becoming universal engine limits. |
| R09 | Lifecycle and population rules needed sharper distinctions. | Baseline viability independent of growth/reproduction; separate damage, reproduction, optional growth, conditional death scenarios; offspring identity only on establishment; death does not automatically clear remains/ATP. | Added separate scenario and post-death/occupancy/lineage constraints. |
| R10 | Phase scheduling and transaction semantics were too high-level. | Explicit phase order, consistent snapshot evaluation, explicit conflict resolution, atomic commits; request/evaluation does not mutate/reserve. | Added execution contract and no-effect-on-failure invariant. |
| R11 | Persistence requirements did not enumerate full continuation state. | Persist configuration/model/catalog versions, world/organism/population, active processes, clock/scheduler, RNG state, events, ledgers and integrity metadata. | Added complete checkpoint/recovery requirements; fail closed on unsupported/corrupt state. |
| R12 | GUI observability requirements did not fully specify read-only semantics and evidence. | Inspect world/local fields, footprints, processes, transactions, pools/ATP, ledgers, events, populations/lineage; visualization cannot alter simulation. | Added observability as correctness obligation and explicit preview/production boundary. |

## Result

The architecture map is now reconciled at the responsibility/invariant level with the approved board decisions above. The repository documents have been updated to make the governing scientific model and software authority boundaries consistent. No biological numerical values, equations, rates, priorities or new mechanisms were invented in this pass.

## Explicitly not yet complete

- Detailed numerical calibration and unresolved parameter choices remain open on the board.
- The ten initial transformation definitions have a specified test matrix, but test execution/evidence remains pending.
- The MVS has not been demonstrated to complete baseline viability, reproduction, or any full lifecycle acceptance scenario.
- The current Rust/GUI skeleton is not yet an implementation of the reconciled contracts.

## Next gate: concrete typed contracts

Before biological mechanics, define and test Rust representations and boundaries for:

1. Immutable, versioned run/environment configuration and provenance.
2. World geometry, patches, local inventories/energy sources/conditions, boundary semantics, occupancy and spatial footprints.
3. Organism-owned biological state, R1–R10 pools, ATP and opaque R10-associated information payload.
4. Transformation definitions, requests, immutable-snapshot evaluations, process instances, transactions and atomic multi-owner commit.
5. Append-only causal events and material/energy ledgers.
6. Complete versioned snapshots/checkpoints including clock, scheduler, active processes and RNG state.

Keep all domain fields traceable to the board's Steps 7.1–7.11. Do not assign unresolved numerical defaults merely to make a schema convenient.


## Step 0.1 implementation progress — 2026-12-01

The first executable contract slices are now present on implementation/step-0-foundation:

- Typed SI quantities and versioned material identity/inventory entries.
- Finite world geometry, stable patch identity/coordinates, explicit boundary modes, six-neighbor axial-hex adjacency, finite-edge behavior and patch-local inventories.
- Parameter status/provenance records, profile-typed immutable environment configuration versions, typed canonical-unit compatibility checks, and run records pinning configuration/model/catalog/schema/profile versions and seed.
- SimulationState and in-memory snapshots retain the exact immutable environment configuration and its full parameter/provenance records. Restore rejects a snapshot whose retained configuration pins do not match the run record.

The earlier environment foundation and configuration implementation passed GitHub Actions formatting, Clippy, Rust tests, and GUI build checks at that point in development. The current hex-geometry correction and executable API migration require a fresh CI run. See the implementation records:
- STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md
- STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md
- STEP-0.1-CONFIGURATION-IMPLEMENTATION.md

These are contract primitives, not a complete simulation. RunConfiguration is now required by SimulationConfig and retained by SimulationState/Snapshot alongside the exact immutable EnvironmentConfiguration and current World. Durable checkpoint serialization is not yet implemented. The full initial-world parameter schema, environment serialization/recovery, local redistribution and boundary-exchange processes, physical movement execution/interpolation, material ledger and atomic transactions remain unimplemented. Organism continuous position, explicit footprint, exclusive occupancy and caller-supplied path-sample validation/atomic replacement are implemented as spatial-state foundations. Unit/value compatibility is enforced for typed quantity values using exact canonical unit symbols; additional compound quantities require explicit types before use in a profile schema. No biological equations or numerical defaults were added.

### Next implementation gate

Complete the checkpoint contract as the relevant domains are implemented: scheduler/phase boundary, active process state, RNG internal state, event and ledger positions, and integrity metadata. Then encode the complete board-approved initial-world parameter schema, including typed value/unit compatibility, provenance and explicit unresolved values. Durable serialization/recovery follows only when the complete checkpoint boundary is represented. User-facing environment authoring controls remain subject to user review before GUI implementation.


## Approved spatial-model change — 2026-12-01

The user approved replacing the square patch grid and four/eight-neighbor spatial model with a finite hexagonal patch tessellation and six edge-sharing patch neighbors. Environmental material redistribution is restricted to adjacent patches and remains explicitly accounted. Organism travel uses twelve distinct headings at 30-degree intervals, represented independently from patch adjacency; movement distance/rate, usable headings, costs and capabilities remain evolvable and physically constrained. Multi-patch footprints, exclusive patch occupancy, full-path/destination validation, local access and conservation invariants remain required. The 40×40 reference is a patch-count reference, not a square-shape requirement.

**Implementation status:** The Rust foundation implements finite axial hex coordinates, six edge-sharing patch neighbors, corrected pointy-top physical geometry, twelve distinct 30-degree headings, continuous Cartesian world positions, explicit multi-patch footprints, exclusive occupancy, and atomic validation/commit of caller-supplied full-footprint path samples. The square-grid/four-or-eight-neighbor description above is superseded. Remaining spatial decisions and implementation include movement distance/rate and how capabilities vary, path interpolation/tolerance, geometric position-to-footprint mapping, detailed boundary/barrier/obstruction interactions, edge-only redistribution and transport conservation. Regression tests cover finite edges/no wraparound, all six physical neighbor distances, twelve unique headings, explicit footprints, missing-patch rejection, occupancy conflicts, path conflict rejection without mutation, and successful occupancy replacement.

**Board recording:** The user approved this change in conversation. The live tldraw board could not be read or edited in this session because editor calls repeatedly timed out; its board record therefore remains pending. The board remains the authoritative scientific specification.


### Geometry and executable-entry correction — 2026-12-01

The first physical mapping used a centre basis whose adjacent-coordinate separation was `√3 d`, despite declaring `d` as the centre-to-centre spacing. The mapping is corrected to:

- `X = X₀ + d(q + r/2)`
- `Y = Y₀ + (√3/2)dr`

Each of the six axial neighbor offsets therefore maps to a physical center exactly `d` away. Regression coverage checks all six offsets. The executable example was also migrated to the current `WorldGeometry` and `World` APIs and no longer refers to the retired `NeighborhoodTopology::EightDirectional` type.

These edits implement the initial spatial-state and occupancy foundation only; they do not yet implement physical movement interpolation/rates, geometric position-to-footprint mapping, barrier semantics, environmental transport, or biological processes. Rust formatting has been applied to the new spatial implementation; a full CI run against the formatted source is being triggered. GitHub Actions run 46703688843 passed formatting, Clippy, all 46 Rust unit tests, and the GUI build for source commit `4d4bc0e34ae41a1300d09060a1de6eabea270abe`.


## Approved spatial-model change — EVO-WORLD-002 — 2026-12-04

The user approved uniform, invariant depth for every patch and three-dimensional world construction by stacking patches in discrete layers. This supersedes any interpretation of independently variable patch depth and any permanent two-dimensional-only world ceiling.

**Canonical geometry:** Each layer is a finite axial-hex tessellation. Existing six edge-sharing neighbors remain lateral within a layer. Patch identity expands from `(q,r)` to `(q,r,k)`, where `k` is the discrete layer index. All patches share one world-configured depth `h`; per-patch depth is not independently configurable. For planar hex area `A=(√3/2)d²`, each patch volume is `V=A·h`; a column at horizontal coordinate `(q,r)` with `N(q,r)` explicitly present patches has vertical extent `D(q,r)=N(q,r)·h`. Column stack counts may differ. Patch position and volume remain derived from authoritative world geometry.

**Initial MVS profile:** One patch depth in each configured horizontal column. One patch's uniform depth is sufficient for the initial single-cell ecosystem. This starting profile is not a universal architecture limit.

**Vertical relationships:** An explicitly present patch at the same `(q,r)` in the immediately adjacent layer is a vertical neighbor. Column stack counts may differ; no absent patch or layer is implicitly created; no wraparound. Rules for gaps, overhangs and disconnected vertical segments remain open. Cross-layer movement, transport, diffusion, collision, barriers, boundary behavior and occupancy require explicit physically valid contracts and retain full conservation/accounting. Vertical adjacency does not pool inventories or transfer material automatically.

**Evolution/configuration boundary:** Uniform patch depth is a world-geometry invariant, not an independently evolvable patch parameter. The model permits additional configured layers and does not preclude later world-changing mechanisms, but this approval does not establish that organisms can create layers, that layer count is genome-controlled, or any mechanism/rate for layer creation or extension.

**Required follow-up:** Reconcile world/patch identity, geometry, adjacency, footprint, movement and environmental transport contracts; initial-world configuration and checkpoint schemas; and visualization/inspection. Numerical depth, whether layer footprints must match, inter-layer physics, dynamic layer changes, persistence migration and computational scaling remain open. No implementation, tests, calibration or biological viability are claimed.

See `docs/EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md`. The live planning board is authoritative.


## M1 executable-runtime source audit — BCC21 — 2026-12-04

The implementation baseline was checked against the current default-branch source of `coringilbert16-cmyk/EvoSim-` (head `182028dfbca430494ab0eff0c772b63856fd52bb`). `RuntimeState::step()` delegates to `Simulation::step()` and records history. The simulation tick performs environmental transport/chemistry and advances ambient/spatial-field state; it is not clock-only. However, `Simulation::step_with_transport_reuse()` explicitly removes organisms, active transformations and decomposing bodies from the active tick, runs the environmental tick, then restores those holders. Biological lifecycle, organism-owned reactions, decisions, movement, reproduction, maintenance and death therefore do not execute in this production phase.

Legacy organism state includes genome, structure, physical-material storage, position/occupancy, stress and scalar usable energy. Existing energy-ledger APIs settle physical/structural/usable energy; they are not an M1 ATP ledger. Existing material storage is physical-material entries, not the approved aggregate R1–R10 material economy. Existing local reaction settlement is reusable, but the inspected crate has no generic AUD-089 OperationRequest → OperationExecution → Transaction/Commit implementation or shared biological effect coordinator. The viability validator's structural/genome-cavity checks do not establish metabolic viability.

**Correction to source-status wording:** do not describe the whole production tick as clock-only. The precise boundary is active environmental simulation with biological execution deliberately dormant. BCC3's source-trace note should be read as the absence of the M1 biological execution/transaction runtime, not absence of environmental tick behavior.

This is a bounded source audit; it does not establish that all legacy functionality is unusable. Reuse existing code only after a semantic mapping demonstrates that it satisfies the M1 state/ownership/atomicity contract. No implementation, passing CI, executed M1 acceptance tests or viability claim is made here.

See `docs/research/BALANCED-CLOSURE-CYCLE-21-SHARED-OPERATION-RUNTIME-STATE-INTERFACE.md`.


## M1 authoritative state-to-code map — BCC22 — 2026-12-04

The inspected `EvoSim-` default-branch head is `182028dfbca430494ab0eff0c772b63856fd52bb`. Main-branch source contains: `Environment` / `ActiveMaterialField` / `FieldCell` for a 2D physical/chemical material field; `Material` and `MaterialStorage` for named physical composition and discrete physical-material entries; `Organism` with legacy genome, physical structure, stored material, scalar usable energy and position; `EnergyLedger` / `EnergyTransaction` for physical/structural/world energy; `PhysicalConstituentGraph` for unit/bond geometry; `Genome` for traits/developmental blueprint; and legacy BREAK/COMBINE, movement, maintenance/death and reproduction code.

These are not semantically equivalent to the approved M1 state owners: aggregate R1–R10 material economy, distinct ATP ledger, opaque R10 information, aggregate membrane/PG/machinery structures and AUD-089 request/execution/transaction records. No generic OperationRequest, OperationExecution, OperationTransaction or shared biological effect coordinator was found in the inspected main source. Existing local energy settlement and rollback patterns are candidate reuse, subject to semantic mapping.

The production tick continues environmental chemistry/transport/field evolution but detaches organism and in-flight biological holders; biological behavior is dormant. Existing viability validation checks physical genome-cavity/structure conditions only. The inspected default branch is 2D; single-layer M1 remains possible, while stacked-layer support remains a later integration requirement.

**Source traceability mismatch:** the live BCC1 card reports `PatchPhaseVolumes` and source verification, but no such symbol appears in the inspected default-branch tree or code search. The cited CI identifiers could not be resolved as workflow-run IDs in this repository. Preserve the prior record but reconcile its exact branch/commit before using it as current-main evidence.

See `docs/research/BALANCED-CLOSURE-CYCLE-22-M1-AUTHORITATIVE-STATE-TO-RUST-IMPLEMENTATION-MAP.md`. No M1 runtime implementation, passing M1 acceptance suite or viability demonstration is established.


## Corrected M1 implementation baseline — BCC21/BCC22 — 2026-12-04

The authoritative M1 Rust source is `coringilbert16-cmyk/EvoSim2.0`, branch `implementation/step-0-foundation`, head `9b506333863a97d6c3122f523edf527d80adf817`. The separate `EvoSim-` repository is a legacy simulator and is not the M1 implementation baseline. The M1 branch contains `PatchPhaseVolumes`, finite axial-hex world geometry, patch-local material inventories, material definitions/catalog, SI quantities, configuration provenance, typed identities and spatial occupancy validation. `SimulationState::step()` increments the tick only; no environmental or biological processes execute.

The phase-volume ledger is initialized on a Patch and capacity-validated at World construction, but no post-initialization update API or atomic AUD-089 effect integration exists. Typed `RequestId`, `EvaluationId` and `TransactionId` exist, but corresponding operation records/coordinator do not. There is no M1 organism state, aggregate R1–R10 economy, ATP owner, membrane/PG/machinery state, opaque R10 payload, D1–D10 runtime or M1 acceptance suite.

The earlier BCC22 statement that `PatchPhaseVolumes` was absent is superseded: that check inspected the separate legacy repository. BCC1's source identification is confirmed against the correct M1 branch. CI #1244, #1248, #1255 and latest #1310 report failed Rust/GUI jobs with empty step records and unavailable logs; cause remains undetermined, so no passing CI or specific code failure is established.

Branch synchronization remains open: main has 33 documentation-only commits not in the active implementation branch, including BCC7–BCC20, the generalization audit and EVO-WORLD-002. The active branch has the Rust core and earlier Step 0.1/decision/matrix/roadmap records. Bring the documentation into alignment through a dedicated PR, preserving existing branch-specific registers and checklist history. See BCC22 for the nine-workstream map and route forward.
