# Balanced Closure Cycle 90 — Specialized D2 phase-volume boundary

**Record:** BCC90-D2-VOLUME-BOUNDARY-01  
**Date:** 2026-12-07  
**Scope:** Ensure the specialized intracellular R6-to-product adapter cannot silently accept environmental phase-volume effects it does not stage.

## Change

The specialized `SimulationState::commit_r6_product_conversion` path now rejects a non-empty phase-volume effect payload on either the evaluated proposal or its transaction record. The adapter owns intracellular R6 debit, product inventory credit, constituent balance, ATP delta and derived cytosolic substrate reconciliation; it does not own environmental patch phase-volume changes.

The guard runs before profile lookup, candidate staging or commit. A regression was added to the existing public R6-to-product success test: it first attempts the same conversion with an unsupported environmental aqueous-volume effect and verifies rejection leaves the simulation state, request and execution unchanged. It then executes the original valid conversion successfully.

This is a scope guard, not a claim that intracellular conversion has zero physical-volume effect. Intracellular volume accounting is a distinct unresolved physical model and is not represented by environmental patch phase-volume records.

## Verification

CI run **#2248** passed on commit `376cbce8861e50971f45209870a1add0fd5809ca`:

- `cargo fmt` — passed
- Clippy with warnings denied — passed
- Workspace tests — **282 passed, 0 failed**
- GUI typecheck and build — passed

## Remaining

- Define any required intracellular volume/compartment effects with an explicit physical basis and owner.
- Keep environmental patch phase-volume effects out of this specialized intracellular adapter.
- Continue reconciling specialized D1 and D2 pathways against the shared AUD-089 transaction contract.
