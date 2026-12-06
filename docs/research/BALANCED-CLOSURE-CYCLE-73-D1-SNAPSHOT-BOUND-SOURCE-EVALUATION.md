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

## Internal cytosol ownership closure

The organism aggregate now optionally owns an explicit cytosol state with one shared, explicitly evidenced volume and exact-version free-substrate entries. It does not infer volume from geometry, membrane area, or resource-pool quantity. A cytosolic substrate observation can become an InternalCytosol compartment state only when both amount and volume evidence are execution-ready.

When cytosol state is attached to an organism, its profile must match the organism's retained genome/profile binding. Every present free-substrate entry must also reconcile to the same exact material version in R6; the R6 quantity must use molar amount basis, and the free amount cannot exceed the R6 amount. This makes cytosolic free substrate a constrained availability subset of the organism-owned usable-carbohydrate inventory rather than a second independently counted material stock. An unresolved R6 inventory cannot support a resolved cytosol entry.

SnapshotBoundInternalFreeSubstrate carries the organism identity, exact internal compartment state, and snapshot revision. D1 requires the internal and external source bindings to share the evaluation revision, match the organism identity, and match both sides of the supplied gradient exactly.

## Tests added

- D1 remains unresolved when otherwise-ready machinery and gradient evidence have no patch-bound external source;
- D1 blocks a source binding pinned to a different snapshot revision;
- D1 remains unresolved without organism-owned cytosol evidence;
- D1 blocks an internal gradient that differs from the organism-owned cytosol amount/volume;
- cytosol concentration is derived only from explicit mol and m^3 evidence;
- provisional cytosol amount is not execution-ready;
- duplicate exact-version cytosol entries are rejected;
- existing read-only, machinery-class, and exact-substrate-version checks remain represented.

## Verification status

The GitHub Rust engine run for commit `2b16e8d` completed with Clippy passing and 212 tests passing. The GUI typecheck/build job also passed. The formatting command reported existing repository-wide Rust formatting differences; the CI workflow now uses the same automatic formatting behavior as the local Control Center before the Rust checks. The newest R6 ownership reconciliation is included in that verified commit.

## Remaining D1 implementation

1. **Completed in BCC75:** the candidate transfer debits the exact aqueous allocation and matching aggregate inventory, checks organism footprint access, and credits R6 in one validated candidate update. It does not yet calculate uptake rate or update cytosolic free-substrate evidence.
2. Bind the internal free-substrate amount and cytosol volume to the uptake result without double counting R6; R6 alone is not a cytosolic concentration ledger.
3. Connect the revision-pinned D1 evaluator to candidate staging and integrate the proposal with the existing versioned state commit, request/execution history, transaction evidence, and conservation checks.
4. Add integrated D1 tests proving that stale evidence, non-aqueous material, unavailable stock, invalid organism state, and transaction failure cannot partially mutate either owner.

## Abstraction boundary

The gate operates on a patch ID, snapshot revision, material ID/version, explicit phase and volume ledgers, and profile-scoped free-substrate evidence. It does not require atomistic solute representation or invent a transport response law.


## BCC75 follow-up

The generic transfer candidate now requires an explicit complete phase partition, exact aqueous allocation, molar quantity, and source-patch occupancy. It debits both aggregate and aqueous ledgers while preserving other phase allocations. See [BCC75](BALANCED-CLOSURE-CYCLE-75-PHASE-AWARE-D1-ACQUISITION-ACCOUNTING.md). This does not yet calculate the uptake amount or update the cytosolic free-substrate observation.
