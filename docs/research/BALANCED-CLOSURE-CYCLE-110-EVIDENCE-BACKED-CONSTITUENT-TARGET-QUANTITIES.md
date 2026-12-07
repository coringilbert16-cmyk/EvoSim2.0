# BCC110 — Evidence-backed constituent target quantities

**Date:** 2026-12-07  
**Status:** IMPLEMENTED; CI verification pending.  
**Authority:** Existing profile-owned target-demand declaration and required-slot contract; BCC107–109 supply coverage.

## Purpose

BCC109 established that a required constituent target must have an explicit transformation-output route or a finite, provenance-backed T0 stock allocation. It did not establish how much of that constituent the target actually requires. BCC110 adds an independently declared quantity for each required constituent identity.

## Implementation

- Added `TargetDemandParameterKind::ConstituentRequiredAmount`, scoped to the same target domain and exact subject as its `ConstituentMaterial` identity.
- The value is a typed `MaterialQuantity` with an explicit basis (mol, kg or count); its provenance carries the profile-scoped evidence reference/context and unit.
- Integrated founder preflight requires the quantity slot to be independently present in the profile's required-slot manifest and execution-ready in the declaration. Aggregate domain `TargetAmount` cannot substitute for a per-constituent requirement.
- For each T0 seed-stock binding, founder preflight now verifies that the reserved allocation is at least the declared constituent requirement. Typed subtraction fails closed for both under-allocation and quantity-basis mismatch.
- The existing acquired-material inventory and abiotic-stock provenance remain authoritative; this increment does not mint stock or create a second ledger.

## Regression coverage

- Updated the seed-stock founder fixture with a synthetic required amount and an allocation above that requirement.
- Added rejection for an allocation below the required amount.
- Added rejection for an incompatible amount/mass basis.
- Retained the existing rejection for allocations exceeding the candidate's available acquired inventory.

Synthetic test values are used only to exercise contracts; they are not M1 biological quantities.

## Boundaries that remain open

- A nonempty evidence/provenance context is traceability metadata; this contract does not adjudicate the external scientific source, uncertainty or applicability.
- A transformation-output binding still establishes material identity and topology only. Transformation definitions/ports do not yet declare a guaranteed output quantity, and runtime execution does not yet compare the produced quantity against this target requirement.
- This does not establish chemical usability, bioavailability, kinetics, source accessibility, reaction stoichiometry, ATP/redox coupling, residual disposition or D4–D7 route closure.
- No biological material identity, amount, recipe or coefficient is inferred.

## Next

Add evidence-backed output quantity/capacity requirements to the relevant transformation route contract and enforce them against evaluated transaction effects. Keep the target demand distinct from producer capacity and runtime realized quantity. Then continue closing the approved D4/D5 → D6/D7 pathways.
**Verification:** CI run ID 47881838043 passed `cargo fmt --all`, Clippy with warnings denied, all **309 workspace tests**, and GUI typecheck/build. The first run exposed only test-fixture ownership errors; those were corrected before the passing run. The verified code includes the sufficient, underfunded, wrong-basis and inventory-overallocated founder regressions.
