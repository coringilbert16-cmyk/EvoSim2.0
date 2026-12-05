# BCC46 — ExecutionAttempt lifecycle state-machine implementation

**Date:** 2026-12-05  
**Status:** Approved lifecycle transitions implemented as a pure Rust state machine; tests authored but CI execution is unverified. No process/request/transaction runtime or biological execution is claimed.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** Transformation Matrix Register §§10.12–10.14 (AUD-083–085), BCC21/AUD-089, BCC30, BCC45.

## 1. Purpose

Begin the runtime work at the lowest independently closed layer: implement the already-approved ExecutionAttempt lifecycle transition rules without inventing scheduling, retry policy, timestamps, cancellation, persistence or biological effects.

## 2. Source change

Added `crates/evosim-core/src/execution.rs` and exported it from `lib.rs`.

The module defines:
- `ExecutionAttemptState`: Pending, Evaluating, InProgress, Deferred, Interrupted, Completed and Failed.
- `can_transition_to`: the exact permitted transition relation from the approved matrix.
- `transition_to`: a pure checked transition returning a typed error for a forbidden transition.
- `ExecutionAttemptTransitionError`: preserves the attempted from/to states.

The implementation preserves the approved distinctions:
- Deferred and Interrupted must return to Evaluating before work resumes.
- Failed is terminal for that attempt; retry means a new attempt under the same ProcessExecution, not resetting the failed record.
- Completed is terminal for that execution record.
- Lifecycle transitions mutate orchestration metadata only. They do not reserve or alter materials, ATP, structures, information, environment or occupancy.

## 3. Focused tests authored

- Every one of the twelve permitted transitions is accepted.
- Representative forbidden transitions are rejected, including skipping Evaluating from Pending/Deferred/Interrupted and resuming Failed/Completed.
- Failed and Completed accept no outgoing transition.
- Deferred and Interrupted can resume only through Evaluating.

Tests are authored but not verified. Push CI run [#47472186294](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47472186294) reports both Rust and GUI jobs failed with null step lists; direct job-log retrieval returns `BlobNotFound`. The run exposes no command-level evidence, so it does not establish that formatting, Clippy, compilation, tests or GUI build began. No build/test pass is claimed.

## 4. Deliberate limits

This is only the lifecycle transition primitive. It does not yet implement:
- ProcessDefinition / ProcessExecution / ExecutionAttempt identity records or ordered attempt history.
- OperationRequest, OperationExecution or Transaction/Commit records.
- Evaluation, proposal, arbitration, atomic commit or idempotency enforcement.
- D8 process scheduling, retry orchestration, interruption recovery or objective evaluation.
- State revision references, append-only event history, persistence, snapshot/restore or crash reconciliation.
- D1/D2/D4–D7 biological operations.

These remain separate layers under AUD-085–089. In particular, the pure state transition cannot establish that a biological operation committed.

## 5. Next implementation order

1. Add the minimal ProcessExecution/ExecutionAttempt identity and append-only attempt-history aggregate using the approved ProcessDefinition → ProcessExecution → ExecutionAttempt hierarchy.
2. Add OperationRequest identity and immutable semantic payload with the five AUD-087 outcomes and AUD-088 retry/reconciliation rules.
3. Add OperationExecution history separately from request outcome.
4. Add the Transaction/Commit record and state-basis/result references under AUD-089.
5. Only then implement one fully specified atomic operation vertical slice, beginning with D1 once its realizer/physical-feasibility input contract is closed.

No new lifecycle state, transition, scheduler rule or biological behavior is approved by BCC46.
