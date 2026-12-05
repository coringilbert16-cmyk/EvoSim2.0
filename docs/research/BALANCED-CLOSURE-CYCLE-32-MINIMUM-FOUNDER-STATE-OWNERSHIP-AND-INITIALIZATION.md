# BCC32 — Minimum aggregate founder-state ownership and initialization contract

**Date:** 2026-12-04  
**Status:** Architectural contract closure; no executable organism runtime or biological values are introduced.  
**Authority:** Live governance board, Step 7.3.6/AUD-087–089, BCC3 founder bootstrap, BCC21 shared coordinator, BCC30 first-operation gate, BCC31 manifest audit, and the Development Checklist (sole roadmap).

## 1. Purpose and result

BCC31 established that Step 0.1 configuration can describe the finite environment but does not create an authoritative organism. BCC32 closes the next architectural question: what is the smallest single owner of founder biology, how is it initialized, and how does it remain consistent with Environment without duplicating inventories?

**Decision:** one authoritative organism-domain state root per organism, owned by the simulation state domain and initialized from the profile's founder seed declaration. The organism state owns biological quantities, structures, machinery, information and its authoritative spatial record. Environment continues to own patch inventories, conditions, boundaries and the occupancy projection. A shared simulation coordinator is the only component permitted to commit effects spanning those owners.

This is a state-ownership contract, not a molecular cell model, a second configuration schema, or a claim that the types/runtime exist.

## 2. Source-verified current baseline

The active Rust core currently exports configuration, environment, identity, material and quantity.

- SimulationState currently owns run/configuration, World and tick; step() only increments the tick. SimulationSnapshot persists/restores those same domains.
- Typed OrganismId, StructureId, GenomeId, CapabilityId, request/evaluation/transaction/event IDs already exist.
- World owns finite patches and their MaterialInventoryEntry values.
- OrganismSpatialState groups position, heading and explicit footprint. SpatialOccupancy is an Environment-owned projection for collision/occupancy validation, not the authoritative biological/location record.
- MaterialDefinition/MaterialQuantity and SI quantity primitives exist. They do not define organism resource ledgers or biochemical conversions.
- No organism state root, organism-owned resource/ATP ledger, structure/machinery/information state, founder initializer, operation coordinator or biological process executor is implemented.

Adding founder biology is a later runtime/schema milestone, not a Step 0.1 environment-schema patch. Snapshot/schema evolution must account for the new state when implementation begins.

## 3. Minimum authoritative organism state

The conceptual state root has exactly these aggregate domains. This is the complete ownership boundary for M1 initialization; each domain may be internally compact and profile-defined.

| Aggregate domain | Sole authoritative owner | Minimum content | Explicit exclusions |
|---|---|---|---|
| Identity and provenance | Organism state root | Organism ID, founder/run linkage, seed/profile provenance and initialization identity | No inferred identity from position or display name |
| Spatial state | Organism | Position, heading and explicit footprint via existing OrganismSpatialState | No inferred footprint, body shape, movement law or occupancy map |
| Internal resource pools | Organism | Profile-required R1–R10 aggregate pool records with typed identity, quantity basis, amount/status and provenance | No individual molecular species unless a closed operation requires them; no duplicate material inventory |
| Acquired material inventory | Organism | Only separately owned acquired material not already represented by an R-pool or structure-owned composition; D1 glucose destination is the approved R6 owner | No duplicate copy of the same amount in acquired inventory and R6 |
| ATP reserve | Organism | One finite ATP reserve/ledger with quantity basis, amount, provenance and any approved reserve/capacity semantics | No second ATP balance; no PMF/PEP/UTP/NAD(P)(H) relabeled as ATP |
| Structures | Organism | Aggregate membrane and PG structures, with identity/version, composition descriptor, condition/capacity and provenance as required | No spatial molecule coordinates or individual lipid/protein records |
| Machinery and realizers | Organism | Aggregate essential machinery/realizer classes, functional condition, capacity/ownership and composition reference sufficient for enabled operations | No bare capability flags; no individual protein/peptide inventory by default |
| Information | Organism | Opaque heritable information payload reference/state and separately typed carrier/maintenance state where required | No assumed sequence-level genome model or implicit expression |
| Biological condition/lifecycle | Organism | Viability/condition and damage/loss state needed to gate operations and maintenance | No scheduler or process timing embedded in biological condition |

### 3.1 Resource accounting and no duplicate ledgers

- R1–R10 remain aggregate resource classes under their existing scientific definitions; BCC32 does not redefine their chemistry or assign new membership.
- A material quantity has one authoritative current owner. Patch inventory, organism R-pool, acquired-material amount and structure-owned constituent amount are not four views that can all be independently debited.
- D1's approved environmental glucose transfer credits the designated organism-owned R6 destination by the same compatible amount debited from the exact local patch. It is not also credited to a parallel generic acquired-material balance.
- If an operation needs an acquired-material intermediate distinct from R6, its type and transfer/consumption boundary must be specified in that operation's approved contract before implementation; do not add a speculative shadow pool now.
- Structure-owned composition is part of the structure's state and is not simultaneously counted as free internal pool stock. Any recoverable constituent transfer must be an explicit operation.
- ATP has one authoritative owner and ledger. The amount/basis and exact transaction effects must be supplied by the selected profile/operation contract; BCC32 assigns no numeric reserve or energetic calibration.
- Unknown required state remains unresolved and blocks the relevant operation. It is never initialized as zero or silently omitted.

## 4. Initialization contract

Initialization consumes, rather than copies, the already-authoritative inputs:

1. **Run/configuration pins:** existing immutable RunConfiguration and EnvironmentConfiguration identify the exact run, profile, environment, schema/model/catalog versions and finite World.
2. **Founder seed declaration:** one profile-specific declaration identifies each organism, initial spatial state, required aggregate biological state, finite quantities, composition references, condition and provenance. It is not a second copy of the environment or a parallel material ledger.
3. **Validation:** validate all IDs/references/versions, quantity bases and nonnegative finite amounts; require a unique owner for each quantity; ensure every footprint patch exists; ensure the occupancy projection can register the founder without collision; and reject unresolved required state for any operation declared enabled at T0.
4. **Materialization:** create one authoritative organism state root per founder. Preserve typed pool, ATP, structure, machinery, information and condition state exactly as declared. No reactions, uptake, equilibration, repair, hidden synthesis or energy generation occur during initialization.
5. **Occupancy projection:** register the organism's validated spatial state in Environment's SpatialOccupancy. The projection does not become a second owner of the organism's location.
6. **T0 readiness report:** report each required operation gate as satisfied, blocked or unresolved with explicit reasons. Passing initialization means only that the declared state is internally consistent and its declared initial gates are met; it does not mean the organism is viable or has executed a transaction.

Initialization must be all-or-none. If any founder, required reference, spatial registration or ownership validation fails, no partially initialized run is published. The eventual implementation must stage/validate all founders and occupancy registrations before publishing the initialized state.

## 5. T0 and post-T0 boundary

| State/effect | Permitted at T0 | Required after T0 |
|---|---|---|
| Founder identity, initial structures, machinery and information | May be seeded as a fully formed finite founder with provenance | Must be maintained/replaced through ordinary operations |
| Internal pools and ATP | May be seeded with explicit finite quantities and one owner | Every change requires a complete accounted operation/transaction |
| Environmental material and conditions | Supplied by immutable environment configuration | Changes only through approved environmental or cross-owner operations |
| Spatial position/heading/footprint | Declared in founder seed and validated against World | Movement/location changes through approved spatial operations; occupancy projection updated consistently |
| D1 glucose acquisition | No pre-credit unless the founder seed explicitly contains the pool amount under its proper owner | Patch debit and equal R6 credit in one atomic transaction |
| D2 conversion and ATP yield | No post hoc credit at T0 | Only through complete D2 transaction with all co-inputs, products and ATP effects |
| Repair, replacement and renewal | Initial functional machinery may be seeded | At least one essential machinery class and relevant structures must be renewed by ordinary post-T0 operations for M1 continuity |
| Reproduction | Not required | M2 only |

No T0 seed is exempt from finite accounting. Seeding a functioning realizer is allowed; treating its future outputs as already available is not.

## 6. D1/D2 readiness gates using the same owner model

### D1 — selective passive glucose uptake

- Environment owns the finite glucose inventory in the exact local patch.
- Organism owns its selective boundary/entry realizer, initial spatial state and R6 destination.
- The evaluator reads both owners from one consistent snapshot.
- The transaction debits the patch inventory and credits R6 equally, with no chemical conversion and direct ATP delta exactly zero.
- Gradient/physical-feasibility basis and capacity must be declared and supported; no transporter identity or kinetic law is inferred.
- Stale source/destination/realizer/occupancy state rejects the plan without partial effects; retry cannot duplicate a committed transfer.

### D2 — homolactic conversion

- Organism owns acquired R6, the seeded homolactic realizer, ATP reserve, required co-input/cofactor pools and explicit product/residual destinations.
- D2 is independently gated; D1 success does not imply D2 feasibility.
- All material/cofactor/ATP effects are prepared and committed together. The approved abstract net +2 ATP/glucose-equivalent effect is applied exactly once only when the full route contract is satisfied.
- Lactate must be retained in an owned destination or exported through a separately supported D3; it cannot disappear.

### M1 continuity

The state root must also support a target-specific D8-coordinated maintenance sequence. D8 owns coordination only. Child operations debit finite resources and energy, update the authoritative structure/machinery owners atomically, and retain causal history. The seeded expression/production realizer's own continuity/renewal remains explicit; no permanent free machinery assumption.

## 7. Snapshot, commit and history requirements

- SimulationState is the aggregate state container, not a biological ledger owner separate from Organism.
- SimulationSnapshot must include all authoritative organism roots and the matching Environment occupancy projection (or a deterministically reconstructible projection with verified consistency); restore must reject duplicate IDs, dangling references, owner conflicts, invalid footprints and inconsistent occupancy.
- Schema versioning must be advanced compatibly when the new persisted domain is introduced. No silent restore of an old schema into a new biological state.
- Operation evaluation is read-only. The shared BCC21/AUD-089 coordinator stages effects across Environment and Organism owners, revalidates against current authoritative state and commits all or none.
- Each successful operation has exactly one Transaction/Commit with one authorizing OperationRequest, before/after state references and append-only causal event history. D8 does not create a second process-wide atomic transaction.
- No direct mutation shortcut in D1/D2 or organism methods may bypass the coordinator.

## 8. Minimal acceptance contract (specification only)

| ID | Case | Required result |
|---|---|---|
| BCC32-INIT-01 | Valid founder initialization | One organism root is materialized with declared state and correct run/profile provenance |
| BCC32-INIT-02 | Duplicate ownership | Duplicate ownership of one quantity across R-pool/acquired inventory/structure is rejected |
| BCC32-INIT-03 | Missing required state | Unresolved state required by an enabled T0 operation blocks initialization/readiness with a specific reason |
| BCC32-INIT-04 | Spatial reference | Missing patch, invalid footprint or occupancy collision rejects initialization with no partial founder registration |
| BCC32-INIT-05 | Finite state | Negative/nonfinite/invalid-basis quantities or invalid references reject initialization |
| BCC32-INIT-06 | T0 no hidden effects | Initialization creates no reaction, uptake, ATP yield, synthesis, repair or environmental redistribution |
| BCC32-SNAP-01 | Snapshot/restore | Organism state and occupancy restore consistently; invalid/dangling/duplicate state rejects restore |
| BCC32-D1-01 | Owner-correct D1 | One commit debits local patch and credits R6 equally; no second acquired-material credit; ATP delta 0 |
| BCC32-D1-02 | D1 stale state | Changed relevant state rejects without partial effects |
| BCC32-D2-01 | Owner-correct D2 | Complete material/cofactor/product and ATP effects commit once under one transaction |
| BCC32-MAINT-01 | Post-T0 renewal | A finite, ordinary child operation renews an essential machinery class; no D8-created resources |
| BCC32-TRACE-01 | Provenance | Founder seed, request, evaluation, transaction and resulting state remain traceable |

These are acceptance specifications, not executed tests. They do not select numeric quantities, chemistry, route coefficients or kinetic parameters.

## 9. Nine-workstream impact

| Workstream | Contract contribution | Remaining closure |
|---|---|---|
| W1 Environment/world | Environment owns patches, inventories, conditions and occupancy projection | Profile source values/provenance and end-to-end atomic occupancy integration |
| W2 Material economy | One owner per material quantity; R6 is D1 destination | R-pool definitions/composition and D4–D7 acquisition/processing/precursor routes |
| W3 Energy | One organism ATP owner, distinct from other energy carriers | ATP reserve amount/basis, reserve semantics and complete operation energy ledger |
| W4 Structures | Aggregate structure owners with condition/composition references | Membrane/PG assembly, repair and renewal routes |
| W5 Information/expression | Opaque information and aggregate machinery/realizer owners | R9 conditional needs, expression production inputs/outputs and FM-11 self-renewal |
| W6 Transformations | All biological changes use the shared request/evaluation/transaction path | D1/D2 executable effects and D3–D7 route closure |
| W7 Lifecycle | Condition/damage state is organism-owned; D8 coordinates child operations | Viable maintenance continuity and recovery/loss execution |
| W8 Spatial | Organism owns location; Environment owns occupancy projection | Atomic cross-owner movement and local access effects |
| W9 Runtime/validation | Initialization/snapshot/readiness/commit acceptance contracts identified | Runtime modules, state history, scheduler, CI observability and executed tests |

## 10. Disposition

**Closed by BCC32:** the minimum organism state ownership boundary; no-duplicate-ledger rule; environment/organism spatial ownership; T0 materialization and all-or-none initialization semantics; T0/post-T0 boundary; D1/D2 mapping to the same state owners; snapshot/restore and transaction-history requirements; and a compact acceptance specification across all nine workstreams.

**Still open:** actual profile-specific founder values; exact R1–R10 definitions/field types where not already canonically specified; full material ownership taxonomy for any operation-specific intermediates; executable Rust state types and initialization; snapshot schema migration; operation coordinator; D1/D2 routes and quantitative feasibility; post-T0 maintenance route; CI diagnosis and executed tests.

**Next implementation bridge:** map this contract to the existing Rust types and canonical Step 7.3.6 schemas, identify the minimum new types/modules and schema-version implications, then implement only the state root/initializer scaffolding once the exact fields are traceable. Do not implement biochemical behavior or select founder values in that pass.

No Development Checklist item is marked complete. No M1 viability, executable biological process, passing CI or executed acceptance test is claimed.
