# Balanced Closure Cycle 101 — Profile-owned target requirements and founder gate

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED.  
**Authority:** BCC96, BCC100, AUD-113 and the live M1 profile/acceptance contracts.

## Purpose

BCC100 added a correct comparison between a target-demand declaration and an independently supplied required-slot list. This increment gives that list a stable owner and makes the comparison part of founder preflight.

## Implementation

- `ProfileDefinition` now stores an optional profile-version-owned `required_target_demand_slots` manifest.
- The builder validates slot semantics through `TargetDemandSlot` and rejects duplicate required slots.
- The manifest is immutable with its profile version; changing it requires a new profile version/catalog publication.
- Integrated founder assessment compares the profile's target-demand declaration against that manifest.
- Founder preflight rejects:
  - a required-slot manifest without a target-demand declaration;
  - any required slot absent from the declaration;
  - any required slot whose parameter is present but not execution-ready.
- Existing exact material ID/version resolution against the run-pinned MaterialCatalog remains in the same preflight path.

The manifest is optional for backward compatibility and for profiles that have not yet declared target-demand requirements. Once a profile declares requirements, the gate is fail-closed. No silent defaults or inferred requirements are added.

## Regression coverage

- Profile stores a required-slot manifest and rejects duplicate slots.
- Founder preflight rejects a declaration with an unresolved target amount and a missing lipid-class slot.
- Founder preflight rejects a required manifest when the profile has no target-demand declaration.
- BCC100 separately verifies that missing and unresolved slots are represented distinctly.

## Scientific and architectural boundaries

- AUD-113 remains the approved synthetic unicellular phenotype direction. No fixed species/strain is selected.
- No concrete M1 required-slot manifest is populated by this increment.
- No target quantities, component fractions, lipid classes, PG precursor identities, coefficients, routes or energy budgets are inferred.
- A passing profile validation is not proof of a complete biological target or viable founder unless the profile's manifest itself is complete and evidence-backed.
- No separate ledger or transaction path is introduced. State-changing operations remain on the shared Transformation Engine and AUD-089 boundary.

## Verification

Final code commit: `9236a35055100a0d028540b00f0ac9d15fd961fc`.

CI #2342 / run #47858660209 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **299 passed, 0 failed**
- GUI typecheck and build

## Next

Populate a concrete required-slot manifest only from the already approved M1 machinery/structure acceptance contracts and sourced target evidence. Keep every unavailable biological slot explicitly unresolved. Then connect profile completeness to the broader founder bootstrap and finite-horizon maintenance proof without treating target readiness as viability.
