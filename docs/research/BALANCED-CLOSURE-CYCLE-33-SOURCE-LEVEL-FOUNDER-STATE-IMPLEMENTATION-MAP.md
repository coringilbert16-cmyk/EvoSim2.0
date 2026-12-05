# BCC33 — Source-level founder-state implementation map

**Date:** 2026-12-04  
**Status:** Source audit and implementation-boundary closure; no Rust source changes in this cycle.  
**Authority:** BCC32, BCC21/AUD-089, BCC31, Step 0.1 contracts, Development Checklist and live governance board.

## 1. Purpose

Translate BCC32's minimum aggregate founder-state contract into the smallest source-level implementation plan. This pass identifies what can be reused, what is missing, where it belongs, and which decisions must remain open before writing state types.

**Result:** the existing kernel provides reusable identity, world, material quantity and spatial primitives, but no organism-domain state or founder initialization. The correct next implementation is a small organism state module plus an all-or-none initializer integrated into SimulationState. Do not add biochemical process behavior, a duplicate material catalog, or guessed biological fields.

## 2. Verified current source baseline

Audited on `implementation/step-0-foundation`:

- `crates/evosim-core/src/lib.rs`: exports configuration/environment/identity/material/quantity; `SimulationState<P>` owns run pins, environment configuration, `World`, and tick; `step()` only increments tick; `SimulationSnapshot<P>` stores/restores those domains.
- `identity.rs`: existing opaque typed IDs include `RunId`, `OrganismId`, `GenomeId`, `GenomeVersionId`, `CapabilityId`, `StructureId`, `SnapshotId`, `RequestId`, `EvaluationId`, `TransactionId` and `EventId`. Their constructors validate nonblank representation only; they do not allocate IDs or enforce domain-wide uniqueness.
- `environment.rs`: `World` owns the finite patch set and provides `patch_at`; `OrganismSpatialState` already groups position, heading and explicit footprint; `SpatialOccupancy::register` validates world identity, duplicate organism ID, extant footprint patches and collisions before mutating its own projection. It is an Environment-owned occupancy index, not an authoritative organism record.
- `material.rs`: `MaterialInventoryEntry` is a typed material ID/version plus `MaterialQuantity`; it does not mutate an inventory or perform transfers.
- `quantity.rs`: SI wrappers and `MaterialQuantity::{Amount,Mass,Count}` provide nonnegative finite construction and checked compatible-basis arithmetic.
- `configuration.rs`: `EnvironmentConfiguration` already retains version-pinned world/configuration and patch inventory status/provenance. `RunConfiguration` pins run, seed, configuration, model/catalog, schema and profile. Neither defines founder biological state.

No organism root, internal resource ledger, ATP reserve, aggregate structure/machinery/information state, founder seed declaration/initializer, or shared operation coordinator exists in the audited kernel.

## 3. Reuse map — avoid rebuilding existing primitives

| BCC32 need | Reuse as-is | Boundary |
|---|---|---|
| Organism identity | `identity::OrganismId` | Caller/profile supplies IDs; uniqueness validated by initializer |
| Run/profile provenance | `RunConfiguration` accessors | Founder state references run/profile pins; must not copy/redefine all run configuration |
| Spatial state | `environment::OrganismSpatialState` | Organism owns authoritative value |
| World/patch validation | `environment::World::patch_at`, `World::id` | Finite world remains Environment-owned |
| Occupancy projection | `environment::SpatialOccupancy` | Register only after full staged validation; its registration is individually atomic, not a multi-founder transaction |
| Material quantity | `material::MaterialInventoryEntry`, `quantity::MaterialQuantity` | Reuse only where material identity is defined; no duplicate R-pool shadow copy |
| Quantity validation | SI wrappers and checked arithmetic | Do not create a second generic unit system |
| Structure/genome/capability identifiers | Existing typed IDs | Do not create stringly typed identifiers |

## 4. Minimum new source boundary

The smallest likely source addition is one `organism` module, exported from `lib.rs`, containing the organism-domain state root and its internal aggregate subrecords. A separate initializer module is not yet justified; initialization can begin as a narrowly scoped constructor/builder associated with the simulation state or organism module, then split only if complexity warrants it.

Conceptual source boundary (names are provisional, not API approval):

- `OrganismState`: organism ID, run/profile provenance reference, authoritative `OrganismSpatialState`, and required aggregate biological state.
- `OrganismCollection` or a keyed collection in `SimulationState`: unique organism IDs and deterministic iteration/order policy. Exact collection type/order remains an implementation choice; avoid unordered iteration affecting reproducibility.
- Typed aggregate resource-pool record(s): only after canonical R1–R10 identities, quantity bases and unresolved/present semantics are traced to approved contracts. Do not encode R1–R10 as invented enum variants or assume one common unit.
- ATP reserve: do not alias ATP to a generic material pool until its typed identity, quantity basis and transaction accounting contract are closed.
- Aggregate structure/machinery/information/condition records: only the minimum typed references and state required by the approved founder manifest. No sequence model, molecular component lists, kinetic state or capability booleans standing in for functional realizers.
- Founder seed declaration: configuration input distinct from the live organism state. It should reference existing run/profile/world/catalog pins and declare finite founder-owned initial state, without duplicating environment inventory.

Do not create generic `AcquiredMaterialInventory` alongside R-pools by default. BCC32 assigns D1 glucose directly to organism R6; a separately owned intermediate is permitted only when a specific approved operation requires and defines it.

## 5. SimulationState integration

Current `SimulationState::initialize(config)` is infallible after `SimulationConfig::new` and has no founder input. Founder initialization changes that contract:

1. `SimulationConfig` continues to own immutable run/environment setup; it should not become a mutable biological state container.
2. Add a profile-specific founder-seed input at the run-initialization boundary. It must not silently synthesize founder values from the environment or PRNG seed.
3. Validate all founders against the same `World`, run/profile pins, typed references, quantity validity and unique ownership before publishing any state.
4. Stage a fresh `SpatialOccupancy` and register every founder into that temporary projection. A later registration failure discards the temporary projection and all staged organism states; do not partially mutate a live `SimulationState`.
5. Construct `SimulationState` only after every founder and projection validates. Initialization returns a typed error on failure; no partially initialized state escapes.
6. Store organism roots and occupancy as separate authoritative/projection fields. Expose read-only accessors initially; mutation remains unavailable until the BCC21/AUD-089 commit boundary exists.

The existing `SpatialOccupancy::register` validates one registration before mutating that occupancy object, but it does not make a sequence of registrations globally atomic. Staging a new occupancy value provides the multi-founder all-or-none boundary without changing its API.

## 6. Snapshot and schema-version implications

Current `STATE_SCHEMA_VERSION` is 1 and is also compared directly to `EnvironmentConfiguration::schema_version`; `RunConfiguration` copies that same schema version. This currently couples persisted simulation-state schema and environment-configuration schema.

Before organism roots are persisted, resolve this version-domain coupling explicitly. Prefer separate, clearly named version pins for the persisted simulation snapshot schema and environment configuration schema, with explicit compatibility checks. Do not simply increment the shared constant and accidentally require an environment configuration schema change for a state-only addition. The migration/compatibility policy must be documented before implementation.

Snapshot/restore additions must:

- Persist every authoritative organism root and the occupancy projection, or reconstruct the projection deterministically from organism-owned spatial states and validate exact consistency.
- Reject duplicate organism IDs, duplicate/invalid ownership, dangling world/profile/catalog references, absent footprint patches, spatial collisions, or a projection that disagrees with organism-owned location.
- Restore atomically; no partially restored organism collection/projection.
- Preserve existing run/configuration/engine pins and tick semantics.
- Include explicit tests for old/unsupported schema handling and the chosen compatibility policy.

No snapshot migration format or backwards-compatibility promise is selected in this source map.

## 7. Tests to add with the implementation

The following are implementation acceptance cases, not tests executed in BCC33:

| Test group | Minimum cases |
|---|---|
| State construction | valid aggregate root; invalid/blank identity; provenance mismatch |
| Founder validation | duplicate organism ID; profile/run mismatch; invalid typed references; unresolved required enabled state |
| Quantity ownership | invalid/nonfinite/negative amount rejected by existing wrappers; duplicate owner rejected; incompatible basis rejected; no shadow duplicate R6 |
| Spatial integration | absent patch; invalid footprint; duplicate footprint/organism registration; collision; multiple founders stage successfully |
| Atomic initialization | failure on later founder leaves no published state and no mutated original world/config |
| Snapshot/restore | round-trip organism roots and occupancy; reject duplicate IDs, dangling references, inconsistent occupancy and unsupported schema |
| No hidden biology | initialization leaves environment inventory, pools and ATP exactly as declared; no uptake, synthesis, reaction, repair or energy generation |

Do not assert D1/D2 execution, biochemical balances or M1 viability in this initializer test suite.

## 8. Nine-workstream impact

| Workstream | BCC33 implementation mapping | Still open |
|---|---|---|
| W1 Environment/world | Reuse World and SpatialOccupancy | Multi-founder staging, later cross-owner atomic occupancy updates |
| W2 Material economy | Reuse MaterialInventoryEntry/MaterialQuantity | Canonical R-pool identities, ownership map and route-specific intermediates |
| W3 Energy | Dedicated organism ATP owner boundary | ATP type/basis/reserve semantics and full energy ledger |
| W4 Structures | Aggregate organism-owned records | Approved minimal fields and structure renewal |
| W5 Information/expression | Existing GenomeId/GenomeVersionId can identify opaque information references | Payload/carrier state, expression and machinery continuity |
| W6 Transformations | Organism state will be a future transaction participant | BCC21 coordinator and D1/D2 complete effect plans |
| W7 Lifecycle | Condition/maintenance state belongs under organism root | Viability/damage/renewal semantics and D8 child operations |
| W8 Spatial | Reuse OrganismSpatialState + Environment projection | Atomic location/occupancy commit across owners |
| W9 Runtime/validation | Integrate initialization and snapshots in lib.rs | Deterministic runtime, event history, CI observability and execution |

## 9. Disposition and next action

**Closed by BCC33:** source reuse map; missing module boundary; initializer staging strategy; no-duplicate-owner constraint; snapshot requirements; and the schema-version coupling issue that must be resolved before persisted founder state is implemented.

**Not implemented:** no Rust source changed; no new organism type, initializer, state field, schema version, biological value, route, test or checklist completion is claimed. CI is not treated as passing.

**Next balanced closure pass:** resolve the version-domain contract and trace the exact minimum founder-seed fields against canonical Step 7.3.6/AUD-087–089 and R1–R10 records. Then implement only the approved structural types and all-or-none initialization scaffolding, with tests. Keep biological processes and transaction execution out of that implementation pass.


## 10. Source reconciliation supersession — BCC35–BCC37 (2026-12-04)

The source baseline and disposition above are historical and are superseded where they say no organism/founder modules exist or that implementation has not begun. Subsequent work changed the source:

- BCC34 separated environment-configuration and simulation-snapshot schema version domains in `lib.rs`.
- BCC35 added `organism.rs` primitives: `InternalResourceType`, `ResourcePoolContents`, `ResourcePoolState` and `AtpReserve`.
- BCC36 added `OrganismResourceState`, enforcing exactly one canonical R1–R10 pool record, one ATP reserve, and uniqueness of material ID/version ownership across those pools.
- The current `founder.rs` adds `FounderSeedEnvelope`, `FounderReadinessReport`, `FounderBatchAssessment` and `assess_founder_batch`. The seed envelope composes run/profile/organism identity, `OrganismSpatialState` and `OrganismResourceState`. Batch assessment validates run/profile pins, duplicate organism IDs and spatial registration against a cloned occupancy projection.

**Current implementation boundary:** this is partial organism-domain scaffolding, not a complete organism root or initializer. `assess_founder_batch` deliberately marks Structures, EssentialMachinery, HeritableInformationAndCarrier, and BiologicalCondition unresolved for every founder; `is_publishable()` therefore remains false. The cloned occupancy projection is used for validation only and is not published. No organism roots are inserted into `SimulationState`, no snapshot integration is present, and no biological process or transaction executes.

**Verification correction:** BCC35/BCC36 tests are authored but not verified. CI run #47457612392 reports both jobs failed with null step lists/log URLs; direct job-log retrieval returned `BlobNotFound`. This does not identify a source-code defect or prove that build/test commands ran. The current execution environment also lacks `rustc` and `cargo`; no independent Rust verification is available.

**Disposition:** BCC33's architectural mapping remains useful. Its statements that organism/founder source modules are absent, and its next-step sequencing before BCC34–BCC36, are historical only. Use BCC37 and the current source files as the present implementation baseline. No Step 0.1 checklist completion or M1 viability claim is made.


### BCC38 source follow-up — acquired-material owner (2026-12-04)

The founder envelope now composes `OrganismMaterialState`, not `OrganismResourceState` directly. `OrganismMaterialState` groups the R1–R10/ATP resource aggregate with one distinct `AcquiredMaterialInventory`; construction rejects duplicate material ID/version ownership between any R-pool and the acquired-material inventory. The acquired inventory distinguishes Present, ExplicitlyAbsent and Unresolved, rejects empty Present and duplicate entries, and retains each entry's catalog version and quantity basis. Founder readiness continues to block publication because acquired-material profile compatibility/provenance and the four structural/information/condition domains remain unresolved. No quantity, material identity or source provenance is selected.
