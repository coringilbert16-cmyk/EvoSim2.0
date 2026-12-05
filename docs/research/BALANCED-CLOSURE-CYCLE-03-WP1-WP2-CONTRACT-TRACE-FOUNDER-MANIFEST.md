# Balanced Closure Cycle 3 — WP1/WP2 Contract-to-Code Trace and Founder Manifest

**Record:** BCC3-WP12-TRACE-01  
**Date:** 2026-12-04  
**Branch:** `implementation/step-0-foundation`  
**Status:** Source-verified mapping and profile-scoped manifest checklist; no runtime implementation or viability proof.  
**Authority:** AUD-089, AUD-096–105, AUD-112, AUD-117–130; BCC2-VOL-MAP-01; BCC3-M1-INTEGRATION-01.

## 1. Purpose and guardrails

This record completes the first source-level pass of Cycle 3 WP1 and WP2. It maps the already-approved AUD-089 records and effect domains onto the current Rust foundation, then turns the founder seed boundary into a checklist for the selected M1 profile.

It does not create a second transaction schema. Names below distinguish (a) canonical planning records, (b) existing Rust types/modules, and (c) missing implementation. A typed identifier is not an implemented record; a data structure is not an execution path; a passing unit test for geometry is not proof of biological viability.

The representation remains deliberately coarse-grained under AUD-128/129: aggregate pools, aggregate machinery, aggregate membrane and one aggregate PG sacculus. No individual molecular agents or molecular coordinates are required.

## 2. Canonical AUD-089 record-to-code trace

| Canonical record / responsibility | Approved meaning | Current Rust evidence | Implementation status / gap |
|---|---|---|---|
| ProcessDefinition | Immutable versioned process contract; defines objective, mode and coordinated work | `ProcessDefinitionId` identity wrapper exists | No process-definition record/runtime module exported by `evosim-core` |
| ProcessExecution | One bounded execution pinned to exact definition version/configuration and evaluation baseline | `ProcessInstanceId` legacy identity wrapper exists; board reconciliation maps legacy ProcessInstance to ProcessExecution | No process execution record, scheduler or lifecycle runtime in exported core |
| ExecutionAttempt | One attempt to carry out a ProcessExecution; retries preserve lineage/provenance | No dedicated attempt ID was identified in the exported identity module inspected | Missing runtime record and retry persistence |
| OperationRequest | Immutable semantic request, request identity and pinned transformation definition/version | `RequestId` and `TransformationDefinitionId` wrappers exist | No request record, immutable semantic payload, idempotency index or admission path |
| OperationExecution | Per-handling execution record; evaluation detail belongs here | `EvaluationId` wrapper exists | No execution record or execution-attempt linkage |
| TransformationEvaluation | Read-only feasibility evaluation against one authoritative state basis; no reservation or mutation | No corresponding evaluation implementation found in exported core | Missing evaluator and typed proposed-effect representation |
| Transaction / Commit | One successful authoritative state-change record, exactly one authorizing request; complete atomic effect; before/after state references | `TransactionId` wrapper exists | No transaction record, multi-owner commit coordinator, rollback boundary or commit evidence |
| Event / history | Append-only observable execution and transaction history | `EventId` wrapper exists | No event log/history store or replay linkage |
| State basis / resulting state | Transaction pins authoritative pre-state and resulting state references | `SimulationSnapshot` supports whole-state snapshot/restore | No transaction-scoped state-basis/result references or committed replay chain |

**Important identity caveat:** the inspected `identity.rs` contains strong ID wrappers (including ProcessInstanceId, RequestId, EvaluationId, TransactionId and EventId). These validate non-empty identifiers only. They do not provide identity allocation, uniqueness persistence, idempotency, record schemas or transaction behavior.

## 3. Current authoritative-state ownership map

| State domain | Current source-level owner / representation | AUD-089 mapping consequence |
|---|---|---|
| Run configuration, seed, schema and version pins | `SimulationConfig`, `RunConfiguration`, `EnvironmentConfiguration` in configuration/lib foundation | Immutable initialization inputs; not mutable biological inventories |
| World geometry and finite patch set | `environment::World`, `WorldGeometry`, `PatchCoordinate` | World identity and patch identity must be referenced by local effects |
| Patch-local environmental materials and conditions | `environment::Patch` with `MaterialInventoryEntry` and environmental conditions | Patch is source/destination owner for local environmental transfers; no global pooling |
| Patch phase-volume initialization and capacity | `PatchPhaseVolumes` and `WorldGeometry::patch_volume` | Initialization and capacity validation exist; post-t0 updates must be explicit BCC2-VOL-MAP-01 effects in the same transaction as related material/structure effects |
| Material definitions and composition | `material` module; versioned material definitions, chemical/heterogeneous composition, density metadata and constituent references | Definition/catalog data is not an inventory and does not authorize conversion or mass-volume inference |
| Material quantities and physical units | `quantity` module; validated SI quantities and explicit material quantity bases | Use typed compatible bases; no implicit unit conversion or biochemical stoichiometry inferred from quantity types |
| Organism-owned acquired materials and R1–R10 | Not represented as a complete runtime owner in the exported core modules inspected | Must be added as one canonical organism-owned state model; avoid duplicate inventory ledgers |
| ATP energy ledger | Not represented as an executable organism-owned ledger in the inspected core modules | Must remain separate from material quantities and typed non-ATP carriers; unresolved energy is not zero |
| Structures and structure-owned composition | Structure identity exists; complete membrane/PG/machinery runtime owners not found in exported core | Assembly/repair/replacement/remodeling/deconstruction/loss effects need explicit target owners and atomic ownership transfer |
| Information payload and physical carrier | Genome/version identity foundations exist; complete payload/carrier state runtime not found in exported core | Payload copy and physical R10 carrier remain separate state domains |
| Organism spatial state and occupancy | Environment module contains organism spatial state/occupancy foundations and patch indexing | Spatial registration/movement is not a substitute for biological operation commits; biological effects must name local footprint/patch scope |
| Clock and snapshots | `SimulationState` owns tick and snapshots of current configuration/world | `step()` only advances tick; snapshots do not constitute transaction history or biological execution |

### State-ownership constraints

1. Environmental water/material remains patch-owned; organism R1–R10 pools are organism-owned.
2. Acquired material is one authoritative inventory; N/P/S are constituent metadata, not separate spendable inventories.
3. Free pools and structure-owned composition cannot both own the same material.
4. ATP is one spendable intracellular energy ledger; PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and carrier states remain typed material/cofactor state unless a distinct approved energy-store model is introduced.
5. Information payload is not the physical R10 carrier.
6. Patch phase-volume occupancy is patch-owned, dynamically authoritative after initialization, and changed only by supported effects committed atomically with related material/structure effects.
7. Derived values (e.g. concentration, water activity, capacity estimates) must not become shadow inventories or independent mutable state without an explicit decision.

## 4. Transaction boundary mapping — no parallel model

The canonical operation path is:

1. Resolve immutable OperationRequest semantics and pinned definition version.
2. Create/associate an OperationExecution under the relevant ExecutionAttempt and ProcessExecution.
3. Evaluate read-only against one consistent authoritative state basis.
4. Produce a complete proposed effect set, including explicit material, ATP, carrier/cofactor, structure, information, phase-volume, spatial and event/history consequences.
5. Validate every participating owner and invariant against that same state basis.
6. Commit all affected authoritative owners atomically, recording one Transaction/Commit and before/after references.
7. Record outcome/history. Failed or deferred attempts do not mutate authoritative state. Indeterminate commit remains frozen until authoritative evidence resolves it.
8. A retry preserves request semantics and identity; it must not duplicate committed effects. Process-level failure does not undo earlier successful operation commits.

This is a mapping of approved AUD-087–089 semantics, not a proposed new schema. D8–D10 coordinate multiple underlying requests; they do not own material or energy ledgers and do not introduce process-wide atomicity.

## 5. M1 founder manifest checklist

The founder is fully formed at T0. Its declared initial contents may be seeded without simulating prehistory. Every change after T0 uses ordinary operations and AUD-089 commits. The manifest is profile-specific, finite, versioned and provenance-bearing; it is not a universal cell template.

| Manifest section | Minimum declaration | M1 disposition now |
|---|---|---|
| Identity/provenance | Run/profile/schema versions, founder identity, initialization event, T0 boundary, source and provenance for every seeded state | Required schema fields; actual run values not selected |
| Spatial placement | World/patch identity, continuous position, heading, explicit footprint, initial occupancy | Configuration owns initial placement; organism owns live spatial state; environment maintains occupancy index |
| Environment | Finite single-layer patch set, boundary conditions, local glucose and approved aqueous chemically defined low-oxygen environment; explicit local source quantities | Environmental class approved; exact recipe/quantities and N/P/S source species open |
| Envelope | One selective cytoplasmic membrane; one external aggregate PG sacculus; condition, composition descriptor, capacity/headroom and owner | T0 seed permitted; exact membrane chemistry and membrane/PG renewal routes open |
| PG chemotype | AUD-126 approved L. lactis-like reference: GlcNAc–MurNAc; L-Ala–γ-D-Glu–L-Lys–D-Ala–D-Ala; D-Asp bridge on L-Lys³; D-Asp→D-Asn amidation variable | Aggregate PG representation approved by AUD-129; no source, precursor supply or assembly machinery is presumed |
| Internal functional pools | Explicit R1–R10 quantities and quantity bases; only profile-required pools populated | R1 water ownership approved (AUD-122); all founder quantities and other pool values open |
| Acquired material | One organism-owned acquired-material inventory, distinct from R-pools and structures | Required by AUD-096; actual inventory owner/runtime missing |
| Energy | Initial ATP reserve, quantity basis, provenance, reserve floor/first-operation feasibility; separate any other modeled stores | ATP is sole spendable energy ledger; actual reserve and operational ledger open |
| Metabolic capability | Glucose entry realizer, homolactic conversion machinery, redox/cofactor state, lactate disposition machinery/capacity | May be T0-seeded; D1 is already defined as selective passive glucose uptake to R6 (equal local transfer, ATP delta 0, no conversion). Transporter realizer/traits, gradient basis, capacity/kinetics, quantities, full D2 co-inputs and lactate handling remain blockers |
| Water/osmotic capability | Membrane permeability and initial water/solute state; R1 and patch water ownership | Passive exchange contract specified under AUD-124; quantitative osmotic/flux law and mechanical coupling open |
| PG/membrane/machinery assembly | Aggregate precursor pools, reusable carrier states where required, assembly/repair/turnover capabilities and energy prerequisites | T0 machinery can be seeded; post-t0 supply and renewal are not closed |
| Information/expression | Information payload, physical carrier, expression/translation machinery, already expressed essential proteins, integrity state | T0 seed permitted; copy chemistry and replacement routes open |
| Lifecycle/damage | Initial condition/damage state, capacity/headroom, explicit loss/repair/replacement semantics | Contracts specified; profile-specific maintenance route remains open |
| Optional/M2 | Reproduction, offspring establishment and any D10 growth machinery/state | M2-deferred; not required for M1 baseline viability |

### Founder classification rules

Every manifest entry must carry exactly one primary disposition:
- **T0-SEED** — present and functional at initialization with declared amount/condition/provenance/owner.
- **POST-T0** — future change or renewal requires an ordinary operation and commit.
- **M2-DEFERRED** — excluded from M1 viability requirements.
- **OPEN-BLOCKER** — required route is not yet fully supported.
- **NOT-ENABLED** — intentionally excluded from this M1 profile.

Unknown must remain distinct from absent and zero. A founder-seeded capability does not prove that the capability can be renewed. Do not use a future D6/D7 product to satisfy a T0 prerequisite unless an independently seeded precursor/realizer route exists.

## 6. Integrated M1 capability and continuity ledger

| Essential function | T0 seed that may be declared | First post-t0 continuity requirement | Blocking closure |
|---|---|---|---|
| Boundary/internal organization | Intact membrane, PG, aqueous state and compatible initial condition | Passive water exchange; integrity maintenance; repair/replacement/loss accounting | Quantitative water mechanics, membrane lipid supply/insertion and PG precursor/assembly routes |
| Material acquisition | Functional glucose transporter and finite local glucose | D1 selective passive uptake: equal local patch glucose debit / organism R6 credit, ATP delta 0, no conversion; D2 begins at R6 | Molecular transporter realizer/traits, glucose-specific gradient basis, kinetics/capacity and organism-owned R6 runtime; D1 is not an unresolved choice among PTS/PMF routes in this approved M1 definition |
| Energy capture/use | Functional homolactic machinery, cofactors and finite ATP reserve | D2 conversion with complete material/cofactor/ATP disposition | Full D2 co-inputs, ATP ledger, reserve floor and operational feasibility |
| Product handling | Initial lactate capacity and export/retention machinery if declared | Explicit lactate retention or local export; pH/capacity consequences | Export mechanism, coupling, capacity and pH model |
| Structural integrity | Functional aggregate PG and membrane plus machinery | Target-specific precursor production, assembly/insertion, remodeling, repair and loss | No complete post-t0 PG/membrane renewal route |
| Information/expression | Information payload/carrier, expression machinery and essential expressed proteins | Integrity maintenance and ordinary replacement of lost machinery | No complete information/expression/machinery replacement route |
| Damage control/renewal | Initial functional damage-control capability | D8-coordinated maintenance composed of individually committed operations | No target-specific D8 maintenance route yet proven |

**M1 is not viable yet.** The founder can be specified as a fully formed initial state, but no enabled post-t0 maintenance route has been demonstrated end-to-end.

## 7. First vertical-slice gate

A candidate operation is eligible for the first executable slice only when its source, target, realizer, typed material effects, ATP/cofactor effects, spatial scope, phase-volume disposition, failure semantics and AUD-089 commit are all specified.

Current candidate order remains:
1. Initialize declared founder and finite single-layer environment.
2. Commit the already-defined D1 selective passive glucose-uptake operation once its quantitative feasibility inputs and organism-owned R6 state are implemented.
3. Commit homolactic conversion at an explicit D2 boundary.
4. Retain or export lactate explicitly.
5. Attempt D8-coordinated maintenance only after one target-specific maintenance route closes.

No transporter, coefficient, ATP reserve, precursor route or missing effect is selected by this checklist. If no candidate operation passes the gate, implementation remains blocked rather than inventing a mechanism.

## 8. CI observability update

Latest observed push run during this pass: GitHub Actions run **47378678381** (run #1255, push on `implementation/step-0-foundation`, commit `001e64d7b61436c2771646e5add332c3bcb47f12`). Both jobs are reported failed:
- Rust engine
- GUI typecheck and build

The jobs endpoint returned no step records and no log URL. Therefore the failure cause is **undetermined**; it is not evidence of a Rust code failure, GUI code failure, or even that the requested commands started. The current state remains CI-unobservable, not passing.

## 9. Work completed and next closure tasks

Completed in this pass:
- Source module inventory reconfirmed: `configuration`, `environment`, `identity`, `material`, `quantity`; no operation/transaction runtime module exported.
- Canonical record-to-code gaps separated from existing ID wrappers.
- State ownership boundaries mapped without creating parallel ledgers.
- Founder manifest expanded with current approved AUD-122/126/128/129/130 decisions.
- CI failure evidence refreshed and classified as undiagnosed/unobservable.

Still required:
1. Locate and cross-reference the complete canonical Step 7.3.6 schemas and all supporting AUD-087–089 details against this trace.
2. Resolve remaining ID/record gaps only within the existing approved schema.
3. Close the founder's first feasible post-t0 operation, including ATP reserve and all co-inputs.
4. Close at least one post-t0 structural maintenance route before any M1 viability claim.
5. Restore CI logs/step observability and run actual checks.
6. Reconcile the Cycle 3 companion record, roadmap, decision register and governance board.

**Non-claims:** no source-code implementation; no runtime transaction engine; no executed biological operation; no quantitative recipe, coefficient or ATP reserve; no completed maintenance route; no M1 viability; no M2 reproduction.


## 10. Canonical Step 7.3.6 schema cross-reference (board verification, 2026-12-04)

The reconstructed canonical schema card `shape:recovered-step7-3-6` on board page **14.1–14.3 — Core Data Contracts & Entity Schemas** was located and read. It specifies:

- **ProcessDefinition / legacy ProcessInstance:** reusable scheduling/activation definition and per-owner lifecycle instance, with exact definition/version, owner, status, activation/timing/progress, priority/concurrency context and targets. Process state is not transformation state.
- **Request / evaluation:** request identity, proposer/owner, targets, requested operation/version and source snapshot; evaluation pins the exact definition/version, request, run, immutable snapshot, model/parameter versions, feasibility, proposed extent/rate and explicit rejection/deferral reasons. Evaluation is read-only and does not reserve/debit inventory.
- **Transaction:** causal request/evaluation references, exact rule versions, participating owners, input/output quantities, material/ATP effects, affected entities, commit status and event references. It records actual committed outcome, not a proposal.
- **Atomicity:** all participating owners validate against one consistent snapshot; commit is atomic across affected domains; failure leaves no partial material, ATP, structure, occupancy or lifecycle effects; retries are idempotent.
- **Evolution:** definition versions are immutable; mutations create provenance-linked versions; historical process/transaction records retain the exact version executed.

### Later AUD-078–089 reconciliation controls the naming and granularity

The older Step 7.3.6 card is a reconstructed schema baseline, not an alternative authority where later approved decisions refined it. A separate D1 definition card on page 14.4–14.5 establishes the selected initial-profile transport strategy as selective passive glucose uptake (environmental glucose → R6; equal transfer; ATP delta 0; no conversion); transporter traits, gradient basis, kinetics and quantities remain unresolved. Apply these reconciliations:

1. Legacy **ProcessInstance** maps to canonical **ProcessExecution**; preserve the ProcessDefinition → ProcessExecution → ExecutionAttempt hierarchy.
2. The operation path is **OperationRequest → OperationExecution → Transaction/Commit**. The older TransformationEvaluation content is evaluation detail owned by OperationExecution, not a competing independent transaction path.
3. Exactly one successful Transaction/Commit per OperationRequest, containing every authoritative effect of that operation and exactly one authorizing request. D8–D10 coordinate multiple operation requests/transactions; no process-wide atomicity.
4. Each successful transaction stores both authoritative `state_basis_ref` and `resulting_state_ref`; commit evidence, not a proposal or incomplete history, establishes success.
5. AUD-087 outcomes and AUD-088 indeterminate/retry reconciliation govern request disposition. An Indeterminate request remains frozen until authoritative commit evidence resolves it; a proven no-commit retry preserves request semantics/identity and creates a new attempt/execution linkage as approved.

The board's AUD-089 contract card `shape:audit-089-transaction-record-contract` on page **14.4–14.5 — Transformations & Processes** confirms the three primary records and append-only history. The canonical records have therefore been located and cross-referenced; remaining work is a finer field-by-field schema-to-Rust map, not schema discovery.

**WP1 status:** canonical schema discovery complete; field-level implementation mapping remains in progress. No new transaction architecture is proposed.


## 11. BCC30 first-operation manifest cross-reference (2026-12-04)

[BCC30](BALANCED-CLOSURE-CYCLE-30-T0-FIRST-OPERATION-FEASIBILITY.md) turns the founder-manifest categories in §§5–7 into the ordered D1/D2 feasibility gate. D1's designated first-operation status is inherited from BCC3, not newly selected. The profile-specific manifest still lacks actual finite quantities/condition values, a fully declared D1 realizer and gradient/capacity basis, and the executable organism-owned R6/transaction state. D2 separately requires complete co-input/cofactor/product disposition and an authoritative ATP reserve/ledger. This cross-reference does not populate unknown founder values or mark any route/acceptance case complete.


## 11. BCC31 founder manifest field-to-gate cross-reference (2026-12-04)

[BCC31](BALANCED-CLOSURE-CYCLE-31-T0-FOUNDER-MANIFEST-FIELD-AUDIT.md) converts the founder checklist in §5 into a field-to-implementation/gate audit. The checklist remains the governing domain inventory; it is not a populated manifest. Step 0.1 configuration owns versioned run/profile/environment pins, finite world and patch-local inventory, catalog/composition representation, environmental conditions and initial-placement configuration. It does not own live founder biology. R1–R10, organism-acquired materials, ATP reserve/ledger, aggregate membrane/PG/machinery, information payload/carrier and functioning realizer state require a future single authoritative organism-state owner. D1/D2 execution and D8 maintenance are post-T0 operations under BCC21/AUD-089, not static manifest fields.

No founder quantities, source recipe, ATP reserve, transporter, enzyme inventory or biochemical route is inferred. D1/D2 remain blocked by the BCC30 prerequisites. No M1 viability or checklist completion is claimed.

## 12. BCC32 minimum founder-state ownership cross-reference (2026-12-04)

[BCC32](BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) defines one authoritative organism state root for aggregate biological state and separates it from Environment's patch inventories and occupancy projection. The root owns profile-required R1–R10 pools, distinct acquired-material state only when an approved operation needs it, one ATP reserve, aggregate structures/machinery, opaque information, condition and authoritative spatial state. D1's environmental glucose transfer credits R6 directly, not a shadow acquired-material balance. T0 initialization is staged/all-or-none and creates no biological effects; post-T0 changes use ordinary BCC21/AUD-089 operations. This contract adds no founder values or runtime implementation.

## BCC34 — Independent schema domains and founder manifest — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. The founder manifest is reconciled with BCC31/BCC3 and BCC30 first-operation gates. Schema pins are independent; RunConfiguration retains environment schema only. Reuse typed OrganismId, World, OrganismSpatialState, SpatialOccupancy, MaterialQuantity and existing configuration pins. R1 water and D1-to-R6 glucose mappings are grounded; do not invent remaining R-pool identities or common units. Founder state, initializer, coordinator and snapshot integration remain unimplemented.


BCC34 SOURCE IMPLEMENTATION UPDATE — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Initial Rust correction now separates `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` from `SIMULATION_SNAPSHOT_SCHEMA_VERSION`; `SimulationConfig` validates the former, snapshot initialization/restore validate the latter, and `RunConfiguration::environment_schema_version()` retains only the environment pin. Restore now checks run/environment pin agreement without equating it to snapshot schema. Regression test explicitly retains a supported snapshot schema while testing a mismatched environment pin. CI push run #47456169145 was queued for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`; outcome pending and no tests are claimed passed. Founder R1–R10 type/basis trace and biological state/initializer remain open. This supersedes any earlier BCC34 note saying no source changes; no checklist completion or M1 viability status changes.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


BCC34 RESOURCE IDENTITY CROSSWALK CORRECTION — 2026-12-04
Direct read-back of the authoritative Materials — Resource Families & Accounting board card closes the R1–R10 functional identity mapping. R1 water; R2 amino-acid building blocks; R3 functional proteins; R4 lipid precursors; R5 functional lipids; R6 usable carbohydrates; R7 stored carbohydrates; R8 structural carbohydrates; R9 information-material precursors; R10 heritable information-bearing material/state. ATP remains separate. BCC25's proteinogenic L-amino-acid demand is input demand for R3 machinery and is supplied by R2; it does not redefine R3. R6 and R7 are distinct; R8 is not automatically PG; R9 precursors and R10 physical carrier remain distinct from opaque heritable information content. Functional identities are closed; exact profile-specific quantity bases, typed representations and present/absent/unresolved field semantics remain open. Canonical detail: BCC34 §4.1. This corrects earlier BCC34 synchronization notes that said the remaining pool identities still required source tracing.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.


BCC35 CI FOLLOW-UP — 2026-12-04: Push run #47457271047, triggered by the new organism resource/ATP module and lib export, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began are unknown; no passing test/build or source defect is established. CI observability remains blocked. Canonical BCC35 record §9. No checklist completion or M1 viability status change.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.


BCC36 CI FOLLOW-UP — 2026-12-04: Push run #47457612392, triggered by the OrganismResourceState aggregate/ownership implementation, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began remain unknown; no passing test/build or source defect established. CI observability remains blocked. Canonical BCC36 §6. No checklist completion or M1 viability status change.
