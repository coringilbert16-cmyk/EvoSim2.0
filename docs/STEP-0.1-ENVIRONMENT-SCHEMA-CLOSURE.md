# Step 0.1 — Initial Environment Schema Closure

**Status:** Approved implementation scope; field schema and code coverage in progress  
**Authority:** EVO-CONFIG-001, EVO-ENV-001, EVO-MAT-001, EVO-ENER-001  
**Governing contracts:** [Step 7.8](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md), [Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md), [Step 7.2 quantity/schema matrix](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile)

## 1. Purpose and boundary

This document reconciles the approved initial-world configuration requirements with the Step 0.1 executable schema. It is a configuration/schema contract, not a biological or environmental runtime model.

Step 0.1 owns immutable initial inputs, typed values, profile scope, status, provenance, referential integrity and pre-run validation. It does not execute environmental transport, chemical equilibrium, energy consumption, recipe generation dynamics, biological acquisition or material/energy transactions.

The existing `World`, `Patch`, `MaterialInventoryEntry`, `MaterialDefinition`, `MaterialCatalog`, `ConfigurationParameter<T>`, `PatchConditionMetadata`, `PatchPhaseVolumeMetadata` and `MaterialDistributionRecipePlan` remain the foundations. Extend these contracts; do not create a competing configuration hierarchy.

## 2. Cross-cutting field contract

Every admitted configuration field must preserve, as applicable:

- Stable field/entity identity and exact referenced definition/version.
- Typed value and canonical unit or conserved quantity basis.
- Profile scope and explicit required/optional status.
- APPROVED, DERIVED, PROVISIONAL or UNRESOLVED approval status.
- Source/record lineage, authoring provenance and rationale.
- Directly measured versus derived status; derivation method/version and input references when derived.
- Optional uncertainty metadata, kept separate from the nominal value.
- Explicit distinctions among omitted, not applicable, explicitly absent, explicit zero and unresolved/not characterized.
- Validation findings without silently repairing, normalizing or defaulting values.

Required unresolved fields block initialization. Optional unresolved fields remain unresolved. Unknown is never zero. A derived aggregate or analytical measurement is not an additional inventory contribution.

## 3. Material inventory and composition

### 3.1 Per-patch material inventory

The existing entry already stores material ID, exact definition version and typed quantity basis. The configuration extension must attach per-entry status/provenance without duplicating the quantity held by the patch inventory.

The profile declares its admitted material set and requiredness. Each entry's provenance identifies its source or derivation, rationale and profile. Exact catalog resolution remains mandatory. An absent entry, an explicitly absent material, a zero quantity and an unresolved quantity are distinct states.

### 3.2 Composition

Reuse the existing versioned material-composition hierarchy:

- Chemically defined identity with optional elemental stoichiometry.
- Heterogeneous constituent material references with mass fractions.
- Explicit complete versus partial characterization.
- Exact version-pinned constituent references and acyclic hierarchy.

Add profile-level status/provenance and characterization coverage where composition is admitted. Do not add elemental detail, species lists, accessibility flags or composition values unless the selected profile requires them. Biological accessibility is determined by organism acquisition/transformation capabilities, not a universal material property.

### 3.3 Quantity and conservation boundary

Preserve the approved amount/mass/count basis. Do not infer mass-to-volume conversion from density metadata alone. A recipe's generated world total is calculated from its patch allocations; no target total, normalization, scaling or silent redistribution is introduced.

## 4. Dissolved chemistry and analytical observations

### 4.1 Species inventory

Represent identified dissolved chemical species as explicit, profile-scoped inventory records with exact species/material identity and version, typed quantity or concentration basis, and field status/provenance. Concentration is referenced to the actual local aqueous volume where used; do not invent that volume or infer a conversion when it is unresolved.

The initial reference-profile scope includes major dissolved ions, dissolved inorganic carbon species and dissolved nutrients. CO2, bicarbonate and carbonate remain separate species records. Dissolved oxygen is optional. Trace constituents remain unresolved unless later required. The exact species catalogue, concentrations and requiredness are not selected here.

### 4.2 Analytical measurements

Represent bulk analytical observations separately from the species inventory. A measurement record preserves its measured/derived status, unit/basis, method, source lineage, sampling context, uncertainty and profile scope. It must not add measured totals to species inventory or create a second material pool.

The approved reference-evidence scope is inland surface waters (lakes and rivers), with multiple comparable published datasets, retained sampling/geographic/seasonal context, and documented exclusions/pooling. Dataset selection, nominal-value estimators, comparability thresholds and numerical values remain separate research work.

### 4.3 Derived aggregates and validation results

Derived aggregates (including dissolved inorganic carbon derived from its component species) are metadata/results with explicit input references and derivation version, not inventory entries. Preserve separately any speciation-validation result. Representing initial species composition does not require or imply an equilibrium solver.

Salinity is derived from dissolved composition; no independent competing salinity inventory/field is added. The initial reference-profile salinity metric, basis and derivation remain unresolved until chemistry is finalized. Alkalinity, charge balance and high-resolution speciation remain optional/profile-dependent; do not add them as universal requirements.

## 5. Environmental energy-source records

Support optional, profile-defined environmental energy-source records, distinct from material inventories and intracellular ATP. The schema must be able to preserve:

- Source identity/type as supplied by the selected profile, without a universal fixed category list.
- Static initial availability and its typed quantity/basis.
- Spatial scope or patch assignment.
- Optional temporal availability profile.
- External supply/input separately from environmental consumption/depletion.
- Status, provenance, source/derivation and uncertainty where applicable.

These records matter only when a valid biological transformation uses the source. No source identity, amount, gradient, schedule, consumption mechanism or universal presence is implied. Chemical energy carried by substrates remains associated with the substrate inventory. ATP remains the single intracellular spendable currency. The initial MVS receives no implicit external energy input.

## 6. Initial spatial assignment and material recipe representation

Keep two distinct concepts:

1. **Initial condition assignment:** uniform defaults, reusable spatial assignment definitions and explicit patch-level values/overrides. Explicit patch overrides supersede the uniform default for that patch. Conflicts among overlapping reusable assignments remain unresolved.
2. **Material distribution recipe layers:** uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation and seeded stochastic. Multiple layers contribute additively; sequence order does not imply precedence.

Represent each reusable assignment/layer with stable identity, target field/material and patch scope, family/version, typed parameters, status/provenance and seed/generator identity when stochastic. Preserve the distinction between recipe definition, contribution record and resulting patch value. Generated world totals are calculated from resulting patch allocations.

Do not implement or infer gradient equations, localized-deposit geometry, stochastic distributions, target-selection algorithms, merge behavior among overlapping reusable assignments, rounding policy or optional world-total limits until their governing contracts are approved. Do not normalize or scale contributions to force a predetermined total.

## 7. Validation obligations

Implement only established, general validation:

- Type/unit/basis and finite-value validity.
- Exact material/species/catalog/version references.
- Unique identities and valid patch targets.
- Required-field coverage and profile scope.
- Status/value-presence consistency, including absent/zero/unresolved distinctions.
- Composition fraction and acyclic-reference rules already supported by the material catalog.
- Analytical aggregate input references and non-double-counting.
- Assignment/recipe identity and schema-version integrity.
- Explicit provenance for direct values, overrides, generated contributions and derived results.
- Deterministic stochastic configuration identity where a seeded stochastic layer is admitted.
- Existing world/phase-volume capacity checks.

Do not add preferred biological operating ranges, lake ecological thresholds, equilibrium/speciation solvers, unsupported charge-balance rules, guessed salinity equations, implicit defaults, hidden energy sources or material accessibility flags. Cross-field physical rules are added only when an approved source defines them.

## 8. Implementation sequence and evidence

1. Add configuration-owned per-patch material inventory/composition status and provenance; validate exact coverage and catalog references.
2. Add typed dissolved-species, analytical-measurement, derived-aggregate and speciation-validation records, with no equilibrium solver.
3. Add optional environmental energy-source and static/temporal profile records, distinct from substrate inventories and ATP.
4. Add reusable initial-condition assignment and recipe-layer parameter/provenance records, while leaving unapproved algorithms unevaluated.
5. Integrate validation into immutable environment configuration and test missing/zero/absent/unresolved, duplicate, wrong-unit, wrong-profile, bad-reference, non-double-counting and atomic-failure cases.
6. Reconcile schema/version compatibility, implementation map, roadmap, tests and board.
7. Run adversarial foundation audit and full CI on the exact final Step 0.1 commit.

Each increment must preserve the nine-workstream balanced-closure method. A passing schema test is not evidence that scientific values or mechanisms have been selected. Step 0.1 closes only when every approved initial-world field is represented and traceable, all required invariants are tested, and final CI passes.
