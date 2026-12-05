# BCC51 — In-Memory Atomic Commit Coordinator

**Date:** 2026-12-05  
**Status:** IMPLEMENTED — UNVERIFIED  
**Scope:** Generic in-memory versioned-state replacement coordinated with request, execution and transaction history. No biological transformation is connected.

## 1. Governing contract

Implements the in-memory portion of the atomic boundary in Transformation Matrix Register §10.19(C–F) (AUD-089), preserving AUD-086–088:

- A commit must be evaluated against the current authoritative state basis.
- The transaction's basis and resulting-state references must match the supplied revisions.
- The transaction, request and OperationExecution must link to one another.
- At most one successful transaction may be registered for a request.
- Request outcome and OperationExecution history must be updated with the transaction.
- All fallible validation/metadata operations must complete before authoritative state is replaced.
- Rejected, Deferred, Failed and unresolved Indeterminate handling must not produce partial state changes.

## 2. Source implementation

Expanded `crates/evosim-core/src/transaction.rs` with generic `VersionedState<S>`:

- Owns a current `SnapshotId`, authoritative value and `TransactionRegistry`.
- `commit` checks expected basis against the current revision and rejects unchanged result revisions.
- It verifies transaction basis/result references and request/execution linkage.
- It clones/stages the transaction registry, request outcome history and OperationExecution history; each fallible operation runs before any authoritative mutation.
- It then replaces the state value with `mem::replace`, updates the revision and publishes the staged registry/request/execution records, and only then drops the previous value. This prevents a user-defined destructor on the generic state value from interrupting publication halfway through.
- Failed and Indeterminate requests remain blocked because no authoritative history-completeness/reconciliation proof is yet available.

The commit candidate is supplied by the caller and must already have passed domain-specific validation. The coordinator does not calculate or validate biological material deltas.

## 3. Tests authored

Added focused tests for:
1. Successful coordinated state/revision/transaction/request/execution update.
2. Stale state basis rejected with no partial state or metadata changes.
3. Indeterminate request rejected before any state or transaction update.
4. Transaction registry uniqueness and request/execution cross-links.

Tests are authored but **not verified**. CI run [#47473014031](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47473014031) reports failed Rust/GUI jobs with null step lists and null logs; direct log retrieval returns `BlobNotFound`. No compile or test pass is claimed.

## 4. Explicit limitations

- In-memory exclusive access only; no durable atomic persistence, cross-thread/process locking or crash recovery.
- Not yet integrated into `SimulationState`.
- No domain-specific state-basis snapshot validation beyond revision identity.
- No validation that referenced state-change records fully describe the candidate value or satisfy constituent/material/ATP conservation.
- No proof that commit-evidence or commit-order references are authoritative.
- No authoritative history-completeness marker, Failed retry authorization or Indeterminate reconciliation.
- No D1–D10 transformation execution.

## 5. Next implementation target

Integrate the versioned transaction boundary with the single simulation-state root and its actual Environment/Organism state owners, without duplicating ownership. Then implement the smallest approved D1 state-change effect set using explicit source/destination inventory accounting and the existing physical-feasibility constraints. Do not claim M1 execution until the realizer, local input, gradient, capacity, route and material-balance contracts are all validated.


## 6. CI follow-up

The synchronization push triggered CI run [#47473282475](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47473282475) (run 1605). Both GUI typecheck/build and Rust engine jobs report failure with null step lists and null log URLs. Direct Rust job-log retrieval returned HTTP 404 / `BlobNotFound`. The local environment also has no `cargo` or `rustc` executable. Compilation/test execution and any source-level cause remain unknown; no verification pass is claimed.


## 7. Source read-back

Direct GitHub read-back confirms the `execution`, `request`, `operation_execution` and `transaction` modules are exported by `lib.rs`; the request pins one nonblank definition version; and `VersionedState::commit` stages request/execution/registry updates before replacing the value and revision. This is a source-presence/trace check, not compilation or behavioral verification.


**Source refinement CI follow-up:** The subsequent source push for the delayed-drop publication ordering triggered CI run [#47473405753](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47473405753) (run 1608). Both jobs again report failure with null steps/log URLs; direct Rust log retrieval returns `BlobNotFound`. Compilation and test execution remain unknown.
