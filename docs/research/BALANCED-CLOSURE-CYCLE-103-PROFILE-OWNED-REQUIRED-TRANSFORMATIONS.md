# Balanced Closure Cycle 103 — Profile-owned required transformation manifest

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED  
**Code:** `crates/evosim-core/src/profile.rs`

## Gap addressed

The profile model already retained exact versioned transformation definitions, required capability definitions, required machinery classes and required target-demand slots. It did not provide an independent declaration of which transformation definitions are mandatory for a configured profile. Consequently, a transformation could exist in a profile without the profile expressing that its M1 acceptance contract requires it.

## Implementation

- Added `TransformationRequirement`, an exact transformation-definition ID and non-zero version pair.
- Added an optional `required_transformations` manifest to `ProfileDefinition`.
- The manifest rejects duplicate requirements and any required definition/version not present in the profile.
- Replacing the profile's transformation definitions revalidates the manifest and rejects removal or version drift of a required operation.
- Resolution is exact; no latest-version fallback is introduced.

## Regression coverage

The profile tests verify a valid exact requirement, zero-version rejection, duplicate rejection, missing/wrong-version rejection, and rejection when a later transformation-definition replacement would invalidate a requirement.

## Verification

Commit: `b05a6c1d1b44bd0de04f6a3f907b5033016eaa04`  
CI #2381 / run #47863190343 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **303 passed, 0 failed**
- GUI typecheck and build

## Boundaries

This is a profile-readiness declaration mechanism, not a biological pathway. It does not select or create D1–D7 definitions, choose source species or recipes, resolve chemistry/kinetics/energy, execute transformations, or demonstrate founder viability. The manifest remains optional until an approved M1 profile acceptance contract supplies the required set. No biological route or M1 checklist item is closed by this increment.

## Next

Use the manifest when the M1 profile's exact required operation set is populated from the existing route-feasibility ledger and approved profile contract. Continue closing D4/D5 source-to-product routes and D6/D7 target synthesis/assembly together with their energy, realizer, structure, spatial and transaction dependencies.