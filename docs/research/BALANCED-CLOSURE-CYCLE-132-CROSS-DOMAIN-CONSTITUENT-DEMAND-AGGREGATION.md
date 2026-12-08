# BCC132 — Cross-domain exact-form constituent-demand aggregation

**Date:** 2026-12-07  
**Status:** Implemented in the shared target-demand declaration; source-deficit integration remains open.  
**Authority:** BCC25 aggregate amino-acid demand envelope; BCC130 approved M1 D4 source strategy; BCC131 exact-form source deficit arithmetic.

## Implementation

Added `ProfileTargetDemandDeclaration::aggregate_constituent_demands`. It pairs each exact constituent-material reference with its same-domain/same-subject required-amount parameter, then aggregates identical material ID/version references across R3, PG and membrane demand domains.

The function:
- rejects unresolved material or amount evidence;
- rejects missing material/amount pairs;
- rejects mixed quantity bases for the same exact material identity;
- uses checked arithmetic and rejects overflow;
- keeps different material identities and versions separate.

## M1 significance

Amino-acid demand for a shared L-form can now be summed across machinery renewal and PG obligations before BCC131 computes the environmental source deficit. D-form PG precursors remain separate exact material identities; L-form demand cannot be silently substituted for D-form demand. The aggregate does not infer target quantities or composition fractions; those must already be supplied by approved/derived profile parameters.

## Verification

Regression aggregates 2 mol R3 L-alanine plus 3 mol PG L-alanine into one 5 mol demand, while retaining a distinct 4 mol PG D-alanine requirement. CI #47950031659 passed formatting, Clippy, all 347 workspace tests and GUI typecheck/build.

## Remaining work

1. Bind this aggregate to the selected M1 profile's complete required-slot contract.
2. Reconcile exact T0 compatible inventory and enabled D5/D6 route outputs per material ID/version.
3. Feed the resulting positive deficits into profile-specific D4 source selection.
4. Pin source patch/phase/stock, transport capability/response law and ATP coefficient before atomic acquisition.
