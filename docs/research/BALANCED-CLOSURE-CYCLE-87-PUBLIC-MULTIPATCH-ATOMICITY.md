# Balanced Closure Cycle 87 — Public multi-patch material and phase-volume atomicity

**Record:** BCC87-MULTIPATCH-AUD089-01  
**Date:** 2026-12-07  
**Decision:** Implements the already approved AUD-089 atomic commit and BCC2 phase-volume effect contracts; no scientific or architectural decision changed.  
**Scope:** Verify a single public transformation request that debits an organism-owned resource, credits material to two distinct environmental patch owners, updates each patch's declared material phase and phase-volume category, and publishes the complete result through one AUD-089 transaction.

## Implementation

The D1 integration fixture now includes two independently identified, adjacent environmental patches, each with its own material inventory, phase-material allocation, phase-volume ledger and configuration metadata.

A test-only split-release transformation exercises the generic public SimulationState::commit_transformation path. It has two independent consumed source ports against the organism product inventory and two output ports targeting separate environmental patch owners. The fixture uses an explicit constituent-balanced rule for the split outputs; each port effect matches the operation extent. Both environmental outputs carry their own phase-volume effect and exact StateChangeDomain::PhaseVolume reference. The transaction envelope includes all affected owner scopes and material, constituent and phase-volume state-change references.

## Acceptance verified

- One public request transfers material from the organism to two distinct environmental patches.
- Both destination aggregate material inventories and aqueous phase allocations reconcile.
- Both destination aqueous phase-volume ledgers update by their individually declared synthetic deltas.
- One transaction record retains both typed phase-volume effect payloads.
- The operation publishes one resulting state revision and committed request outcome.
- A second public regression makes the later patch exceed fixed capacity after the first patch has a valid proposed increase. The whole operation is rejected: organism product inventory, both patch material inventories, both phase allocations, both phase-volume ledgers, transaction history and state revision remain unchanged.
- Existing single-patch rollback, candidate-level multi-patch all-or-none, phase-transition and replay regressions remain passing.

## Verification

CI run **#2223** passed on commit f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66:

- cargo fmt — passed
- Clippy with warnings denied — passed
- Workspace tests — **281 passed, 0 failed**
- GUI typecheck and build — passed

## Boundaries and remaining work

The numerical amounts and volume deltas are synthetic regression inputs, not biological parameters or an inference that material amount universally determines volume. The test verifies the public generic transaction pathway, not a completed D1–D8 biological operation.

This closes the public multi-patch material-plus-volume transfer and rollback gap for the generic transformation path. It does not close specialized D1 volume/accounting reconciliation, environmental versus organism/structure occupancy non-overlap, or external persistence beyond the current in-memory transaction/snapshot model. Those remain separate acceptance gaps and must continue to follow the approved BCC2/AUD-089 contracts.
