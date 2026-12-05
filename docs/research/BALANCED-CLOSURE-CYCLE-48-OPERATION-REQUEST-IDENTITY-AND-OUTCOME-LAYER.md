# BCC48 — Operation Request Identity and Outcome Layer

**Date:** 2026-12-05  
**Status:** PARTIALLY IMPLEMENTED — UNVERIFIED  
**Scope:** OperationRequest metadata envelope and authoritative outcome vocabulary. No operation execution or transaction commit is implemented.

## 1. Governing contract

Implements the initial source layer for Transformation Matrix Register §§10.15–10.16 (AUD-086–087):

- An OperationRequest has an identity distinct from its transformation definition, process invocation, execution attempt and any transaction.
- A process-originated request retains ProcessExecution and ExecutionAttempt references.
- An external request retains an explicit external origin context; it is not assigned fictitious process ownership.
- Request outcomes are exactly Committed, Rejected, Deferred, Failed and Indeterminate.
- Request disposition remains distinct from OperationExecution diagnostics/history and Transaction/Commit existence.
- Duplicate delivery of a committed request must not repeat its effect; failed and indeterminate requests must not be blindly replayed.

## 2. Source implementation

Added `crates/evosim-core/src/request.rs` and exported it from `lib.rs`.

- `OperationRequestOrigin` distinguishes process origin (both parent references) from explicit external context.
- `OperationRequest` stores a typed request ID, exact transformation-definition ID/version, origin, opaque input/target references and ordered outcome history.
- Request identity and semantic reference fields are private with read-only accessors; there are no mutators for those fields.
- `OperationRequestOutcome` contains the five approved dispositions.
- `handling_rule()` distinguishes terminal outcomes, same-request Deferred reevaluation, Failed retry only after no-commit confirmation, and Indeterminate reconciliation before retry.
- `record_outcome` permits first disposition and Deferred reevaluation. It blocks replay from Failed until commit-history evidence exists, blocks further handling from Indeterminate until reconciliation exists, and treats Committed/Rejected as terminal.

The input/target reference envelope is not yet a complete canonical semantic payload. Payload canonicalization/fingerprinting, duplicate identity conflict detection across a persistent request registry, retention horizon and concurrency-safe deduplication remain open. The current conservative guards intentionally do not implement Failed retry or Indeterminate reconciliation without the authoritative transaction-history layer.

## 3. Tests authored

Focused tests cover:
1. Process-origin links and external-origin validation.
2. The five distinct outcomes and their handling classifications.
3. Deferred reevaluation retaining the same request identity and preserving history.
4. Committed/Rejected terminal handling.
5. Failed and Indeterminate requests blocking blind replay.

Tests are authored but **not verified**. No local Rust toolchain is available, and CI observability remains blocked by failed jobs with null steps/logs.

## 4. Not implemented

- OperationExecution records and their per-request history.
- Evaluation/proposal/validation/arbitration pipeline.
- Persistent/global OperationRequest registry and duplicate-delivery coordination.
- Canonical semantic payload and identity-conflict checking.
- Transaction/Commit record, state basis/result references and AUD-089 atomic commit.
- Failed retry after authoritative no-commit proof and Indeterminate reconciliation.
- Any D1–D10 biological operation or state mutation.

## 5. Next layer

Implement OperationExecution history separately from request outcome. Then implement Transaction/Commit and the atomic state-owner boundary under AUD-089. Do not connect a biological transformation until duplicate-effect prevention, state-basis validation and atomic application are available.

No checklist completion or M1 viability status changes.


## 6. CI follow-up

The synchronization push triggered CI run [#47472693281](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47472693281) (run 1579). Both GUI typecheck/build and Rust engine jobs report failure with null step lists and null log URLs. Direct Rust job-log retrieval returned HTTP 404 / `BlobNotFound`. It is unknown whether compilation or tests started; no pass or source defect is established. Verification remains blocked by CI observability.


**BCC50 source refinement:** The request now requires and pins a nonblank exact transformation-definition version. This closes the definition-version field in AUD-089's request record; canonical semantic payload, prior-request lineage, creation time and context-reference schema remain open.
