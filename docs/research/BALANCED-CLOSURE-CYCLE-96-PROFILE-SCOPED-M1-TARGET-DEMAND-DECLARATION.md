# BCC96 — Profile-scoped M1 target-demand declaration contract

**Date:** 2026-12-07  
**Status:** Symbolic declaration types implemented, attached to exact profile versions and CI-verified. No numeric demand, composition, route or source choice is made.  
**Authority:** BCC44 §6; BCC45 §§2, 5 and 7; EVO-CONFIG-001; EVO-MAT-001; current profile/catalog contracts.

## 1. Purpose

Implement the first BCC44 target-demand step without creating a second configuration system or inserting guessed biological values. The profile must be able to carry versioned, profile-specific demand slots for the three coupled M1 target domains:

- R3 functional machinery;
- peptidoglycan support;
- membrane renewal.

The declaration is attached to an existing immutable profile definition, so the existing exact profile ID/version and run-pinned ProfileCatalog remain authoritative.

## 2. Implementation

Added crates/evosim-core/src/target_demand.rs and exported it from lib.rs.

The contract includes:

- target domains for R3, peptidoglycan and membrane;
- typed parameter roles for target amount, composition fraction, PG target coefficient, composition basis, renewal mode, selected machinery class, PG chemotype, bridge descriptor and lipid class;
- typed values for material quantities, exact material-definition references, fractions, coefficients, descriptors and explicit inclusion flags;
- a catalog-validation method that resolves every declared constituent material by exact ID/version against the supplied material catalog;
- integrated founder preflight validation that checks declared target constituent references against the run-pinned material catalog before the founder assessment is returned;
- parameter status and provenance scoped to the exact profile ID;
- a declaration pinned to both profile ID and profile version;
- unresolved parameter slots represented with no value, never with a zero placeholder;
- validation for quantity basis/unit agreement, dimensionless composition fractions/coefficients, component identity even for unresolved vector slots, target-domain/role compatibility, duplicate IDs and duplicate domain/role/subject slots. R3 class-specific target amounts are keyed by machinery class; PG and membrane target amounts are aggregate scalar slots.

ProfileDefinition::with_target_demand_declaration accepts only a declaration matching that exact profile ID and version. One immutable profile version can carry at most one declaration; changing it requires a new profile version. Existing profiles without this optional declaration remain valid.

## 3. Scientific and accounting boundaries preserved

This increment does not choose:

- R3 machinery classes, renewal amounts, amino-acid composition fractions or the common composition basis;
- PG repair/partial/full-renewal mode, target amount, chemotype, bridge descriptor or precursor coefficients;
- membrane target amount, lipid classes or composition;
- environmental or T0 source material identities, quantities or usable fractions;
- D4/D5/D6/D7 routes, reaction equations, energy/cofactor effects, ATP reserve, kinetics or observation horizon.

A fraction is bounded to [0, 1]; a PG target coefficient is dimensionless and nonnegative but is not incorrectly constrained to be a fraction. Material target quantities retain their own mol/kg/count basis. Unlike bases are not combined.

The declaration's is_execution_ready predicate is only a completeness/status gate over its declared parameter slots. It does not establish route feasibility or M1 viability. An incomplete parameter list must not be interpreted as a scientifically complete target.

## 4. Tests added

Focused tests cover:

- unresolved target slots retaining profile provenance without a value;
- composition fractions requiring a component identity and dimensionless unit;
- material quantity/unit mismatch rejection;
- duplicate parameter-slot rejection;
- cross-profile provenance rejection;
- invalid parameter-role/domain combinations;
- PG coefficients remaining distinct from bounded composition fractions;
- exact profile ID/version attachment and mismatch rejection;
- constituent material resolution against an exact catalog version, with a mismatched material-definition version rejected;
- integrated founder preflight rejects a target constituent reference absent from the run-pinned material catalog;
- zero profile version and empty declaration rejection.

## 5. Verification

CI run [#47852793615](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47852793615) passed on code commit `386eb377bc561cf2c4a1ce60c86f213ee2b11f50`:

- `cargo fmt --all`: exit 0;
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0;
- `cargo test --workspace`: exit 0, **292 passed, 0 failed**;
- GUI dependency installation and build: passed.

The initial run #47852496569 exposed one test-fixture error: the R3 target-amount fixture omitted its required machinery-class subject and therefore failed at the earlier subject-scope guard instead of the intended unit mismatch. The fixture was corrected and run #47852793615 passed. The later API-readiness clarification was also verified by run #47853573482. Diagnostics are retained in the CI artifacts.

Verified code commit: `386eb377bc561cf2c4a1ce60c86f213ee2b11f50`. Documentation reconciliation follows separately and does not change the tested code.




**BCC96 API precision follow-through:** Renamed the declaration-level readiness query to `all_declared_parameters_execution_ready`. This prevents a partially populated declaration from being mistaken for a complete target merely because all currently present slots are resolved. The per-parameter readiness check remains available. Code commit: `8fa032ba9e4a43790ecc50ae4cd0bbd9cf2a9ff3`. CI #47853573482 passed on documentation sync commit `a9a591eceb1bc08444ef03a272d7dc047c2c5806`: 292 Rust tests, formatting, Clippy with warnings denied and GUI typecheck/build.


**Exact material-reference follow-through:** Constituent-material slots now carry a versioned MaterialDefinitionReference and can be validated against the exact MaterialCatalog supplied by the run. This connects target components to pinned definitions without selecting any material identities in the M1 profile. CI #47854849658 passed on code commit `cc54f6f85ea7777f54956835d13b7096445f8c37`: formatting, Clippy with warnings denied, **293 workspace Rust tests**, and GUI typecheck/build.


**Founder-preflight integration:** The integrated founder assessment now resolves the exact run-pinned profile version and validates every declared target constituent material reference against the same material catalog already checked against the run's catalog-version pin. A missing material ID/version blocks preflight instead of leaving a manually callable validation step. CI #47855354804 passed on code commit `b5f731e74a20c367cfbcf801ea017f259f0d5072`: formatting, Clippy with warnings denied, **294 workspace Rust tests**, and GUI typecheck/build.
