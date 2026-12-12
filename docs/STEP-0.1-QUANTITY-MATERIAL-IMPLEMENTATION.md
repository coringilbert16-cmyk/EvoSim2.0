# Step 0.1 — Canonical Quantity and Material Contracts

> **Decision IDs:** [EVO-MAT-001, EVO-ENV-001, EVO-ENER-001, EVO-WORLD-001, EVO-CONFIG-001](DECISION-STATUS-REGISTER.md). These types establish representation and validation boundaries; they do not approve unlisted transport or biochemical equations.


> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** representation contracts, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implemented types do not approve biological conversion or transport rules.


**Status:** Initial Rust contract layer implemented. The current active-branch source is included in full CI run [46722792023](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46722792023), which passed on commit `c1446e0c47cda67bac5522c8a068309607555902`. This verifies the primitive contract layer at that earlier revision. The latest interim full CI run [46781684746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46781684746) passed 106 workspace Rust tests, formatting, Clippy and GUI build on code commit `d2150a17790563724b047b3e0afeb1881953fa48`. This does not close the remaining Step 0.1 audit or prove material-ledger conservation, which is not implemented here.

## Implemented

- SI-valued finite quantity wrappers: nonnegative amount of substance (mol), mass (kg), energy (J), area (m²), volume (m³), length (m), thermodynamic temperature (K), pressure (Pa), and a strictly positive material mass density (kg/m³). Mass density is a distinct semantic type from mass concentration despite sharing the same dimensions.
- Material inventory basis is explicit: amount of substance, mass, or integral count.
- Checked addition/subtraction rejects overflow, negative balances, and incompatible material quantity bases.
- Zero is a valid quantity. Absence remains represented separately (for example, `Option<T>`).
- Material definitions have stable typed identity, positive version, and non-empty display label. They may carry a versioned composition description separate from inventory allocation.
- Chemically defined compositions retain a required chemical identity and optional elemental stoichiometry; molecular detail is not mandatory unless the selected profile needs it. Heterogeneous compositions retain exact-version constituent material references and typed dimensionless mass fractions constrained to [0, 1]. Complete characterization requires the characterized fractions to account for the whole mass; partial characterization explicitly permits an uncharacterized remainder and does not force known fractions to sum to 100%. Catalog construction validates heterogeneous constituent references against exact material definition versions. Nested heterogeneous compositions are supported without flattening: each constituent resolves to its own version-pinned definition and composition hierarchy. Catalog construction rejects self-references and multi-definition cycles. Nested heterogeneous compositions are retained as a hierarchy (not flattened); self-references and multi-definition cycles are rejected.
- `MaterialDensityProperty` records a material ID/version, positive typed density, explicit density basis (pure-substance reference, particulate bulk, effective aggregate, or mixture/solution), physical phase, reference temperature/pressure, source and uncertainty/range. It is stored in a version-pinned `MaterialCatalog` and must reference an exact material definition version.
- Inventory entries retain material identity, definition version, and quantity basis.
- No conversions between mass, amount, and count are inferred. Such conversions require explicit approved material properties and rules.

## Scientific boundaries preserved

- A material definition does not imply biological usability, membership in R1–R10, or participation in any transformation.
- This implementation does not classify glucose, clay, quartz, or any other named substance into a functional resource category.
- Energy in joules is a physical quantity, not an ATP reserve and not a spendable environmental energy currency.
- No material-specific density values, density-basis selections, mass-to-volume conversions, molecular weights, reaction stoichiometry, rates or calibration values are introduced. The `MassDensityKgPerCubicMetre` type validates the dimension and positivity; `MaterialDensityProperty` records identity/version, phase, explicit basis, reference conditions, source and uncertainty/range. Chemical elemental stoichiometry is optional composition metadata only; it does not define reaction stoichiometry. Exact catalog integration and version/reference validation are implemented. Composition status/provenance, profile-specific inventory fields and any mass-to-volume conversion rule remain open. Nested composition is approved and implemented; recipe families and GUI authoring semantics remain open.
- Quantity wrappers validate representation only; domain owners and transaction logic will enforce conservation and inventory ownership.

## Initial-world quantity-to-schema mapping

The completed field-by-field Step 7.2 mapping is maintained in the [Step 0.1 cross-artifact audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md#step-72-quantity-to-schema-matrix--initial-world-profile). It distinguishes canonical quantity dimensions from field semantics and records which types are implemented, conditionally required, or still unresolved. In particular, mass concentration and material density share kg/m³ dimensions but are not interchangeable semantic fields; salinity requires an explicit basis; water availability must not duplicate the water inventory; and alkalinity requires a separate equivalent-concentration definition if a profile enables that chemical resolution. No additional wrapper is approved solely by this mapping.

## Known limitations / next work

- Floating-point SI values are used for continuous quantities. Deterministic canonical serialization, precision policy, and tolerance policy remain to be specified before persistence or cross-platform replay is claimed.
- Environmental energy-source potential/state and ATP quantity need separate domain records; this layer only supplies the distinct physical joule quantity.
- `MaterialCatalog` now pins an immutable catalog version, resolves exact material ID/version pairs, validates density-property references against exact definitions, and resolves patch inventory entries without latest-version fallback. `EnvironmentConfiguration::validate_against_catalog` checks the catalog version pinned by the configuration and every patch-local material reference. Composition status/provenance, profile-specific inventory/distribution fields and material-property authoring remain open.
- `MaterialDensityProperty` is integrated into the immutable version-pinned `MaterialCatalog`; configuration validation checks its exact material definition reference. It is not yet admitted by the initial-MVS parameter schema. Per-field status/provenance for material inventory/composition/distribution fields and mass-to-volume derivation remain open. Phase-volume status/provenance is implemented separately in the configuration sidecar. Pure crystal density must not be substituted for particulate bulk or effective aggregate density; mixture/solution density must not be obtained by averaging pure densities.
- Property-based conservation tests belong with the material ledger and atomic transaction implementation, not in these primitive wrappers alone.

## Latest verification

The material-composition representation, typed mass-fraction bounds and catalog-reference tests passed the full CI workflow on commit `7153518674f738ce270df31ebf2ddf6537309888`: [run 46787903089](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46787903089). Rust formatting, Clippy with warnings denied, all 114 workspace Rust tests, and GUI typecheck/build passed. This verifies the current representation layer only; it does not complete material inventory/composition status-provenance coverage, recipe authoring or the full initial-world schema.

The phase-volume ledger, positive finite material-density quantity, and version-pinned `MaterialDensityProperty` record passed the full repository CI workflow on commit `aa9fe67e817c7d4e36487c4a808901c45c7d322b`: [run 46778369701](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46778369701). Both Rust engine checks (formatting, Clippy and workspace tests) and GUI typecheck/build completed successfully. This verifies the implemented representation and tests; it does not close catalog integration, material composition, profile status/provenance, or mass-to-volume derivation. The immutable `MaterialCatalog` and `EnvironmentConfiguration::validate_against_catalog` implementation then passed the same full workflow on commit `9889648e4124c84b6f71c8619c1fea53e6558779`: [run 46779068201](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46779068201). Exact catalog/version resolution is verified; material composition, complete material-profile fields and their status/provenance, and mass-to-volume derivation remain open. Phase-volume status/provenance is now implemented separately. The latest full CI also passed on code commit `d2150a17790563724b047b3e0afeb1881953fa48`: [run 46781684746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46781684746).

## Tests added
- Typed square-metre area representation and canonical unit validation (`area_uses_canonical_square_metre_unit`).
- Positive finite material mass-density representation, distinct from mass concentration (`material_density_is_positive_finite_and_distinctly_typed`).
- Version-pinned material density property metadata, basis/phase distinction, reference conditions, source, and explicit uncertainty/range state (`density_property_retains_material_version_basis_phase_conditions_and_source`, `density_basis_categories_remain_distinct`, `density_property_requires_nonzero_version_and_nonempty_source`, `density_uncertainty_must_contain_the_stated_density_or_explain_absence`).
- Exact material catalog version/definition resolution, density-property referential integrity, and configuration-to-catalog inventory validation (`material_catalog_resolves_exact_versioned_definitions_and_density_properties`, `material_catalog_rejects_duplicate_definition_versions`, `material_catalog_rejects_density_properties_without_exact_definitions`, `material_catalog_inventory_resolution_requires_exact_version`, `configuration_validates_material_references_against_exact_catalog_version`, `configuration_rejects_a_catalog_version_mismatch`, `configuration_rejects_unknown_patch_material_references`).

- Reject negative, NaN, and infinite continuous values.
- Accept explicit zero and distinguish it from absence.
- Reject arithmetic across incompatible material quantity bases.
- Detect integer count overflow.
- Preserve separate joule-valued energy type.
- Validate material definition identity, version, and display label.
- Allow chemical identity without unnecessary molecular detail and optional elemental stoichiometry.
- Validate heterogeneous constituent mass fractions, explicit complete/partial characterization, and exact-version catalog references.
- Preserve material identity/version/basis in inventory entries.


## Approved material-schema directions — 2026-12-01

The user approved a three-way distinction:

- **Material definition:** identity/version of the modeled substance (for example, clay).
- **Material composition:** the constituent materials and their composition within that definition.
- **Inventory allocation:** the quantity of the defined material assigned to a particular patch or organism-owned structure.

The user further approved the two-part composition representation: chemically defined compounds carry only the chemical detail required by the selected profile (identity alone is valid; elemental stoichiometry is optional), while heterogeneous materials identify constituent materials and their mass fractions. Partially characterized heterogeneous compositions are explicitly supported; known fractions need not sum to 100% when characterization is partial. The implementation represents complete versus partial characterization separately and validates exact-version constituent references.

Composition does not confer biological usability. Whether an organism can access or process a constituent depends on that organism's actual acquisition capabilities and valid transformation definitions. Do not encode a universal usable fraction or fixed material-level usability flag.

Environmental distribution uses five established recipe families: uniform, spatial gradient, localized deposit, explicit patch-by-patch allocation, and seeded stochastic. Multiple families may be combined within one material distribution through additive layering: contributions accumulate rather than replacing or taking precedence over earlier contributions. Generated per-patch allocations must be explicit, inspectable and reproducible. Each recipe contributes quantities additively; the resulting world total is calculated afterward as the sum of all resulting patch quantities, not supplied as a predetermined target. No automatic normalization or scaling is performed. The calculated aggregate is preserved through generation and subsequent allocation. Any optional user-defined world-total limit is a separate, undecided feature. Recipe quantity authoring is fully customizable; no single quantity-entry mode is imposed, and users may author the desired spatial allocation. Initial suggested biome layouts are limited to small water-based environments: lakebed, puddle, tide pool and deep-sea hydrothermal vent. These are editable starting presets, not ecological constraints; terrestrial biome presets (including forests, deserts and tundra) are out of scope for this initial set. Preset-specific values and recipe configurations are not approved. Exact contribution formulas, blending, family-specific parameters, allocation algorithms and stochastic semantics remain undecided. Density metadata remains separate and does not authorize mass-to-volume or composition derivation.

Environmental energy-source records, where needed by a profile, remain distinct from substrate material inventories and intracellular ATP. ATP remains the single intracellular spendable currency; the closed initial MVS has no implicit external energy input.

**Next implementation gate:** add field-level status/provenance for material composition and inventory records, complete the profile-specific initial inventory fields, and specify the recipe parameter/algorithm contract boundaries for GUI-authored environment customization. The five recipe families and additive combination rule are established; their contribution arithmetic, quantity reconciliation, blending and stochastic semantics remain undecided. Biological accessibility is capability/transformation-dependent; no universal usability fraction is authorized. Energy-source types and profile-specific fields remain undecided; no numerical values are inferred.


## Approved quantity customization and initial biome-preset scope — 2026-12-01

The user approved fully customizable recipe quantities. The authoring experience must not impose one fixed quantity-entry mode; users can customize the desired spatial allocation. The established five recipe families and additive layering/world-total rules continue to apply. Exact recipe arithmetic, family parameters, allocation algorithms and stochastic semantics remain undecided.

The initial suggested biome layouts are restricted to small water-based environments: lakebed, puddle, tide pool and deep-sea hydrothermal vent. These are editable starting presets, not fixed ecological rules or constraints on what users may simulate. Terrestrial biome presets, including forests, deserts and tundra, are out of scope for this initial preset set. No preset-specific quantities, material lists or environmental values are approved by this scope decision.


## EVO-BIO-002 — interval semantics and biological parameter ranges (2026-12-12)

The existing MaterialQuantityInterval represents ordered lower/upper bounds for a typed material quantity and is suitable for reuse where a biological parameter is a material quantity. It is an interval representation, not a probability distribution, and its endpoint arithmetic does not imply that every value is equally likely or functionally viable.

Do not duplicate this abstraction for organism configuration. Extend the existing parameter/provenance model where needed to retain parameter-specific units, profile scope, evidence class, uncertainty and a realized-value link. Other physical parameter domains may require their existing typed interval types rather than being forced into material-quantity intervals.

Composition, regional allocation, geometry, material capacity and energy feasibility are coupled constraints; interval endpoints alone do not validate the combinations. Use established conservation and exact-sum rules, and leave unapproved dependency laws unresolved. The governing design and implementation sequence are in [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md).


### First implementation increment — typed material parameter ranges

The configuration layer now has a profile-scoped `MaterialQuantityParameterRange` that wraps the existing `MaterialQuantityInterval`; it does not create a second material interval type. Its evidence metadata distinguishes measurement, comparator, model derivation and provisional estimate. Unit/basis and evidence completeness are validated, and concrete material values can be checked against the configured bounds. This is configuration validation only: it neither samples a value nor proves viability. Joint composition, PG regional, geometry, scaffold and energy constraints are not yet implemented by this type.
