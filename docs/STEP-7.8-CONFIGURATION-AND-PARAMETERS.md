# Step 7.8 — Configuration & Parameters

**Status:** RECONSTRUCTED AND RE-HOMED FROM SURVIVING APPROVED SOURCES — 2026-12-01  
**Decision ID:** `EVO-CONFIG-001`  
**Scientific requirement status:** ESTABLISHED — reproducible, versioned initial-world configuration and provenance  
**Contract completion status:** IN PROGRESS — the general contract is consolidated; the complete initial-world field schema, profile values and several validation rules remain open  
**Historical recovery boundary:** The original standalone Step 7.8 wording was not recovered. This contract is a transparent reconstruction from the sources listed in §1, not a byte-for-byte restoration.  
**Authority:** Developmental board; this document is the consolidated repository contract for Step 7.8.

## 1. Purpose, authority and source hierarchy

Define the versioned configuration and parameter contract used to describe a simulation before initialization, pin its exact scientific/software definitions, validate its readiness, and preserve enough provenance to reproduce and explain a run.

Configuration describes the initial conditions and declared run controls. It is not a second mutable store for live Environment, Organism, Population, scheduler or execution state. Runtime state remains with its authoritative owner.

This reconstruction consolidates, without replacing or silently broadening, these surviving sources:

- **MVS Step 6.6 — Reproducibility & Configuration State Schema (APPROVED):** primary general configuration, versioning, provenance, immutability, RNG, ownership and run-reproduction requirements.
- **Step 7.3.2 — Run & Configuration Schemas (RECONSTRUCTED):** run/configuration record structure, validation-before-run and exact version pinning. This is a supporting partial schema, not an independent authority for unresolved ownership.
- **Step 7.7.1 — Validation Model & Rules (APPROVED):** shared validation layers, rule metadata, ownership and structured outcomes.
- **Steps 7.6.1–7.6.8 — Persistence & Recovery (APPROVED):** canonical serialization, coherent snapshots, loading, checkpoints, restoration and provenance.
- **MVS Step 7.11B.3J — Consolidated Initial MVS Configuration (APPROVED):** initial-MVS profile integration, world/material/energy/organism initialization, parameter status and calibration boundaries.
- **Step 0.1 configuration implementation records and roadmap:** implementation evidence and explicit implementation gaps only; implementation does not approve missing scientific rules.

Where these sources cover different scopes, this contract preserves that distinction. General requirements govern every profile. Initial-MVS requirements apply only to the explicitly selected initial MVS profile. Profile-specific values must not become universal engine defaults.

## 2. General configuration contract — all profiles

### 2.1 Configuration identity and immutable versions

Every run-ready configuration must identify:

- stable `configurationId`;
- immutable `configurationVersionId` (or an equivalently unambiguous immutable version identity);
- configuration schema version;
- creation/provenance metadata;
- canonical content fingerprint/hash covering every outcome-relevant field;
- selected profile identity and version, where a profile is used;
- compatible model/software build identity and exact referenced definition/catalog versions.

Editing a configuration creates a new immutable version or an explicitly recorded revision with equivalent historical integrity. A run pins the exact configuration, schema, model, software and catalog versions it used. Later edits or changed defaults must not reinterpret an existing or historical run.

The exact identifier format, hash algorithm and version-migration mechanism remain implementation/design work; they must preserve these invariants.

### 2.2 Configuration content and scope

A configuration may declare:

- initial world geometry, finite patch identities/topology, physical scale and boundary rules;
- initial environmental conditions and local patch-condition records;
- finite environmental material inventories, quantity bases/units, catalog references and spatial distributions;
- environmental energy-source definitions and initial availability, distinct from material inventories and organism ATP;
- initial organism/profile inputs and any initialization data required by the selected profile;
- model, material, transformation, genome, capability, structure, process and other definition/version references;
- typed simulation parameters and numerical/execution policy;
- random seed and random-generator initialization identity/version;
- explicitly modeled external source/sink or reservoir rules, if the selected world/profile permits them;
- enabled features and initialization/acceptance criteria.

A configuration records initial conditions and declared controls, not evolving state. It must not duplicate live owner data or silently create matter, energy, capabilities or biological state.

### 2.3 Typed parameter records and provenance

Every declared parameter must be represented so its meaning and interpretation are unambiguous. The parameter contract must support, as applicable:

- stable parameter key/identity and schema/version;
- typed value (including a clear distinction between numeric, boolean, categorical, structured and referenced values);
- canonical unit and quantity basis where applicable;
- required/optional status and explicit absent/null/zero semantics;
- applicable profile/model scope;
- source, derivation or default provenance;
- rationale/evidence and authoring provenance;
- status: **APPROVED**, **DERIVED**, **PROVISIONAL** or **UNRESOLVED**;
- approved or declared range/constraints, where known;
- version and compatibility information.

No scientifically meaningful parameter may be an undocumented hidden constant. A default that affects outcomes must be explicitly materialized in the configuration or unambiguously pinned to a versioned definition. Missing required data must not be silently replaced with zero, false, an arbitrary default or a value from a newer schema.

The four parameter statuses are not interchangeable:

- **APPROVED:** the value/rule is explicitly approved for its stated scope.
- **DERIVED:** calculated from approved inputs by an explicit, traceable derivation.
- **PROVISIONAL:** a scoped reference/calibration choice that remains revisable.
- **UNRESOLVED:** no value or rule has been approved; it blocks any initialization that requires it.

### 2.4 Model and catalog references

Pin exact stable identifiers and versions for all outcome-relevant definitions, including material/compound catalogs, R1–R10 resource definitions, structure definitions, transformation definitions and constraints, genome/capability schemas, reproduction strategies, process definitions, event/transaction schemas and numerical/model algorithms.

Use references rather than inconsistent copies of shared definitions. A run records the exact definitions used. A changed definition that can affect outcomes requires a new compatible version; it must not retroactively alter an existing run.

### 2.5 Randomness and reproducibility

Record the initial random seed, generator algorithm and version, initialization procedure, and any stream/substream policy required by the deterministic execution contract.

The initial seed/setup belongs to configuration/run provenance. The evolving random-generator state belongs to active execution state and must be captured for checkpoint/resume. A resumed run restores the saved evolving generator state, not merely the original seed.

Reproduction claims must identify the configuration fingerprint, model/software and catalog versions, seed/generator, numerical and execution policy, run identity, and interventions. Runs with different outcome-relevant inputs are not identical reproductions. Expected deterministic equivalence is bounded by the explicitly declared numerical policy/tolerances.

### 2.6 Initialization boundary and immutability

Before run creation/initialization, validate the complete candidate configuration and all required references. Invalid or incomplete candidates are rejected atomically; no partially initialized run may be exposed as valid.

After initialization, the original configuration is immutable historical provenance. A supported runtime intervention or parameter change must be separately represented as a time-stamped, versioned event/record with source, authorization, affected scope and old/new values. It must not rewrite the initial configuration. Whether a particular profile permits interventions is profile-specific and must be explicit.

### 2.7 Ownership boundary

Configuration/run provenance owns immutable initial conditions, parameter sets, profile selection, model/catalog references, version identifiers and initial random-seed/generator setup.

Live state remains with its authoritative owner: Environment owns live environmental state; each Organism owns its live biological state; Population Dynamics owns its defined population state/derived membership; the Core Simulation Engine owns live clock, phase, scheduler and evolving random state; historical/event records own committed event and intervention history. Persistence coordinates coherent capture but does not become a competing state owner.

**Initial organism placement ownership — ESTABLISHED (2026-12-02).** Immutable run configuration owns the initial placement record (world location, initial position, heading and explicit footprint). Organism initialization consumes that record to create initial biological and spatial state. Thereafter, the organism owns its live state and Environment maintains the corresponding occupancy/collision index. Configuration does not duplicate live state.

### 2.8 Persistence, compatibility and replay

Configuration and run records must use canonical typed serialization, stable references, explicit units/bases and version identifiers. Required, optional, nullable, zero-valued, absent and derived fields must remain distinguishable.

Saved state/checkpoints must represent one coherent committed boundary and preserve the exact configuration/model/catalog pins and all execution state required by the applicable persistence contract. Loading validates integrity and compatibility before exposing state; loading itself must not advance biological simulation.

Unknown required fields or incompatible definitions cause a clear compatibility failure. Schema evolution and migration must be explicit, versioned and testable. The exact migration matrix and policy remain open until separately specified.

## 3. Validation contract

Apply the approved Step 7.7.1 validation framework at the following levels:

1. **Schema/field:** type, identity, requiredness, unit, quantity basis, status and field-level constraints.
2. **Entity:** internal consistency of a world, patch, material inventory, energy source, organism initialization record or parameter set.
3. **Cross-entity:** referential integrity and compatibility across world, patches, materials, energy sources, organisms, genomes, capabilities, transformations and profiles.
4. **Domain invariants:** ownership, finite inventory, material/energy accounting, spatial validity, capability compatibility and other approved scientific invariants.
5. **Initialization/commit gate:** complete-candidate validation before run creation; reject atomically if required checks fail.

Each validation rule has a stable ID/version, category, target, preconditions, evaluation logic, severity, diagnostic code, applicable model/schema versions and responsible authority. Results distinguish valid, invalid, warning, deferred/not currently assessable and validation error. A warning does not authorize a prohibited operation. Validation is deterministic for a given input snapshot and rule version unless an explicit external dependency is recorded.

Each authoritative domain validates its own state; the Core Simulation Engine coordinates validation gates. Validators do not independently mutate authoritative biological state.

Configuration-specific numeric ranges and cross-field physical rules are not invented here. They must be sourced from approved scientific/profile contracts and remain UNRESOLVED where no such source exists.

## 4. Initial-MVS profile overlay — not universal defaults

When the initial MVS profile is selected, its configuration must integrate the approved Step 7.11B.3J profile requirements. This section does not constrain future profiles.

### 4.1 World and boundary

- Use the finite explicit pointy-top axial-hex patch set, six edge-sharing neighbors for interior patches and no implicit wraparound.
- The historical “40×40” notation does not establish a 1,600-patch rectangle or a radius. Patch-set size/radius migration remains unresolved.
- Patch geometry follows the approved relationships (A=(\sqrt{3}/2)d^2) and (V=A\,h). Numerical (d) and (h) remain unresolved; the former 0.5 μm square-patch footprint and derived volumes are not current values.
- The former 5 μm effective depth is only a provisional, profile-scoped calibration anchor if explicitly retained; it is not a universal default.
- The approved reference conditions are temperate near-neutral freshwater, 20 °C, 101.325 kPa and initial pH 7.2. These are profile-scoped values, not universal constants.
- The initial MVS uses a closed finite-world boundary: no implicit replenishment, atmospheric oxygen exchange or energy input.
- Distinguish nominal volume, aqueous volume, organism occupancy and aggregate solid occupancy. Concentration-based quantities use actual local aqueous volume.
- A finite dissolved-oxygen reference is retained only if an active MVS process uses oxygen; the fermentative organism must not silently depend on aerobic metabolism.

### 4.2 Environmental materials and energy

Instantiate only environmental pools required by active initial capabilities, including the profile's accessible glucose-based fermentable substrate (R6), nitrogen-bearing, phosphorus-bearing and sulfur/other essential constituent sources as required by configured biomass composition, water and other required dissolved inorganic nutrient functions.

Environmental nutrients must supply every constituent required by the configured organism. Glucose is not a substitute for elements it does not contain. Complex dissolved organic matter and particulate detritus may be absent; mineral solids may be omitted or represented in aggregate unless a distinct active behavior requires more detail.

Keep finite material inventories distinct from environmental energy-source definitions and organism ATP. ATP remains the single abstract intracellular spendable energy currency. Glucose/substrate chemical energy is not a second spendable reserve; ATP is generated only through valid configured transformations and available substrates. No energy is silently created or replenished. Fermentation yield and byproduct/material balance must be specified before numerical execution.

### 4.3 Initial organism and spatial allocation

The reference profile initializes one heterotrophic prokaryotic organism with genome/heritable capability configuration, functional boundary, internal aqueous environment, protein machinery, structural support, information-bearing material, configurable internal material reserves and ATP reserve. It is initially alive, viable and functional.

The profile's capability intent includes local acquisition, glucose fermentation, required biosynthesis/assembly, maintenance/repair, movement, growth, conditional reproduction, turnover and recycling where supported by valid transformations. Not every capability executes every cycle; reproduction is not guaranteed.

Initialize finite environmental material quantities with reproducible, configurable distributions that preserve world totals. Organism location, explicit footprint, occupied volume and accessible local resources must be mutually consistent. Prevent double counting between environmental pools, organism pools and incorporated structures.

The exact initial biomass, structural proportions, placement values, footprint, internal reserves and ATP quantities remain unresolved until jointly calibrated. Placement-record ownership is established as stated in §2.7.

### 4.4 Profile parameter readiness

Every initial-MVS parameter carries the status, unit, source/rationale and profile scope described in §2.3. Approved baselines, derived values, provisional references and unresolved values must remain visibly distinct.

The following remain unresolved until jointly calibrated: initial glucose and essential nutrient quantities/distributions; initial organism biomass and structural composition; footprint and reserves; ATP reserve; fermentation yield and accounted outputs/byproducts; acquisition, synthesis, assembly, maintenance, movement, growth and reproduction rates/costs; timestep and process scheduling controls not already specified; and numerical tolerances.

Do not assign arbitrary numbers or select values to guarantee survival, growth or reproduction. A coherent profile must permit meaningful resource limitation and conditional outcomes without encoding a preferred evolutionary pathway or guaranteeing a particular outcome.

The Step 0.1 field-by-field quantity/basis/derivation crosswalk for the currently approved initial-MVS domains is maintained in the [Step 0.1 cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile). That matrix is an implementation/specification mapping, not an expansion of the scientific authority or a declaration that the full field schema is complete.

## 5. GUI authoring and inspection requirements

The GUI is a non-authoritative client of the configuration contract. It must support the approved project GUI workflows for authoring and reviewing environment/organism profiles and configuration parameters without becoming a second simulation implementation.

At minimum, the configuration workflow must make it possible to:

- create, inspect and edit a configuration draft before run initialization;
- distinguish general configuration fields from profile-specific fields;
- show each parameter's type/value, unit/basis, status, source/rationale, profile scope and validation state;
- distinguish missing, null, zero, derived, provisional and unresolved values;
- display structured validation findings and identify the field/entity/cross-field rule responsible;
- inspect the exact immutable configuration version and fingerprint selected for a run;
- show pinned model/catalog/schema versions and random seed/generator provenance;
- compare configuration versions and make outcome-relevant differences explicit;
- prevent UI edits from mutating a configuration already pinned to a run; edits create a new version/draft;
- expose no silent defaults and no GUI-only simulation behavior.

The GUI must not present unresolved fields as approved, infer scientific ownership from screen layout, or silently repair/normalize scientifically meaningful values. Detailed interaction design remains governed by the approved GUI specification.

## 6. Required invariants

A conforming configuration system preserves all of the following:

1. **Reproducible identity:** every run points to one exact immutable configuration/schema/model/catalog/software version set.
2. **Fingerprint integrity:** any outcome-relevant configuration change changes the canonical fingerprint.
3. **No hidden inputs:** scientifically meaningful parameters, defaults, units and provenance are explicit or version-pinned.
4. **No inferred science:** unresolved values and rules remain unresolved; no arbitrary defaults, zeroes or derivations are substituted.
5. **Single state ownership:** configuration stores initial conditions/provenance, not duplicate live state.
6. **Placement ownership:** immutable run configuration owns initial placement inputs; organism initialization materializes initial state; live state remains with its authoritative owner.
7. **Finite accounting:** configured initial material and energy quantities and explicit boundary/source rules reconcile; no implicit replenishment or creation.
8. **Capability consistency:** initial organism capabilities must be supported by the selected genome/model configuration.
9. **Atomic initialization:** invalid/incomplete required configuration cannot create a partially valid run.
10. **Historical immutability:** later edits/interventions cannot rewrite the original run configuration.
11. **Deterministic provenance:** seed/generator and all outcome-relevant execution controls are recorded; checkpoints preserve evolving random state.
12. **Compatibility safety:** schema/model/catalog incompatibility is explicit and cannot silently reinterpret old runs.
13. **Profile isolation:** initial-MVS settings do not become universal engine defaults.
14. **Evolutionary neutrality:** configuration does not encode preferred transformations, pathways, complexity or evolutionary outcomes.

## 7. Verification and acceptance strategy

Tests verify conformance to this contract; they do not approve scientific rules or missing values.

- **Unit/schema tests:** typed parameter values, identity/version fields, units/bases, required/optional/null/zero distinctions, status/provenance fields and canonical fingerprints.
- **Validation tests:** deterministic field/entity/cross-entity/domain findings; boundary cases; missing required data; unsupported references; unit/range failures; structured diagnostics; warning versus rejection; atomic initialization failure.
- **Ownership tests:** configuration remains immutable; live Environment/Organism state is not duplicated; placement ownership is not accidentally asserted by schema or GUI.
- **Accounting/profile tests:** finite initial inventories, actual aqueous-volume basis, spatial allocation total preservation, no material/energy double counting, ATP/substrate separation and capability/genome compatibility.
- **Version/reproducibility tests:** exact pins, changed-fingerprint behavior, same-config/seed deterministic initialization, intervention provenance, schema incompatibility and migration tests when policy is approved.
- **Persistence tests:** canonical round-trip, exact configuration references, coherent checkpoint boundary, restored evolving RNG state and no biological side effects on load.
- **GUI contract tests:** status/units/provenance visibility, unresolved-field treatment, version comparison, immutable run-pinned configuration and no hidden defaulting.
- **Acceptance fixtures:** the initial MVS profile and any later profile are separate explicit fixtures. A fixture cannot pass by filling unresolved scientific fields with arbitrary values.

Implementation/test locations are cross-referenced in the roadmap, configuration implementation record and traceability protocol. The current Step 0.1 implementation covers only the typed/provenance/versioned primitives and represented-field validation identified there; this document does not claim the complete schema or GUI is implemented.

## 8. Explicit open items — retained, not decided by reconstruction

| Item | Status | Constraint on planning/implementation |
|---|---|---|
| Initial organism placement-record ownership | **ESTABLISHED** | Run configuration owns immutable initial placement inputs (location, position, heading, explicit footprint); organism initialization creates initial biological/spatial state; Environment maintains occupancy/collision indexing. |
| Salinity representation | **ESTABLISHED** | Derive salinity from dissolved material composition; exact calculation, basis/speciation details and numeric value remain open. Do not add an independent duplicate salinity field. |
| Water availability | **ESTABLISHED** | Represent physical water quantity only. Accessibility is handled by organism capabilities; do not add a separate environmental accessibility measure. Capability semantics remain open. |
| Complete initial-world field/quantity schema and profile coverage | **INCOMPLETE** | Complete field-by-field coverage and units/bases before declaring schema complete. |
| Environmental energy-source records | **INCOMPLETE — POLICY ESTABLISHED** | General optional source records may be supplied by profile and matter only when used by a valid biological transformation. No fixed source categories, source identities, values, gradients or universal presence are established; detailed schema remains incomplete. |
| Per-patch condition and phase-volume status/provenance; universal physical validity | **PARTIALLY IMPLEMENTED** | Status/provenance is recorded for represented temperature, pH and pressure fields and all five phase-volume categories with patch/field coverage, canonical units, profile checks, absent-versus-zero preservation and required-unresolved run gating. Requiredness is supplied by the selected profile and is not inferred. Material inventory/composition/distribution fields remain uncovered; approved ranges/cross-field rules are not invented and remain open. |
| Profile-specific material inventory/distribution and composition | **INCOMPLETE** | Exact immutable catalog-version and patch-inventory reference validation is implemented; composition basis, profile-specific admitted material set, distribution parameters/provenance and conservation behavior remain open. |
| Approved numeric ranges, defaults and physical-consistency rules | **UNDECIDED unless separately sourced** | No arbitrary defaults or bounds. |
| Configuration/model/catalog/schema compatibility and migration policy | **OPEN DESIGN/IMPLEMENTATION WORK** | Specify explicit version compatibility and migration behavior. |
| Empty parameter-set rejection | **PROVISIONAL implementation constraint only** | Current constructor behavior is not a scientific or universal profile requirement. |
| Exact serialization/hash format, parameter registry, RNG algorithm/streams, intervention semantics and numerical tolerances | **OPEN DESIGN/IMPLEMENTATION WORK** | Resolve under the relevant implementation/persistence contracts without weakening the invariants. |

## 9. Completion gates

Step 7.8 is not fully complete merely because this reconstruction is approved or because a typed configuration primitive exists.

The contract may be marked **SPECIFICATION COMPLETE** only when:

- the general configuration schema is field-complete and cross-referenced to its governing sources;
- each field has a declared owner, type, unit/basis, requiredness, status and provenance policy;
- the initial-MVS profile overlay is complete for all admitted quantities and catalog references, or explicitly records a justified unresolved dependency that prevents run readiness;
- initial placement ownership is established; salinity and water-availability semantics are resolved where needed for the target profile, or remain explicit blockers rather than guessed;
- universal physical-validity checks are enforced; profile-specific preferred/biological operating ranges and additional ecological cross-field constraints are not required by the 2026-12-02 approval; environmental energy-source record schema remains open;
- GUI requirements are cross-referenced to the approved GUI specification;
- validation, persistence, versioning and acceptance contracts are linked and consistent;
- the board, decision register, roadmap, implementation map and tests all point to the same contract and preserve the same statuses.

A run/profile may be declared **READY TO INITIALIZE** only when all required fields for that selected profile are resolved and its validation/acceptance checks pass. A profile-specific unresolved value may block that profile without imposing a universal restriction on other profiles.

## 10. Reconstruction and change history

This contract was created with explicit user approval on 2026-12-01 to re-home/reconstruct Step 7.8 from the surviving sources in §1. The missing original text remains unrecovered. This reconstruction does not retire the Step 7.8 number, change any existing scientific decision, resolve the open items in §8, or claim implementation completion.

See [Step 7.8 Recovery Record](STEP-7.8-RECOVERY-RECORD.md) for the source inventory and recovery boundary.


## 11. Explicitly approved schema directions — 2026-12-01

The user approved the following architecture directions for material and environmental configuration:

1. Material identity, material composition and spatial/owner allocation are separate. A named material such as clay may have a constituent composition; a patch or organism inventory separately records how much of that material is present. The composition basis and exact representation remain open.
2. Material composition does not imply biological usability. Organism access to constituents is governed by actual acquisition capabilities and valid mutable transformations, not a universal usable fraction or a fixed material-level usability flag.
3. Environmental material distribution supports multiple recipe kinds. The GUI participates in environment customization by allowing recipe selection/configuration and inspection of the resulting explicit patch allocations. Recipe families, parameters and stochastic semantics remain open. The generated allocation must be reproducible and preserve configured world totals.
4. Environmental energy-source records are conceptually separate from substrate inventories and ATP. ATP remains the single intracellular spendable currency. The closed initial MVS has no implicit external energy input; no external source is added unless an approved active process/profile requires one. General profiles may explicitly represent environmental sources.

These are architectural approvals, not permission to invent a composition basis, recipe family, source type, numerical value, or biological access rule. Profile-specific requiredness, status and provenance must remain explicit.


## 2026-12-02 approval refinement — profile metrics, temporal sources and spatial conditions

- **Salinity:** each profile declares the derived salinity metric and basis; salinity is calculated from dissolved material composition. No universal metric/basis is imposed. Avoid double-counting species; exact metric equations and inputs remain open.
- **Environmental energy sources:** configuration supports static initial availability and optional temporal availability/input profiles. Temporal behavior is opt-in. Source identity, quantities, schedules, external-boundary rules and runtime use remain to be specified; no source is universally present.
- **Initial environmental conditions:** support uniform values and patch-specific values. This is a representational capability, not approval of any gradient, interpolation, stochastic assignment or preset value.

The schema remains incomplete until these alternatives have typed fields, provenance/status coverage and validation tests.


## 2026-12-02 approval refinement — reference salinity, source accounting and spatial assignment

The user approved these refinements:

- **Initial reference-profile salinity metric — UNDECIDED (D):** do not select a metric or basis for the initial reference profile until its reference chemistry is finalized. The previously established general rule remains: salinity is derived from dissolved material composition, and each environment profile declares its own metric and basis. No universal metric/basis is imposed; species accounting must avoid double-counting. This refinement does not reverse the general representation policy; it explicitly leaves the reference profile's concrete choice open.
- **Environmental energy-source profiles — ESTABLISHED (C):** support static initial availability and optional temporal profiles, and represent external supply/input separately from environmental consumption/depletion. These are distinct accounting/process concepts and must not be collapsed into one undifferentiated time-varying availability curve. Temporal profiles remain opt-in. This does not establish any source identities, categories, values, schedule, consumption mechanism, boundary behavior, or runtime coupling.
- **Initial-condition spatial assignment — ESTABLISHED (C):** support uniform defaults, reusable spatial assignment definitions, and explicit patch-level values/overrides. The schema must preserve the distinction between a reusable assignment definition and the resulting patch values, with field/patch provenance. No gradient formula, interpolation, localized-deposit shape, stochastic assignment, precedence beyond explicit patch overrides of the uniform default, or profile values are approved.

These decisions refine configuration representation only. They do not complete the initial-world schema or authorize runtime environmental energy dynamics.


## 2026-12-02 approval — reference chemistry representation

The user approved the following configuration directions:

1. Represent dissolved composition as an explicit inventory of identified chemical species and their quantities. Bulk analytical measurements/totals may be stored separately as measurements; do not add them again to the species inventory or double-count their quantities.
2. Preserve three distinct constituent states: explicitly absent, explicitly zero, and unresolved/not yet characterized. An omitted value must not silently collapse these states.
3. Preserve the specified initial species composition as the configuration input and support a separate speciation-validation result. Do not require an equilibrium solver merely to represent the initial composition, and do not imply that such a solver is implemented.

This approval does not select the constituent list, concentrations, analytical methods, equilibrium constants, speciation algorithm, numerical tolerances or reference-profile salinity metric. The latter remains undecided until reference chemistry is finalized. Typed fields, status/provenance coverage and validation tests are still required before this contract is implemented completely.

## 2026-12-02 approval — reference freshwater chemistry scope and uncertainty

The user approved the following:

1. Use a hybrid profile: explicitly quantify selected dissolved species and separately record useful bulk analytical measurements. Do not double-count measurements as additional species inventory.
2. Specify major constituents in the initial reference profile. Leave trace constituents unresolved unless required later; unresolved must not be interpreted as absent or zero.
3. Ground the representative natural freshwater reference environment in published measurements without selecting one specific real-world water body. Preserve provenance and source limitations.
4. Store nominal values with optional uncertainty metadata (for example, ranges or reported measurement uncertainty). Metadata alone does not trigger runtime sampling.

This does not approve any specific species, concentration, analytical measurement, publication/source, uncertainty value, or salinity metric/basis. Those remain open. The reference-profile salinity metric/basis remains undecided until the chemistry values and composition are finalized.

## 2026-12-02 approval — reference freshwater data selection

The user approved:

1. Anchor the reference population in inland surface waters (lakes and rivers), not an unspecified mixture of all freshwater types.
2. Derive nominal values by aggregating measurements from multiple comparable published datasets. The statistical aggregation method and dataset-comparability criteria remain open.
3. Represent a static initial reference condition; seasonal or dynamic chemistry is outside this initial profile decision.
4. Retain conflicting published measurements and document how nominal values are selected. Do not automatically discard constituents because sources disagree.

This establishes the evidence and scope strategy, not specific datasets, sources, values, statistical methods, quality thresholds, constituents or salinity metric/basis. Those remain open. The concrete reference-profile salinity metric/basis remains undecided until chemistry is finalized.

## 2026-12-02 approval — reference freshwater dataset comparability

The user approved:

1. Include multiple geographic regions and retain climate/geographic context to evaluate regional differences.
2. Require documented sampling conditions; exclude measurements that cannot be interpreted reliably. Minimum metadata and reliability criteria remain open.
3. Select the nominal-value statistic separately for each constituent based on distribution and available evidence. No specific statistic is approved.
4. Retain observations unless there is a documented measurement or data-quality reason for exclusion. Natural extremes are not automatically outliers to discard.

This defines evidence handling, not the statistical methods, metadata thresholds, exclusion criteria or source datasets. Preserve traceability from source observations through exclusions and nominal-value selection. The reference-profile salinity metric/basis remains undecided until chemistry is finalized.


## 2026-12-02 approval — reference chemistry constituent scope

**ESTABLISHED configuration requirements**

- Cover major dissolved ions, dissolved inorganic carbon species, and dissolved nutrients in the initial reference-profile scope.
- Represent dissolved CO2, bicarbonate and carbonate as identified species, with a separately derived aggregate dissolved-inorganic-carbon total. The aggregate is derived metadata/quantity, not a second inventory contribution.
- Permit dissolved oxygen as an optional profile constituent; it is not universally required.
- Represent characterized nutrients as individual dissolved chemical species. Permit separately recorded aggregate analytical nutrient measurements where available.

**Schema and validation implications**

Keep identified-species quantities separate from bulk analytical observations and derived aggregates. Validate derivation/accounting links so aggregates cannot be double-counted as inventory. Preserve distinctions among omitted, unresolved, explicitly absent and explicit zero values. Optional profile constituents do not become zero or absent merely because they are not configured.

**Not decided:** complete species catalogue, nutrient species selection, concentrations, units/analytical methods for particular datasets, equilibrium/speciation solver, constants, tolerances, and initial reference-profile salinity metric/basis. This approval defines scope and representation, not chemistry values or an executable chemical model.

## 2026-12-02 approval — reference freshwater data admissibility

**ESTABLISHED evidence requirements**
- Prefer directly measured values; allow derived values when methods, inputs and uncertainty are documented.
- Retain lake/river distinction and combine observations only when comparability is justified for the constituent.
- Preserve sampling-date and seasonal context in dataset comparison; the initial reference profile remains static.
- Accept peer-reviewed publications, government monitoring datasets and other documented scientific datasets meeting evidence requirements.

Schema/audit implications: source records must preserve measurement-versus-derivation status, derivation inputs/method/uncertainty, waterbody class, sampling date/seasonal context, source type, and rationale for any pooling or exclusion. No specific dataset, statistical estimator, seasonal window, comparability rule or numeric threshold is selected by this approval.


## 2026-12-02 — research-source cross-reference

Candidate freshwater chemistry sources, documented parameter coverage, metadata strengths/caveats, direct links and unresolved evidence questions are recorded in [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md). Treat all sources as candidates only; sample-level extraction and constituent-specific comparability assessment remain outstanding.


## 2026-12-02 — sample-level research mapping update

See [REFERENCE-FRESHWATER-DATASET-RESEARCH.md](REFERENCE-FRESHWATER-DATASET-RESEARCH.md) for GLORICH documented parameter columns, units, sample identifiers, source-reference fields, censor/derivation flags, LAGOS-US surface-layer constraints, GRQA cross-source cautions and the GEMStat v3 correction. The pass is documentation-level only; raw sample rows and parameter-specific counts remain outstanding.
