# Documentation Guide

This page is the navigation index for the EvoSim2.0 repository documentation. It explains which document to use for each question and prevents parallel documents from becoming competing sources of truth.

## Authority and document roles

The project uses distinct, complementary sources:

1. **tldraw developmental board** — scientific decision authority: approved requirements, rationale, diagrams and open questions. Repository documentation must not claim board synchronization without successful board read-back.
2. **Decision Status Register** — authoritative repository index of decision status, scope, boundaries and stable decision IDs.
3. **Scientific specifications and architecture contracts** — detailed descriptions of the approved model and the software contracts that implement it.
4. **Development Roadmap** — implementation task list and progress evidence; it does not approve scientific decisions.
5. **Cross-Artifact Audit** — chronological record of inconsistencies, corrections and synchronization findings. Later correction entries supersede earlier findings where stated.
6. **Research documents** — evidence, source coverage, extraction status and methodological analysis. Research findings are not automatically scientific approvals.
7. **Source code and tests** — executable behavior and verification evidence, not authority to redefine the scientific model.

When documents differ, use the board for scientific authority, the Decision Status Register for the current repository status, and the relevant detailed specification for the full approved contract. Record and resolve discrepancies; do not silently choose whichever wording is most convenient.

## Start here

| If you need to know… | Start with |
|---|---|
| What EvoSim2.0 is and how the repository is organized | [Root README](../README.md) |
| What is established, provisional or undecided | [Decision Status Register](DECISION-STATUS-REGISTER.md) |
| What work remains and what has been implemented | [Development Roadmap](DEVELOPMENT-ROADMAP.md) |
| How board, register, checklist, code and tests stay aligned | [Traceability and Synchronization Protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) |
| What inconsistencies have been found and corrected | [Cross-Artifact Synchronization Audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) |
| The governing scientific model and initial MVS | [Master Charter](EVOSIM-2.0-MASTER-CHARTER.md) |
| Software ownership and architecture boundaries | [Software Architecture](ARCHITECTURE.md) |
| How specifications map to software responsibilities | [Specification-to-Implementation Map](SPECIFICATION-IMPLEMENTATION-MAP.md) |

## Adaptive-resolution foundation

- [Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md) — approved direction, implementation sequence, architecture invariants, staged acceptance checklist, performance gates and session-resume instructions. This is the durable engineering handoff; implementation status must be verified against source and CI.

## Scientific foundations and environmental model

- [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md) — conceptual identity, scope, environmental domains and approved material/recipe framework for the lake-like reference.
- [Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) — detailed environmental state, material catalogue, recipes, spatial assignment and generation contract.
- [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md) — four material-accounting locations, R1–R10, ATP, seven transformation categories, shared engine, universal definition contract, Step 7.4 transaction boundary, Structures and Information foundations.
- [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) — approved three-level hierarchy, ten identified initial-MVS definition IDs, per-definition matrix fields, and remaining R1–R10/dependency/ATP/equation audit sequence.
- [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md) — category-level resource relationships and general accounting equations. It does not define a fixed individual-rule catalogue or invent identifiers.
- [Initial Organism–Environment Dependency Audit](research/INITIAL-ORGANISM-ENVIRONMENT-DEPENDENCY-AUDIT.md) — preliminary environmental dependencies of the initial organism, with unresolved chemical and capability details kept explicit.
- [Step 7.8 Configuration and Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) — general configuration contract and initial-MVS profile overlay.
- [Step 7.8 Recovery Record](STEP-7.8-RECOVERY-RECORD.md) — provenance and limits of the reconstructed configuration contract.

## Scientific research and evidence

- [Reference Freshwater Dataset Research](REFERENCE-FRESHWATER-DATASET-RESEARCH.md) — candidate datasets, source metadata and research progress.
- [Lake Reference Data Coverage Assessment](research/LAKE-REFERENCE-DATA-COVERAGE-ASSESSMENT.md) — coverage and suitability assessment for the lake-like reference.
- [Lake Raw-Data Extraction Log](research/LAKE-RAW-DATA-EXTRACTION-LOG.md) — what data were retrieved, parsed or remain unextracted.
- [Reference Freshwater Profile Methodology Review](research/REFERENCE-FRESHWATER-PROFILE-METHODOLOGY-REVIEW.md) — evidence comparability and profile-construction methodology.
- [Step 0.1 Coarse-Grained Modeling Research](research/STEP-0.1-COARSE-GRAINED-MODELING-RESEARCH.md) — scientific rationale for the model's abstraction level.
- [Step 0.1 Research Source Inventory](research/STEP-0.1-RESEARCH-SOURCE-INVENTORY.md) — source inventory and intended use.

## Local development and tooling

- [Windows desktop Control Center](../control-center/README.md) — desktop application architecture, packaging instructions, first launch and operational boundaries.

- [Windows Local Development and Control Center](LOCAL-DEVELOPMENT-WINDOWS.md) — first-use setup, safe GitHub sync, local verification, simulation and GUI launch. This is a PowerShell orchestration layer, not yet a packaged desktop application.

## Software and implementation contracts

- [Step 0.1 Executable Foundation Contract Design](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) — ownership, state, transaction, persistence, GUI and test contracts.
- [Step 0.1 Configuration Implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) — implemented configuration/provenance behavior and remaining work.
- [Step 0.1 Environment Foundation Implementation](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md) — implemented world/environment primitives and remaining work.
- [Step 0.1 Quantity and Material Implementation](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md) — implemented quantity/material primitives and boundaries.
- [Step 0.1 Reconciliation Record](STEP-0.1-RECONCILIATION-RECORD.md) — specification-to-architecture reconciliation history.
- [Development Workflow](DEVELOPMENT.md) — local formatting and development commands.

## Maintenance rules

- Keep one current status for each stable decision ID in the Decision Status Register.
- Keep detailed scientific or implementation content in its appropriate specification; link to it rather than duplicating it in checklists.
- Keep the roadmap task-focused. Do not use it as a second scientific decision register.
- Keep audit findings chronological, but label superseded assumptions clearly and link to the correction.
- Research documents must distinguish measured evidence, source limitations, analysis, recommendations and user-approved decisions.
- Do not infer missing identifiers, equations, coefficients, pathways, values or implementation completion.
- Update links and affected cross-references whenever a file is renamed or a contract changes.
- The active documentation branch is `implementation/step-0-foundation`. The default `main` branch is not assumed to contain this documentation set until it is explicitly reconciled.


## Spatial architecture amendment

- [EVO-WORLD-002 — Uniform Patch Depth and Stacked Spatial Layers](EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md): approved 2026-12-04. Uniform patch depth, 3D stacking, variable vertical stack count per horizontal column, one-depth initial MVS, and unresolved cross-layer mechanics.


### BCC32 — Minimum founder-state ownership and initialization

See [BCC32 — Minimum Aggregate Founder-State Ownership and Initialization](research/BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) for the organism/environment state-owner boundary, T0 initialization contract, D1/D2 owner mapping, snapshot/restore requirements and acceptance specifications.

### BCC33 — Source-level founder-state implementation map

See [BCC33 — Source-level Founder-State Implementation Map](research/BALANCED-CLOSURE-CYCLE-33-SOURCE-LEVEL-FOUNDER-STATE-IMPLEMENTATION-MAP.md) for the Rust reuse map, missing organism-state boundary, all-or-none initializer design and snapshot schema-version blocker.

## Balanced closure cycle 34
- [BCC34 — Independent Schema Domains and Founder Manifest](research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md)

- BCC34 schema-separation implementation: `research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`

- [BCC35 — Founder Resource Quantities and ATP Reserve](research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md)

- [BCC36 — Organism Resource Aggregate and Ownership](research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md)


### BCC37 — Founder source reconciliation

See [BCC37 — Founder Source Reconciliation and State-Domain Closure](research/BALANCED-CLOSURE-CYCLE-37-FOUNDER-SOURCE-RECONCILIATION-AND-STATE-DOMAIN-CLOSURE.md) for the superseding source inventory after BCC34–BCC36, current founder publication blockers and the next aggregate state-domain scope.

### BCC38 — Acquired-material inventory and founder ownership

See [BCC38 — Acquired-Material Inventory and Founder Ownership](research/BALANCED-CLOSURE-CYCLE-38-ACQUIRED-MATERIAL-INVENTORY-AND-FOUNDER-OWNERSHIP.md) for the new acquired-material owner, cross-pool ownership validation, founder seed integration and verification boundary.


### BCC39 — Aggregate structure and PG carrier state

See [BCC39 — Aggregate Structure State and Peptidoglycan Carrier Accounting](research/BALANCED-CLOSURE-CYCLE-39-AGGREGATE-STRUCTURE-AND-PG-CARRIER-STATE.md) for the coarse-grained structure owner, cross-domain material uniqueness and AUD-129 carrier partitions.


### BCC40 — Machinery, information and lifecycle state

See [BCC40 — Aggregate Machinery, Opaque Information and Lifecycle Condition](research/BALANCED-CLOSURE-CYCLE-40-MACHINERY-INFORMATION-AND-LIFECYCLE-STATE.md) for the FM-class realizer state, R10-bound opaque information, lifecycle condition and founder-envelope cross-domain validation.


### BCC41 — One authoritative organism state aggregate

See [BCC41 — Organism State Aggregate and Founder Envelope](research/BALANCED-CLOSURE-CYCLE-41-ORGANISM-STATE-AGGREGATE-AND-FOUNDER-ENVELOPE.md) for the single organism-owned M1 state aggregate, cross-domain invariants and non-publishing founder assessment boundary.


### BCC42 — Qualitative M1 founder requirements

See [BCC42 — Qualitative M1 Founder Requirement Validator](research/BALANCED-CLOSURE-CYCLE-42-QUALITATIVE-M1-FOUNDER-REQUIREMENTS.md) for profile-bound structural, machinery, information, lifecycle and T0 acquired-stock gates, with blocked/unresolved distinction.


### BCC43 — Founder provenance and pinned-catalog closure

See [BCC43 — Founder Provenance and Pinned-Catalog Closure](research/BALANCED-CLOSURE-CYCLE-43-FOUNDER-PROVENANCE-AND-PINNED-CATALOG-CLOSURE.md) for T0 owner/origin reconciliation and exact run-pinned catalog reference validation, with scientific source/profile compatibility and quantitative bootstrap gates remaining open.


### BCC44 — M1 founder material-demand and route-interface reconciliation

See [BCC44 — M1 Founder Material-Demand and Route-Interface Reconciliation](research/BALANCED-CLOSURE-CYCLE-44-M1-FOUNDER-MATERIAL-DEMAND-AND-ROUTE-INTERFACE-RECONCILIATION.md) for the integrated D1/D2 and D4/D5/D6/D7 source-to-target crosswalk across the founder's essential material demands.


### BCC43 — Founder provenance and pinned-catalog closure

See [BCC43 — Founder Provenance and Pinned-Catalog Closure](research/BALANCED-CLOSURE-CYCLE-43-FOUNDER-PROVENANCE-AND-PINNED-CATALOG-CLOSURE.md) for T0 material ownership/origin reconciliation and exact run-pinned catalog-reference validation, with scientific source/profile compatibility and quantitative bootstrap gates remaining open.


### BCC45 — M1 target-demand and bootstrap dependency closure

See [BCC45 — M1 Target-Demand and Bootstrap Dependency Closure](research/BALANCED-CLOSURE-CYCLE-45-M1-TARGET-DEMAND-AND-BOOTSTRAP-DEPENDENCY-CLOSURE.md) for the consolidated symbolic demand equations, first-operation sequence, FM-02/FM-03 comparison boundary and D8/FM-11 continuity gates.


### BCC46 — ExecutionAttempt lifecycle state-machine implementation

See [BCC46 — ExecutionAttempt Lifecycle State-Machine Implementation](research/BALANCED-CLOSURE-CYCLE-46-EXECUTION-ATTEMPT-LIFECYCLE-IMPLEMENTATION.md) for the pure Rust implementation of the approved seven-state attempt lifecycle and its verification boundary.


### BCC47 — Process execution and ordered attempt history

See [BCC47 — Process Execution and Ordered Attempt History](research/BALANCED-CLOSURE-CYCLE-47-PROCESS-EXECUTION-AND-ORDERED-ATTEMPT-HISTORY.md) for ProcessExecution identity, pinned definition/organism references, ordered attempt history and the explicit verification boundary.


### BCC48 — Operation request identity and outcome layer

See [BCC48 — Operation Request Identity and Outcome Layer](research/BALANCED-CLOSURE-CYCLE-48-OPERATION-REQUEST-IDENTITY-AND-OUTCOME-LAYER.md) for the OperationRequest reference envelope, process/external origin distinction and five approved request outcomes, with transaction reconciliation and atomic commit explicitly outstanding.


### BCC49 — OperationExecution append-only history

See [BCC49 — OperationExecution Append-Only History](research/BALANCED-CLOSURE-CYCLE-49-OPERATION-EXECUTION-APPEND-ONLY-HISTORY.md) for per-request execution history, attempt/evaluation-context linkage and ordered references to evaluation, proposal, arbitration, diagnostics and outcomes.


### BCC50 — Transaction record and request uniqueness index

See [BCC50 — Transaction Record and Request Uniqueness Index](research/BALANCED-CLOSURE-CYCLE-50-TRANSACTION-RECORD-AND-REQUEST-UNIQUENESS.md) for the AUD-089 transaction metadata, exact request/execution/definition linkage, state basis/result references and in-memory at-most-one-transaction-per-request guard. Atomic state mutation and durable concurrency-safe commit remain outstanding.


### BCC51 — In-memory atomic commit coordinator

See [BCC51 — In-Memory Atomic Commit Coordinator](research/BALANCED-CLOSURE-CYCLE-51-IN-MEMORY-ATOMIC-COMMIT-COORDINATOR.md) for the generic versioned-state commit boundary that stages request, execution and transaction history before replacing the in-memory state, with durability, SimulationState integration and biological accounting still outstanding.


### BCC52 — SimulationState biological runtime root integration

See [BCC52 — SimulationState Biological Runtime Root Integration](research/BALANCED-CLOSURE-CYCLE-52-SIMULATIONSTATE-BIOLOGICAL-RUNTIME-ROOT-INTEGRATION.md) for the unified versioned SimulationState owner of World, organism aggregates, spatial occupancy and transaction history.


### BCC53 — Exact patch-to-R6 material transfer accounting

See [BCC53 — Exact Patch-to-R6 Material Transfer Accounting Primitive](research/BALANCED-CLOSURE-CYCLE-53-EXACT-PATCH-TO-R6-MATERIAL-TRANSFER-ACCOUNTING.md) for the equal typed debit/credit candidate primitive, before/after evidence and all-or-none candidate validation. This is not complete D1 execution.


### BCC54 — D1 passive uptake physical-feasibility source audit

See [BCC54 — D1 Passive Uptake Physical-Feasibility Source Audit](research/BALANCED-CLOSURE-CYCLE-54-D1-PASSIVE-UPTAKE-PHYSICAL-FEASIBILITY-SOURCE-AUDIT.md) for the remaining evidence gap between exact material transfer accounting and physically eligible passive glucose uptake.


### BCC55 — D1 passive-uptake evidence contract

See [BCC55 — D1 Passive-Uptake Evidence Contract and Evaluator Boundary](research/BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md) for the minimum evidence needed to evaluate passive glucose uptake without inventing concentrations, transporter parameters, capacity or phase mappings. It distinguishes internal free glucose from aggregate R6 and defines a read-only Eligible/Blocked/Unresolved evaluator boundary. D1 remains unenabled pending profile evidence.

### BCC56 — Bacterial passive glucose-facilitator evidence screen

See [BCC56 — Bacterial Passive Glucose-Facilitator Candidate Evidence Screen](research/BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md) for primary research supporting Glf-mediated bacterial facilitated glucose diffusion, the separation of transport from glucokinase, and unresolved substrate-selectivity/parameter-transfer limits. This is a candidate archetype only, not an M1 transporter or species selection.

### BCC57 — M1 reference-profile and D1 realizer abstraction

See [BCC57 — M1 Reference-Profile Identity and D1 Realizer Abstraction Resolution](research/BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md) for the Master Charter reconciliation: M1 is a genome-configured reference profile, not a named species. Glf is a biological precedent/calibration reference only; the model uses generalized aggregate capability traits rather than a species-specific transporter implementation.

### BCC58 — D1 realizer-trait ownership source map

See [BCC58 — D1 Realizer-Trait Ownership and Configuration Source Map](research/BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md) for the source-level ownership boundary: existing FM realizer state is minimal; configuration provenance is profile-scoped to the environment/run; opaque R10 information is not a typed genome-configuration owner. The missing reusable layer is a versioned genome-configured capability/realizer definition, plus separately owned dynamic expression and free-glucose state.

### BCC59 — Approved project direction and pre-evolution acceptance

See [BCC59 — Approved Project Direction and Pre-Evolution Acceptance](research/BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md). Captures the user's approval of generalized quantitative biology, finite explicit environment, finite heterogeneous bootstrap founder stock, sustained self-maintenance, successful reproduction/viable descendants and evolution only after reproduction works. M1/M2/M3 boundaries remain distinct: viable founder, reproduction, evolution. The combined pre-evolution proof requires M1 and M2.


### BCC60 — Profile-pinned capability/realizer definition foundation

See [BCC60 — Profile-Pinned Capability/Realizer Definition Foundation](research/BALANCED-CLOSURE-CYCLE-60-PROFILE-PINNED-CAPABILITY-REALIZER-DEFINITION-FOUNDATION.md). Adds a reusable versioned profile-pinned capability/realizer definition, explicit provenance/status-bearing substrate and response-law evidence, distinct expression state and a host-structure instance reference. The schema is not yet integrated into the organism root; free-glucose state, D1 evaluator and execution remain open. CI verification is pending/opaque.


### BCC61 — Organism capability binding and free-substrate state

See [BCC61 — Organism Capability Binding and Free-Substrate State](research/BALANCED-CLOSURE-CYCLE-61-ORGANISM-CAPABILITY-BINDING-AND-FREE-SUBSTRATE-STATE.md). Typed capability instances are now owned by OrganismMachineryState and validated against functional realizer identity, class and host structure; aggregate revalidation preserves them. Separate external aqueous/internal cytosol free-substrate state now records material identity/version, amount, phase volume and provenance. These are evidence/state references, not additional inventory. Concentration difference alone is not chemical activity or a transporter law; D1 remains disabled and unverified.


### BCC62 — Revision-pinned D1 feasibility evaluation foundation

See [BCC62 — Revision-Pinned D1 Feasibility Evaluation Foundation](research/BALANCED-CLOSURE-CYCLE-62-REVISION-PINNED-D1-FEASIBILITY-EVALUATION-FOUNDATION.md). Capability substrate acceptance is now exact material identity/version; separate profile-pinned chemical-activity evidence and a read-only revision-pinned D1 evaluator classify Eligible/Blocked/Unresolved. Only Approved/Derived evidence can authorize eligibility. Eligible means prerequisites for later rate evaluation, not transport execution. No response law, rate or parameter is selected; CI remains unverified.


### BCC63 — Founder genome/profile binding

See [BCC63 — Founder Genome/Profile Binding](research/BALANCED-CLOSURE-CYCLE-63-FOUNDER-GENOME-PROFILE-BINDING.md). OrganismInformationState now carries an explicit binding between opaque genome ID/version and generalized profile ID. OrganismStateAggregate requires typed capability instances to match that binding and preserves it during reconstruction. No genome sequence detail or species choice is introduced. Profile-catalog resolution and D1 execution remain open; CI remains unverified.


### BCC64 — D1 evaluator binding and exact-version guard

See [BCC64 — D1 Evaluator Binding and Exact-Version Guard](research/BALANCED-CLOSURE-CYCLE-64-D1-EVALUATOR-BINDING-AND-EXACT-VERSION-GUARD.md). The read-only evaluator now checks the actual organism-owned functional realizer's identity, version, class and host, derives condition from that realizer, and verifies free-substrate profile plus exact accepted material version. Tests are authored but unverified; no D1 execution or M1 acceptance is claimed.


### BCC65 — Exact-version organism profile catalog

See [BCC65 — Exact-Version Organism Profile Catalog](research/BALANCED-CLOSURE-CYCLE-65-EXACT-VERSION-ORGANISM-PROFILE-CATALOG.md). Adds immutable versioned profile definitions and a catalog that resolves exact profile and capability-definition versions, rejecting duplicate or mismatched definitions. It reuses the existing material catalog and capability schema. Founder/run configuration pinning and catalog-backed founder initialization remain the next integration steps. Tests are authored but unverified because GitHub Actions execution is unavailable.


### BCC66 — Founder validation against the profile catalog

See [BCC66 — Founder Profile Catalog Validation](research/BALANCED-CLOSURE-CYCLE-66-FOUNDER-PROFILE-CATALOG-VALIDATION.md). Adds a read-only pre-publication gate that resolves the exact profile version, checks the founder genome/profile binding, and verifies each typed capability instance against its exact catalog definition version. The run-pinned catalog/version still needs to be threaded through immutable run configuration and snapshots. Tests/CI remain unverified.


### BCC67 — Run-pinned profile catalog and founder validation integration

See [BCC67](research/BALANCED-CLOSURE-CYCLE-67-RUN-PINNED-PROFILE-CATALOG-AND-FOUNDER-VALIDATION.md). Environment metadata and RunConfiguration now retain an optional exact profile-version pin; RunConfiguration/environment matching includes it. SimulationConfig can attach only a ProfileCatalog matching the run's catalog pin and exact profile ID/version. SimulationState and snapshots retain the catalog, restore revalidates it, and state-level founder validation uses only these run-owned pins. Legacy configs without a profile version remain explicitly unpinned and cannot attach/use this gate. CI/tests remain unverified.


### BCC68 — Profile-required capabilities and founder completeness

See [BCC68](research/BALANCED-CLOSURE-CYCLE-68-PROFILE-REQUIRED-CAPABILITIES-AND-FOUNDER-COMPLETENESS.md). ProfileDefinition can declare exact required capability ID/version pairs; construction rejects zero, duplicate, or undefined requirements. Run-bound founder validation now rejects founders missing any declared typed capability instance. Existing profiles default to no declared requirements until populated. This is structural completeness only, not expression/functionality or M1 viability. CI/tests unverified.


### BCC69 — Profile machinery-class reconciliation

`research/BALANCED-CLOSURE-CYCLE-69-PROFILE-MACHINERY-CLASS-RECONCILIATION.md` records the separate profile representation for the M1 baseline's coarse machinery classes.


### BCC70 — Phase-partitioned patch material inventories

`research/BALANCED-CLOSURE-CYCLE-70-PHASE-PARTITIONED-PATCH-MATERIAL-INVENTORIES.md` records exact-version, quantity-basis-preserving phase allocation for patch material stock.


### BCC82 — Run-pinned generic transformation evaluation and commit

See [BCC82 in the Development Roadmap](DEVELOPMENT-ROADMAP.md). Adds the run-pinned public transformation evaluation/commit entry point through the shared Transformation Engine and AUD-089 coordinator. It is generic execution infrastructure, not D1–D8 route completion.

### BCC83 — Explicit environmental phase-qualified transformation locations

See [BCC83 in the Development Roadmap](DEVELOPMENT-ROADMAP.md). Adds explicit phase-qualified material source/destination locations and atomic aggregate-inventory/phase-allocation updates. Material phase allocation is distinct from physical phase-volume occupancy.

### BCC84 — Public product-to-environment release regression

See [BCC84](research/BALANCED-CLOSURE-CYCLE-84-PUBLIC-PRODUCT-TO-ENVIRONMENT-RELEASE.md). Verifies a synthetic D3-shaped product-to-environment material transfer through the public AUD-089 path; it does not select or implement the biological D3 route.

### BCC85 — Phase-volume runtime integration

See [BCC85](research/BALANCED-CLOSURE-CYCLE-85-PHASE-VOLUME-RUNTIME-INTEGRATION-AUDIT.md). Adds typed phase-volume proposal effects and candidate application with fail-closed unresolved/absent-ledger/underflow handling and fixed-capacity validation. Initial runtime slice passed CI; durable causal provenance and public paired material-plus-volume transaction acceptance remain open.


**BCC85 verification follow-through:** Public paired material-plus-phase-volume success and single-patch capacity rollback are now verified. CI #2168 passed 276 workspace tests, formatting, Clippy and GUI typecheck/build. Multi-patch, phase-transition, durable causal effect records, retry and occupancy non-overlap remain open.


### BCC86 — D1–D8 execution coverage audit

See [BCC86](research/BALANCED-CLOSURE-CYCLE-86-D1-D8-EXECUTION-COVERAGE-AUDIT.md). Reconciles the actual D1–D8 source implementation against the existing matrix, distinguishing shared execution infrastructure and generic owner primitives from complete biological operation pathways.


**BCC85 multi-patch follow-through:** Phase-volume effect sets now stage all-or-none across patches; a two-patch failure regression passes. CI #2185 passed 278 workspace tests, formatting, Clippy and GUI typecheck/build. Public multi-patch material-plus-volume transfer and remaining causal/occupancy acceptance cases are still open.


**BCC85 phase-transition/replay follow-through:** Synthetic declared phase-transition and public duplicate/replay regressions now pass; replay cannot apply the phase-volume effect twice. CI #2193 passed 279 workspace tests, formatting, Clippy and GUI typecheck/build. Public multi-patch material-plus-volume transfer, durable causal records and structure/environment occupancy non-overlap remain open.


**BCC85 transaction-history follow-through:** AUD-089 now retains the full typed phase-volume effect payload and checks it against the evaluated proposal; a regression reads the payload back from committed transaction history. CI #2205 passed 279 workspace tests, formatting, Clippy and GUI typecheck/build. This is in-memory snapshot history; public multi-patch material-plus-volume transfer, specialized-path reconciliation, occupancy non-overlap and external persistence remain open.


**BCC87 public multi-patch atomicity:** One public transaction now updates organism material and two environmental patches' material, phase allocation and phase-volume state together; a later-patch capacity failure rolls back every owner. CI #2223 passed 281 tests, formatting, Clippy and GUI typecheck/build. See `BALANCED-CLOSURE-CYCLE-87-PUBLIC-MULTIPATCH-ATOMICITY.md`.


**BCC88 D1 volume/occupancy boundary:** Specialized D1 rejects unsupported phase-volume effect records rather than silently dropping them or inferring volume from molar uptake. The occupancy audit confirms organism patch membership is not volumetric occupancy. CI #2233 passed 282 tests and GUI checks. See `BALANCED-CLOSURE-CYCLE-88-D1-VOLUME-OCCUPANCY-AUDIT.md`.


**BCC89 D1 transport extent:** D1's current evaluator checks prerequisites but does not calculate quantitative flux from its response-law reference. The proposal amount is externally supplied derived evidence, bounded by free substrate. Predictive transport remains open pending an approved executable law. See `BALANCED-CLOSURE-CYCLE-89-D1-TRANSPORT-EXTENT-AUDIT.md`.


**BCC90 D2 volume boundary:** Specialized intracellular R6-to-product conversion now rejects unowned environmental phase-volume effects rather than silently dropping them. CI #2248 passed 282 tests and GUI checks. See `BALANCED-CLOSURE-CYCLE-90-SPECIALIZED-D2-VOLUME-BOUNDARY.md`.


**BCC91 phase-explicit acquisition:** Generic public environment-to-acquired transfer now declares its aqueous source phase and verifies aggregate/phase debit plus acquired-inventory credit. CI #2255 passed Rust and GUI checks. Biological D4 remains open. See `BALANCED-CLOSURE-CYCLE-91-EXPLICIT-PHASE-ACQUISITION.md`.


**BCC92 D5 constituent ledger:** Shared elemental balance validation exists, but currently supports molar quantities with chemically defined elemental stoichiometry only; mass/count and heterogeneous mass-fraction compositions fail closed. See `BALANCED-CLOSURE-CYCLE-92-D5-CONSTITUENT-LEDGER-BOUNDARY.md`.


**BCC93 shared heterogeneous mass-fraction accounting:** The shared conversion validator now supports complete heterogeneous compositions on a mass basis by balancing version-pinned constituent identities and mass quantities across all ports. Partial composition, mixed bases, count quantities and implicit mass↔mole conversion remain fail-closed. CI #47846843802 passed 283 workspace tests, Clippy, formatting and GUI checks. This is generic accounting support, not a completed D5 route. See research/BALANCED-CLOSURE-CYCLE-93-SHARED-MASS-FRACTION-ACCOUNTING.md.


**BCC94 D5 source-chemistry boundary:** Audit of the approved nitrogen, orthophosphate, cysteine, selective amino-acid and T0-composite directions confirms BCC93 only covers complete heterogeneous mass-fraction constituent accounting. It does not provide chemical reaction balancing or mass↔mole conversion for chemically defined sources. Regression guards reject identity-changing chemical conversions, mixed mass/molar ledgers and uncharacterized leaves. Chemically defined leaves are conserved only by exact identity and mass; no elemental mass inference or mass↔mole conversion is introduced. Exact material definitions and sourced composition/molar-mass bases must precede any broader shared-contract change. See research/BALANCED-CLOSURE-CYCLE-94-D5-SOURCE-CHEMISTRY-ACCOUNTING-BOUNDARY.md.


**BCC94 verification:** CI #47848276075 passed on code commit c7b59624cd5763ead56aadb6567279525a82f6f8: 284 workspace Rust tests, formatting, Clippy with warnings denied, and GUI typecheck/build. The negative-path guards reject identity-changing chemical conversions and mixed mass/molar ledgers; BCC95 permits chemically defined leaves only as unchanged identity-bearing constituents. BCC94 does not select D5 chemistry or close a biological route.


**BCC95 hierarchical mass-fraction accounting:** The shared validator now recursively expands nested complete heterogeneous compositions to chemically defined leaf identities, allowing physical partition into the exact declared constituent materials. Chemical leaves are conserved by ID/version and mass only; identity-changing reactions and mass↔mole conversion remain unsupported. CI #47849346808 passed 284 Rust tests, formatting, Clippy and GUI checks. See research/BALANCED-CLOSURE-CYCLE-95-HIERARCHICAL-MASS-FRACTION-ACCOUNTING.md.


**BCC96 profile-scoped M1 target-demand declaration:** Adds symbolic, profile-version-pinned declaration slots for R3, peptidoglycan and membrane target parameters. Unresolved values and provenance remain explicit; no numerical composition or demand is selected. CI #47852793615, readiness-API CI #47853573482 and exact-material-reference CI #47854849658 passed (latest: 294 Rust tests), formatting, Clippy and GUI build. Target constituent references now resolve by exact ID/version against the run-pinned material catalog during integrated founder preflight. See [BCC96](research/BALANCED-CLOSURE-CYCLE-96-PROFILE-SCOPED-M1-TARGET-DEMAND-DECLARATION.md).


**BCC97 FM-01–FM-13 T0/first-cycle dependency audit:** Reconciles the qualitative founder gate and machinery contract: all thirteen FM classes are seeded at T0; D1 requires FM-01 boundary context and FM-02 acquisition; FM-02/FM-03 remain unranked for first renewal; FM-11 continuity and FM-08/09 structural maintenance remain explicit. No concrete route or renewal amount is selected. See [BCC97](research/BALANCED-CLOSURE-CYCLE-97-FM-SEEDING-FIRST-CYCLE-DEPENDENCY-AUDIT.md).


**BCC98 aggregate target/source evidence audit:** Reconciles 3I/3M/3N/3O/3P and BCC13/14. The E. coli B/r percentages remain comparators only; membrane geometry does not resolve areal mass; source candidates do not close D4/D5. R3/PG/membrane targets and exact T0/environmental source membership remain unresolved. See [BCC98](research/BALANCED-CLOSURE-CYCLE-98-AGGREGATE-TARGET-SOURCE-EVIDENCE-AUDIT.md).


**BCC99 D1/D2 first-cycle effect ledger audit:** Reconciles D1's atomic aqueous debit/R6/cytosol credit with its still-uncomputed response-law extent, and D2's glucose-to-lactate +2 ATP abstraction with its missing biochemical co-input/cofactor/redox boundary. D1/D2 accounting remains shared and atomic; lactate disposition and D8 maintenance remain open. See [BCC99](research/BALANCED-CLOSURE-CYCLE-99-D1-D2-FIRST-CYCLE-EFFECT-LEDGER-AUDIT.md).


## Current M1 execution status — 2026-12-08

The sole roadmap is the [Development Checklist on the authoritative EvoSim2.0 tldraw board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v0.0.1660.919.l7PvNegLoUW1IjUIKjqn-). Its repository status mirror and nine-workstream baseline are maintained in [BALANCED-CLOSURE-ROADMAP.md](research/BALANCED-CLOSURE-ROADMAP.md). Detailed implementation evidence is indexed in [TRANSFORMATION-MATRIX-REGISTER.md](research/TRANSFORMATION-MATRIX-REGISTER.md). Keep these synchronized; do not create a second checklist.

Current position: shared runtime/Transformation Engine and AUD-089 transaction foundations are implemented; D1–D3 have partial integrated paths; D4 glutamine/glutamate source acquisition and D5 glutamate/aspartate conversion examples are executable in profile-scoped tests. D6 target-specific synthesis, D7 biological structure assembly, D8 post-T0 repair/renewal, complete founder source/energy closure and finite-horizon M1 viability remain open. M1 is not demonstrated. See the roadmap's Current Synchronized Execution Baseline for all nine workstreams and the exact verification boundary.


**BCC141 — D6 precursor audit:** The current integration material catalog is test-only, not a production PG catalog. BCC141 maps the exact material identities, profile route decisions, source/seed provenance, balanced chemistry, cofactor/energy and D7/D8 gates required before D6 can execute. This closes the dependency audit, not D6 implementation. See [BCC141](research/BALANCED-CLOSURE-CYCLE-141-D6-PRECURSOR-MATERIAL-AND-DEPENDENCY-CLOSURE-AUDIT.md).


**BCC142 — PG chemical identity register:** Source-backed candidate identities and parent formulas, with explicit ionic-state and profile-selection gates. No production chemistry was silently promoted from test fixtures. See [research/M1-PG-CHEMICAL-IDENTITY-REGISTER.md](research/M1-PG-CHEMICAL-IDENTITY-REGISTER.md).

- **M1 PG chemical identity register:** `research/M1-PG-CHEMICAL-IDENTITY-REGISTER.md` records source-pinned Glm participant identities and the BCC144 production material catalog implementation in `crates/evosim-core/src/pg_chemistry.rs`.
