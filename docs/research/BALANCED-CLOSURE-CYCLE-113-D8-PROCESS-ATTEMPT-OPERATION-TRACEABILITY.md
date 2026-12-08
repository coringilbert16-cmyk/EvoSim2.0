# BCC113 — D8 process-attempt operation traceability

**Date:** 2026-12-07  
**Status:** Implemented and CI-verified as a process-history primitive; D8 process definition, objective evaluation and maintenance coordination remain open.  
**Authority:** Transformation Matrix Register §§10.12–10.16 and approved D8 process-accounting decisions.

## Change

`ExecutionAttempt` now retains `ProcessOperationReference` records for underlying operation handling. Each reference contains only the exact request ID, operation-execution ID, outcome and optional transaction ID. It does not duplicate material, energy, structure or other transaction effects.

`ProcessExecution::record_operation` validates the links before recording:

- The request origin identifies this exact ProcessExecution and ExecutionAttempt.
- The OperationExecution identifies the same request and attempt.
- Its latest outcome event agrees with the request's latest authoritative outcome.
- A committed outcome carries its transaction ID; non-committed outcomes retain no transaction ID under the existing OperationExecution event contract.
- One OperationExecution identity cannot be recorded twice in the same attempt.

A deferred request may be reevaluated as the same request through a distinct OperationExecution. Both dispositions remain in ordered process history; a later commit is linked to its own transaction. The process record remains a reference/index only. Underlying transaction effects remain authoritative and independently atomic.

## Regression coverage

Added tests for:
1. Recording a committed child operation and its transaction reference.
2. Preserving Deferred then Committed handling for the same request without overwriting the earlier execution.
3. Rejecting mismatched request/execution outcomes without appending a process reference.

CI run **#47891798005** passed:
- Rust formatting
- Clippy with warnings denied
- Workspace tests
- GUI typecheck/build

## Boundary

This increment implements the approved operation-history linkage only. It does not implement a ProcessDefinition, selected D8 mode/configuration, objective/baseline evaluation, child-operation planning or sequencing, process scheduler, retry/reconciliation policy, or a biological D8 maintenance cycle. It does not make a multi-operation process atomic. Committed child transactions remain committed if a later child fails or the process is interrupted.

## Next implementation target

Add the version-pinned ProcessDefinition/configuration and bounded ProcessExecution objective contract, then implement D8 as a coordinator that re-evaluates authoritative state after each child-operation disposition and requests only still-required work. Do not add process-level resource ledgers or infer maintenance chemistry, ATP costs, triggers or sequencing.
