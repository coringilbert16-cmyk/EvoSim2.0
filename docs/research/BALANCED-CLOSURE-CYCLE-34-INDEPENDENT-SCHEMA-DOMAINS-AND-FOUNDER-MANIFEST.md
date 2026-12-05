# BCC34 — Independent schema domains and minimum founder manifest

**Date:** 2026-12-04  
**Status:** Contract-level closure plus initial Rust schema-separation implementation; CI jobs failed with unavailable diagnostics. Canonical R1–R10 identities source-traced. No biological values, routes or M1 completion claims.  
**Authority:** BCC32, BCC33, BCC31, BCC30, BCC25, BCC3 founder manifest, BCC21/AUD-087–089, Step 0.1 configuration contracts and the Development Checklist.  
**Branch:** `implementation/step-0-foundation`

## 1. Purpose and result

BCC34 closes the version-domain distinction needed before organism state is added to snapshots, and reconciles the minimum founder declaration against the canonical R1–R10 and T0/post-T0 requirements.

**Result:** environment-configuration schema and persisted simulation-snapshot schema are independent compatibility domains. The environment configuration owns its schema pin; the run configuration retains that environment pin; the snapshot owns its own schema pin. A snapshot schema change must not force an environment schema change, and vice versa.

The founder manifest is a profile-specific declaration of the minimum aggregate T0 state, not a new universal cell schema. The required domains are known, but exact R1–R10 typed records, quantities and several biological subfields remain open. No Rust types should yet invent those missing definitions.

## 2. Source-verified version coupling

The active branch source was inspected directly:

- `EnvironmentConfigurationMetadata` owns `schema_version: SchemaVersion`.
- `EnvironmentConfiguration::schema_version()` exposes that environment-configuration version.
- `RunConfiguration` copies the same environment schema version alongside configuration, model, catalog and profile pins; `matches_environment()` checks those pins.
- `lib.rs` declares `STATE_SCHEMA_VERSION = 1`.
- `SimulationConfig::new()` currently compares `EnvironmentConfiguration::schema_version()` directly to `STATE_SCHEMA_VERSION`.
- `SimulationState` and `SimulationSnapshot` both carry `schema_version`; restore checks that state version and also requires the run-configuration schema version to equal the snapshot schema version.

The defect is therefore not that the two fields happen to share the number 1. It is that one constant is used as the compatibility authority for two different record formats, and restore explicitly equates the environment pin with the snapshot pin.

The current snapshot is an in-memory typed clone/restore structure. No serialized migration format or backwards-compatibility promise was identified in the audited source. BCC34 does not invent one.

## 3. Independent version-domain contract

### 3.1 Ownership

| Version domain | Sole authority | What it versions | Must not version |
|---|---|---|---|
| Environment-configuration schema | `EnvironmentConfigurationMetadata` | Shape and interpretation of immutable environment configuration and its metadata | Organism runtime or snapshot record layout |
| Simulation-snapshot schema | `SimulationSnapshot` / `SimulationState` | Persisted simulation-state record layout, including later organism roots and state-owned projections | Environment configuration format merely because it is retained inside a snapshot |

`RunConfiguration` retains the environment-configuration schema pin because it already records which exact environment definition a run uses. It does not own or duplicate the snapshot schema version.

### 3.2 Required source-level correction

The implementation change, to be made in a later approved source pass, must:

1. Introduce separately named supported-version constants, e.g. `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` and `SIMULATION_SNAPSHOT_SCHEMA_VERSION`. Keep their values independently maintained.
2. Make `SimulationConfig::new()` validate the environment configuration against the environment-schema constant only.
3. Keep the snapshot/state version field and restore check tied only to the snapshot-schema constant.
4. Rename the `RunConfiguration` field/accessor from ambiguous `schema_version` to `environment_schema_version` (or an equally explicit name); retain its equality check against the retained `EnvironmentConfiguration`.
5. Remove the restore invariant that compares the run's environment-schema pin to the snapshot-schema version. Replace it with two independent checks: supported snapshot schema, and run/environment pin agreement.
6. Preserve exact configuration/model/catalog/profile pin validation and engine-version validation.
7. Add tests proving the domains vary independently.

The existing `SchemaVersion` value wrapper can be reused initially with semantically explicit field/accessor names and separate support constants. A second generic schema type hierarchy is not justified yet; introduce distinct nominal wrappers only if a later serialization/migration boundary demonstrates a concrete type-safety need.

### 3.3 Compatibility matrix

| Change | Environment schema pin | Snapshot schema pin | Expected compatibility |
|---|---:|---:|---|
| Environment configuration format changes only | Changes to its supported version | Unchanged | New environment format is validated independently; snapshot record version does not change solely for this reason |
| Snapshot gains organism roots or changes state-record layout | Unchanged | Changes to its supported version | Existing environment configuration remains valid under its own schema |
| Both record formats change | Changes | Changes | Both domains are independently checked |
| Run retains mismatched environment configuration pins | Any | Any | Reject restore/configuration validation |
| Unsupported snapshot schema | Any | Unsupported | Reject snapshot restore |
| Unsupported environment schema | Unsupported | Any | Reject run configuration before state initialization |

This contract establishes independent exact-version support, not automatic migration. Until a versioned serialized format and explicit migration specification exist, unsupported versions are rejected. No promise is made to migrate old snapshots.

### 3.4 Required regression tests

- Environment schema v1 with snapshot schema v1 is accepted when both are supported.
- A supported environment schema change does not require changing the snapshot schema constant.
- A snapshot schema change does not require changing the environment schema constant.
- Unsupported environment schema is rejected by run configuration validation.
- Unsupported snapshot schema is rejected by restore.
- RunConfiguration environment-schema pin mismatch against the retained EnvironmentConfiguration is rejected.
- Restore preserves engine/configuration/model/catalog/profile pins and tick.
- No test equates the two independent version values.

These are acceptance specifications; they have not been implemented or executed in BCC34.

## 4. Founder manifest: minimum logical sections

BCC31/BCC3 already define the required checklist. BCC34 does not create a parallel manifest or require every possible biological pool to be populated. A selected M1 profile must declare the following logical sections, with explicit provenance and present/explicitly-absent/unresolved distinctions wherever applicable.

| Logical section | Minimum declaration | Source-level disposition |
|---|---|---|
| Run/profile and founder identity | Existing run/profile/configuration/model/catalog pins; unique typed OrganismId; founder seed identity/provenance and T0 boundary | Reuse existing typed IDs and RunConfiguration; initialization identity/event linkage remains open |
| Spatial placement | Existing World reference; authoritative OrganismSpatialState (position, heading, explicit footprint); occupancy projection | Reuse existing spatial types; founder-to-occupancy staged initialization is not implemented |
| Internal aggregate pools | Only profile-required R1–R10 pools, each with canonical typed identity, quantity basis, amount/status, provenance and one owner | No complete R1–R10 runtime record exists; canonical functional identities are traced, while per-pool quantity bases and typed field semantics remain open |
| Separately acquired material | Only a distinct acquired amount required by an approved operation and not already represented by an R-pool or structure | Do not add a parallel generic inventory by default; D1 glucose is credited directly to R6 |
| ATP | One finite organism-owned ATP reserve/ledger and its approved quantity/accounting basis | ATP owner is specified conceptually; typed identity, basis, reserve/capacity semantics and runtime remain open |
| Structures | Aggregate membrane and PG state, identity/version, composition descriptor, condition/capacity and provenance required by the enabled profile | Aggregate representations/reference PG chemotype exist conceptually; complete founder runtime fields and membrane chemistry remain open |
| Machinery/realizers | Actual aggregate functional structures with identity, composition reference, owner, condition and capacity for each T0-enabled operation | No bare capability flags; no individual protein inventory; minimum composition and renewal routes remain open |
| Information | Opaque heritable payload reference/state; distinguish payload from physical R10 carrier and any separately required carrier-maintenance state | Opaque abstraction approved; exact payload/carrier state types and maintenance demand remain open |
| Biological condition/lifecycle | T0 condition, damage/loss state and only those gates needed to validate enabled operations | Exact condition model/fields remain open; future repair/renewal is an ordinary post-T0 operation |
| Enabled-operation gates | Explicit references to enabled D1/D2 and their T0 prerequisites; unresolved required gates block | Reuse BCC30/BCC21 contracts; do not duplicate process definitions or encode future products as T0 stock |

### 4.1 Canonical R1–R10 functional identities

The authoritative Materials — Resource Families & Accounting decision defines all ten internal functional identities. These are aggregate accounting categories, not individual molecules or a closed environmental inventory.

| Pool | Canonical functional identity | Founder-state interpretation |
|---|---|---|
| R1 | Water | Organism-owned functional water pool supporting reaction-medium and transport/processing functions |
| R2 | Amino-acid building blocks | Compatible amino-acid building-block pool supporting protein production |
| R3 | Functional proteins | Available functional protein material; once assembled into machinery/structures, composition belongs to the assembled structure rather than a duplicate free pool |
| R4 | Lipid precursors | Inputs for functional lipid production |
| R5 | Functional lipids | Boundary/membrane material and other configured lipid functions |
| R6 | Usable carbohydrates | Inputs to energy transformations and synthesis; D1's designated glucose-equivalent destination |
| R7 | Stored carbohydrates | Reserve material; mobilization into usable carbohydrate is not implied without a compatible operation |
| R8 | Structural carbohydrates | Structural-carbohydrate resource where required; it is not automatically peptidoglycan |
| R9 | Information-material precursors | Functional inputs for maintaining or copying heritable information-bearing material/state |
| R10 | Heritable information-bearing material/state | Physical material carrying finite heritable information; the abstract genome/information content remains distinct from its carrier |

**ATP is separate:** it is the single intracellular spendable energy currency, not an eleventh R-type and not a material pool.

**Demand clarification:** BCC25's symbolic proteinogenic L-amino-acid demand is the constituent demand for renewing selected R3 functional machinery. Those amino-acid building blocks are R2 inputs; the equation does not redefine R3 as an amino-acid pool.

**Ownership and conversion boundaries:**
- R1 is organism-owned; environmental water remains local environmental material. Passive exchange transfers equal compatible quantities between the local patch and R1.
- D1 transfers local environmental glucose to R6 with equal source debit and destination credit, no conversion, and direct ATP delta zero.
- R2 building blocks are not credited merely because a source contains nitrogen or amino-acid constituents; compatible acquisition/processing routes are required.
- R3/R5/R8 material incorporated into assembled structures is structure-owned and is no longer simultaneously available as free pool stock.
- R6 usable carbohydrate and R7 stored carbohydrate are distinct; storage does not imply mobilization.
- R8 is not a generic label for PG. PG retains its separately defined aggregate structure/chemotype and precursor/assembly requirements.
- R9 precursors and R10 carrier material are distinct from the abstract heritable information payload. Information copying is M2; R9 is a baseline M1 gate only if the selected carrier/maintenance design requires post-T0 material renewal.

**Still unresolved before Rust pool types are finalized:** exact quantity basis and typed quantity representation for each profile-enabled pool; exact material identities/composition for heterogeneous or profile-specific inputs; present/explicitly-absent/unresolved field representation for each pool; ATP identity/basis/reserve semantics; and the selected profile's actual finite quantities. Step 7.2 establishes the dimensional policy (molar amount where a defined compound supports it; explicit alternative bases for non-molecular/bulk materials) but leaves the exact basis for each R pool open. Do not assume all ten pools share one unit or one `MaterialQuantity` variant.

### 4.2 Explicit non-duplication rules

- Environment patch inventory, organism R-pools, separately acquired material and structure-owned composition are distinct owners, not shadow copies.
- D1 glucose has one destination owner: R6. Do not also credit a generic acquired-material balance.
- Structure-owned constituents are not simultaneously free-pool inventory.
- ATP is one ledger and is not interchangeable with PEP, PMF, UTP, NAD(P)H, acetyl-CoA or other cofactors.
- Information payload and physical R10 carrier are separate concepts.
- Unknown required state is unresolved and blocks the relevant operation; it is not zero or silently absent.

## 5. T0 versus post-T0 founder boundary

| At T0 | After T0 |
|---|---|
| Declare finite environment and founder identity/provenance | Changes require ordinary approved operations |
| Seed finite pools and one ATP reserve with explicit ownership | Every pool/ATP change is accounted and committed |
| Seed aggregate membrane/PG and functioning essential machinery/realizers with condition and provenance | Repair, replacement and renewal use ordinary operations |
| Seed opaque information payload and any required physical carrier | Integrity/maintenance changes are explicit operations |
| Declare initial spatial state and validate occupancy | Movement/location changes update authoritative organism state and occupancy consistently |
| Declare D1/D2 enabled gates and their prerequisites | D1/D2 evaluate read-only, revalidate and commit atomically under BCC21/AUD-089 |
| Declare initial condition/damage state | D8 coordinates; child operations own and commit actual repair/renewal effects |

Initialization performs validation and materialization only. It does not perform uptake, conversion, equilibration, synthesis, repair, energy generation or any other hidden biological effect. Multi-founder initialization stages every founder and a temporary occupancy projection, then publishes the state only after all validation succeeds.

## 6. Nine-workstream balanced impact

| Workstream | BCC34 closure | Still open |
|---|---|---|
| W1 Environment/world | Environment schema pin is independently owned; finite world and placement references reused | Complete profile inventory/provenance and dynamic occupancy effects |
| W2 Material economy | Pool ownership and no-duplicate rules reconciled to founder fields | Full R1–R10 typed definitions; D4/D5 sources and D6/D7 routes |
| W3 Energy | One ATP owner and independent schema treatment established | ATP type/basis/reserve and full energy ledger |
| W4 Structures/interfaces | Aggregate membrane/PG founder fields identified | Complete composition, renewal and repair routes |
| W5 Information/genetics | Payload/carrier distinction preserved | R10 carrier state and minimum expression-realizer composition/continuity |
| W6 Transformations | D1/D2 gates referenced, not duplicated | Executable operations and D4–D7 route closure |
| W7 Lifecycle | T0 seed vs post-T0 ordinary renewal separated | D8-coordinated maintenance execution and continuity |
| W8 Spatial | Existing spatial owner and occupancy projection reused | Atomic live occupancy updates and movement |
| W9 Architecture/validation | Independent version contracts and acceptance tests specified | Rust types, initializer, snapshot integration, coordinator, CI diagnostics and executed tests |

## 7. BCC34 disposition and next implementation boundary

**Closed at contract level:**
- Independent ownership and compatibility of environment-configuration and simulation-snapshot schema versions.
- RunConfiguration's schema pin is explicitly an environment-configuration pin.
- Required independent validation rules and regression-test set.
- Minimum founder manifest logical sections and T0/post-T0 boundary.
- No-duplicate ownership rules, including D1-to-R6.
- Reuse boundary for existing IDs, World, OrganismSpatialState, SpatialOccupancy, MaterialQuantity and configuration pins.

**Not closed:**
- Exact canonical definitions and typed quantity bases for every R1–R10 pool.
- ATP identity/basis/reserve semantics.
- Exact profile founder quantities and required/absent/unresolved entries.
- Complete aggregate structure/machinery composition and condition fields.
- R10 carrier state and maintenance demand.
- Founder Rust state records, staged initializer and snapshot schema integration.
- Any biochemical route, D1/D2 executable feasibility, post-T0 maintenance, transaction runtime or M1 viability.

**Next safe source step:** obtain actionable CI diagnostics and verify the independent version-domain correction with focused tests. Then resolve only profile-relevant per-pool quantity bases and present/absent/unresolved field semantics before authoring minimum typed founder records. The canonical R1–R10 functional identities are now traced; next resolve only their profile-relevant quantity bases and present/absent/unresolved field semantics, then author minimum typed founder records. Do not reopen the already-established functional identities or invent a common unit. Keep the Development Checklist completion counts unchanged until code and evidence meet each item's stated completion level.

No Rust source code, numerical founder values, biochemical routes, checklist completion status or M1 viability status are changed or claimed by BCC34.

## 8. Initial source implementation — 2026-12-04

The independent version-domain correction has now been implemented on `implementation/step-0-foundation`:

- `lib.rs` defines `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` and `SIMULATION_SNAPSHOT_SCHEMA_VERSION` as separate supported-version constants.
- `SimulationConfig::new()` validates the environment configuration against the environment-schema constant.
- `SimulationState`/`SimulationSnapshot` initialization and restore use the snapshot-schema constant only.
- `RunConfiguration` now names its retained pin `environment_schema_version`; `matches_environment()` compares it only with the retained EnvironmentConfiguration.
- The erroneous restore comparison between RunConfiguration's environment schema and SimulationSnapshot's state schema has been removed.
- The mismatch regression test now explicitly keeps the snapshot schema supported while providing a mismatched RunConfiguration environment pin, proving the two validation domains are independent.

**Verification:** GitHub Actions push run #47456169145 was created for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473` and was queued at the time of this update. Build/test outcome is not yet known. No local Rust toolchain is available in the current execution environment. Do not treat this implementation as verified until CI exposes usable results.

**Still open:** profile-relevant quantity bases and typed field semantics for R1–R10 pools; ATP typed identity/basis/reserve semantics; profile founder values; organism state types and staged initializer; snapshot integration for organism roots; coordinator and biological operations. No founder-state code or biological route was implemented in this source pass.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


## 9. Canonical resource-identity trace — board source read-back

The Materials — Resource Families & Accounting board card (`shape:materials-resource-families`) was read directly during BCC34 and its complete functional identity table is now transcribed in §4.1. This closes the identity crosswalk that the earlier BCC34 draft had conservatively left as an open source lookup. The remaining implementation question is not what R1–R10 mean; it is the profile-specific quantity basis, typed representation and field-state semantics for each enabled pool. Preserve the distinctions between R2 amino-acid building blocks and R3 functional proteins; R6 usable and R7 stored carbohydrates; R8 structural carbohydrate and the separate PG structure; and R9 precursors, R10 physical carrier and opaque heritable information content.


CI LOG RETRIEVAL ATTEMPT — 2026-12-04: Direct job-log retrieval was attempted for both jobs in runs #47456169145 and #47456246015. All four requests returned GitHub storage `BlobNotFound` (HTTP 404); step lists and log URLs remain null. The CI cause cannot be determined from the available evidence.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.
