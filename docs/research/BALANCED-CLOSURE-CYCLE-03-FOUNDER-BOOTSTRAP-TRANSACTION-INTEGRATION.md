# Balanced Closure Cycle 3 — Founder Bootstrap, Transaction Boundary and Executable Vertical Slice

**Record:** BCC3-M1-INTEGRATION-01  
**Date:** 2026-12-04  
**Status:** Work package established; integrated contract mapping in progress; no new biological mechanism, recipe, numeric coefficient, implementation or viability result approved by this record.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** AUD-089–131; BCC1-M1-CAP-01; BCC1-M1-GRAPH-01; BCC1-M1-ROUTE-01; BCC2-EN-ROUTE-01; BCC2-M1-SOURCE-01; BCC2-VOL-MAP-01.

## 1. Purpose

Cycle 3 advances the nine workstreams together toward the first executable M1 cell. The central deliverable is one integrated founder-bootstrap and post-time-zero operation map, connected to the existing AUD-089 transaction boundary and the actual Rust implementation boundary.

This cycle does not attempt to finish every biochemical pathway. It identifies the minimum coherent vertical slice, distinguishes founder-seeded state from post-t0 renewal, maps every required effect to one authoritative owner and transaction, and makes unresolved dependencies visible as blockers rather than implicit defaults.

The governing test is:

> For every enabled essential function, can the model trace the required source, typed material, realizer, structure, energy/cofactor, spatial access, operation, authoritative state owner, commit and acceptance evidence?

A route is not closed because its capability is named, its founder machinery is seeded, or its specification exists. Post-t0 continuity must use ordinary operations.

## 2. Cycle 2 reconciliation carried forward

Cycle 2 established:
- Operation-level distinctions among ATP, PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and reusable carriers.
- Approved D1 selective passive glucose uptake to R6 and the explicit D1 transport-only / D2 conversion boundary; transporter traits and gradient/kinetic parameters remain open.
- Cross-route precursor dependencies for PG, membrane lipids, amino acids, information expression and maintenance.
- A source/precursor coverage inventory without selecting a universal medium or exact species.
- Dynamic patch-owned phase-volume occupancy, initialized by configuration and updated only through physically supported effects in the same AUD-089 atomic commit as related material/structure effects.

The phase-volume ownership decision is approved. BCC2-VOL-MAP-01 specifies its semantic transaction interface. Runtime mutation and atomic integration remain unimplemented. Earlier Cycle 2 text that describes phase-volume ownership as awaiting decision is superseded by the approved BCC2-VOL-DEC-01 decision and its effect mapping.

## 3. Nine-workstream Cycle 3 deliverables

| Workstream | Cycle 3 deliverable | Required distinction / open boundary |
|---|---|---|
| W1 Environment & world | Minimum single-layer M1 source/access contract; patch material and phase-volume owners; local footprint access | No global pooling. No vertical links inferred; stacked layers remain a later enabled-profile feature. Exact environmental recipe/quantities remain open. |
| W2 Material / constituent economy | Founder inventory and post-t0 source-to-pool-to-product map for glucose, water, N/P/S, amino acids, PG precursors, membrane precursors, nucleotides and cofactors | Environmental compound, acquired material, R-pool, typed intermediate, reusable carrier and structure-owned material remain distinct. No duplicate ownership or implicit waste loss. |
| W3 Energy | Per-operation energy disposition for the proposed M1 vertical slice | ATP is the only spendable energy ledger. PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and carriers remain typed material/cofactor state. Unknown required effects block quantitative execution. |
| W4 Structures & interfaces | Membrane, PG and essential-machinery lifecycle map | Founder-seeded intact structures are allowed; post-t0 assembly, repair, replacement, remodeling, deconstruction and causal loss remain distinct. No complete post-t0 structural continuity route is yet established. |
| W5 Information & genetics | Minimum information-expression functional dependency map | Founder may seed information, carrier, expression machinery and already expressed essential proteins. Replacement must use ordinary material/energy/assembly routes. Do not select genes or enzymes without a concrete need. |
| W6 Transformations & processes | One integrated process-to-operation graph for acquisition, fermentation, export, precursor supply and D8 maintenance | D8 coordinates; underlying operations own all effects. D9 reproduction remains M2; D10 growth is not required to establish M1 viability. |
| W7 Evolution, lifecycle & reproduction | Founder-seed / post-t0 continuity / M2-deferred boundary for every essential capability | No founder exemption after t0. Mutability remains open wherever biologically plausible; no artificial fixed evolutionary ceiling. |
| W8 Spatial representation | Minimum spatial contract for a single-layer founder and local exchange | Uniform-depth patches; fixed geometric capacity; dynamic phase-volume effects use BCC2-VOL-MAP-01. No vertical topology is required for single-layer M1. |
| W9 Executable architecture & validation | Canonical AUD-089 state-effect mapping, runtime dependency inventory and first vertical-slice acceptance plan | No parallel transaction model. Existing source-level configuration/geometry code is not evidence of biological execution. Tests remain specified until run and observed passing. |

## 4. Founder bootstrap and continuity matrix

Use the following status vocabulary for every capability:
- **T0-SEED:** may be present and functional in the fully formed founder at time zero, with declared composition, condition, provenance and owner.
- **POST-T0:** any subsequent change or renewal requires an ordinary versioned operation and AUD-089 commit.
- **M2-DEFERRED:** not needed to establish M1 viability; retained for the reproductive-lineage milestone.
- **OPEN-BLOCKER:** no complete source/realizer/energy/structure/spatial/transaction route has been demonstrated.
- **NOT-ENABLED:** excluded from the selected M1 profile.

| Capability cluster | Permitted T0 seed | Required post-t0 behavior | Current closure |
|---|---|---|---|
| Boundary / water / osmotic stability | Functional membrane, PG sacculus, internal aqueous state, R1 pool and compatible initial condition | Passive water exchange; maintain boundary integrity and condition; explicit repair/replacement/loss | Water ownership and exchange ontology approved; quantitative water mechanics and structural continuity open |
| Glucose acquisition | Functional transport realizer and finite local glucose source | D1 selective passive glucose uptake: local environmental glucose debit and equal organism R6 credit; no conversion and ATP delta 0 | D1 strategy and D1/D2 boundary established; molecular transporter realizer/traits, glucose-specific gradient basis, kinetics/capacity and quantities open |
| Fermentation / ATP | Functional homolactic machinery, cofactors and finite initial ATP reserve | D2 substrate/product/ATP effects in one atomic operation | Abstract +2 ATP/glucose-equivalent approved; detailed co-inputs, reserve, boundary and runtime open |
| Lactate handling | Initial internal product capacity and compatible export machinery if declared | D3 export or retained-product handling with patch capacity and pH consequences | Destination, mechanism, capacity, coupling and energy open |
| PG synthesis / assembly | Functional PG sacculus, precursor/assembly machinery and any declared initial pools | Target-specific precursor supply, D6 synthesis, carrier handling and D7 incorporation/remodeling | Chemotype and aggregate representation approved; source routes, operation split, energy and post-t0 repair open |
| Membrane renewal | Functional membrane and declared assembly/maintenance machinery | Source-to-lipid synthesis, insertion, remodeling and loss/replacement | Candidate FASII/phospholipid interfaces mapped; route and energy closure open |
| Information / expression | Finite information payload, physical carrier, expression/translation machinery and already expressed essential proteins | Maintain information integrity and expression; replace machinery through ordinary routes | Functional classes mapped; minimum realizer and replacement route open |
| Essential machinery continuity | Initially functional machinery and condition state | Repair/replacement/loss through material, information, energy and assembly dependencies | No complete post-t0 machinery replacement route closed |
| Reproduction | Not required | None in M1 | M2-deferred |
| Growth | Not required for viability | None required for M1 viability | Optional / not enabled as an M1 requirement |

A T0-SEED entry is an explicit initial condition, not a claim of self-sustaining renewal. The founder may begin fully formed without a simulated prehistory. It may not use seed status to bypass post-t0 accounting.

## 5. Canonical operation-effect envelope

Every post-t0 operation in the first executable slice must be expressible through the existing AUD-089 contract. The following is a semantic mapping checklist, not a new Rust schema or parallel transaction design.

| Effect domain | Required transaction content | Owner / invariant |
|---|---|---|
| Request identity | Immutable semantic request ID, definition/version, requested scope and idempotency identity | One request cannot create duplicate effects |
| Evaluation | Authoritative starting-state basis, conditions, dependencies, feasibility and proposed effects | Read-only; no authoritative mutation |
| Materials | Typed debit/credit, amount basis, composition/constituents, source/destination and residual/coproduct disposition | One authoritative inventory owner per material/location |
| Energy | ATP delta and explicit typed cofactor/carrier effects; unresolved status where unknown | One ATP ledger; no hidden zero or shadow ATP pool |
| Structures | Structure-owned composition/condition/state changes and causal references | No material simultaneously free and structure-owned |
| Phase volume | BCC2-VOL-MAP-01 effect disposition, patch/category, signed m³ delta, basis/provenance and capacity evaluation | Patch-owned occupancy; fixed geometric capacity; atomically coupled to related effects |
| Information | Payload/template state changes only where the operation explicitly owns them | Payload copy does not create physical R10 carrier |
| Spatial | Exact patch/organism/structure owners and local access scope | No implicit footprint-wide or global pooling |
| Event/history | Execution outcome, commit identity, before/after references and observable event | Append-only history; failed attempts do not mutate state |
| Commit | All-or-none state change across every affected owner | Exactly one successful transaction per successful request |

Explicit no-effect is valid only where the operation contract establishes it. Omission or unknown is not zero. A ProcessDefinition (D8–D10) coordinates work but does not own underlying material, energy or phase-volume effects.

## 6. Candidate first executable vertical slice

The cycle uses the already-selected D1 passive transport strategy and avoids prematurely selecting molecular transporter identity or unsupported quantitative parameters:

1. Initialize one fully declared founder and a finite single-layer local environment.
2. Evaluate and commit D1 selective passive glucose uptake (environment glucose → R6, equal transfer, ATP delta 0, no conversion) once gradient/capacity inputs and the R6 runtime owner are available, with required phase-volume disposition.
3. Evaluate and commit the approved homolactic conversion with complete material/cofactor/ATP effects at a declared D2 boundary.
4. Handle lactate through an explicit retained-product or export disposition; do not silently discard it.
5. Coordinate a maintenance attempt through D8, but do not claim success until at least one target-specific post-t0 maintenance route has complete source, realizer, energy, structure and commit closure.

This is a proposed integration sequence, not authorization to invent missing coefficients or force a route through unresolved dependencies. If no candidate route is fully supported, the slice remains blocked and the missing dependency is recorded.

The first demonstrated biological operation must change authoritative material and/or energy state after t0 through the normal transaction path. Clock advancement, schema validation and initialization do not count.

## 7. Runtime architecture mapping

Before implementing biological behavior, map existing source modules and types to:
- authoritative state owners;
- immutable OperationRequest identity and version pins;
- OperationExecution / evaluation records;
- proposed multi-owner state effects;
- atomic commit and rollback boundary;
- idempotency and uncertain-outcome reconciliation;
- append-only execution/transaction history;
- process coordination and deterministic scheduling;
- phase-volume effect application;
- snapshot/restore and replay semantics;
- event/observability records.

The inspected `SimulationState::step()` currently advances only the discrete clock and explicitly does not execute biological or environmental processes. The current source-level foundation includes configuration, identity, quantities, material and environment structures. It does not yet demonstrate a biological transaction runtime. The canonical effect contract must be mapped onto the existing architecture before any parallel state-change system or standalone patch mutator is introduced.

## 8. Acceptance cases

All cases below are **specified, not executed**.

| ID | Acceptance requirement | Pass condition |
|---|---|---|
| BCC3-BOOT-01 | Founder completeness | Every enabled capability has a declared T0 realizer/state or is explicitly blocked |
| BCC3-BOOT-02 | No founder exemption | Every post-t0 change uses an ordinary versioned operation and transaction |
| BCC3-ROUTE-01 | Source traceability | Every enabled operation input traces to finite founder inventory or an accessible named patch source |
| BCC3-ROUTE-02 | Full effect accounting | Products, coproducts, residuals, constituents and owner/location changes are explicit |
| BCC3-ENER-01 | Energy completeness | Every required operation has supported ATP/non-ATP status; unknown required effects block quantitative execution |
| BCC3-STRUCT-01 | Lifecycle separation | Assembly, repair, replacement, remodeling, deconstruction and causal loss remain distinct |
| BCC3-INFO-01 | Expression continuity | Essential machinery traces to information/expression state; replacement uses ordinary routes |
| BCC3-SPAT-01 | Locality and occupancy | Transfers use local patch access and required phase-volume effects; no over-capacity or double-counting |
| BCC3-TX-01 | Atomic multi-owner commit | Material, energy, structure and phase-volume effects commit together or none do |
| BCC3-TX-02 | Idempotent retry | Duplicate/retried requests cannot duplicate any effect |
| BCC3-TX-03 | Process failure | Earlier committed operations persist when a later process step fails; failed operation leaves no partial effect |
| BCC3-EXEC-01 | Biological vertical slice | At least one post-t0 material/energy-changing operation executes through the normal transaction path |
| BCC3-EXEC-02 | Reproducible state | Snapshot/restore and replay preserve authoritative state and transaction history |
| BCC3-VAL-01 | Honest validation | Build/test results are observed and recorded; unspecified, unavailable or unrun tests are never reported as passing |

## 9. Work packages for this cycle

- **WP1 — Contract-to-code trace:** map each AUD-089 record and state effect to existing Rust types/modules, identify missing canonical types and avoid parallel models.
- **WP2 — Founder/bootstrap matrix:** turn the capability and route ledgers into one profile-scoped manifest checklist, preserving T0 seed vs post-t0 continuity.
- **WP3 — Cross-route dependency closure:** close D1 gradient/capacity and D2 co-input/energy dependencies, then compare D3 lactate handling and shared carbon/cofactor allocation with PG, membrane and information needs.
- **WP4 — Lifecycle interfaces:** map membrane, PG and essential machinery assembly/repair/replacement/loss to the same operation/effect envelope.
- **WP5 — Spatial/phase-volume integration:** bind BCC2-VOL-MAP-01 semantics to the transaction effect envelope; keep single-layer M1 minimal.
- **WP6 — Validation/CI observability:** identify why current CI jobs fail or are unobservable; run relevant formatting, lint, tests and GUI checks only when the execution environment provides actual diagnostics.
- **WP7 — Cross-system reconciliation:** update board, decision register, transformation matrix register and roadmap so status and scope agree.

## 10. Exit criteria and non-claims

Cycle 3 is ready for a later implementation milestone only when:
- the canonical transaction/effect envelope maps to one state ownership model;
- the founder manifest fields and T0/post-t0 boundaries are unambiguous;
- the first candidate vertical slice has no hidden source, energy, structure, spatial or transaction dependencies;
- unresolved routes remain explicitly blocked rather than defaulted;
- acceptance cases map to schemas and executable tests;
- board and GitHub status are reconciled.

This record does **not** claim:
- a molecular glucose-transporter identity/traits, calibrated gradient/kinetic law or PMF-based alternative; the initial-profile D1 strategy is already selective passive uptake;
- a final nutrient recipe or exact N/P/S source species;
- complete PG or membrane synthesis chemistry;
- selected enzyme/gene inventory;
- numeric ATP costs, kinetic coefficients or physical calibration;
- implemented transaction runtime, passing CI or executed acceptance tests;
- post-t0 self-maintenance, M1 viability, growth or reproduction.

M1 viability remains unestablished. Reproduction remains M2. The initial founder may be fully formed at time zero, but all subsequent changes remain subject to ordinary biological and transaction rules.


## 11. Source-verified implementation boundary (2026-12-04)

The following findings were checked against the current `implementation/step-0-foundation` source, not inferred from the planning board:

| Source module | Verified responsibility | Boundary relevant to Cycle 3 |
|---|---|---|
| `lib.rs` | `SimulationConfig`, `SimulationState`, initialization, clock, snapshots and restore validation | `SimulationState::step()` only increments `tick`; its source comment explicitly says biological and environmental processes are not executed |
| `configuration.rs` | Parameter status, immutable environment/run configuration, provenance and initial-world validation | Configuration-time declaration is not a runtime biological operation or transaction |
| `environment.rs` | Axial patch geometry, finite world, patch-local environment state, initial phase-volume values and capacity checks | Initial phase-volume representation is present; no AUD-089 transaction-facing runtime update path was found in the inspected API |
| `material.rs` | Versioned material definitions, composition/density metadata and identity-preserving inventory-entry foundations | Does not implement the complete cross-owner material transaction or biological synthesis/processing engine |
| `quantity.rs` | Validated SI quantities and explicit material quantity bases | Physical quantity types exist; they do not themselves define biochemical reaction stoichiometry or conversion rules |
| `identity.rs` | Strongly typed IDs including request, evaluation, transaction, event, process and organism identities | Identity wrappers exist, but their presence alone does not establish OperationRequest, evaluation, atomic commit, idempotency or process-execution behavior |

The module inventory exported by `lib.rs` is currently `configuration`, `environment`, `identity`, `material` and `quantity`. No operation/transaction execution module is exported there. This is a source-level inspection of the current core crate, not a claim that no related planning documents or UI concepts exist.

**Implementation consequence:** Cycle 3 must define how the existing identity and state-owner foundations are extended into one canonical transaction runtime. It must not create an independent phase-volume mutator, material ledger, energy ledger or second execution engine. No biological behavior should be represented as implemented until it can be exercised through that runtime.

## 12. CI observability check

The latest push-triggered CI run observed during this pass was run #1256 for commit `31d4594abac954aff076b69b8daffc6d2f05fa8c`. Both jobs completed with failure, but each job record had an empty `steps` array, no runner assignment and no usable execution diagnostics. The same pattern recurred in runs #1254–#1256. The workflow definition requests Rust formatting, Clippy and workspace tests, plus GUI install/build, but the observed run does not establish that any of those commands started.

Disposition: **CI verification blocked / cause undetermined.** Do not classify this as a Rust code failure, a GUI code failure or a passing test. The next validation task is to restore observable CI execution or run the same checks in a known working environment and retain the actual command output.


## 13. Reconciliation to the existing canonical execution contract

The live board's **Step 7.3.6 — Execution, Transformation & Transaction Schemas** already specifies the semantic record boundaries. Cycle 3 preserves and maps these; it does not replace them.

| Existing canonical record | Required semantic content | Current Rust source finding |
|---|---|---|
| ProcessDefinition | Reusable scheduling/activation behavior and supported-operation references | No process-definition runtime type in the exported core module set |
| ProcessInstance | Exact definition/version, authorized owner, lifecycle status, activation conditions, timing/progress, priority/concurrency context and targets | `ProcessInstanceId` exists; process-instance state/coordination not implemented in inspected core |
| OperationRequest | Request ID, proposer/owner, target entities, requested operation/version and source snapshot | `RequestId` exists; request record/evaluation path not implemented in inspected core |
| TransformationEvaluation | Exact definition/version, request/run/snapshot, model/parameter versions, feasibility, proposed extent/rate and explicit rejection/deferral reasons | `EvaluationId` exists; read-only evaluation record/path not implemented in inspected core |
| Transaction | Transaction ID, causal request/evaluation, exact rule versions, participating owners, input/output quantities, material/ATP effects, affected entities, commit status and event references | `TransactionId` exists; atomic commit record/coordinator not implemented in inspected core |
| Event | Causal transaction and affected-entity references | `EventId` exists; authoritative event emission/history path not implemented in inspected core |

The board contract further establishes:
- Process state is not transformation state.
- Evaluation does not mutate authoritative state or reserve/debit inventory.
- All participating owners validate against one consistent snapshot.
- Commit is atomic across affected domains; failure leaves no partial material, ATP, structure, occupancy or lifecycle effects.
- Retries are explicitly idempotent.
- Transformation definition versions are immutable; mutations create provenance-linked versions, and historical executions retain the exact version used.

**Cycle 3 implementation rule:** extend these exact semantic records with the approved phase-volume effect and any other missing typed state effects inside the same proposal/commit path. Do not add a new record hierarchy or infer that the existing identifier wrappers already implement these contracts.


## 13. BCC30 first-operation gate reconciliation (2026-12-04)

[BCC30 — T0-to-first-operation feasibility](BALANCED-CLOSURE-CYCLE-30-T0-FIRST-OPERATION-FEASIBILITY.md) formalizes, without replacing, the candidate D1 → D2 → lactate disposition → D8 maintenance sequence in §6. D1 remains the designated first-operation candidate under the existing passive-transfer contract; it is not executable until its T0 realizer, local source, supported gradient/capacity basis, R6 destination and AUD-089 runtime path are present. D2 is independently gated by acquired R6, homolactic realizer, complete co-input/cofactor/product disposition and a finite ATP reserve/ledger. BCC30 adds explicit no-effect rejection, stale-plan revalidation and idempotent retry gates. No biochemical mechanism, quantity, coefficient, implementation or viability status changes.
