# BCC73 — D1 evaluator requires snapshot-bound external source evidence

## Purpose

Close the gap between a valid-looking free-substrate gradient and an actual environmental source. D1 evaluation must not become eligible from an unbound concentration snapshot that could have been copied from unrelated aggregate inventory.

## Implementation

PatchBoundExternalFreeSubstrate now carries a nonzero runtime snapshot revision in addition to the exact patch identity and external free-substrate state. Its constructor revalidates the state against that patch's explicit aqueous volume and complete exact-version phase inventory.

D1EvaluationContext now accepts this binding as an explicit input. After checking the configured glucose-acquisition machinery, expression, and accepted substrate, evaluate_d1 requires the binding to:

- exist;
- have the same snapshot revision as the evaluation context; and
- contain exactly the same external free-substrate state as the gradient's external side.

Missing binding returns Unresolved. A binding from another revision or a different external state returns Blocked. Existing earlier prerequisite failures retain their existing precedence, so unrelated invalid machinery or substrate identity is still diagnosed directly.

The evaluator remains read-only and does not calculate transport rate, consume material, infer free fractions, or commit state.

## Tests added

- D1 remains unresolved when otherwise-ready machinery and gradient evidence have no patch-bound external source;
- D1 blocks a source binding pinned to a different snapshot revision;
- existing read-only, machinery-class, and exact-substrate-version checks remain represented.

## Verification status

Source and test changes are committed. The local full verification suite has not yet been run against this commit; no compile or test pass is claimed. The user can run the Control Center's local verify command after updating the branch.

## Remaining D1 implementation

1. Add a phase-aware uptake candidate that debits the exact aqueous allocation and the matching aggregate inventory in one validated patch replacement.
2. Bind internal free-substrate amount and cytosol volume to organism-owned state; R6 alone is not a cytosolic concentration ledger.
3. Integrate uptake with the existing versioned state commit, request/execution history, transaction evidence, and conservation checks.
4. Add integrated D1 tests proving that stale evidence, non-aqueous material, unavailable stock, or invalid organism state cannot partially mutate either owner.

## Abstraction boundary

The gate operates on a patch ID, snapshot revision, material ID/version, explicit phase and volume ledgers, and profile-scoped free-substrate evidence. It does not require atomistic solute representation or invent a transport response law.
