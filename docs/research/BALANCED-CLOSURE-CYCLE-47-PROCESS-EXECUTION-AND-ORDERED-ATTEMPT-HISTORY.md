# BCC47 — Process Execution and Ordered Attempt History

**Date:** 2026-12-05  
**Status:** IMPLEMENTED — UNVERIFIED  
**Scope:** First persistent in-memory orchestration record layer. No scientific or biological behavior is introduced.

## 1. Governing contract

Implements the approved identity hierarchy and attempt-continuity rules in Transformation Matrix Register §§10.13–10.14 (AUD-083–AUD-085):

- A ProcessExecution is one invocation of a pinned ProcessDefinition version for one owning organism.
- Each ExecutionAttempt has a distinct identity, parent-owned ordinal and approved seven-state lifecycle.
- A ProcessExecution retains ordered attempt history. A failed attempt remains represented; a retry appends a new attempt.
- Deferred and Interrupted attempts remain the same attempt and must pass through Evaluating before resuming.
- These records are orchestration metadata only. They do not own or mutate biological state, issue operations, schedule work or establish commits.

## 2. Source implementation

Updated `crates/evosim-core/src/identity.rs` with strongly typed `ProcessExecutionId` and `ExecutionAttemptId`, alongside the existing definition and organism identities. Also introduced typed `OperationRequestId` and `OperationExecutionId` for the next request-history layer; those IDs do not yet imply corresponding records.

Expanded `crates/evosim-core/src/execution.rs`:

- `ProcessExecution` stores its unique ID, ProcessDefinition ID, nonblank pinned definition-version token, owning Organism ID and ordered attempts.
- `start_attempt` appends a new Pending attempt with a parent-assigned one-based ordinal.
- Duplicate attempt IDs within one invocation are rejected.
- `ExecutionAttempt` stores its own ID, ordinal and lifecycle state, and only changes state through the approved transition validator.
- The previous pure transition relation remains unchanged.

No timestamp, scheduler, retry policy, definition payload schema, operation semantic payload, transaction log or persistence format was invented.

## 3. Tests authored

Focused unit tests cover:
1. All approved lifecycle transitions.
2. Pinned definition version and ordered attempt history.
3. Failed attempt retention and a second attempt with the next ordinal.
4. Duplicate attempt identity and blank definition-version rejection.
5. Failed attempt cannot be reset or resumed.

Tests are authored but **not verified**. The environment has no available local Rust toolchain, and prior CI runs have returned failed jobs with null step lists/logs. A fresh run must be inspected before any verification claim.

## 4. Remaining implementation layers

1. OperationRequest record with immutable operation identity/content and process/attempt origin links.
2. Five authoritative request outcomes under AUD-087, distinct from OperationExecution diagnostics/history.
3. OperationExecution history per request.
4. Transaction/Commit records and AUD-089 atomic cross-owner state application, including duplicate-effect protection.
5. Only after those boundaries: D1 vertical slice, then D2 and D8 coordination.

AUD-086–AUD-089 semantics remain governing; this cycle does not fill unresolved payload canonicalization, persistence, concurrency, crash-recovery or commit-reconciliation mechanisms.

## 5. M1 and milestone status

No D1–D10 operation executes. `SimulationState::step` remains a clock-only step; founder assessment remains non-publishing. No checklist completion, biological execution, M1 viability or functioning-organism claim changes.


## 6. CI follow-up

The synchronization push triggered CI run [#47472498871](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47472498871) (run 1570). Both GUI typecheck/build and Rust engine jobs reported failure with null step lists and null log URLs. Direct log retrieval returned HTTP 404 / `BlobNotFound`. Therefore it is unknown whether compilation or tests started; no test pass, compilation result or source defect is established. A separate lookup for the subsequent identity-test update did not yet return a workflow run. Verification remains blocked by CI observability.
