# BCC49 — OperationExecution Append-Only History

**Date:** 2026-12-05  
**Status:** PARTIALLY IMPLEMENTED — UNVERIFIED  
**Scope:** Per-request handling/execution history references. No evaluator, proposal engine, arbitration engine or transaction commit is implemented.

## 1. Governing contract

Implements the record/history boundary in Transformation Matrix Register §10.19(B) (AUD-089):

- Each distinct handling of an OperationRequest has its own OperationExecution identity.
- Each OperationExecution links to exactly one request and conditionally to the responsible ExecutionAttempt.
- The evaluation context is explicitly referenced.
- Evaluation findings, proposals, arbitration results, diagnostics and request outcomes are retained as ordered append-only events.
- Request outcomes remain the five AUD-087 values. A transaction reference is present only for Committed.
- Evaluation/proposal/arbitration records are not proof of state mutation or commit.

## 2. Source implementation

Added `crates/evosim-core/src/operation_execution.rs`, exported from `lib.rs`.

- `OperationExecution` stores its typed identity, OperationRequest link, optional ExecutionAttempt link, required nonblank evaluation-context reference and append-only event list.
- `OperationExecutionEventKind` represents evaluation result, proposal, arbitration result, diagnostic and request-outcome references.
- Event sequence numbers are local ordering metadata assigned by the parent record; they are not simulation ticks or wall-clock timestamps.
- Result/proposal/diagnostic bodies remain opaque referenced records. No unsupported evaluation, proposal or diagnostic schema was invented.
- A Committed outcome requires a TransactionId reference; every other outcome must omit it.

## 3. Tests authored

Focused tests cover:
1. Request, attempt and evaluation-context links.
2. Append-only event retention and monotonic local ordering.
3. Committed/transaction-reference consistency.
4. Required context and event-reference validation.

Tests are authored but **not verified**. No local Rust toolchain is available and CI observability remains blocked.

## 4. Deliberately unresolved

The record contract also requires evaluation result details, proposal content, arbitration result, diagnostic collection, started/ended timing, and durable append-only storage. This implementation supplies references and local event order only. It does not define timing units, persistence, event durability, concurrency, evaluator behavior, proposal construction or arbitration policy. Those must be implemented against the approved contracts without inventing schema or biological behavior.

## 5. Next layer

Implement the Transaction/Commit record and atomic state-owner boundary under AUD-089, including exact state-basis/result references, complete state-change accounting, authoritative commit evidence and one-transaction-per-request idempotency. Only then connect a biological transformation.

No checklist completion or M1 viability status changes.
