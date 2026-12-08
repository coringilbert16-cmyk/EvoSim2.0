# BCC131 — Demand-derived exact-form environmental source deficits

**Date:** 2026-12-07  
**Status:** Implemented accounting primitive; integrated profile demand/source-set binding remains open.  
**Authority:** BCC25 aggregate amino-acid demand envelope; BCC130 approved M1 D4 source strategy.

## Implementation

Added `derive_environmental_source_deficit` to the shared target-demand module. For one exact, version-pinned material identity, it computes:

`environmental deficit = max(0, aggregate compatible demand - compatible T0 stock - enabled internal-route supply)`

The function preserves the material reference and quantity basis. It supports amount, mass and count arithmetic, rejects mixed bases and arithmetic overflow, and returns no source requirement when existing/derived supply fully covers demand. Callers must aggregate all compatible consumers before invoking it (for example, R3 and PG L-alanine obligations) and must include only T0/internal quantities that can actually become the exact material ID/version.

## Why this matters for D4

This provides the accounting step needed to derive amino-acid source membership from actual configured demand rather than a hardcoded 20-amino-acid list. L/D forms and distinct chemical definitions remain separate because the deficit is keyed by the exact material reference. The primitive does not infer biological compatibility, environmental source presence, transport, ATP cost, chemical speciation, or source accessibility.

## Verification

Added regressions for positive deficit, fully covered demand, mixed quantity-basis rejection, and count-basis arithmetic. These are unit-level tests; the primitive is not yet wired to a complete M1 R3+PG demand declaration or to a source-specific D4 profile route.

## Remaining work

1. Bind the selected R3 and PG target-demand declarations to one shared per-material demand ledger.
2. Reconcile exact compatible T0 inventory and complete D5/D6 internal route outputs.
3. Use positive deficits to select only approved environmental source material identities.
4. Resolve exact material/catalog versions, patch phase/stock, transporter evidence, response law and ATP-per-extent cost.
5. Commit each source debit, organism acquired-material credit and ATP debit atomically through the existing generic transformation dispatcher.


## CI verification

CI run #47949747428 passed `cargo fmt`, Clippy, all 346 workspace tests and GUI typecheck/build. The new unit regressions cover positive/zero source deficits, exact material reference retention, mixed-basis rejection and count arithmetic.


## BCC132 follow-through — source deficit input demand aggregation

The profile target-demand declaration now aggregates exact material ID/version requirements across R3, PG and membrane consumers before BCC131's source-deficit calculation. It pairs same-domain/same-subject material and quantity slots, rejects unresolved or incomplete pairs and mixed quantity bases, and keeps stereochemical forms distinct. See [BCC132](BALANCED-CLOSURE-CYCLE-132-CROSS-DOMAIN-CONSTITUENT-DEMAND-AGGREGATION.md). CI #47950031659 passed 347 workspace tests, Clippy, formatting and GUI typecheck/build.


## BCC133 follow-through — profile-level source-deficit set

The target-demand declaration now aggregates exact material requirements across target domains and derives the positive source-deficit set against explicit compatible T0 and enabled internal-route supplies. A missing supply record is unresolved, not zero. See [BCC132](BALANCED-CLOSURE-CYCLE-132-CROSS-DOMAIN-CONSTITUENT-DEMAND-AGGREGATION.md). CI #47950259883 passed all 348 workspace tests, Clippy, formatting and GUI typecheck/build.
