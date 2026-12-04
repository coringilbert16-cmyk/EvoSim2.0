# Step 0.1 — Executable Foundation Contract Design

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Decision boundary:** This is a software-contract design, not approval of unlisted biology. Typed representation and ownership contracts can be implemented now; missing transport, transaction, membrane or information mechanisms cannot be inferred from these types.


**Status:** Contract design draft derived from approved Steps 7.1–7.10. No biological numerical values or unresolved model choices are selected here.  
**Authority:** The developmental board's canonical data contracts remain authoritative. This document translates them into implementation-ready Rust boundaries for review before biological mechanics are added.

**Milestone scope:** This document is the target executable-foundation contract across the project, not a claim that every section is a Step 0.1 deliverable. Step 0.1 closes on the foundational identity/quantity/material/world/spatial/configuration/run contracts, the complete authoritative initial-world schema, and their required tests. Cross-artifact synchronization is a separate project-wide governance workstream, not a Step 0.1 exit criterion. Scheduler/runtime execution, full process/request/transaction execution, material/energy ledgers, append-only event history, durable checkpoint round-trip and continuation are staged by the Development Roadmap and later milestone contracts; their presence below does not pull them into Step 0.1 or make them prerequisites for its exit gate.

**Governing decision IDs:** [EVO-SW-001, EVO-ARCH-001, EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001, EVO-MAT-001, EVO-ENER-001, EVO-ENV-001, EVO-CONFIG-001]. See the [Decision Status Register](DECISION-STATUS-REGISTER.md) for board-card crosswalks.

## Decision-status boundaries

- **ESTABLISHED:** typed stable identities; explicit SI quantity bases; immutable version pins; finite axial-hex world and six edge-neighbor topology; twelve distinct organism headings; independent Cartesian position/heading/footprint; read-only evaluation and atomic state-owner commits; explicit unresolved configuration values.
- **PROVISIONAL:** one organizational membrane boundary as a software abstraction; generic transaction request/evaluation/commit records as an implementation architecture. **ESTABLISHED FOR INITIAL MVS:** finite heritable information uses the approved functional/opaque abstraction. Resolution beyond the initial MVS is undecided.
- **UNDECIDED:** exact per-material transport laws/equations and calibration; movement execution and geometric mapping; membrane permeability/transport; definition-specific equations/stoichiometry/coefficients/rate-law selection and calibration where not already approved; no fixed individual-rule catalogue is assumed; exact simultaneous-request arbitration; information mutation/expression algorithms. The Universal Transformation Specification and Step 7.11.2 kinetic framework are already established.
- **ESTABLISHED:** initial organism-placement ownership. Immutable run configuration owns initial placement inputs; organism initialization materializes initial state; Environment owns occupancy/collision indexing.

## 1. Contract design rules

1. One authoritative owner per mutable state domain. Persistence, GUI, analysis and derived views do not become competing owners.
2. Persistent identities are stable, typed, opaque and never reused. Display names, array indices and coordinates are not identities.
3. Quantities carry canonical SI units and an explicit material/quantity basis. Unlabelled physical scalars are not accepted at domain boundaries.
4. Reusable definitions are distinct from run-specific instances, requests, evaluations, committed transactions and resulting state.
5. Configuration versions are immutable once pinned to a run. Editing creates a new version; it does not rewrite an active or historical run.
6. Evaluation is read-only against a consistent snapshot. A proposal does not reserve or debit resources. State changes only through validated atomic commit by the relevant owners.
7. Required, optional, nullable, zero and absent values remain distinct. Missing required data is an error, not a silent default.
8. Persist only coherent committed boundaries. Loading/recovery has no biological side effects and fails closed on invalid or incompatible state.
9. The schema defines capability to represent approved model state; it does not introduce biological equations, rates, defaults or mechanisms absent from the board.

## 2. Version and identity layer

Every persistent record carries the applicable entity type, schema version, typed stable ID, owner, and relevant run/model/catalog provenance.

Initial Rust boundary types should use distinct newtypes rather than interchangeable strings:

- `RunId`, `ConfigurationId`, `ConfigurationVersionId`
- `WorldId`, `PatchId`, `OrganismId`, `GenomeId`, `StructureId`
- `MaterialDefinitionId`, `EnergySourceDefinitionId`
- `TransformationDefinitionId`, `ProcessDefinitionId`, `ProcessInstanceId`
- `RequestId`, `EvaluationId`, `TransactionId`, `EventId`, `CheckpointId`
- `ModelVersionId`, `CatalogVersionId`, `SchemaVersion`

IDs are opaque; code must not infer time, type, order or location from their character content. IDs are assigned only when the corresponding entity is successfully established/created. A proposed offspring has no committed `OrganismId` until establishment commits.

## 3. Run and immutable configuration contracts

### Run record

A run pins:
- run identity and lifecycle status;
- exact configuration/version, model version, schema version and material/catalog versions;
- simulation clock/cycle/phase boundary;
- random seed and complete random-generator state/provenance;
- references to authoritative World and population records;
- execution and checkpoint history references.

### Run configuration

A validated immutable configuration version contains:
- selected initial profile identity (`ProfileId`) and supported feature flags; every parameter's provenance scope must match that selected profile. **Current implementation choice only:** the Rust constructor rejects an empty parameter set; this remains provisional and is not a scientific rule or universal profile requirement.
- world geometry, patch topology/neighborhood, boundary behavior and spatial units;
- initial environmental material identities, finite quantities and distributions;
- environmental energy-source definitions, spatial distributions, explicit external-input rules and gradients where configured;
- environmental condition fields with canonical units and approved ranges;
- initial organism/profile setup and placement (**ownership ESTABLISHED: immutable run configuration owns initial placement inputs; organism initialization materializes live state; Environment owns occupancy/collision indexing**);
- scheduler/runtime controls and explicitly supported interventions;
- exact schema/model/catalog version pins.

A candidate configuration is validated in full before a run exists. Unsupported or missing required settings reject initialization atomically. The finite hex patch set is configurable. The historical MVS “40×40” notation does not yet establish a numeric total of 1,600 patches or a radius and must not be encoded as a rectangular grid; the reference-size migration remains unresolved. Unresolved calibration values remain required inputs or explicitly unresolved profile fields; do not invent defaults.

## 4. World and Environment ownership contract

**Owner:** World/Environment domain.

### World
- stable world identity and run reference;
- configurable finite pointy-top hex geometry indexed by axial coordinates `(q, r)`, with six edge-sharing neighbors and explicit center spacing/depth;
- stable patch identities and coordinates/geometry;
- six edge-sharing axial patch neighbors; organism travel headings are separately represented as twelve distinct 30-degree directions;
- explicit boundary mode: closed, open or configured reservoir.

### Patch
- stable patch/world references;
- local environmental material inventories, retaining material identity and quantity basis;
- environmental energy sources/availability/gradients, represented as potential and source state, not a spendable ATP-like currency;
- local physical/chemical condition state (only approved/configured fields);
- living organism occupancy and physical obstruction references.

### Environment invariants
- redistribution, when implemented, moves existing quantities and preserves material identity (**established invariant; transport law and rate remain undecided**);
- every external source/sink and boundary exchange is explicit and recorded;
- no automatic pooling between patches;
- no wraparound unless explicitly specified by a later approved model change;
- closed boundaries exchange nothing; open boundaries record explicit losses; reservoir boundaries record configured sources and sinks;
- environmental condition changes arise from represented processes and remain consistent with water quantity, chemistry, dissolved materials, energy exchange and represented physical processes;
- environmental state does not own organism biology or internal resource pools.

## 5. Organism-owned biological state contract

**Owner:** Organism domain.

An established organism references:
- stable organism/run identity and lifecycle/biological condition;
- genome identity/version and heritable instruction content;
- genome-configured capabilities and their current availability/condition;
- internal functional resource pools R1–R10;
- one ATP reserve;
- structures and structural condition/composition;
- multi-patch spatial footprint and location;
- viability-relevant physiological state at the approved abstraction.

The finite heritable information-bearing payload is associated with the applicable R10 material carrier and is not a second material inventory. The functional/opaque payload is the established initial-MVS representation; higher-resolution sequence-, component- or molecule-level representation in future profiles is outside current scope and requires a separate scientific decision. Information integrity/maintenance is distinct from copying/inheritance.

Structures are owned by the organism and retain accounted constituent composition. Material incorporated into a structure is not simultaneously counted as a free resource pool. The initial MVS uses one selective membrane plus an external support layer; the general Structures foundation permits an ordered multilayer envelope.

The organism owns its movement capability and proposed footprint. Position is continuous world-frame Cartesian `(x, y)` in metres; heading is one of twelve distinct 30-degree directions; footprint is an explicit set of axial patch coordinates and is not inferred from either. The Environment spatial-occupancy foundation validates that every footprint patch exists, prevents multiple organisms occupying the same patch, and validates all caller-supplied intermediate full-footprint path samples and the destination before atomic occupancy replacement. Movement rate, path interpolation/tolerance, position-to-footprint mapping, barrier/obstruction semantics and detailed boundary interactions remain explicit unfinished contracts owned by the later environmental transport and movement milestone (Step 0.3.C); they are not prerequisites for completing the Step 0.1 spatial-state foundation. Local material access/capture/release is limited to accessible occupied patches; patches are not automatically pooled.

## 6. Transformation and process contracts

Keep these records separate:

### Transformation definition
A reusable, immutable-versioned description of a possible operation: identity/version, one of seven functional categories, typed inputs/outputs, preconditions, capability requirements, environment/organism constraints, kinetics/capacity, energy consequences, accounting rules and permitted state-change targets. Definitions remain mutable through evolution by creating provenance-linked versions; old versions remain interpretable.

### Process definition and instance
A process definition describes activation/scheduling behavior and references supported operations. A process instance has a stable ID, exact definition version, authorized owner, lifecycle state, activation/trigger conditions, timing/progress and concurrency context. Organism-level processes are owned by the organism; environmental processes are owned by Environment. Simulation Engine owns global time/scheduling.

**Identity/lifecycle clarification (AUD-084–AUD-087):** A scheduled process instance is one ProcessExecution invocation and may contain multiple ExecutionAttempts. The seven approved lifecycle states apply to each ExecutionAttempt. Queue/scheduler labels such as accepted-for-execution are not committed outcomes. OperationRequest has its own immutable identity and five authoritative outcomes; OperationExecution history/diagnostics and Transaction/Commit existence remain distinct. Cancellation is not an approved request outcome and remains open. See Transformation Matrix Register §§10.13–10.17.


### Execution request
An attempt submitted by an authorized process/owner, with target entities, requested operation/version, requested extent/inputs, location/context and source snapshot. It is not a reservation or state change.

### Evaluation
An immutable, deterministic evaluation against one consistent snapshot, referencing request, definition/version, model/parameter versions and random context where relevant. It returns feasibility/outcome, proposed extent/rate, validated material/energy deltas, owner-specific state-change proposals and structured reasons. Evaluation never mutates state or reserves resources.

### Transaction and commit
A transaction links causal request/evaluation references, exact rule versions, all participating owners, input/output quantities and proposed owner deltas. Owners revalidate current versions/preconditions. The Simulation Engine resolves conflicts deterministically and coordinates atomic all-or-none commit across owners. Stale evaluations are rejected/deferred/reevaluated per explicit policy. Failed commit leaves every owner unchanged; retries cannot duplicate effects.

The same Transformation Engine evaluates organism-initiated and explicitly modeled abiotic environmental transformations. Biological capability checks apply only when a biological actor is required. No second environmental reaction engine is introduced.

## 7. Material, energy, event and diagnostic records

### Material ledger
Record constituent/material identity and version, quantity and canonical unit/basis, source/destination owner and location (patch, organism, pool, structure, intermediate, residual or output), transaction/event references and reconciliation status.

### Energy ledger
Keep distinct:
- ATP quantity in the organism's single ATP reserve;
- energetic value in joules where the approved model requires it;
- environmental energy potential/source state;
- explicit external energy inputs, transfers, capture and dissipation.

Do not treat substrate as ATP, create an environmental ATP-like currency, or allow energy to disappear on dissipation/death. ATP remaining at death stays in the recorded final organism state until an explicit supported process changes it.

### Events
Append-only immutable facts with event ID/type/schema version, run/time/cycle/sequence, causal references, source subsystem, affected typed entities, model/catalog versions and typed payload. Distinguish attempt, evaluation, rejection/deferment, committed transformation, lifecycle, environmental/spatial, population, checkpoint and diagnostic events. Only committed events describe authoritative state changes and link to successful transactions.

### Diagnostics
Structured code/category/severity, affected entity/field, run/model/schema versions, time/phase, originating process/request/transaction and causal context. Biological rejection/blocking is not an engine fault. Invariant violations block commit; committed-state integrity failure halts/quarantines execution rather than silently repairing biology.

## 8. Simulation coordination contract

The Simulation Engine owns clock, deterministic scheduling, phase coordination, conflict resolution, consistent state commits and execution provenance—not organism or environment state.

Approved phase order:
1. Environmental dynamics.
2. Organism state assessment.
3. Organism action and movement requests.
4. Request evaluation against a consistent snapshot.
5. Explicit conflict resolution.
6. Atomic state-owner commits.
7. Applicable population/lifecycle processes.

Not every process runs each cycle. Rates, durations, triggers, capacities and concurrency are process-specific. Rendering frequency and wall-clock speed cannot alter biological outcomes. Exact timestep, activation, arbitration and concurrency parameters remain open until the approved calibration decision selects them.

## 9. Persistence and checkpoint contract

A persisted package/checkpoint captures one coherent committed boundary and includes:
- run/configuration/model/schema/catalog versions;
- world, patches, environmental material and energy-source state;
- organisms, genome/capability versions, R1–R10 pools, ATP, structures, footprints and lifecycle state;
- population membership and lineage or a validated deterministic reconstruction basis;
- active process instances and valid progress;
- clock/cycle/phase, scheduler and pending deterministic execution context;
- complete random-generator state;
- committed transactions, events and material/energy ledgers;
- checkpoint identity, integrity metadata and event/transaction positions.

Save capture occurs only at a consistent boundary and is finalized atomically. Loading validates the complete package and all cross-domain references/invariants before publishing the reconstructed run. Loading does not trigger transformations, growth, maintenance, redistribution, reproduction, death or process advancement. Corrupt, incomplete or incompatible required data fails closed. Restore-and-continue must match uninterrupted execution under the same versions, inputs and random state.

## 10. GUI and analysis contracts

The GUI submits versioned typed configuration/commands and renders read-only committed snapshots/events. It cannot own biological rules, silently correct configuration, mutate state directly, advance time through rendering, or bypass engine validation. Environment authoring, run setup/control, world/organism/process/ledger/lineage inspection and experiment comparison must be supported through the engine contract. Until the production Rust/WASM bridge exists, preview behavior remains explicitly non-biological.

Analysis tooling consumes versioned snapshots/events and independently recomputes balances and validation metrics. It cannot mutate authoritative state. Derived measurements and scientific metrics never become hidden evolutionary objectives.

## 11. Contract test gates

Before biological equations are introduced, add executable tests for:
- typed-ID non-interchangeability, stable identity and reference integrity;
- immutable configuration versioning, full validation and atomic run initialization;
- SI quantity dimensional validity and explicit missing/null/zero semantics;
- finite local inventories, boundary behavior, local patch access and occupancy/footprint validity;
- distinct environmental energy potential, ATP quantity and joule-valued energy;
- one-owner-per-state and no mutation during request/evaluation/inspection;
- deterministic phase order, arbitration, atomic multi-owner commit and zero partial effects;
- append-only event causality and ledger reconciliation;
- complete checkpoint round-trip and uninterrupted-vs-restored continuation, including RNG/scheduler/process state;
- fail-closed handling of unknown schemas, missing references, corruption and incompatible versions;
- rendering/inspection frequency independence.

The MVS acceptance contracts require coverage of each actual approved individual transformation definition and independent scenario acceptance; they do not establish a D1–D10 catalogue or fixed rule count. Specifying those tests is not evidence that they have passed.

## 12. Explicitly unresolved / not to be guessed

- Numerical environmental and organism inventories, process rates/capacities, ATP budgets and machinery quantities.
- Exact timestep policy, viability observation window, activation frequencies, arbitration/fairness and concurrency settings.
- Exact abiotic process set and calibrated condition-change equations.
- Exact material constituent coefficients/tolerances and any unresolved initial-profile fields.
- Storage backend, compression and retention strategy; these are implementation choices only after canonical serialization and recovery semantics are preserved.

These values and policies must be sourced from the relevant approved board contracts/calibration decisions. This design does not authorize defaults for unresolved parameters.


**Legacy schema compatibility:** ProcessInstance in the reconstructed Step 7.3.6 and Step 7.5.2 contracts is the ProcessExecution invocation record; ExecutionAttempt is its separately identified child effort. TransformationEvaluation is execution/evaluation detail under OperationExecution, not an additional request or commit identity. The OperationRequest identity is the stable idempotency identity; a Transaction/Commit is a separate record created only for a successful atomic commit. See Transformation Matrix Register §10.17.


### Approved process, request and transaction identity crosswalk — AUD-084–AUD-087

The abstract process identity hierarchy is **ProcessDefinition → ProcessExecution → ExecutionAttempt**. ProcessDefinition is versioned and reusable; ProcessExecution is one invocation pinned to the exact definition version/configuration; ExecutionAttempt is one effort within that invocation. The seven approved lifecycle states and transitions apply to ExecutionAttempt. Deferred/interrupted work continues under the same attempt after reevaluation; failure preserves the attempt and retry creates a new attempt under the same ProcessExecution.

Each underlying operation has a stable **OperationRequest** identity distinct from its operation definition, originating attempt and any **Transaction/Commit**. OperationExecution records preserve engine handling/attempt history and diagnostics. The five authoritative request outcomes are **Committed, Rejected, Deferred, Failed and Indeterminate**. A feasible proposal is pre-commit; evaluation errors are diagnostics, not a sixth request outcome. Indeterminate blocks further execution until authoritative transaction history is reconciled. Duplicate delivery must not produce a second committed effect.

This crosswalk records approved abstract contracts only. It does not select ID encoding, database schema, transaction-log/recovery protocol, scheduler algorithm, retry policy, concurrency mechanism or implementation. Older scheduler/eligibility labels are not additional ExecutionAttempt lifecycle states. See Transformation Matrix Register §§10.13–10.17 and Step 0.1 Cross-Artifact Audit AUD-084–AUD-087.


**Open reconciliation edges retained:** A Failed OperationRequest may retain its identity on retry after authoritative confirmation of no commit, while AUD-085 creates a new ExecutionAttempt after a failed attempt. The approved contract does not yet define how the later OperationExecution links to that new attempt while preserving original request provenance. The disposition after an Indeterminate request is reconciled to no commit is also open. Do not infer request reassignment or blind replay. See Transformation Matrix Register §10.17.


## AUD-088 — Transaction reconciliation and retry contract (approved 2026-12-03)

The authoritative Transaction/Commit record is the evidence of successful commit. Absence from incomplete or unrecovered history is not proof of non-commit. An unresolved OperationRequest remains Indeterminate and must not be re-executed. A matching commit resolves Committed and is referenced rather than repeated. When authoritative recovery proves no commit, resolve Failed for established execution failure or Deferred for temporary unavailability; reevaluate the unchanged request under the same OperationRequest identity. If evidence remains insufficient, remain Indeterminate.

A same-identity retry after a failed ExecutionAttempt creates a new ExecutionAttempt under the same ProcessExecution. The subsequent OperationExecution links to the same OperationRequest and new attempt, while the original request origin, originating attempt, previous execution records and failure history remain intact. Provenance is additive and never reassigned. Changed semantic content requires a new OperationRequest ID. The five AUD-087 outcomes remain exhaustive.

This is an abstract correctness contract, not an implementation selection. Transaction log/storage, durability, locking/concurrency, recovery algorithm, acknowledgement handling, ID encoding, retry scheduling and external side effects remain open. Step 0.1 remains in progress.



### AUD-089 — Approved abstract transaction record contract (2026-12-03)

The approved abstract record contract distinguishes immutable-semantic OperationRequest, per-handling OperationExecution, and successful authoritative Transaction/Commit, with append-only history. Each request has stable identity, exact operation definition/version, immutable semantic payload and provenance/context links. Each execution has its own identity and links to request, attempt and evaluated authoritative context; it records findings, optional proposal, arbitration, diagnostics, authoritative request outcome, transaction reference only on commit and execution timing. Each successful transaction links exactly one request and its producing execution/definition, complete affected scope and state changes, applicable conservation accounting, state basis, resulting state reference, commit evidence and commit time/order.

Approved transaction granularity is exactly one successful transaction per OperationRequest, containing all state changes of that atomic operation. Approved state-reference rule requires both authoritative starting basis and resulting state reference. D8–D10 remain process-level non-atomic and multiple underlying requests produce separate transactions. Append-only history preserves original provenance, prior executions, failures and Indeterminate/reconciliation history.

Detailed invariants and the scope boundary are in Transformation Matrix Register §10.19. ID encoding, serialization/schema types, persistence, durability, recovery, locking/concurrency, evidence mechanism, retention, precision and tolerances remain open. Step 0.1 remains in progress; no implementation, tests or CI completion is implied.


### BCC2-VOL-DEC-01 — patch phase-volume effect extension to AUD-089 (approved interface mapping)

The approved dynamic phase-volume ownership rule is an extension to the existing AUD-089 transaction's complete state-change payload. It does not create a new transaction type, commit boundary, owner, event stream or ledger.

For any operation that changes patch occupancy, the evaluated proposal and successful transaction must carry a collection of `PhaseVolumeEffect` records (or an equivalent typed state-change representation) with the following minimum semantic fields:

- `patch_id`: exact existing patch identity whose occupancy changes.
- `phase_category`: one of the already represented patch categories: aqueous, mineral-solid, organic-particle, other-occupied, or explicitly represented unoccupied/non-liquid volume. The effect must not introduce overlapping occupancy contributors.
- `signed_delta`: signed aggregate physical-volume change, represented in canonical cubic metres (`m³`) with a typed quantity; no unlabelled scalar.
- `physical_basis`: operation-supported aggregate basis and applicability/provenance. Density-derived effects additionally require compatible quantity basis, density basis and phase, reference conditions, and profile volume convention. Density alone is insufficient.
- `effect_disposition`: explicit supported effect, explicit no-effect where physically established, or unresolved. Unresolved is not zero and cannot pass a quantitative capacity check when the operation could affect occupancy.
- causal linkage: the existing OperationRequest, producing OperationExecution/evaluation, exact operation definition/version and transaction references supplied by AUD-089; do not duplicate or replace their identities.

**Evaluation and commit invariants**

1. Evaluation remains read-only and proposes all material, structure, occupancy and phase-volume effects together.
2. A successful transaction contains every phase-volume effect required by the operation; there is no post-commit repair/update path.
3. All affected patch owners and any associated organism/structure owners participate in the same all-or-none AUD-089 commit. Starting-state references and resulting-state references cover the phase-volume state as well as other affected authoritative state.
4. For every affected patch, calculate the candidate post-commit category totals using checked arithmetic. No represented category may become negative; the represented total may not exceed that patch's fixed geometric capacity.
5. Patch-to-patch transfer effects must debit and credit the appropriate patch owners in the same transaction. Equal volume deltas are required only when the physical operation establishes equal-volume transfer under the same basis; do not assume volume conservation across phase changes or non-additive mixture/solution behavior.
6. A phase transition updates all affected categories atomically. Preserve total represented volume only where the physical operation establishes that invariant; otherwise require a supported aggregate outcome.
7. Organism/structure occupancy and environmental material occupancy must be disjoint contributors. A structure cannot be counted once as organism occupancy and again as environmental `other-occupied` volume.
8. The geometric capacity is invariant; a transaction cannot resize the patch to accommodate an over-capacity effect.
9. Explicit no-effect is allowed only when the operation contract establishes no occupancy change. Missing/unknown effect is not interpreted as no-effect.
10. The effect changes geometric occupancy accounting only. It cannot alter material identity, quantity, composition, or ownership; those remain in their existing ledgers/state changes.

**Integration boundary and implementation status**

The existing repository core currently contains initial patch phase-volume configuration, validation and geometric-capacity checks. The inspected `evosim-core/src` module set does not yet expose the complete AUD-089 request/evaluation/transaction/atomic-commit runtime. Therefore this mapping is specification-only at present: do not add a standalone phase-volume mutator to `Patch` or `World`, and do not claim atomic runtime support. Implement the effect only when the canonical transaction state-change representation and cross-owner commit coordinator are available to extend. The next implementation task is to identify/close that shared transaction runtime dependency, then integrate phase-volume effects into the single commit path and add tests for negative categories, over-capacity rejection, multi-patch atomicity, explicit no-effect, unresolved effect blocking, and phase-category transitions.
