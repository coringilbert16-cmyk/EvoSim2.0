# BCC96 — Profile-scoped M1 target-demand declaration contract

**Date:** 2026-12-07  
**Status:** Symbolic declaration types implemented and attached to exact profile versions; automated verification pending. No numeric demand, composition, route or source choice is made.  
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
- typed values for material quantities, fractions, coefficients, descriptors and explicit inclusion flags;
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
- zero profile version and empty declaration rejection.

## 5. Verification status

The changes were committed directly to implementation/step-0-foundation:

- 0a3e4bb — target-demand module;
- a4a5f9a — exact profile-version attachment;
- f222bb7 — module export;
- bc0beca — domain/role and coefficient guards;
- 4126436 — profile attachment tests;
- d451d6f — domain and PG coefficient tests;
- 1e0ecc6 — unresolved component-scope validation.

GitHub commit read-back succeeded. The GitHub Actions workflow-run lookup returned no runs for the latest push commit (1e0ecc6), and the combined commit status has no reported checks. The current execution environment has neither cargo nor rustfmt; therefore formatting, Clippy, compilation and tests are not verified. Do not mark this increment complete until a CI run executes successfully and its diagnostics are inspected.

## 6. Next work

1. Verify BCC96 with the repository's full Rust and GUI CI workflow.
2. Continue BCC45's next work order: reconcile the FM-01–FM-13 realizer set against the minimum D1 first-operation and D8 first-maintenance dependency graph, explicitly distinguishing T0-seeded realizers from post-T0 renewal obligations.
3. Populate only source-backed target parameter values and exact run-pinned material references; retain all unresolved slots.
4. Derive the minimum compatible D4/D5/D6/D7 route instances and shared material/constituent/ATP/cofactor balances.
5. Close D1/D2 effects and the D8 child-operation/FM-11 continuity boundary before making any M1 operation or viability claim.

## 7. Non-claims

No profile is yet populated with a complete M1 target declaration. No target quantity, composition vector, source, route, energy coefficient, first-renewal ranking, executable biological pathway, founder publication, M1 viability or Step 0.1 completion is claimed.
