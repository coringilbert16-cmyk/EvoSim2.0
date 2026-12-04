# Step 0.1 — Specification-to-Architecture Reconciliation Record

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Status clarification:** This reconciliation captures approved architecture and constraints. It does not mean detailed transport algorithms, transaction equations, movement mechanics, membrane permeability or information encoding have been designed.


**Date:** 2026-12-01  
**Repository:** `coringilbert16-cmyk/EvoSim2.0`  
**Branch:** `implementation/step-0-foundation`  
**Specification authority:** Live EvoSim2.0 developmental board. This reconciliation inspected the 19 technical pages present at the time; the later-added **00 — Governance & Traceability** page brings the current board inventory to 20 pages and adds the project-wide cross-reference protocol. The technical pages remain the scientific decision authority.

## Scope and method

Inspected the live board page inventory and the relevant approved environment, architecture, MVS, entity-schema, transformation, persistence/configuration, event/observability and acceptance contracts. Compared those decisions with the repository Master Charter, Architecture note and Specification-to-Implementation Map. This was an architecture/contract reconciliation, not a re-audit of every biochemical equation or numerical calibration.

## Findings and resolutions

**Energy-source reconciliation:** The approved initial MVS energy contract (Steps 7.11B.3F, 3H and 3J) defines finite chemical energy as associated with locally available fermentable-substrate material. That substrate remains solely in the material inventory; it is not copied into a second independently spendable environmental-energy quantity or treated as ATP. The organism's ATP reserve is a separate, configurable internal state, and changes only through valid energy-yielding or energy-consuming transformations. No continuous external energy input is assumed for the closed initial scenario. The broader architecture may represent other explicitly configured environmental energy sources/gradients when an approved scenario requires them, but this does not authorize duplicate accounting for chemical energy already represented by material inventories. ATP quantity, substrate loading, yields, costs and dissipation remain uncalibrated.

**Canonical quantity and patch-condition correction:** Step 7.2 specifies mol/m³ as the internal concentration unit; `ConcentrationMolPerCubicMetre` now stores that unit and mol/L is boundary-only. Celsius input is explicitly converted to canonical kelvin. Patch state now carries typed local temperature, pH and optional pressure. The initial MVS reference fixture uses the board-approved 20 °C, pH 7.2 and 101.325 kPa conditions. pH is finite and dimensionless but is not assigned an invented numeric validity range. Per-patch condition status/provenance, salinity and water-availability semantics/representation (including any derivation rules), and physical consistency validation remain incomplete. The unresolved glucose concentration and its actual local reference volume remain uncalibrated.

| ID | Finding in repository wording / omission | Governing board decision | Resolution for implementation |
|---|---|---|---|
| R01 | Repository Master Charter described six capability domains and omitted the integrated five-foundation architecture. | Five genome-governed foundations: Materials, Reactions, Structures, Energy, Information; seven shared reaction categories. | Reconciled Master Charter to five foundations and seven categories; cross-cutting functions are not extra foundations. |
| R02 | Mapping did not clearly distinguish the Simulation Engine from the Transformation Engine or define state ownership. | Organism and Environment own their state; Transformation Engine evaluates; Simulation Engine coordinates time, scheduling, conflict resolution and atomic commits. | Explicitly separated owners and both engines in the mapping and architecture note. |
| R03 | Environmental energy sources/gradients were not sufficiently represented in the map. | Chemical energy remains associated with finite substrate material; ATP is the single internal energy currency. Other environmental sources/gradients require explicit configuration and valid capture transformations. | Clarified source-dependent energy accounting while prohibiting a duplicate spendable chemical-energy pool; the initial closed MVS has no continuous external input. |
| R04 | Spatial movement and multi-patch footprint were not explicit in the map. | Movement and footprint are required in first working simulation; local patch access; full path/destination validation; no overlap or automatic pooling. | Added spatial footprint, occupancy, movement, path, barrier and local-access requirements. |
| R05 | Environment mapping underrepresented local dynamics and condition consistency. | Local material redistribution, energy gradients, condition changes and explicit replenishment; closed/open/reservoir semantics; condition variables tied to represented processes. | Added environmental dynamics and physical/chemical consistency constraints. |
| R06 | Single membrane/support wording could be misread as a universal one-layer limit. | Initial MVS profile has one selective membrane plus external support; general Structures allows ordered multilayer envelopes. | Clarified profile-specific baseline versus extensible structural model. |
| R07 | Information mapping omitted its R10 material-carrier relationship. | Finite information-bearing payload associated with R10; functional/opaque storage is established for the initial MVS, not a second inventory; resolution beyond the MVS remains undecided. | Added the R10 carrier relationship and established the initial-MVS functional/opaque abstraction; separated integrity maintenance from copying/inheritance. |
| R08 | Mapping did not fully state the initial profile and its status. | Initial MVS is a single heterotrophic prokaryote in a finite freshwater world; historical 40×40 reference notation (not a current grid/1,600-patch commitment); seven approved functional transformation categories; ten initial-profile transformation definitions D1–D10 are registered and mapped to canonical versioned mvs.* IDs; this is not a universal fixed rule count. | Clarified reference-profile scope and prevented profile values becoming universal engine limits. |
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

These are contract primitives, not a complete simulation. RunConfiguration is now required by SimulationConfig and retained by SimulationState/Snapshot alongside the exact immutable EnvironmentConfiguration and current World. Durable checkpoint serialization is not yet implemented. The full initial-world parameter schema, environment serialization/recovery, local redistribution and boundary-exchange processes, organism footprint/occupancy, material ledger and atomic transactions remain unimplemented. Unit/value compatibility is now enforced for typed quantity values using exact canonical unit symbols; additional compound quantities require explicit types before use in a profile schema. No biological equations or numerical defaults were added.

### Next implementation gate

Complete the checkpoint contract as the relevant domains are implemented: scheduler/phase boundary, active process state, RNG internal state, event and ledger positions, and integrity metadata. Then encode the complete board-approved initial-world parameter schema, including typed value/unit compatibility, provenance and explicit unresolved values. Durable serialization/recovery follows only when the complete checkpoint boundary is represented. User-facing environment authoring controls remain subject to user review before GUI implementation.


## Approved spatial-model change — 2026-12-01

The user approved replacing the square patch grid and four/eight-neighbor spatial model with a finite hexagonal patch tessellation and six edge-sharing patch neighbors. Environmental material redistribution is restricted to adjacent patches and remains explicitly accounted. Organism travel uses twelve distinct headings at 30-degree intervals, represented independently from patch adjacency; movement distance/rate, usable headings, costs and capabilities remain evolvable and physically constrained. Multi-patch footprints, exclusive patch occupancy, full-path/destination validation, local access and conservation invariants remain required. The historical 40×40 notation is retained as a reference label only; it does not yet establish 1,600 patches, a rectangular geometry or a radius. Actual finite hex patch-set size migration remains unresolved.

**Implementation status:** The Rust foundation implements finite axial hex coordinates, six edge-sharing patch neighbors, corrected pointy-top physical geometry, twelve distinct 30-degree headings, continuous Cartesian world positions, explicit multi-patch footprints, exclusive occupancy, and atomic validation/commit of caller-supplied full-footprint path samples. The square-grid/four-or-eight-neighbor description above is superseded. Remaining spatial decisions and implementation include movement distance/rate and how capabilities vary, path interpolation/tolerance, geometric position-to-footprint mapping, detailed boundary/barrier/obstruction interactions, edge-only redistribution and transport conservation. Regression tests cover finite edges/no wraparound, all six physical neighbor distances, twelve unique headings, explicit footprints, missing-patch rejection, occupancy conflicts, path conflict rejection without mutation, and successful occupancy replacement.

**Board recording at the time of this reconciliation:** The user approved this change in conversation. The live tldraw editor calls repeatedly timed out in that session, so board read-back was pending then. The subsequent live-board audit is recorded in [STEP-0.1-CROSS-ARTIFACT-AUDIT.md](STEP-0.1-CROSS-ARTIFACT-AUDIT.md); it confirmed the board is readable but identified remaining board-card corrections AUD-010 through AUD-013.


### Geometry and executable-entry correction — 2026-12-01

The first physical mapping used a centre basis whose adjacent-coordinate separation was `√3 d`, despite declaring `d` as the centre-to-centre spacing. The mapping is corrected to:

- `X = X₀ + d(q + r/2)`
- `Y = Y₀ + (√3/2)dr`

Each of the six axial neighbor offsets therefore maps to a physical center exactly `d` away. Regression coverage checks all six offsets. The executable example was also migrated to the current `WorldGeometry` and `World` APIs and no longer refers to the retired `NeighborhoodTopology::EightDirectional` type.

These edits implement the initial spatial-state and occupancy foundation only; they do not yet implement physical movement interpolation/rates, geometric position-to-footprint mapping, barrier semantics, environmental transport, or biological processes. Rust formatting has been applied to the new spatial implementation; a full CI run against the formatted source is being triggered. That earlier source revision passed GitHub Actions run 46703688843 (46 Rust tests). The last recorded interim full CI run [46732165194](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46732165194) subsequently passed formatting, Clippy, all 75 workspace Rust tests, and GUI build on commit `01f535f8766dbed2b26892f78c48f29157beeda5`; Step 0.1 closure still requires its own specification, implementation and verification exit criteria on the final implementation revision. Project-wide cross-artifact synchronization is tracked separately and is not a Step 0.1 exit gate.

## Decision-status reconciliation — 2026-12-01

- **ESTABLISHED:** finite hex topology, six edge-adjacent patch neighbors, twelve distinct 30-degree organism headings, explicit Cartesian position and footprint, adjacent-only environmental redistribution constraint, material identity/quantity accounting, five integrated foundations, one shared Transformation Engine, and no assumed evolutionary benefit.
- **PROVISIONAL:** one organizational membrane boundary as a software abstraction. **ESTABLISHED FOR INITIAL MVS:** the reference one-selective-membrane-plus-support arrangement and functional/opaque heritable-information representation. The general Structures foundation permits ordered multilayer structures; resolution beyond the MVS remains undecided.
- **UNDECIDED:** actual environmental transport laws/rates, membrane permeability and transport, movement distance/rate/cost/interpolation and position-to-footprint mapping, transaction equations/coefficients/kinetics and interactions, and detailed information encoding/mutation/expression.
- **ESTABLISHED (2026-12-02):** initial organism-placement record ownership. Immutable run configuration owns initial placement inputs; organism initialization materializes live state; Environment owns occupancy/collision indexing.

Earlier reconciliation text describes target responsibilities and invariants. Where it could be read as selecting a particular transport or transaction algorithm, this status section governs: only the constraints are approved until the mechanism has its own approved design.


## 2026-12-03 — D1–D10 initial-profile register reconciliation

Direct read-back of the current live board confirms that the ten initial-profile transformations are registered as **D1–D10** in Step 7.10.9 and Step 7.11B.3O, with canonical versioned mvs.* definition IDs. This is distinct from the seven functional reaction categories. The earlier R08 wording that no D1–D10 register exists is superseded. The D1–D10 register is specific to the initial profile, not a universal fixed transformation count; the canonical mvs.* ID/version remains the definition identity. See [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) and audit AUD-061. D1–D10 are transformation identifiers, not dependency-type labels.


## 2026-12-03 — EVO-MAT-002 scope clarification

EVO-MAT-002 applies to **biological organic matter**: it must originate from organisms within the modeled evolutionary tree. This excludes pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits from initial conditions. Abiotic organic compounds may be included only when scientifically justified and relevant, and must be explicitly distinguished from biological material. Biogenic material requires traceable lineage/organism or originating-transformation provenance. This clarification preserves the approved environmental specification's distinction between biological material and abiotic organic compounds; it does not automatically prohibit every abiotic organic molecule. See the governing evolutionary-origin rule in the environmental model specification and the updated board cards on pages 02, 13 and 14.11B.


## 2026-12-03 — EVO-TRANS-HIER-001 transformation hierarchy

The user approved the three-level transformation organization: **fundamental transformations → composite transformations → biological processes**. The levels describe the organization of operations, not separate execution engines. Every transformation continues to use the shared Transformation Engine and the universal transformation/evaluation/accounting/transaction contract. The seven functional reaction categories remain orthogonal classifications, not hierarchy levels. ProcessDefinitions coordinate work over time and are not atomic transformations or state owners. The initial-profile D1–D10 definitions are to be classified against this hierarchy individually; their category numbers alone do not determine their level. See [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md). This is a scientific documentation decision and does not claim that biological transformations or processes are implemented in Step 0.1.


## 2026-12-03 — D1–D10 operation, process and transaction contract reconciliation

The approved abstract D1–D10 operation-coverage decisions and execution contracts are consolidated in [Transformation Matrix Register §§10.7–10.17](research/TRANSFORMATION-MATRIX-REGISTER.md). AUD-078–080 establish the explicit D9 information-copying, D8 structural-deconstruction/recovery and D10 structural-loss operations; AUD-081 records abstract operation-coverage closure; AUD-082 establishes parent/candidate-offspring ownership; AUD-083 establishes the seven-state ExecutionAttempt lifecycle; AUD-084 establishes its transition graph; AUD-085 establishes ProcessDefinition → ProcessExecution → ExecutionAttempt identity; AUD-086 establishes OperationRequest identity/idempotency; AUD-087 establishes the five authoritative request outcomes.

Cross-artifact scope clarification: Step 7.5.7's older scheduler labels do not add states to the approved ExecutionAttempt lifecycle. Step 7.4.6's validation/evaluation fields remain evaluation-level results, distinct from OperationRequest outcomes. Step 7.5.8 event vocabulary does not authorize additional lifecycle transitions. Indeterminate commit status requires reconciliation before further execution. These distinctions are recorded in Matrix §10.17 and the Step 0.1 Cross-Artifact Audit.

These decisions close abstract accounting and lifecycle contracts only. They do not close the full transformation matrix, define material-specific pathways or equations, settle numerical parameters, or establish implementation/test/CI completion. Step 0.1 remains in progress.


## 2026-12-03 — AUD-088 authoritative transaction reconciliation and recovery (approved)

AUD-088 approves the abstract correctness contract for three previously open edges:

- **Commit determination:** A matching authoritative Transaction/Commit establishes Committed. An absent record in incomplete/unrecovered history does not establish non-commit. Keep the request Indeterminate and block re-execution until history is authoritatively reconciled. If a commit is found, reference it and do not repeat the effect.
- **Cross-attempt retry provenance:** Retry of unchanged request semantics retains the OperationRequest ID and creates a new ExecutionAttempt under the same ProcessExecution. The new OperationExecution links to that request and attempt. Preserve the original request origin, originating attempt, prior execution records and failure history; do not reassign or overwrite provenance. Materially changed semantics require a new request ID.
- **Indeterminate with proven no commit:** Resolve to Failed when authoritative evidence establishes execution failure, or Deferred when the valid request is temporarily unable to proceed. Permit reevaluation under the same unchanged OperationRequest identity. If evidence remains inconclusive, remain Indeterminate and do not re-execute.

The five AUD-087 outcomes remain exhaustive; no recovery-specific outcome is added. AUD-088 is an abstract contract only. Transaction-log/storage design, durability, locking/concurrency, recovery algorithm, acknowledgement protocol, ID encoding, retry scheduling and external-side-effect handling remain open implementation/design work. Step 0.1 remains in progress; no implementation, tests or CI completion is implied.



## 2026-12-03 — AUD-089 transaction record contract (approved)

AUD-089 is approved at the abstract record-contract level. It establishes three distinct primary records—immutable-semantic OperationRequest, per-handling OperationExecution, and successful authoritative Transaction/Commit—plus append-only execution/transaction history. The detailed fields, required links and invariants are recorded in Transformation Matrix Register §10.19.

The user approved both transaction granularity and state references: exactly one successful Transaction/Commit per OperationRequest, containing every state change in that atomic operation; and every transaction records both the authoritative state basis and resulting authoritative state reference. Multi-request D8–D10 workflows create separate transactions and remain process-level non-atomic.

This contract preserves AUD-086–088: stable request idempotency, five authoritative outcomes, additive retry provenance, and fail-closed Indeterminate reconciliation. It does not select ID encoding, serialization, storage, locking, durability, recovery implementation, retention, precision or tolerances. Step 0.1 remains in progress; no implementation, tests or CI completion is claimed.


## 2026-12-03 — AUD-090 evolutionary mutability and realized capacity (approved)

AUD-090 establishes the governing principle that biological variables should be mutable wherever scientifically plausible mechanisms can change them, avoiding unnecessary fixed biological parameters. Each variable is to be assessed separately for genetic, regulatory, developmental, physiological and environmental variation, and for evolutionary consequences. Mechanisms are included only where justified by biology and the model's abstraction/resolution.

The contract distinguishes universal physical/conservation/accounting/execution invariants from heritable genome-configured traits, expressed/developmental phenotype, current physiological state, environmental conditions and realized outcomes. For capacity-limited operations, inherited capacity, expressed/current capacity, environmental feasibility, requested extent and realized/committed extent are distinct. The genome configures biological capability but does not override universal constraints or directly mutate authoritative state.

D1's maximum glucose-uptake capacity is genome-configurable and evolvable. Evaluation determines feasible uptake under current biological and environmental constraints; environmental debit equals organism R6 credit, with no conversion and zero ATP delta. D1's specific kinetic and numerical parameters remain open.

Apply the principle systematically across D1–D10 and other biological variables without assuming all mechanisms apply universally. Genetic encoding, mutation, inheritance, regulation, development, plasticity and quantitative-trait architecture remain open. Full principle: [Transformation Matrix Register §10.20](research/TRANSFORMATION-MATRIX-REGISTER.md). Step 0.1 remains in progress; no implementation, tests or CI completion is claimed.


## 2026-12-03 — AUD-091 D1 variable and evolutionary-mechanism audit

Completed a definition-level variable audit of mvs.glucose.selective_passive_uptake v1 under AUD-090. Candidate variable routes include genetic changes to transporter presence/type, sequence, affinity, turnover and specificity; regulatory changes to abundance and response; physiological/environmental changes to transporter abundance/activity, membrane condition, localization and realized flux; and size/surface-area effects on total capacity. These remain candidate mechanisms, not universal requirements.

D1's passive-transfer boundary, material/ATP accounting and request/transaction boundaries remain unchanged. The aggregate maximum capacity should preferably be derived from mechanistic traits rather than duplicated as an opaque independent parameter. Passive transport requires a glucose-specific internal free activity/concentration basis; total R6 must not automatically be treated as that concentration if the pool aggregates species. D2 may alter the internal gradient over time without D1 becoming energy-coupled.

The audit also reconciles D1's legacy "not already reserved" phrase with AUD-086/AUD-089: requests do not reserve inventory; authoritative arbitration and atomic commit prevent competing requests from double-spending the source. Passive glucose facilitation is documented but not the predominant bacterial glucose uptake strategy, so the D1 profile requires lineage compatibility rather than being generalized to all prokaryotes.

Full audit and sources: [Transformation Matrix Register §10.21](research/TRANSFORMATION-MATRIX-REGISTER.md). Open kinetics, lineage, internal-gradient representation, genetic/regulatory encoding, costs, environmental modifiers, destination capacity and calibration remain undecided. This audit does not approve numerical values or implementation.


**AUD-092 — approved clarification:** D1 v1 passive glucose facilitation is not an evolutionary ceiling. Other biologically plausible uptake mechanisms may evolve or replace it, but must carry their own correct transformation, coupling and accounting definitions; they are not subject to D1's passive-gradient or ATP-neutral rules. The initial profile is not the limit of future evolutionary capability. See Transformation Matrix Register §10.22.


## 2026-12-03 — AUD-093 D2 variable and evolutionary-mechanism audit

Completed a definition-level audit of mvs.glucose.homolactic_fermentation v1 under AUD-090 and the approved universal evolvable-transformation contract. The current D2 v1 net reaction remains one glucose-equivalent consumed, two lactate-equivalents produced and +2 abstract ATP per glucose-equivalent reacted, with no CO₂ and no oxygen input. Redox recycling remains implicit in the aggregate pathway capability; lactate is explicitly inventoried and D3 export remains a separate operation. Atomic commit couples material and ATP effects.

The audit identifies candidate variation in pathway identity/topology, substrate range, enzyme composition and catalytic properties, expression/abundance/regulation, feedback/flux control, cofactor/redox management, ATP-generation coupling, product spectrum/tolerance and environmental response. It distinguishes inherited capability from expressed machinery, physiological state, environmental feasibility and realized flux. Effective capacity should emerge from the underlying traits and current constraints rather than duplicate opaque maxima.

D2 v1 is not an evolutionary ceiling. Other scientifically plausible fermentation and energy-conversion strategies may evolve as distinct validated/versioned rules with complete material, redox and energy accounting. The exact D2 v1 yield and product boundaries are not universal invariants. Full findings, sources, consistency checks and open work: [Transformation Matrix Register §10.23](research/TRANSFORMATION-MATRIX-REGISTER.md). No kinetic law, reference lineage, numerical calibration, genetic encoding or implementation is approved by this audit.


## AUD-094 — D3 lactate release/export variable audit (2026-12-03)

Audited `mvs.lactate.release_export` v1 under AUD-090 and the universal evolutionary-mutability rules. D3 remains a conserved, atomic transfer of accounted lactate from organism-associated product inventory to the local environmental inventory. Its route, directionality, coupling, kinetics and capacity remain unresolved; no ATP-neutral or ATP-cost assumption is introduced.

Candidate evolvable traits include export-system presence/architecture; lactate chemical-form and stereochemical specificity; transporter sequence, affinity, turnover and stability; abundance, expression, regulation, assembly and localization; route/coupling mode; membrane composition, area and integrity; geometry; pH/speciation response; gradient sensitivity; acid tolerance; and coordination with fermentation. Realized flux should emerge from these mechanisms and current physiological/environmental state rather than a duplicate opaque capacity parameter.

D3 v1 is not an evolutionary ceiling. Alternative scientifically supported routes may evolve as appropriately versioned rules with their own driving forces, coupling, inputs, outputs and complete material/energy accounting. Proton-coupled export may affect electrochemical gradients, but that is not itself an ATP credit; the model must explicitly decide how such energetic state is represented. D2 and D3 remain separate atomic operations.

Key consistency risk: total lactate alone may not define the transport driving force because lactate/lactic-acid speciation depends on pH; proton/ion-coupled routes may also affect electrochemical state. Full findings, scientific sources and open decisions are in Transformation Matrix Register §10.24. No lineage, mechanism, rate law, coupling coefficient, numerical calibration, genetic encoding or implementation is approved.


## AUD-095 — D4 constituent acquisition audit (2026-12-03)

Completed a definition-level variable/evolutionary audit of D4 under AUD-090. D4 remains a location/ownership transfer into the single authoritative acquired-material inventory. N/P/S identities and quantities are constituent metadata, not separate spendable pools. All represented co-constituents of an acquired source material remain accounted; chemical isolation, fixation, reduction, hydrolysis and precursor synthesis are separate transformations.

The audit identifies source-form repertoire, transport architecture/specificity, kinetics, transporter abundance and regulation, energy coupling, envelope/geometry, nutrient sensing and environmental response as candidate variable traits. N/P/S mechanisms are diverse and lineage-dependent. Environmental elemental presence does not imply accessibility or bioavailability, and organic nutrient sources remain subject to the evolutionary-tree provenance restriction. D4 and D5 remain distinct.

Full findings, scientific sources and open decisions are in Transformation Matrix Register §10.25. No reference lineage, source catalogue, transporter, kinetic law, numerical calibration, genetic encoding or implementation is approved.

## AUD-096 — D1–D7 transaction-contract reconciliation (approved 2026-12-03)

The user approved both reconciliation rules. D4 transfers source material and all represented co-constituents into one authoritative organism-owned acquired-material inventory. N/P/S identities and quantities are composition metadata, not separate spendable pools. D5 performs downstream processing; D4 does not silently convert or separate source material.

D7 may commit incomplete assembly only when it is a valid, explicitly defined and independently accounted authoritative intermediate. Otherwise the incomplete attempt commits no partial state change. Any continuation uses a new OperationRequest and its own atomic transaction. Material cannot be double-counted between free pools and structures.

AUD-089 is the common transaction-record contract for D1–D7. Each transformation's operation-specific state changes and conservation accounting must fit that contract. Full disposition and definition-level notes: Transformation Matrix Register §10.26. Unresolved chemistry, recipes, kinetics and implementation details remain open. Step 0.1 remains in progress.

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


## Approved spatial-model change — EVO-WORLD-002 — 2026-12-04

The user approved uniform, invariant depth for every individual patch and three-dimensional world construction by vertically stacking those uniform-depth patches. Patch identity extends to `(q,r,k)`; each horizontal `(q,r)` column contains an explicit sequence of present vertical patches. Column stack counts may differ, representing different local vertical extents without assigning different depths to individual patches. Each patch has volume `V=A·h`, where `A=(√3/2)d²` and uniform `h` is world-configured. Numerical `d` and `h` remain open.

**Initial MVS:** one patch depth in each configured horizontal column. One patch depth is sufficient for the first single-cell ecosystem. One layer is not a permanent architecture ceiling.

**Spatial relationships:** six axial-hex lateral neighbors remain within a layer; explicitly present patches directly above/below at the same `(q,r)` are vertical neighbors. Gaps, overhangs, differing layer footprints and disconnected vertical segments remain open. Vertical adjacency does not imply automatic transfer or pooling. Full 3D footprint, movement, transport, diffusion, barriers, collision and boundary rules require explicit contracts and conservation checks.

**Water-depth reconciliation:** the prior continuous nonuniform per-patch bathymetric-depth representation is superseded. Local vertical extent is represented by stacked uniform-depth patches. The previously approved connected-water equalization target remains a high-level behavior, but its mapping to discrete columns, vertical/horizontal flow, bed datum, top-patch partial fill and numerical mechanics remain open. No hydrodynamic runtime implementation is authorized by this decision.

**Evolution/configuration boundary:** uniform h is a world-geometry invariant, not an independently evolvable patch parameter. Additional patches/layers are permitted, but this approval does not establish organism-driven layer creation or genome control of stack count. No numerical depth, dynamic layer-change mechanism, persistence migration or computational strategy is selected.

See `docs/EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md`. No implementation, tests, calibration or biological viability are claimed.


## M1 runtime and balanced-closure source reconciliation — BCC21/BCC22 — 2026-12-04

**Correct source baseline:** `coringilbert16-cmyk/EvoSim2.0`, branch `implementation/step-0-foundation`, inspected head `9b506333863a97d6c3122f523edf527d80adf817`. The separate `EvoSim-` repository is a legacy simulator, not the M1 implementation authority.

The M1 core contains versioned configuration/provenance, finite axial-hex world geometry, uniform patch depth, patch-local material inventories and conditions, optional patch-owned `PatchPhaseVolumes` with initial capacity validation, SI quantities, material definitions/catalog and typed identity primitives. It also contains spatial occupancy registration/collision/path validation. The phase-volume ledger is initialized on a Patch and validated by World construction; no post-initialization update API or atomic AUD-089 integration is present.

Typed `RequestId`, `EvaluationId`, `TransactionId`, transformation and process IDs exist, but corresponding request/evaluation/transaction records and a shared coordinator are not implemented. `SimulationState::step()` increments the tick only and explicitly does not execute biological or environmental processes. No organism biological state, R1–R10 internal pools, ATP ledger, membrane/PG/machinery owner, opaque R10 payload, D1–D10 runtime, or M1 acceptance suite exists in this core.

CI runs #1244, #1248, #1255 and latest #1310 report Rust and GUI job failures with empty step records and unavailable logs. The cause is undetermined; no passing CI or specific code failure is established. Step 0.1 remains in progress. The initial single-layer M1 remains supported; stacked-layer runtime is a later spatial integration requirement.

The documentation-only BCC7–BCC20/generalization/EVO-WORLD-002 updates are being synchronized with BCC21/BCC22 through a reviewable PR to the active implementation branch. The existing Decision Status Register, Transformation Matrix Register and Development Roadmap remain the canonical branch records; no parallel register or checklist is created.


## Step 0.1 milestone-boundary clarification — 2026-12-04

The current M1 source audit must be read against the explicit Step 0.1 scope in the Development Roadmap and Executable Foundation Contract Design. Step 0.1 is a tested software/data foundation: repository/toolchain, typed identity and quantities, material identity/catalog, world/patch and initial spatial representation, immutable configuration and run identity. It does **not** require scheduler/runtime execution, transaction engine, material/energy ledgers, environmental redistribution, physical movement execution/interpolation, full organism state, transformation mechanics, durable checkpoints or production GUI. Those are later milestones. The current clock-only `SimulationState::step()` is consistent with this scope.

The Roadmap currently records 48 completed, 15 open and 1 in-progress Step 0.1 items. Closure should focus on those explicit remaining foundation audits/schema items and a passing CI run on the exact final Step 0.1 commit. BCC21's shared AUD-089 coordinator remains a later runtime requirement and must not be used to expand Step 0.1 scope.
