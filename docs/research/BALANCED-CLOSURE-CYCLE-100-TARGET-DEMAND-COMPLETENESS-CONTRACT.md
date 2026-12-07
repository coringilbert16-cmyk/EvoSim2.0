# Balanced Closure Cycle 100 — Target-demand completeness contract

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED.  
**Scope:** Strengthen BCC96 target-demand readiness semantics without selecting biological values or changing the approved M1 phenotype scope.

## Finding

BCC96 correctly distinguishes "all declared parameters are execution-ready" from "the biological target is complete". However, it had no executable comparison against an independent list of required parameter slots. A partial declaration containing only resolved entries could therefore report all-declared readiness while omitting required target dimensions.

## Implementation

`target_demand.rs` now defines:
- `TargetDemandSlot`: a typed required slot (domain, parameter role and optional component subject), validated against the same role/domain/subject rules as declared parameters.
- `TargetDemandCompleteness`: separate lists of missing and present-but-unresolved required slots.
- `ProfileTargetDemandDeclaration::assess_completeness_against`: compares a declaration against an independently supplied requirement set.

The requirement set is intentionally external to the declaration. The method does not infer completeness from present entries, invent a canonical list of required components, or turn a partial declaration into a complete target. A profile/acceptance contract must supply the required slots. A declaration is complete and execution-ready against that contract only when both result lists are empty.

## Regression coverage

1. A declaration with one approved membrane target parameter still reports all-declared readiness, but fails completeness when the external contract also requires a lipid-class slot.
2. A present unresolved PG chemotype slot is reported as unresolved, not missing.

## Boundaries preserved

- No organism or strain is selected. AUD-113's synthetic unicellular phenotype decision remains authoritative.
- No R3, PG or membrane target quantities, compositions, material identities, coefficients or recipes are populated.
- No source-to-precursor route or D4–D7 pathway is claimed complete.
- Existing exact material ID/version validation against the run-pinned catalog remains unchanged.
- All state-changing work continues to use the shared Transformation Engine and AUD-089 transaction boundary.

## Verification

Code commit: `454b5fac5e620aa46e2f52d72c0b37bf60a63ca1`.

CI #2332 / run #47858054214 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **296 passed, 0 failed**
- GUI typecheck and build

Two initial test-only issues (missing test import and a Clippy slice warning) were corrected before the passing run. The passing run is on the corrected code commit above.

## Next

Define the profile-owned required-slot manifest from the already approved M1 machinery/structure and target contracts, then validate that manifest against the target declaration during founder preflight. Populate no numerical values or biological requirements without the existing evidence/approval gates.
