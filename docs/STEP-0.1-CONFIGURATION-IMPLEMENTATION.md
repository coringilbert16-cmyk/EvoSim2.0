# Step 0.1 — Versioned Configuration and Provenance Contracts

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Decision boundary:** Implemented configuration primitives and passing tests are software facts. The complete scientific field schema and unresolved profile values are still open.

**Environmental specification:** The consolidated domain and generation contract is maintained in [Step 0.1 — Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md). This implementation record documents existing code and tests; the new specification defines the wider target and preserves unresolved items.


**Status:** Initial typed parameter, environment-configuration and run-configuration contracts implemented and audited. Focused tests cover unit/value compatibility, all provenance scopes, duplicate IDs, unresolved values and every run-version pin. The complete approved initial-world schema remains open.
**Authority:** Approved developmental board, especially the reconstructed [Step 7.8 Configuration & Parameters contract](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), Step 7.11B initial-world parameter-status rules and Step 14 canonical configuration/version contracts. **Decision IDs:** [EVO-CONFIG-001, EVO-WORLD-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001].

## Implemented

### Typed parameter records

- ParameterStatus distinguishes Approved, Derived, Provisional and Unresolved.
- ConfigurationParameter<T> preserves a typed value when resolved and explicitly stores None when unresolved.
- Unresolved parameters cannot carry a value. Approved, derived and provisional parameters cannot omit a value.
- ParameterProvenance retains unit symbol, source, rationale and typed profile scope.
- Configuration values implement the `UnitTagged` contract. The declared unit must exactly match the value type's canonical unit symbol at construction; raw untyped floating-point values cannot be used as configuration values.
- Canonical unit tags are available for the foundation SI quantity types, including concentration in canonical `mol/m^3`; explicit conversion helpers accept/display `mol/L` at input/output boundaries. Temperature is stored in kelvin, with explicit Celsius conversion at boundaries. pH has a distinct finite dimensionless type. The explicit dimensionless marker type `()` uses unit `1`.
- Parameter and profile identities are distinct opaque IDs.
- Each immutable environment configuration pins its selected `ProfileId`.
- Every represented parameter's provenance profile must match the selected configuration profile. Mixed-profile and mismatched-profile sets fail validation before run creation.
- **PROVISIONAL implementation constraint (not a scientific/configuration requirement):** the current Rust constructor rejects an empty parameter set. This is a software policy selected for the current implementation; no approved scientific source establishes that every valid profile must contain at least one parameter. Keep this behavior visibly provisional and revisit it when the authoritative profile schema is settled.

### Environment configuration

- EnvironmentConfiguration<P> is versioned by configuration ID/version and pins model, catalog and schema versions through a separate immutable EnvironmentConfigurationMetadata record.
- P is a profile-specific typed parameter set, so different approved profiles can define their own typed fields without flattening everything into untyped strings.
- The configuration owns a validated initial World.
- Fields are private and exposed through read-only accessors. Editing is represented by creating a new version, not mutating the version already referenced by a run.
- Schema version zero is rejected.

### Run configuration

- RunConfiguration pins run ID, seed, configuration ID/version, model version, catalog version and schema version from the selected environment configuration.
- SimulationConfig now requires an environment configuration, validates its schema version, and creates the pinned RunConfiguration.
- SimulationState owns the run pins, the exact immutable EnvironmentConfiguration (including every typed parameter/status/provenance record), the current World and clock; its fields are private and exposed read-only.
- SimulationSnapshot captures the exact EnvironmentConfiguration as well as run pins, current World, engine/schema versions and tick. Restore rejects unsupported engine/schema versions, mismatched run-configuration schema and any disagreement between the retained environment's identity/version/model/catalog/schema/profile pins and the run record.
- The run record captures exact provenance rather than relying on display names or a mutable current configuration.

## Initial-world profile schema coverage

The current `EnvironmentConfiguration` pins a validated `World` containing finite geometry, neighborhood topology, boundary semantics, patch-local material inventories, optional resolved `PatchPhaseVolumes` ledgers validated against patch capacity, and explicit typed patch-local temperature, pH and optional pressure. `validate_against_catalog` separately verifies that the supplied immutable `MaterialCatalog` matches the pinned catalog version and resolves every patch inventory entry by exact material ID/version. Temperature is stored in kelvin (Celsius conversion is boundary-only); pH is a distinct finite logarithmic dimensionless type with canonical dimensionless unit symbol `1`. The completed [Step 7.2 quantity-to-schema matrix](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile) maps the currently approved initial-MVS field domains to their canonical quantities and derivations. Salinity representation is **ESTABLISHED**: derive salinity from dissolved material composition; do not add a competing independent salinity field. The exact calculation, basis/speciation details and numeric value remain open. Water availability is **ESTABLISHED** as physical water quantity only; organism capabilities govern accessibility, with no separate environmental accessibility measure. Capability semantics remain open. The phase-volume ledger now has a separate patch/field-keyed status/provenance sidecar for all five categories. Every patch has one record per category; absent ledgers use UNRESOLVED optional records, while explicit zero remains a resolved value. Unit/profile/coverage/status consistency is checked and required unresolved fields block run configuration. Requiredness is supplied by the profile; no initial-MVS requiredness has been selected.

This is not yet the complete approved initial-world environment profile. The historical “40×40” reference must not be silently interpreted as a rectangular grid or 1,600 patches; the approved world is an explicit finite axial-hex patch set, and the reference patch-count/radius migration remains unresolved. Legacy square 0.5 μm patch area/volume calculations and 4×2 patch-footprint projections are not valid current geometry. The canonical contract index lists Step 7.8 — Configuration & Parameters. Its original standalone wording was not recovered; with explicit user approval it has now been reconstructed and re-homed in [Step 7.8 — Configuration & Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), drawing on the surviving approved sources. This closes the missing-contract disposition only; it does not complete the field-level initial-world schema or resolve any open scientific items. The following **undecided/incomplete schema domains** remain to be represented by their own typed contracts:

- Environmental energy-source definitions, initial local availability and spatial gradients, without introducing a second ATP-like spendable currency.
- Status/provenance metadata for represented per-patch temperature, pH and pressure fields is now stored in the immutable configuration as a patch/field-keyed sidecar; the values remain owned by the patch. Metadata requires exact field coverage, unit and profile scope, status/value-presence consistency, and blocks required unresolved fields. Universal physical validity remains the approved operating-range policy. Profile-specific preferred/biological operating ranges and additional ecological cross-field constraints are not required by the 2026-12-02 decision. Salinity derivation and organism water-access capability mechanics remain to be specified. Density/phase-volume fields are required only where the selected material abstraction derives occupied volume from mass; no universal density or aqueous fraction is assumed. Phase-volume metadata does not derive volume from mass or decide whether the initial-MVS profile must supply a ledger.
- The base patch-local inventory entry is implemented: each patch can retain material ID, definition version and typed quantity basis through its `material_inventories` list. Exact catalog/version resolution is implemented through `EnvironmentConfiguration::validate_against_catalog`. Still missing are the complete profile-specific initial material field set, field-level status/provenance for inventory and composition, and family-specific distribution recipe parameters and their provenance. The five approved recipe families are represented by `MaterialDistributionRecipeFamily` in `configuration.rs`; `MaterialDistributionRecipePlan` records selected recipe-family layers for one material distribution. Additive layering is established: each layer contributes to the combined distribution; contributions accumulate rather than replacing or taking precedence over earlier contributions. The stored sequence preserves configuration order but does not imply precedence. The type does not execute layers or define contribution formulas, quantity reconciliation, total constraints, blending, family parameters or allocation algorithms. Material definitions now support chemically defined compositions with optional elemental stoichiometry and heterogeneous constituent mass fractions, including explicit partial characterization. This does not complete the initial inventory profile. Do not treat the base entry type as a complete initial inventory profile.
- Explicit status/provenance for represented patch temperature, pH and pressure fields and all five phase-volume categories is implemented. Equivalent coverage for material inventory/composition/distribution fields and any admitted energy-source fields remains open; no defaults may be supplied to make a profile run-ready. Composition representation is implemented in the material catalog, but composition values, material-field status/provenance and biological accessibility rules remain profile-specific/open.

The following are deliberately outside the currently completed Step 0.1 schema: scheduler/runtime settings belong to Step 0.2; runtime interventions and transport mechanics belong to Step 0.3. **Initial organism-placement ownership is ESTABLISHED (2026-12-02):** immutable run configuration owns the initial placement record (world location, initial position, heading and explicit footprint); organism initialization consumes it to create initial biological and spatial state; the organism owns live state and Environment maintains occupancy/collision indexing. This does not assign live-state ownership to configuration or settle numerical placement values. The generic parameter-set extension point is not proof that the MVS schema is complete.

## Step 7.2 quantity-to-schema mapping

The field-by-field mapping is maintained in the [Step 0.1 cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile). It reconciles the Step 7.2 canonical units card with the Step 7.11B.2A material-basis rules, Step 7.11B.3A aqueous/phase-volume policy and recovered Step 7.8 provenance contract. The matrix is complete for currently approved initial-MVS field domains; it does not mean the field-level schema, profile values or validation rules are complete.

## Concentration unit correction

The approved Step 7.2 requires canonical internal concentration storage in `mol/m^3`, referenced to an explicitly defined local volume. `ConcentrationMolPerCubicMetre` now stores that canonical unit. `mol/L` is supported only through explicit boundary conversion (1 mol/L = 1,000 mol/m^3); it is not used as the internal configuration unit. This does not resolve the glucose concentration value or its reference-volume calibration.

## Explicit unresolved values preserved

The generic test profile still contains an unresolved initial glucose concentration because Step 7.11B.3P leaves that profile's coupled calibration open. Separately, the user-approved M1 provisional environment configuration now materializes a 10 nM D-glucose scenario as finite exact-version stock in every 1 nL patch. That M1 scenario value does not resolve the generic test-profile parameter or establish D1 transport kinetics.

## Verification

The material composition increment, including nested hierarchy and circular-reference rejection, is verified by full CI on code commit `42ad5650b603794d2f9c2d1d93404cdcb31bda1d`: [run 46788551436](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46788551436). Formatting, Clippy (`-D warnings`), all 117 workspace Rust tests and GUI typecheck/build passed. This does not complete the remaining material field status/provenance or recipe schema.

Tests cover:
- all four parameter statuses and required value/absence semantics;
- required unit/source/rationale/profile provenance;
- per-patch condition metadata coverage, field-unit/profile matching, status/value consistency, and required-versus-optional unresolved behavior;
- per-patch phase-volume metadata coverage for all five categories, canonical m³ unit/profile matching, absent-ledger versus explicit-zero semantics, optional unoccupied-volume absence, status/value consistency, and profile-supplied required-unresolved gating;
- duplicate parameter-ID rejection and mixed-profile rejection;
- immutable environment version pins and retained initial world;
- independent mismatch rejection for configuration ID/version, model version, catalog version, schema version and profile ID;
- rejection of schema version zero;
- preservation of an explicitly unresolved glucose parameter.

Historical focused configuration-pin evidence: commit `67696775c62f5493151fafaba219194c58b142a8`, [run 46711098821](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46711098821), passed formatting, Clippy, GUI build and 74 Rust tests at that revision. Latest interim workspace verification is [run 46739711126](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46739711126), commit `2441a896c8a880d39795961113601b955965c38c`, with 77 Rust tests, formatting, Clippy and GUI build passed; final Step 0.1 CI remains pending the closing commit.

## Remaining work — do not overstate completion

- Unit compatibility is enforced at the typed parameter constructor using exact canonical unit symbols. Compound dimensions not yet represented by a dedicated quantity type must not be approximated with raw scalars; they require an explicit typed quantity before being admitted to a profile schema.
- Snapshot is currently an in-memory Rust value, not a durable serialized checkpoint. Save/load, schema migration and recovery from persisted bytes are not implemented. Exact configuration retention is now covered for in-memory state/snapshot round-trips.
- Full continuation state is not yet present: scheduler/phase state, active process instances, RNG internal state, event history and material/energy ledgers remain future checkpoint fields. The seed is retained, but no authoritative RNG stream is implemented.
- The generic parameter set is a typed extension point; the complete board-approved initial-world parameter schema is not yet encoded. Profile identity, cross-parameter provenance scope and value/unit compatibility are enforced, but completeness of the scientific field list remains a separate gate.
- The GUI does not yet expose environment authoring, validation, save/duplicate/load or run setup. These controls are governed by Step 7.8 §5 and the approved GUI requirements; they remain unimplemented pending completion/review of the parameter schema.

## Next Step 0.1 gate

Complete the authoritative initial-world configuration schema and its validation/provenance contracts:

1. Use the reconstructed [Step 7.8 — Configuration & Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) as the consolidated contract. The original text remains unrecovered; do not infer missing rules from Step 7.3.2 or treat reconstruction as field-schema completion.
2. Implement and test the approved placement ownership boundary: immutable run configuration records initial location/position/heading/footprint; organism initialization materializes initial state; Environment owns occupancy indexing. Do not duplicate live state in configuration.
3. Complete material inventory/composition/distribution schema and provenance, including profile-specific field coverage and recipe contracts for GUI environment customization. The five recipe families are established and enumerated in code, and multiple families may be combined in one material distribution. Additive layering is now established: recipe contributions accumulate rather than replacing or taking precedence over earlier contributions. Exact contribution formulas, quantity reconciliation, total constraints, blending details, family parameters, allocation algorithms, stochastic semantics and field provenance remain open. Support general optional environmental energy-source records by profile; they matter only when a valid biological transformation uses the source. Do not impose fixed universal categories or infer source identities, values, gradients or universal presence. Detailed fields/schema remain open. Add status/provenance coverage to each admitted field. The general composition representation (minimal chemical identity/optional elemental stoichiometry; heterogeneous constituents with complete/partial mass-fraction characterization) is implemented, but no concrete composition values or biological usability rules are implied. Per-patch condition and phase-volume metadata coverage is implemented; ranges and cross-field physical consistency remain open until approved.
4. Define approved ranges and cross-field physical-consistency checks only where the board provides authority; preserve all other values as explicitly unresolved/provisional.
5. Add requirement-specific tests only after the governing schema is approved. Keep the artifact links and status labels synchronized in the meantime; specification completion and its CI gate are separate from synchronization closure.

Scheduler/runtime settings, active process state, RNG streams, event/ledger history and durable checkpoint continuation belong to Step 0.2 and later milestones. They are deliberately not Step 0.1 exit requirements and must not be pulled forward merely to make the foundation appear more complete.


## Newly approved environment-customization contract directions — 2026-12-01

The user approved that material identity, composition and inventory allocation are distinct; biological accessibility is determined by organism acquisition/transformation capabilities rather than a universal material usability flag; and the GUI participates in authoring and inspecting environment customization. Generated allocations must be explicit, reproducible and world-total-preserving. The user also approved minimal-detail chemical composition, heterogeneous constituent mass fractions and explicit partial characterization. The five initial distribution recipe families are now established: uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, and seeded stochastic. Multiple families may be combined in one material distribution through additive layering, with contributions accumulating rather than replacing or taking precedence over earlier contributions. Exact contribution formulas, quantity reconciliation, total constraints, blending details, family-specific parameters, exact allocation algorithms, stochastic distribution semantics, profile-specific field provenance and biological accessibility rules remain open.

The user also approved separating any profile-specific environmental energy-source records from substrate inventories and ATP. ATP remains the single intracellular spendable currency. The closed initial MVS receives no implicit external energy input and no invented external source.

These approvals constrain the future configuration schema and GUI. They do not authorize unapproved composition values, recipe combination/evaluation semantics, recipe algorithms/equations, stochastic distribution details, source types, or numerical values. The complete field-level schema remains in progress.


## 2026-12-02 approved configuration refinements

Salinity remains composition-derived, with each profile declaring its salinity metric and basis; the initial reference profile's metric remains undecided pending finalization of its reference chemistry; do not impose a universal metric or count equilibrium species twice. Energy-source configuration must express static initial availability and optional temporal profiles, with external supply/input represented separately from environmental consumption/depletion. Initial environmental condition configuration must support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides, preserving provenance for definitions and resulting patch values. These are schema capabilities, not approval of numerical values, algorithms, schedules, source identities or runtime dynamics. Keep temporal profiles explicitly optional and maintain status/provenance for every admitted field. Implementation remains pending.


## 2026-12-02 approval refinement — reference salinity, source accounting and spatial assignment

The user approved these refinements:

- **Initial reference-profile salinity metric — UNDECIDED (D):** do not select a metric or basis for the initial reference profile until its reference chemistry is finalized. The previously established general rule remains: salinity is derived from dissolved material composition, and each environment profile declares its own metric and basis. No universal metric/basis is imposed; species accounting must avoid double-counting. This refinement does not reverse the general representation policy; it explicitly leaves the reference profile's concrete choice open.
- **Environmental energy-source profiles — ESTABLISHED (C):** support static initial availability and optional temporal profiles, and represent external supply/input separately from environmental consumption/depletion. These are distinct accounting/process concepts and must not be collapsed into one undifferentiated time-varying availability curve. Temporal profiles remain opt-in. This does not establish any source identities, categories, values, schedule, consumption mechanism, boundary behavior, or runtime coupling.
- **Initial-condition spatial assignment — ESTABLISHED (C):** support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides. The schema must preserve the distinction between a reusable assignment definition and the resulting patch values, with field/patch provenance. No gradient formula, interpolation, localized-deposit shape, stochastic assignment, precedence beyond explicit patch overrides of the uniform default, or profile values are approved.

These decisions refine configuration representation only. They do not complete the initial-world schema or authorize runtime environmental energy dynamics.


## 2026-12-02 approved reference-chemistry representation

The approved configuration contract now requires an explicit dissolved-species inventory with quantities; separate optional bulk analytical measurements/totals that are not double-counted as additional species; and distinct semantics for explicitly absent, explicitly zero and unresolved/not-yet-characterized constituents. The specified initial composition remains the configuration input, while any speciation-validation result is represented separately. No equilibrium solver is required by this representation decision, and none is implied to exist.

Implementation remains pending: add typed species/quantity and measurement records, explicit constituent-state representation, provenance/status coverage, validation of internal accounting and species/measurement consistency, and tests for absent versus zero versus unresolved and for no double-counting. Do not add invented constituent identities or concentrations. Do not choose the initial reference-profile salinity metric yet; it remains blocked on finalization of the reference chemistry. No solver, equilibrium constants, algorithm or tolerance is authorized by this approval.

## 2026-12-02 approved reference chemistry scope and uncertainty

The reference-profile configuration contract is refined to support a hybrid specification: explicit quantities for selected dissolved species plus separately recorded bulk analytical measurements where useful, with no double-counting. The initial profile specifies major constituents; trace constituents remain unresolved unless later required and must not be treated as absent or zero. The representative natural freshwater reference is to be grounded in published measurements without selecting one specific real-world water body. Nominal values may carry optional uncertainty metadata (ranges or reported measurement uncertainty); this metadata does not authorize runtime random sampling.

Implementation remains pending: add typed records for analytical measurements and optional uncertainty metadata; retain source provenance and unresolved constituent states; validate that measurements are not duplicated in species inventory; and test that uncertainty metadata does not implicitly introduce stochastic behavior. Do not invent species, values, sources or methods. The concrete reference-profile salinity metric/basis remains undecided until chemistry is finalized.

## 2026-12-02 approved reference freshwater data selection

The implementation contract must support a static initial reference profile grounded in inland surface-water measurements (lakes and rivers). Nominal values are to be derived from multiple comparable published datasets; the specific aggregation method and comparability criteria remain undecided. Conflicting measurements must be retained with documented provenance and an explicit rationale for nominal-value selection, not silently discarded. Seasonal and dynamic chemistry are not required for the initial profile.

Implementation remains pending: provide source/dataset provenance and metadata for sampling context; support multiple source observations and conflicts alongside selected nominal values; represent the static initial condition; and test that source disagreement is preserved. Do not hardcode an aggregation algorithm or thresholds before approval. No specific sources, constituents, values or salinity metric/basis have been selected.

## 2026-12-02 approved reference freshwater dataset comparability

The reference-data implementation contract must preserve geographic/climate context across multiple regions; require documented sampling conditions; allow exclusion only where measurements cannot be interpreted reliably under documented criteria; support constituent-specific nominal-value aggregation methods; and retain observations unless a documented measurement/data-quality reason justifies exclusion.

Implementation remains pending: represent sampling context and geographic/climate metadata; preserve source observations and exclusion rationales; keep aggregation method and evidence traceable per constituent; and test that unusual natural observations are not automatically discarded. Exact metadata requirements, reliability thresholds, statistical estimators and outlier/exclusion rules are not approved and must not be invented. No source datasets or chemistry values are selected.


## 2026-12-02 approval — reference chemistry constituent scope

The approved schema scope now includes major dissolved ions, dissolved inorganic carbon, and dissolved nutrients. Dissolved inorganic carbon is represented by separately identified dissolved CO2, bicarbonate and carbonate species plus a separately derived aggregate total. Dissolved oxygen is an optional profile constituent, not a universal field. Nutrients are represented as individual dissolved species where characterized, with optional separate aggregate analytical measurements.

Implementation requirements:
- Keep species inventory, analytical observations and derived aggregates distinct.
- Do not count aggregate dissolved inorganic carbon or aggregate nutrient measurements as additional species inventory.
- Preserve omitted/unresolved/absent/zero semantics for optional and characterized constituents.
- Retain provenance and status for species quantities, analytical observations and derived values.

This is a schema requirement, not implementation evidence: no code, typed schema, validation, solver, concentration, complete species catalogue or test coverage is claimed by this approval. Exact species selection and the initial reference-profile salinity metric/basis remain open.

## 2026-12-02 approval — reference freshwater data admissibility

The evidence contract must preserve direct-measurement versus derived-value status. Derived values are admissible only with documented methods, inputs and uncertainty. Lake and river populations remain distinguishable; constituent-specific pooling is allowed only when comparability is justified. Sampling dates and seasonal context must be retained and considered during comparability assessment, while the initial profile remains static. Peer-reviewed publications, government monitoring datasets and other documented scientific datasets are admissible when they meet the evidence requirements.

Implementation is not implied by this decision. No specific dataset, source catalogue, statistical estimator, season, comparability threshold or exclusion threshold is selected. The schema and audit must preserve provenance and rationale for all derivations, pooling and exclusions.


## 2026-12-02 — reference chemistry evidence research

A candidate dataset research register has been added at [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md). It records published dataset-level coverage and source metadata only. It does not claim raw observations have been extracted, values analysed, datasets approved, or concentration/profile parameters implemented.


## 2026-12-02 — research evidence mapping update

The research register now records the documented GLORICH parameter schema and qualifier semantics, LAGOS-US LIMNO layer/source limitations, GRQA harmonization and duplicate-detection findings, and the current GEMStat v3 open archive. These are schema/evidence findings only. No raw sample extraction, concentration analysis, dataset approval, implementation or tests are claimed. See [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md).


## 2026-12-04 approved environment-schema closure scope

The approved schema gaps have been decomposed into executable requirements in [Step 0.1 Environment Schema Closure](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md). This is a scope/contract reconciliation, not a claim that the new Rust structures are implemented.

The current code already provides versioned material definitions, chemical and heterogeneous composition primitives, patch-local typed material inventory entries, exact catalog resolution, general typed parameter/provenance records, patch condition and phase-volume metadata, and recipe-family identifiers/layer plans. It does not yet provide complete per-inventory-entry/composition status and provenance, dissolved-species inventory records, separate analytical-measurement records, derived-aggregate/speciation-validation records, optional environmental energy-source records, or complete reusable spatial-assignment/recipe-parameter provenance records.

The approved next implementation increments are:
1. Material inventory/composition status and provenance attached to immutable environment configuration, without duplicating patch-owned quantity values.
2. Typed dissolved-species inventory, separate analytical observations, derived aggregates and speciation-validation results. This is representation/validation only; no equilibrium solver is implied.
3. Optional profile-defined environmental energy-source records with static availability and optional temporal profile, keeping external supply separate from consumption and both separate from substrate inventories and ATP.
4. Reusable initial-condition spatial assignments and recipe-layer parameter/provenance records, preserving explicit patch-over-uniform precedence and additive recipe layering as distinct rules.
5. Configuration-wide requiredness, profile-scope, exact-reference, unit/basis, status/provenance and absent/zero/unresolved validation.

No species catalogue, concentration, analytical value, salinity metric, source category/value, recipe equation, stochastic distribution, biological accessibility flag, preferred operating range or unapproved cross-field rule is selected by this schema scope. Such fields remain explicitly unresolved until their authority is established.

The roadmap now tracks each gap separately. Step 0.1 remains open until implementation, adversarial tests, artifact reconciliation and final CI on the closing commit are complete.


## AUD-125 — first material inventory metadata implementation increment — 2026-12-04

**Status: CODE WRITTEN; CI VERIFICATION INDETERMINATE**

Implemented in `crates/evosim-core/src/configuration.rs` on the active Step 0.1 branch:

- `PatchMaterialInventoryMetadata` associates one patch/material/version field with quantity basis, status, provenance and profile requiredness without duplicating the patch-owned quantity.
- `MaterialInventoryState` distinguishes `Present`, `ExplicitlyAbsent` and `Unresolved`. An explicit zero quantity remains a present inventory entry with zero quantity; it is not treated as absent.
- Constructor validation checks material version, canonical quantity-basis unit and state/status consistency.
- Environment configuration validates metadata patch references, profile scope, duplicate records, entry/state/basis consistency, missing metadata for present inventory entries and required unresolved fields.
- Exact catalog validation also checks metadata material references.
- Test cases were added for state distinction and required metadata coverage.

**Remaining in this slice:** composition characterization status/provenance; richer profile-defined absent/unresolved candidate coverage; tests for duplicate, wrong-profile, wrong-unit, wrong-basis, explicit-zero and required-unresolved cases; complete composition-to-catalog validation. This increment does not complete material schema coverage.

**CI evidence:** push run [47441377925](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47441377925) on code commit `5ac8b8becdbac6a10ccac14577d72e98859360a0` reports both Rust engine and GUI jobs failed. GitHub returned empty job-step records and unavailable logs (BlobNotFound); the cause is undetermined. No passing test/build evidence is claimed. Re-run CI after the diagnostic path is available or after a verified local build; do not attribute the failure to code or infrastructure without evidence.


CI retry note — run 47441377925 was retried using GitHub's failed-job rerun. The second attempt again reported both Rust engine and GUI jobs failed with empty step records and no retrievable logs. The result remains indeterminate, not a diagnosed compile/test failure and not a pass. The available container also has no Rust toolchain, so independent `cargo test`/format verification could not be run in this session.


## EVO-BIO-002 — biological parameter ranges and emergent viability (2026-12-12)

The approved biological parameter-range principle applies to profile-scoped organism configuration as well as environmental model parameters, while preserving their distinct validation policies. Reuse the existing parameter/provenance infrastructure and typed quantity intervals where appropriate; do not create a parallel range framework.

A biological parameter interval must retain canonical unit/basis, profile/configuration scope, evidence class, source, assumptions and uncertainty. It must not imply a probability distribution. A realized value used by one founder/run must retain a reference to the range specification from which it was selected. Correlated parameters require joint constraints or explicit configuration validation; independent endpoint checks are insufficient where combinations can violate composition, geometry, material, energy or capacity constraints.

Do not reinterpret the existing environmental-configuration approval: environmental fields continue to enforce universal physical validity only. Functional or preferred biological ranges must not be added as environmental hard constraints under this decision. Functional viability is established by executing the biological operations and observing sustained essential function.

Implementation order:
1. Audit the existing parameter definitions, parameter values, provenance and quantity intervals.
2. Extend existing types only for missing interval/evidence/joint-constraint semantics.
3. Define evidence-backed ranges where support exists; leave unsupported quantities unresolved.
4. Validate coupled constraints that already have approved governing rules.
5. Instantiate a concrete founder point without discarding the full range metadata.
6. Add adversarial tests before adding any random sampling/distribution behavior.

See [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md). This decision does not select numeric values, sampling distributions, or an evolution algorithm.


## First implementation slice — material-valued biological ranges

`configuration.rs` now defines `MaterialQuantityParameterRange`, which reuses `MaterialQuantityInterval` and the existing profile-scoped `ParameterProvenance`. It records a stable parameter ID, typed material bounds, evidence class, and required/optional status. Evidence classes distinguish direct measurement, literature comparator, model-derived and provisional estimate; each evidence record is validated for nonblank supporting detail. A provisional estimate requires both rationale and uncertainty.

A range supports checking whether a concrete material quantity lies within its bounds and participates in the existing `RunParameterSet` profile/duplicate-ID checks. This does not sample, assign a distribution, prove viability, or yet retain a realized founder value as persistent metadata. Cross-parameter constraints and non-material parameter intervals remain subsequent work. See [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md).


## EVO-BIO-002 follow-up — material range contract coverage

The integration test file tests/material_parameter_range_contract.rs adds focused coverage for the specialized material-range set: duplicate parameter IDs, mixed profile scopes, empty sets, incompatible realized-value bases, and validation of member evidence. These tests are authored but have not yet been executed on the current PR head.

The active M1 structural layer already owns relevant coupled checks. In particular, PG regional allocations are validated as an exact partition of parent PG composition, and the PG carrier's total is derived from its separately owned available, engaged and recovery/recycling quantities. The range abstraction should reference and reuse these validators rather than duplicate their accounting rules. It does not yet perform a complete cross-domain parameter-space validation.
