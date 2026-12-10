# Step 0.1 — Environmental Model and Generation Specification

> **Decision status:** This contract translates approved decisions into an implementable environmental model boundary. It does not approve new scientific values, equations, transport laws, defaults or biological requirements. Scientific status is governed by the [Decision Status Register](DECISION-STATUS-REGISTER.md).
>
> **Milestone scope:** This document specifies the environmental data model and initial-world generation contract needed to complete the Step 0.1 configuration foundation. Runtime transport and environmental dynamics are specified as later work and are not pulled into Step 0.1 implementation scope.
>
> **Governing decisions:** `EVO-ENV-001`, `EVO-WORLD-001`, `EVO-MAT-001`, `EVO-ENER-001`, `EVO-CONFIG-001`, `EVO-SW-001`.
>
> **Status:** Specification IN PROGRESS. The environment identity and conceptual domain definition are recorded in the [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md). Field-level schemas, profile values, allocation algorithms, vertical/spatial representation and several physical/chemical derivations remain explicitly unresolved.

## 1. Purpose and design objective

Define the environmental representation and configuration-time generation contract for EvoSim 2.0. The model must represent enough physical, chemical and spatial detail to support meaningful material availability, organism-environment interaction and later environmental dynamics, without simulating every ion or molecule as an individual entity.

The environment is a spatially distributed, finite world. It contains explicit patches, patch-local physical quantities, material inventories and environmental conditions. Organisms interact with these state domains through their own capabilities and valid transformations. The environment does not decide whether a material is biologically usable.

The implementation must support:
- scientifically traceable reference profiles and alternative profiles;
- heterogeneous spatial distributions and user-authored environments;
- aggregate material quantities with explicit composition where needed;
- derived environmental properties without duplicated independent state;
- reproducible generation from a versioned configuration and random seed;
- conservation/accounting constraints that later runtime systems can enforce;
- a clean separation between configuration-time initialization and runtime environmental change.

The governing design principle is **minimum sufficient scientific representation**: retain the information required to calculate or validate model behavior; do not add molecular-resolution state unless a separately approved behavior requires it.

## 2. Authority, scope and status vocabulary

### 2.1 Authority order

1. The approved developmental board is the scientific decision authority.
2. The [Decision Status Register](DECISION-STATUS-REGISTER.md) records the current status and exact board-card crosswalk for stable decision IDs.
3. This document translates those decisions into an environmental contract; it cannot broaden them.
4. The [Development Roadmap](DEVELOPMENT-ROADMAP.md) controls milestone sequencing and implementation progress.
5. Rust core is the sole authority for simulation behavior. GUI and analysis tools are clients/observers.

If this contract conflicts with the board or register, stop the affected work and reconcile the discrepancy. Do not resolve it by choosing the most convenient implementation.

### 2.2 Status meanings

- **ESTABLISHED** — explicitly approved requirement; implementation must preserve it.
- **PROVISIONAL** — a scoped reference choice or software abstraction that must remain revisable.
- **UNDECIDED** — no complete rule/value has been approved; do not invent one.
- **IMPLEMENTED / VERIFIED** describe software status only and never upgrade scientific status.

A field can have an established meaning while its numerical value, derivation or requiredness remains undecided.

### 2.3 In scope

- Environmental domain boundaries and ownership.
- World/patch representation as used by environment configuration.
- Environmental material identity, composition and aggregate inventory.
- Physical water quantity and patch-local conditions.
- Derived quantities, especially salinity.
- Optional environmental energy-source records.
- Initial condition assignment and the five approved distribution recipe families.
- Additive recipe layering, reproducibility, provenance and generation validation.
- Requirements and acceptance tests for configuration-time generation.

### 2.4 Explicitly outside Step 0.1 implementation scope

- Runtime material redistribution or fluid-flow execution.
- Runtime energy transfer, replenishment, depletion or source scheduling.
- Organism acquisition, membrane transport, metabolism or material usability.
- Biological transformation execution and ATP generation/consumption.
- Physical movement execution, collision response or organism-environment interaction mechanics.
- Scheduler, runtime interventions and full simulation-time advancement.

These systems must be compatible with this contract, but their implementation belongs to later milestones. The roadmap remains authoritative for sequencing.

## 3. Environmental state model

### 3.1 World and patches — ESTABLISHED

The world is a **finite explicit set of pointy-top hexagonal patches** using axial coordinates. Interior patches have up to six edge-sharing neighbors. There is no implicit wraparound. Patch identity and membership are explicit; the world is not defined as a rectangular grid.

The historical “40×40” notation does not establish 1,600 patches or a rectangular shape. For the first M1 reference world, the user has approved a regular pointy-top axial-hex disk of radius 15 patches: all integer (q,r) satisfying max(|q|, |r|, |q+r|) ≤ 15, for 721 horizontal patches. This is a profile-specific finite-world choice, not a universal engine limit; alternative finite user-authored worlds remain supported. The approved first-profile M1 geometry is a 100 µm world-uniform effective depth and 1.0 nL geometric capacity per patch. Therefore each regular hex has area 10,000 µm² and centre-to-centre spacing d = 107.4569931823542 µm, derived from A=(√3/2)d²; V=A·h. The prior d=100 µm / 0.8660254 nL geometry is superseded. The 721-patch reference world has 7.21e-10 m³ (721 nL) total geometric capacity. These geometry values are scoped to the approved first M1 profile and do not define lake bathymetry or runtime water depth. The lake-environment model additionally requires a distinct per-patch bathymetric water depth and bed elevation; these are not the same field as global geometry h. A patch's water-surface elevation is derived from its bed elevation plus local water depth. Exact schema and vertical datum remain unresolved.

Organism spatial state remains distinct from patch topology:
- continuous Cartesian position;
- one of twelve distinct headings separated by 30 degrees;
- explicit axial-patch footprint.

The twelve organism headings are not the six patch-neighbor directions. Position, heading and footprint must not be inferred from one another.

### 3.2A Lake-like water-column depth and equalization — HIGH-LEVEL TARGET RETAINED; REPRESENTATION AMENDED BY EVO-WORLD-002

The 2026-12-02 approval of a continuous nonuniform water-depth scalar per patch and a 2D-only aggregated water column is superseded by EVO-WORLD-002. Each patch has the same invariant geometry depth `h = 100 µm` in the approved first M1 profile. A water-bearing vertical column at horizontal coordinate (q,r) is represented by explicitly present uniform-depth patches at layer indices k; differing local vertical extents are represented by differing stack counts, not by varying the depth of individual patches. The initial single-cell MVS uses one patch depth. Patch volume is V=A·h, with A=(√3/2)d²; for M1, `d = 107.4569931823542 µm` and `h = 100 µm`, yielding 1.0 nL. The first M1 reference profile uses the approved radius-15 horizontal footprint with exactly one patch layer at every horizontal coordinate (721 occupied patches total). This one-layer starting profile does not constrain the engine: the world representation must continue to support explicitly stacked patches and differing stack counts in future profiles.

The previously approved connected-water equalization target by water-surface elevation remains a high-level environmental behavior. Its exact reconciliation to discrete columns remains open: bed/base datum, water-surface derivation, vertical and lateral connectivity, partial occupancy of a top patch, wetting/drying, barriers, flow equations, rates/capacities, timestep and stability method. Vertical adjacency does not itself authorize water transfer. Internal transfers must conserve water; boundary fluxes remain explicit and accounted. Do not implement hydrodynamics or automatic water movement during initial configuration generation until the required contracts are approved.

### 3.2 Patch as the environmental spatial unit

A patch is the local accounting and environmental-state unit. It may contain:
- finite material inventories;
- physical water quantity and, where represented, phase/volume information;
- local environmental condition values;
- derived quantities computed from the appropriate underlying state;
- optional source/sink or boundary-related state when explicitly configured.

A patch is not required to represent every material in every profile. Absence, explicit zero, unresolved and not-applicable are distinct states. A missing record must not be interpreted as zero.

Patch capacity/volume constraints apply only where the selected physical representation defines the relevant quantities and their basis. The current configuration implementation includes a patch/field-keyed phase-volume ledger with five categories, canonical m³ units and status/provenance coverage; absent ledger and explicit zero are distinct. This is implementation capability, not a decision that every profile must provide every category. Profile-supplied requiredness and any further physical consistency rules remain unresolved. Do not derive occupied volume from mass without an applicable density/phase relationship. Do not invent aqueous fraction or universal density/depth.

### 3.3 Material identity, composition and quantity — ESTABLISHED

Environmental compounds and heterogeneous materials are represented through the shared material system. They are not additional canonical internal resource types R1–R10. Material identity, material composition and inventory allocation are separate concepts.

- A chemically defined material may carry elemental stoichiometry and only the chemical detail required by the selected profile.
- A heterogeneous material identifies constituent materials by mass fraction and may be explicitly partially characterized.
- Nested heterogeneous composition preserves its hierarchy; circular composition references are invalid.
- A patch inventory entry identifies a material definition/version and a typed quantity with an explicit basis/unit.
- Composition does not imply biological accessibility or a universal usable fraction. Access depends on organism capabilities and valid acquisition/transformations.

The model is aggregate: a quantity of a material is represented as a typed amount, not as individually tracked molecules. Species-level chemical records are retained where a profile or derived property requires them.

### 3.4 Physical water quantity — ESTABLISHED

Water availability in the environment means **physical water quantity only**. There is no separate environmental “accessibility” score or field. Whether an organism can access or acquire water is determined by its capabilities and later interaction mechanics.

Water quantity, aqueous volume and total patch volume are not interchangeable. The relevant basis must be explicit wherever a concentration or phase-volume calculation uses them.

### 3.5 Environmental conditions

Conditions are patch-local state or derived properties. The current foundation has typed representations for temperature, pH and optional pressure, with field/status/provenance sidecars. Their presence in the code does not mean every profile must supply every field.

The following rules apply:
- Temperature is stored canonically in kelvin; Celsius is an input/display conversion.
- pH uses its distinct finite logarithmic dimensionless type; it is not an additive material quantity.
- Pressure, where represented, has an explicit pressure unit and provenance.
- Requiredness is supplied by the selected profile; no universal condition-field set is assumed.
- Validation enforces universal physical validity only unless a profile-specific scientifically supported rule is separately approved.
- Biological preferred ranges, ecological suitability thresholds and cross-field rules are not silently added as universal constraints.

The initial lake-like profile is a static initial condition. This does not require seasonal or diurnal runtime simulation.

### 3.6 Salinity — ESTABLISHED meaning; derivation UNDECIDED

Salinity is derived from dissolved material composition using a profile-declared metric and basis. It is not an independent arbitrary field competing with the dissolved inventory.

Still UNDECIDED:
- the initial reference profile's salinity metric and basis;
- exact species/constituent inputs;
- the composition-to-salinity calculation;
- treatment of incomplete speciation and uncertainty;
- any profile-specific numerical value.

Until those are approved, preserve the dissolved composition and record salinity as unresolved/not yet derivable. Do not substitute a generic “total dissolved solids” calculation or a conductivity conversion without an approved basis.

### 3.7 Dissolved and non-dissolved material

The model distinguishes the chemical identity/composition of a material from its physical phase or location. A dissolved species inventory is not interchangeable with a bulk or total analytical measurement.

Where both are recorded:
- measured/analytical aggregates remain observations or derived summaries, not additional species inventory;
- aggregate totals must not be counted again as independent constituents;
- dissolved, particulate, suspended, sediment-associated and other phases remain distinct where the profile requires them;
- an uncharacterized fraction is not automatically assigned to a known species.

The five-category phase-volume ledger and its status/provenance behavior are already represented in the Step 0.1 configuration implementation; see [Step 0.1 configuration implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md). What remains UNDECIDED is profile-specific admission/requiredness, physical interpretation and cross-field consistency, plus speciation/equilibrium calculations and cross-phase conversion mechanisms.

### 3.8 Environmental energy sources — optional capability ESTABLISHED; schema UNDECIDED

The configuration may contain optional environmental energy-source records. They support static initial availability and temporal profiles, and distinguish external supply from environmental consumption/depletion.

These records are not a second intracellular spendable energy currency. ATP remains the single abstract intracellular spendable energy currency. Chemical energy in substrates is not duplicated as an independent ATP-like reserve.

UNDECIDED:
- source categories and identities;
- source-specific units/quantities and spatial representation;
- gradients and temporal-profile schema;
- source conversion/capture mechanics;
- external flux and depletion equations.

No fixed source-category list or universal environmental energy field is established. An absent source record, zero availability and unresolved availability must remain distinguishable.

## 4. Initial reference environment and scientific evidence

### 4.1 Reference scenario — ESTABLISHED

The initial freshwater reference scenario is **lake-like**. Reservoir observations contribute to its evidence base as a distinct, traceable stratum; reservoir identity/origin and relevant context must remain visible. Exact weighting and constituent-specific comparability rules remain unresolved. “Typical” means a deliberately selected, scientifically plausible baseline, not a literal global mean or pooled median.

The reference scenario is static at initialization. It is a profile-scoped starting condition, not a universal ecological or engine constraint.

**Existing MVS overlay — preserve its complete scope:** [Step 7.8 §4.1](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) records the initial-MVS overlay, not universal defaults. It specifies the finite axial-hex world and six-neighbor/no-wrap topology; the geometry relationships \(A=(\sqrt{3}/2)d^2\) and \(V=A h\); first-profile M1 values `d = 107.4569931823542 µm` and `h = 100 µm` as established by BCC193 (superseding BCC186's earlier spacing); the first M1 reference profile now uses the approved radius-15 footprint (721 horizontal coordinates) and one patch layer per coordinate; this does not impose a universal count on other profiles; temperate near-neutral freshwater at 20 °C, 101.325 kPa and pH 7.2; and a closed finite-world boundary with no implicit replenishment, atmospheric oxygen exchange or energy input. Concentration-based quantities use actual local aqueous volume, distinct from nominal patch volume, organism occupancy and aggregate solid occupancy. A finite dissolved-oxygen reference is retained only if an active MVS process uses oxygen; the fermentative organism must not silently depend on aerobic metabolism. The overlay also requires environmental material pools only as needed by active capabilities, with essential nutrient supply and substrate/ATP accounting kept distinct. This environmental specification does not silently supersede or generalize any of these entries. Their applicability to the lake-like reference profile must be reconciled explicitly; keep them scoped to the existing MVS overlay unless the governing board explicitly changes that scope.

The initially suggested water-based presets are editable starting layouts: lakebed, puddle, tide pool and deep-sea hydrothermal vent. These do not imply that the lake reference profile has been numerically completed, nor do they make the presets fixed ecological templates.

### 4.2 Evidence requirements — ESTABLISHED

Reference chemistry evidence must:
- prefer directly measured constituent values; derived values are admissible only with documented methods, inputs and uncertainty;
- use lake observations as the primary profile evidence and reservoir observations as a contributing, separately identified stratum; retain origin/type and relevant context, with weighting and constituent-specific comparability still to be established;
- retain river identity as comparative evidence and pool river observations into the lake-like profile only where constituent-specific comparability is documented;
- retain sampling dates and seasonal context, even though the initial profile itself is static;
- include multiple geographic regions and retain geographic/climate context;
- require documented sampling conditions and exclude measurements that cannot be interpreted reliably;
- choose the statistical method separately for each constituent based on its distribution and available evidence;
- retain unusual natural observations unless a documented measurement/data-quality reason justifies exclusion;
- preserve source, method, unit, fraction/speciation, depth, date, waterbody class and relevant quality flags;
- distinguish raw observations, site summaries, harmonized data products and modelled estimates;
- identify source overlap and provenance before pooling records.

For dissolved inorganic carbon, dissolved CO2, bicarbonate and carbonate are separately identified species with a separately derived aggregate total. The aggregate must not be counted as another independent constituent.

Dissolved oxygen is an optional profile constituent, not a universal requirement. Omission, explicit absence, zero and unresolved remain distinct.

Nutrients are represented as individual dissolved species where characterized. Optional analytical aggregate nutrient measurements may be retained as observations, not additional species inventory.

### 4.3 Research status and evidence boundary

The research workstream has identified and audited candidate sources, schemas, provenance, source overlap and licensing constraints. The freshwater research PR is [PR #1 — freshwater dataset access and schema audit](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/1). Its research records distinguish source reconnaissance from raw-observation extraction.

The evidence currently supports selection of a lake-like reference concept and an evidence strategy. It does **not yet establish** a completed, validated joint chemistry profile or numerical concentrations. In particular, source-level marginal distributions from different sites/dates must not be combined into a synthetic joint profile. A source's total record count is not proof of lake-only coverage or independent evidence.

Current extraction priorities:
1. EPA National Lakes Assessment (NLA) 2022 as the first coherent co-measured lake/reservoir chemistry dataset, subject to obtaining and analyzing its observation rows and metadata.
2. LAGOS-US LIMNO if access to the relevant release is confirmed; retain access/release limitations.
3. NLA 2017/2012 for temporal/subtype comparisons.
4. Water Quality Portal WQX 3.0 as an expansion route.
5. GEMStat v3 and SWatCh v2 as global cross-checks with class, method, fraction and lineage controls.
6. PHALK as a harmonized site-summary cross-check, not an independent raw replicate; resolve its license discrepancy before redistributing extracts.
7. GLORICH for river-specific comparisons, not silent pooling into the lake baseline.
8. AWQDFGL for lake-linked physical/contextual measurements where method and missingness limitations permit; its pooled marginal distributions do not establish joint chemistry.

No concentrations, estimator, source weights, lake subtype, salinity metric or profile-specific chemistry values are approved by this specification.



### 4.4 Baseline profile record requirements

Each profile field/value must retain:
- stable field/parameter identity and schema version;
- typed value or explicit unresolved/absent state;
- canonical unit and quantity/speciation basis where applicable;
- profile scope;
- status (approved, derived, provisional or unresolved);
- source citation/record lineage;
- measurement or derivation method;
- sampling context and applicable uncertainty;
- rationale for inclusion, transformation, aggregation or exclusion.

The profile must not hide a pooled estimate behind a single number. Where a value is selected from a distribution, preserve the underlying evidence summary and selection rationale. Where joint co-occurrence is unavailable, do not claim a matched profile.

### 4.5 Environment-first identity and conceptual structure

The approved ecological character is **high productivity**, the approved physical structure is **mixed** (water column, sediment and shoreline/nearshore variation), and the approved research scope is **essential only**. These approvals define the target environment without assigning numerical resource values. They do not establish a named trophic class, bloom/hypoxia condition, lake subtype, vertical layering, organism community or numerical concentrations.

The authoritative conceptual definition, proposed minimum environmental state taxonomy, exclusions and remaining structural gates are maintained in the [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md). That blueprint must be completed at the conceptual/schema level before numerical resource extraction is narrowed to a final variable list. The established lake-like reference class and reservoir evidence stratum in §4.1 remain in force.

## 5. Initial environment configuration and generation

### 5.1 Configuration ownership and immutability — ESTABLISHED

The immutable versioned environment configuration owns initial environmental conditions, world geometry/topology, material distributions, parameter status/provenance, profile selection, model/catalog/schema pins and random seed/setup as applicable. It describes the initial world, not live evolving state.

The World/Environment owns live environmental state. Organisms own their live biological state. Engines coordinate/evaluate operations; they do not become duplicate state owners.

A run pins the exact configuration and relevant model/catalog/schema versions. Editing configuration creates a new immutable version. Validation of a candidate configuration occurs before run creation and fails atomically when required data are invalid or unresolved.

### 5.2 Initial condition assignment — ESTABLISHED

Initial conditions support:
1. uniform defaults;
2. reusable spatial assignment definitions;
3. explicit patch-level values/overrides.

**Approved precedence:** an explicit patch-level override overrides the uniform default for that patch. No additional precedence or conflict rule is approved for overlapping reusable spatial assignment definitions or their interaction with other assignment sources. Preserve the distinction between reusable definitions and resulting patch values, with field/patch provenance.

This assignment precedence is separate from material-recipe additive layering. It does not authorize a patch override to erase, replace or normalize additive recipe contributions. The remaining merge order/conflict behavior among reusable spatial assignments and recipe-derived allocations must be specified without changing either established rule.

### 5.3 Five material distribution recipe families — ESTABLISHED

The initial recipe framework supports:

1. **Uniform** — contributes material allocation across its selected target patch set without assuming a particular numeric value or target scope.
2. **Spatial gradient** — contributes a spatially varying allocation according to a configured gradient definition.
3. **Localized deposit** — contributes material to a configured localized target region/patch set.
4. **Explicit patch-by-patch allocation** — contributes user-authored quantities for identified patches.
5. **Seeded stochastic** — contributes a reproducible stochastic allocation using the run/configuration seed and an explicitly versioned algorithm/parameters.

These are family semantics, not completed algorithms. The exact target-selection language, family parameters, equations, stochastic distribution, random-stream policy, quantity-entry modes and validation rules remain UNDECIDED.

The GUI must ultimately expose these families through comprehensible authoring controls, but the GUI must not define or execute the scientific allocation behavior. Rust core owns validation and generation.

### 5.4 Additive layering — ESTABLISHED

A material distribution may combine multiple recipe layers. Every selected layer contributes to the combined distribution; contributions accumulate rather than replacing or taking precedence over earlier layers.

For material (m) and patch (p), the intended high-level accounting relationship is:

[
Q_{m,p}^{generated} = sum_{k=1}^{n} C_{m,p,k}
]

where (C_{m,p,k}) is the typed contribution of layer (k) to that material/patch, once its family-specific algorithm is approved. This is an accounting expression of additive layering, not an approved recipe formula or a new sign/range rule.

The generated world total is calculated from the resulting patch allocations:

[
Q_{m,world}^{generated} = sum_{p in P} Q_{m,p}^{generated}
]

No predetermined total is required. No automatic normalization, scaling or redistribution is performed to force a target total. An optional user-defined world-total limit is UNDECIDED and must not be silently imposed.

The layer sequence is retained for provenance/configuration identity. Sequence order does not imply precedence. The exact numeric representation, rounding, overflow behavior and quantity reconciliation remain implementation details to specify without changing additive semantics.

### 5.5 Reproducibility and provenance

Generation must be reproducible for an identical immutable configuration, model/catalog/schema versions, seed, generator algorithm/version and execution policy. A stochastic recipe must not depend on uncontrolled ambient randomness.

Every generated patch/material allocation must be traceable to:
- the selected profile and configuration version;
- source material definition/version;
- contributing recipe layer(s);
- recipe family and parameter set/version;
- explicit seed/random-stream identity for stochastic contributions;
- any direct patch override or assignment source;
- the resulting aggregate quantity and unit/basis.

Preserve recipe contributions or an equivalent auditable derivation record. Do not retain only a final quantity if that makes the result impossible to explain or reproduce.

### 5.6 Initial presets and customization

The initial suggested preset families are lakebed, puddle, tide pool and deep-sea hydrothermal vent. They are editable starting configurations, not fixed ecological restrictions.

The first completed numerical reference profile is lake-like. Other presets may remain templates with unresolved values until their own evidence/configuration is available. The environment authoring model must permit custom profiles and user-authored spatial allocations; it must not require users to accept a preset's quantities or layout.

Terrestrial presets are outside the initial preset set. This is a scope boundary for the initial presets, not a claim that the general engine can never represent terrestrial environments.

## 6. Runtime environmental dynamics — specified constraints, not Step 0.1 implementation

### 6.1 Redistribution architecture — ESTABLISHED

One configurable redistribution system handles material/energy-specific movement rules. It is not one universal equation applied to all materials or sources.

Material movement is restricted to edge-adjacent hex patches. Transfers account for:
- material-specific transport properties and mobility;
- local driving gradients/availability;
- relevant environmental conditions;
- barriers and constraints;
- capacity and rate limits;
- the resulting source and destination state.

Each material transfer conserves the identity and quantity of that material unless a separately recorded external boundary flux or valid transformation changes the accounting domain.

### 6.2 Not yet selected

The following remain UNDECIDED and must be selected per material/mechanism with scientific and numerical justification:
- transport law/rule family;
- definition of the driving gradient;
- direction and quantity per update;
- time integration and timestep coupling;
- transport coefficients and calibration;
- phase coupling, dissolution/precipitation and speciation coupling;
- numerical stability, tolerances and error handling;
- fluid-flow or higher-resolution mechanisms, if justified.

Adjacency is not a transport algorithm. Do not silently choose Fickian diffusion, Darcy flow, advection, a cellular automaton rule or a fixed per-tick transfer percentage as a universal default.

### 6.3 Boundaries — ESTABLISHED classes; mechanics UNDECIDED

Closed, open and reservoir boundary concepts are distinct.

- A **closed** boundary permits no unrecorded external material/energy exchange.
- An **open** boundary permits exchange only through explicitly represented and accounted fluxes.
- A **reservoir** boundary represents a separately defined external domain/source/sink with explicit exchange accounting; it is not simply an unlimited concentration clamp unless that behavior is separately approved.

These are conceptual distinctions, not complete executable contracts. Flux direction, source/sink identity, finite/infinite reservoir treatment, rates, driving conditions, temporal behavior and conservation-ledger representation remain UNDECIDED.

Do not confuse reservoir observations contributing to the lake-like reference evidence with a runtime reservoir boundary condition. They are separate meanings.

## 7. Validation and invariants

### 7.1 Universal configuration checks

The configuration/generation validator must check, where applicable:
- unique stable world, patch, material, recipe and profile identities;
- finite explicit patch set and valid axial coordinates;
- valid neighbor relationships and no implicit wraparound;
- material definition/version resolution against the pinned catalog;
- valid composition references, mass fractions and acyclic composition hierarchy;
- typed quantities with explicit units/bases and physically valid finite values;
- required/optional/unresolved/absent/zero consistency;
- exact profile scope and status/provenance coverage for required fields;
- phase-volume ledger consistency with its patch/field/category status metadata, when supplied;
- valid recipe-family identifiers and family-specific schema versions;
- valid target patch references;
- additive-layer contribution accounting;
- deterministic seed and generator identity for stochastic layers;
- explicit patch override/assignment provenance;
- no implicit normalization or hidden source/sink;
- configuration/model/catalog/schema version-pin consistency.

Only universal physical validity is established for environmental operating-range validation. Do not impose preferred biological ranges, lake ecological thresholds or profile-specific chemistry constraints without an approved source.

### 7.2 Conservation/accounting requirements

For generation:
- each material's resulting world quantity equals the sum of its generated patch quantities;
- each patch quantity equals the sum of the approved contributions assigned to it, plus any separately defined initial contribution that is part of the same accounting model;
- no material is silently created, discarded, normalized or redistributed;
- material identity and quantity basis are preserved through generation;
- analytical aggregate observations are not added to species inventories as additional matter.

For runtime transfers (later milestone):
- internal patch-to-patch transfers conserve each material across the world;
- external boundary exchange is explicit and recorded;
- transformations account for inputs, outputs, coproducts and residuals under their own contracts;
- environmental energy sources are not duplicated as ATP-like stores.

### 7.3 Atomicity and error behavior

Candidate configuration validation and generation must be atomic. If any required validation or generation step fails, no partially generated world is published as valid. Return structured diagnostics identifying field/recipe/patch/material and rule where possible.

A required unresolved value blocks generation only when the selected profile or enabled behavior requires it. Optional unresolved fields remain explicitly unresolved. Do not coerce unresolved to zero, absent or a default.

## 8. Conceptual schema map

This section defines domains and relationships, not final Rust type names or complete serialized schemas.

| Domain | Minimum conceptual content | Status / boundary |
|---|---|---|
| World | World identity/version, finite patch set, topology, geometry parameters, boundary definitions | Axial-hex topology ESTABLISHED; first M1 profile footprint ESTABLISHED at radius 15 (721 horizontal coordinates), one layer thick; geometry `d = 107.4569931823542 µm`, `h = 100 µm` ESTABLISHED for that profile; 1.0 nL geometric volume per patch. Other profiles remain configurable. |
| Patch | Stable patch identity, axial coordinate, local material inventory, local condition records, optional phase-volume records | Spatial unit ESTABLISHED; complete required field set profile-specific/UNDECIDED |
| Material definition | Stable material identity/version, chemical or heterogeneous composition, characterization status | Shared material model ESTABLISHED; profile material catalog/value set incomplete |
| Inventory entry | Material reference/version, typed quantity, unit/basis, status/provenance | Separate identity/composition/allocation ESTABLISHED; full per-entry metadata contract incomplete |
| Condition field | Typed value, unit, field status, profile scope and provenance | Temperature/pH/optional pressure primitives exist; universal field set not established |
| Derived property | Derived value/status, derivation identifier/version, input references, unit/basis and uncertainty/provenance | Salinity must be derived; exact derivation UNDECIDED |
| Energy source | Source identity/type, quantity/availability, spatial/temporal scope, external supply/consumption distinction | Optional records ESTABLISHED; schema and source categories UNDECIDED |
| Recipe layer | Layer identity/order, family/version, target, parameters, seed reference where relevant, provenance | Five families and additive layering ESTABLISHED; family algorithms/parameters UNDECIDED |
| Assignment/override | Target scope, field/material, value or contribution, source/provenance | Uniform defaults, reusable spatial assignments and explicit patch overrides ESTABLISHED; merge semantics UNDECIDED |
| Generated world record | Configuration/run pins, patch outputs, calculated world totals, generation provenance | Reproducibility and calculated totals ESTABLISHED; exact persistence schema incomplete |
| Boundary exchange | Boundary class, material/source, direction, quantity/rate/time and provenance | Boundary classes ESTABLISHED; mechanics UNDECIDED |

## 9. Implementation responsibilities and interfaces

### 9.1 Rust core

Rust core owns authoritative:
- world and patch state;
- material/catalog identity and inventory validation;
- environmental configuration and profile validation;
- recipe schema validation and generation algorithms;
- deterministic random generation;
- generation provenance and resulting world totals;
- structured diagnostics and atomic publication.

Existing code already supplies primitives for finite axial-hex world representation, boundary classes, patch-local material inventories and conditions, material composition, typed parameter/provenance records, recipe-family identifiers/layer plans, and immutable environment/run configuration pins. These are partial foundations, not a complete environment schema or functioning recipe generator.

### 9.2 GUI

The GUI is a non-authoritative configuration client. It should ultimately provide:
- selection/customization of an editable starting profile;
- material selection from a versioned catalog;
- material quantity and composition authoring;
- selection and composition of the five recipe families;
- spatial target/patch assignment;
- visible additive layer contributions and calculated world totals;
- status/provenance display for approved, derived, provisional and unresolved fields;
- validation diagnostics before run creation.

The GUI must not calculate authoritative scientific outcomes, silently fill unresolved values, normalize recipe totals, or mutate live simulation state.

### 9.3 Analysis tools

Analysis tools may extract, compare and summarize source data; estimate distributions; inspect co-occurrence; quantify uncertainty; and generate reviewable profile candidates. They do not become a second runtime model. Every proposed profile value must be traceable to source observations and a declared method before being promoted into a versioned configuration.

## 10. Unresolved specification register

The following items remain open. Their presence here is deliberate and is not permission to implement a guessed default.

| ID | Open item | Required resolution | Blocks |
|---|---|---|---|
| ENV-SPEC-001 | Reference chemistry values and profile subtype/context | Complete row-level evidence analysis, co-occurrence, class filtering, uncertainty and baseline selection | A run-ready numerical lake profile |
| ENV-SPEC-002 | Required constituent/species list and profile field requiredness | Reconcile active profile behavior with chemistry evidence; distinguish species from analytical aggregates | Complete profile material schema |
| ENV-SPEC-003 | Initial reference salinity metric/basis and derivation | Select metric, species inputs, method and uncertainty treatment | Derived salinity value |
| ENV-SPEC-004 | Reference world patch count/radius and explicit finite patch membership | SATISFIED for the first M1 reference profile: radius-15 axial-hex disk (721 horizontal coordinates), exactly one patch thick (721 occupied patches). Do not infer 1,600 patches from legacy 40×40 notation. First-profile M1 geometry is established by BCC193 (`d = 107.4569931823542 µm`, `h = 100 µm`, 1.0 nL per patch), superseding BCC186's earlier centre spacing. Alternative profiles remain configurable. | First M1 profile's spatially allocated finite environmental stock |
| ENV-SPEC-005 | Profile-specific phase/aqueous-volume admission and physical semantics | Define which of the implemented phase-volume categories apply to the selected profile, requiredness, aqueous-volume basis and any supported physical consistency rules; do not infer density or phase fractions | Profile-specific concentration/capacity validation where required |
| ENV-SPEC-006 | Five recipe-family parameter schemas and allocation algorithms | Define target selection, parameters, units, equations, stochastic distributions and validation | Executable material recipe generation |
| ENV-SPEC-007 | Remaining assignment/recipe merge semantics | Define conflicts among overlapping reusable spatial assignments and their interaction with recipe-derived allocations; preserve the established patch-override-over-uniform-default rule and independent additive recipe layering | Deterministic configuration resolution |
| ENV-SPEC-008 | Material inventory/composition status and provenance coverage | Complete field-level schema and profile-specific requiredness | Fully traceable run-ready material profile |
| ENV-SPEC-009 | Environmental energy-source schema | Define source identity, quantity, spatial/temporal profile and external exchange semantics | Configured energy-source behavior |
| ENV-SPEC-010 | Runtime material transport law per material | Select and calibrate law, gradients, rates, timestep coupling and numerical method | Environmental redistribution implementation |
| ENV-SPEC-011 | Closed/open/reservoir executable boundary contracts | Define flux accounting, finite/infinite reservoir behavior, direction, rate and time dependence | Runtime boundary exchange |
| ENV-SPEC-012 | Dissolved/particulate/solid phase and chemical-speciation coupling | Define only the required profile-specific phase/species behavior and derivations | Higher-resolution chemistry/phase dynamics |
| ENV-SPEC-013 | Generation precision and numeric error policy | Define canonical arithmetic/rounding, overflow and tolerance policy consistent with reproducibility | Production-grade deterministic generation |
| ENV-SPEC-014 | Reconcile existing initial-MVS overlay with lake-like reference-profile decision | Verify the Step 7.8 §4.1 board crosswalk and determine whether its 20 °C, 101.325 kPa, pH 7.2 and closed-boundary entries remain MVS-only or apply to the lake-like reference profile; do not generalize them by inference | Reconciled initial reference-profile contract |
| ENV-SPEC-015 | Stacked-column vertical extent and water-level schema | Define vertical datum/base elevation, explicit per-column stack membership/counts of uniform-depth patches, water-surface derivation, wet/dry state, optional top-patch partial occupancy and reconciliation with aqueous phase volume and patch capacity; real-lake bathymetric observations are not required | Validated layered column geometry and water quantity |
| ENV-SPEC-016 | Connected-water equalization and flow mechanics | Implement the approved water-surface-elevation equalization target; define connected-water topology, adjacent-patch flow rule, gradient, rate/capacity, timestep, wetting/drying and numerical stability while preserving water accounting | Runtime water redistribution/equalization |

### 10.1 Decision discipline

No item above is closed by a plausible implementation, a passing test, or a source's pooled median. A proposed resolution must:
1. identify the affected stable decision ID(s);
2. cite the exact board card or obtain a new explicit approval;
3. record evidence and rationale;
4. update this contract, register and roadmap;
5. define implementation and verification obligations.

## 11. Acceptance criteria for the environmental configuration/generation contract

The following are acceptance criteria for the configuration/generation slice, not claims that runtime dynamics are implemented.

1. A finite explicit axial-hex world can be configured without interpreting the historical 40×40 notation as a rectangle or 1,600 patches.
2. Each patch has stable identity and valid topology; neighbor relationships are edge-adjacent and no wraparound is inferred.
3. Organism position, twelve-heading orientation and explicit footprint remain separate.
4. Environmental material references resolve against pinned material definitions/versions.
5. Chemically defined and heterogeneous material composition preserve their approved semantics and reject circular references.
6. Inventory quantities have explicit units/bases; unresolved, absent and zero are not conflated.
7. Patch conditions and optional phase-volume records retain field-level status/provenance and profile scope.
8. Salinity cannot be supplied as an independent competing environmental field; it is derived only when an approved metric/basis and required inputs exist.
9. Water quantity is represented physically; no independent environmental accessibility field is introduced.
10. Optional energy-source records, if used, remain distinct from materials and organism ATP.
11. All five recipe families can be represented in configuration without pretending their algorithms are already specified.
12. Multiple recipe layers accumulate; no recipe-layer precedence, normalization or target-total scaling is silently introduced.
13. World totals are calculated from resulting patch allocations.
14. Stochastic generation is reproducible from pinned seed/algorithm/version.
15. Initial condition defaults, reusable spatial assignments and patch overrides retain provenance; their merge semantics are explicit before execution.
16. Invalid or required-incomplete configuration fails before run creation, with no partially published world.
17. GUI and analysis clients cannot bypass Rust-core validation or become authoritative simulation engines.
18. Every unresolved scientific parameter remains explicitly unresolved until approved.

Runtime redistribution, boundary flux execution, chemical kinetics, biological acquisition and organism interaction are not acceptance criteria for Step 0.1 generation implementation.

## 12. Traceability

| Requirement area | Decision IDs | Governing repository sources |
|---|---|---|
| Material identity/composition/inventory and recipe families | `EVO-MAT-001` | [Decision Status Register](DECISION-STATUS-REGISTER.md); [Step 0.1 configuration implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) |
| World topology and spatial state | `EVO-WORLD-001`, `EVO-MOVE-001`, `EVO-SPAT-001` | [Decision Status Register](DECISION-STATUS-REGISTER.md); [Architecture](ARCHITECTURE.md); [Step 0.1 cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) |
| Environment fields, salinity, water and redistribution | `EVO-ENV-001`, `EVO-MAT-001`, `EVO-ENER-001` | [Decision Status Register](DECISION-STATUS-REGISTER.md); [Step 0.1 configuration implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) |
| Versioned initial configuration and provenance | `EVO-CONFIG-001`, `EVO-SW-001` | [Step 7.8 Configuration & Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md); [Traceability protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) |
| Research evidence and profile selection | `EVO-ENV-001`, `EVO-CONFIG-001` | [Freshwater research PR #1](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/1) |

**Board anchors:** See [Decision Status Register §5](DECISION-STATUS-REGISTER.md#5-stable-decision-ids-and-board-crosswalk) for the authoritative exact page/card crosswalk. The Environment page is the primary board home for `EVO-ENV-001` and `EVO-WORLD-001`; the Shared Material System page governs `EVO-MAT-001`; the configuration/MVS pages govern `EVO-CONFIG-001`.

---

**Specification status:** Consolidated environmental model and generation draft; document-level cross-artifact reconciliation completed 2026-12-02. The approved patch-overrides-uniform-default rule, existing phase-volume implementation boundary and full initial-MVS overlay are reflected here. Unresolved items in §10 remain open. The separate developmental-board read-back remains open as AUD-042; this draft does not claim that the full specification, environment generator or runtime transport is complete.


## 11. Approved environmental material catalogue and recipe-generation framework — Levels 1–11

The [Environment-First Blueprint §10](ENVIRONMENT-FIRST-BLUEPRINT.md#10-approved-environmental-material-catalogue-and-composition-architecture--levels-111-2026-12-02) records the complete approved conceptual decisions. This section translates them into the Step 0.1 contract boundary.

### 11.1 Material description hierarchy

The environment supports distinct descriptive levels without conflating them:
- Base environmental material identities/families (Level 1).
- Compositional composites (Level 2).
- Higher-level environmental formations/distributions (Level 3).
- Patch-local material domains and states (Level 4).
- Patch material accounting descriptors (Level 5).

Environmental material identities are not restricted to the ten internal functional resource types R1–R10. Composite and formation labels do not replace constituent identities. Dissolved and suspended are states/locations within the water column, not additive water inventories. Shoreline/nearshore is spatial context tied to substrate elevation and water level. Accounting must prevent double-counting.

### 11.2 Recipe and profile templates

The approved recipe library (Level 6) contains typical lake water, nutrient-bearing water, suspended particulate mixture, mineral lakebed sediment, mixed lakebed sediment, organic-rich sediment, shoreline substrate and carbonate-rich sediment.

The approved assignment methods (Level 7) are direct patch assignment, regional assignment with optional variation, and procedural distribution. Procedural assignment can use the five established distribution recipe families: uniform, spatial gradient, localized deposit, explicit patch-by-patch and seeded stochastic.

The approved patch-profile library (Level 8) contains deep-water, shallow-water, open-water, sediment-rich, shoreline and exposed-bed profiles. Recipes and profiles are configurable templates, not mutually exclusive classifications or mandatory ingredients.

### 11.3 Spatial and generation rules

Level 9 permits gradual neighboring variation and geographically/materially justified sharp boundaries. Material transfers are adjacent-patch and material-specific under the established architecture, with conservation unless an explicit source, sink or transformation applies. No transport law, coefficient or rate is selected by this approval.

Level 10 establishes the conceptual initial-generation order: world geometry and patch elevations; water distribution; substrate materials; dissolved water composition; suspended materials; spatial variation; validation. This order does not pull runtime environmental dynamics into Step 0.1.

Level 11 distinguishes core biological inputs, environmental structure/context materials, and conditional materials. Presence is not usability; organism capabilities and valid acquisition/transformation pathways determine whether environmental materials can supply internal resources.

### 11.4 Step 0.1 implementation boundary

These approvals establish the conceptual catalogue, recipe templates, profile templates, assignment methods, accounting descriptors and generation dependency order. They do not approve numerical concentrations, fixed recipe proportions, exact mineralogy, exhaustive species lists, sediment dimensions, organism-independent usable fractions, detailed chemical pathways, runtime transport equations or coefficients. Those remain open. Level 12's eight recipe assessments have since been completed and conceptually approved. The next activity is numerical composition research and calibration, beginning with Recipe 1 (typical lake water). No numerical baseline, recipe proportions or calibrated values are approved.



## 2026-12-02 approval — Level 12 recipe assessments and evolutionary-origin rule

The user approved the conceptual assessments for Level 12 Recipes 1–5 and the revised Recipe 6 framework. These are composition structures only; no numerical concentrations, fixed proportions, recipe calibration, or runtime process rates are established.

### Approved Level 12 recipe structures

1. **Recipe 1 — Typical lake water:** background freshwater matrix comprising water; major dissolved cations (calcium, magnesium, sodium, potassium); major anions (bicarbonate/carbonate, sulfate, chloride); dissolved silica; dissolved organic material where justified; dissolved nitrogen and phosphorus constituents; other essential constituents; and dissolved gases where relevant. ANC/buffering is a chemical property, not an additional inventory. pH is not interchangeable with ANC. Dissolved and total nutrient measurements are distinct. This is a scientifically plausible background matrix, not a universal lake composition or a numerical baseline.
2. **Recipe 2 — Nutrient-bearing water:** an additive enrichment layer over the background water matrix. Distinguish dissolved inorganic nitrogen (ammonium/ammonia, nitrate, and nitrite where useful), dissolved organic nitrogen, particulate/bound nitrogen, dissolved inorganic phosphorus (orthophosphate), dissolved organic phosphorus, and particulate/bound phosphorus. Total N/P are aggregate accounting/measurement views, not extra inventories. Nutrient presence does not imply biological availability, a bloom, hypoxia, or contamination.
3. **Recipe 3 — Suspended particulate mixture:** fine inorganic particles; organic detrital particles; biological particulate material; and mixed particulate aggregates/flocs. Aggregation is organization of existing material, not an additional inventory. Turbidity is not a direct mass measure. Settling and resuspension transfer existing material between water-column and bed domains. Biological particles require an eligible source within the simulation's evolutionary tree under the later-approved provenance rule.
4. **Recipe 4 — Mineral lakebed sediment:** silicate mineral material; carbonate mineral material; reactive iron/manganese minerals; and conditional other secondary inorganic minerals. Particle size is an independent physical descriptor, not another material inventory. Porewater is distinct from solid sediment and is not double-counted.
5. **Recipe 5 — Mixed lakebed sediment:** mineral fraction; coarse organic detritus; fine decomposed organic matter; and mixed organomineral aggregates. Organic source provenance (inside/outside lake) and mineral association are descriptors, not additional inventories. This recipe is subject to the evolutionary-origin restriction below: biological organic matter cannot be imported from an assumed external ecosystem.
6. **Recipe 6 — Organic-rich sediment:** the initial independently populated recipe is withdrawn/reframed. It is not a required initial environmental recipe. Organic-rich sediment is an emergent formation that may develop through material generated by organisms in the simulated evolutionary tree. Its composition, provenance, decomposition state and associated mineral fraction remain traceable; no substantial pre-existing biological biomass is assumed.

### Governing evolutionary-origin rule for biological organic matter — EVO-MAT-002 — APPROVED

All **biological organic matter** in the simulated environment must originate from organisms belonging to the evolutionary tree being simulated.

- The initial environment contains no assumed pre-existing biological biomass, dead organisms, biological detritus, biological waste, or biological organic deposits from an external/pre-existing ecosystem.
- Biological material enters environmental inventories through simulated organisms' growth, metabolism, waste, death, turnover and decomposition, as supported by configured capabilities and modeled processes.
- Biological material and its transformed products retain traceable provenance to their simulated biological source where relevant to accounting.
- Abiotic organic compounds may exist only where scientifically justified and relevant. They are explicitly distinguished from biologically produced material and do not imply an external biological community.
- The environment must not spontaneously generate biological organic matter or replenish it to sustain organisms.
- Biological particulate matter in Recipe 3 and biological organic components of Recipe 5 must obey this rule.
- Recipe 6 is an emergent sediment formation, not an independently seeded initial recipe. Organic-rich deposits can accumulate only through permitted, traceable sources and transformations.
- This rule does not prohibit inorganic mineral material or scientifically justified abiotic organic compounds.

### Recipe 7 — Shoreline substrate — APPROVED

Shoreline substrate represents geological material at the submerged, partially submerged and exposed transition around the lake. Shoreline is a physical location/condition, not a separate biological ecosystem.

Four components:
1. **Consolidated mineral substrate:** exposed rock and bedrock.
2. **Coarse unconsolidated mineral material:** boulders, cobbles, gravel and sand.
3. **Fine unconsolidated mineral material:** silt and clay.
4. **Mixed mineral deposits:** mixtures of the preceding mineral materials.

Particle size, compaction, slope and exposure are descriptors, not additional inventories. Component distribution depends on local geology, wave exposure, fetch, slope, shelter and water-level variation; sheltered settings may accumulate finer material while exposed settings may retain coarser material, but these are tendencies rather than universal rules.

The shoreline may be submerged, partially submerged or exposed according to bed elevation and water-surface elevation. Material may exchange with adjacent lakebed and suspended inventories through erosion, transport and deposition. No separate terrestrial ecosystem or initial vegetation/biological debris is assumed. Biological material remains subject to the approved evolutionary-origin rule. No universal shoreline composition or numerical proportions are established.

### Recipe 8 — Carbonate-rich sediment — APPROVED

Carbonate-rich sediment is an optional geological/environmental formation, not a mandatory feature of every lakebed and not inherently a biological deposit.

Four components:
1. **Calcite-rich material:** calcite and magnesium-bearing calcite, including fine carbonate mud and larger mineral grains.
2. **Other calcium carbonate forms:** aragonite, included conditionally where the environmental chemistry and geological setting justify it.
3. **Calcium-magnesium carbonate material:** dolomite and related forms, conditional rather than assumed in every freshwater setting.
4. **Mixed carbonate sediment:** carbonate minerals combined with silicate, clay and other inorganic sediment, including marl-like mixtures.

Mineral identity and particle size are descriptors of these components, not additional inventories. Carbonate may enter as detrital geological material or form through abiotic precipitation under suitable chemical conditions. Dissolution and precipitation transfer material between solid sediment and dissolved environmental inventories; the same material must not be double-counted as both mineral and dissolved ions. Carbonate minerals may influence water chemistry and buffering through modeled dissolution/precipitation, but alkalinity or dissolved ions are not duplicate sediment inventories.

Geological/detrital and abiotic carbonate are permitted where scientifically justified. Biological carbonate, including shells and skeletal structures, is excluded from the initial environment and may appear only if produced by organisms in the simulated evolutionary tree. No universal carbonate composition, precipitation mechanism/rate or numerical proportion is established.

### Shared accounting and scope constraints

- Material identity, composition, quantity, physical state, location and organism-relative usability remain distinct as applicable.
- Dissolved, suspended, particulate, deposited, bound and porewater states must not be conflated.
- Aggregate measurements/totals do not create additional material inventories.
- Nutrient-bearing particles and organic compounds must not be double-counted as freely dissolved nutrients.
- Presence does not imply biological usability; configured organism capabilities and valid acquisition/transformation pathways govern usability.
- The recipe structures are reusable and configurable. They do not require every recipe or component to be present in every initial world.
- Numerical values, proportions, chemical pathways, sediment dimensions, transport laws/rates and runtime implementation remain open.



## BCC192 — profile-scoped synthetic initial concentration field

For the approved BCC190 radius-15 one-layer reference world, the initial L-aspartate concentration field is user-approved as a synthetic scenario: 663 patches at 2 nM background and 58 patches at 15 nM in three compact clusters (20/19/19) centered at axial coordinates (-7,0), (7,0), and (0,7). The exact deterministic coordinate assignment and evidence boundary are documented in [BCC192](research/BALANCED-CLOSURE-CYCLE-192-USER-APPROVED-SYNTHETIC-L-ASPARTATE-INITIAL-FIELD.md). The 15 nM concentration and cluster arrangement are not measured Lake Zurich patch values; BCC191's 2 cm sampling interval remains a scale limitation.

The Rust core module `m1_initial_field` exposes this assignment as a reproducible configuration/data contract. Conversion to absolute moles requires an explicit aqueous volume for each patch. Production World seeding, exact material catalog identity/version, environmental conditions and atomic initial-state integration remain separate implementation gates. No uptake or D6 execution is implied.


## BCC194 — materialized M1 reference World

The approved BCC192 concentration assignments and BCC193 geometry can now be materialized by `crates/evosim-core/src/m1_world.rs` into an actual finite engine `World`. The builder creates 721 patch records, one exact-version L-aspartate aggregate inventory per patch, an exactly reconciled aqueous phase allocation, and a T0 phase-volume ledger with 1.0 nL aqueous and zero other represented categories per patch. Finite molar stocks are derived from each concentration and `WorldGeometry::patch_volume()`, avoiding a second independent volume constant.

The builder requires explicit world ID, origin, boundary condition, exact material ID/version and immutable material catalog. It applies the approved initial-MVS conditions uniformly to all patches: 20 °C (293.15 K), pH 7.2, and 101.325 kPa (101325 Pa). The exact catalog definition must carry chemically defined identity CHEBI:29991. No catalog or material-version default is selected. The test catalog is a fixture only. Production catalog admission and integration into a fully validated versioned `EnvironmentConfiguration` and run remain open.
