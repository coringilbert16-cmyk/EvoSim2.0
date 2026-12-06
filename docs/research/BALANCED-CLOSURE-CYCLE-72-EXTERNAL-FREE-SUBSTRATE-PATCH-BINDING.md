# BCC72 — External free-substrate binding to authoritative aqueous patch state

## Purpose

Close the first environmental evidence dependency for D1. A free-substrate observation must be tied to an actual patch and exact material definition version; aggregate patch stock alone must not be treated as dissolved, free, or biologically available.

## Implementation

PatchBoundExternalFreeSubstrate binds an ExternalAqueous CompartmentFreeSubstrateState to one patch. Construction requires:

- an explicit patch phase-volume ledger;
- the state volume to equal that patch's represented aqueous volume;
- a complete, reconciled phase-material partition;
- an exact material ID/version allocation in the aqueous phase;
- amount-of-substance basis for the aqueous inventory comparison; and
- the independently sourced free amount not to exceed total aqueous amount.

The binding retains the patch ID and original free-substrate state. It does not replace the free amount with the total aqueous amount, infer a dissolved fraction, or assert transportability. Mass and count inventories are rejected for this comparison; no molecular-mass conversion is inferred.

## Tests added

- valid exact-version aqueous binding while preserving the separately specified free amount;
- missing phase-volume ledger;
- missing phase-material partition;
- material represented only in a non-aqueous solid phase;
- free amount exceeding aqueous amount;
- incompatible mass quantity basis; and
- mismatch between observed aqueous volume and patch aqueous volume.

## Verification status

Implementation and test source are committed. These tests have not yet been executed in the user's local Control Center in this work session; no compile or test pass is claimed. Run the local verify command after updating the branch.

## Remaining D1 dependencies

1. Require this binding at the D1 eligibility boundary, with the binding and free-substrate gradient drawn from the same runtime snapshot.
2. Debit the aqueous phase allocation—not merely aggregate patch stock—when staging uptake.
3. Bind internal free-substrate amount and cytosol volume to organism-owned state with explicit ownership and provenance.
4. Integrate the resulting D1 candidate into the existing versioned atomic commit and conservation record.

## Abstraction boundary

This implementation uses patch-level phase classes and exact material-version accounting. It does not model individual solute molecules, infer free fractions from bulk stock, or introduce an unsupported transport coefficient.
