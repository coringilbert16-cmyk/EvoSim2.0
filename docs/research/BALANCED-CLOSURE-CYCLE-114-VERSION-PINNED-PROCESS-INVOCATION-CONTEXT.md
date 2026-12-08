# BCC114 — Version-pinned process invocation context

**Date:** 2026-12-07  
**Status:** Implemented and CI-verified as an invocation-context primitive; D8 objective evaluation and child-operation coordination remain open.  
**Authority:** Transformation Matrix Register §§10.13–10.16 and approved bounded ProcessExecution decision.

## Change

Added `ProcessExecutionContext` to retain four explicit references for one process invocation:

- selected genome-derived configuration;
- selected process mode;
- declared objective contract; and
- evaluation baseline/context.

`ProcessExecution::new_with_context` creates an invocation with that context pinned alongside its exact ProcessDefinition ID/version and organism identity. Blank references are rejected. The existing constructor remains available for legacy/test contexts without a complete invocation context; M1 process execution should use the context-bearing constructor.

The context is immutable invocation metadata. It does not itself evaluate the objective, mutate organism state, schedule work, reserve resources or create transactions.

## Regression coverage

Added tests proving all four references are retained with the exact process-definition version, and blank baseline/context references are rejected.

CI run **#47892351202** passed Rust formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build.

## Boundary and next step

This does not yet define a typed ProcessDefinition or D8 mode schema, objective predicate evaluator, baseline-state snapshot semantics, child-operation plan, scheduler, retry policy or biological maintenance loop. The next step is to define the typed D8 ProcessDefinition/mode contract against the approved four modes, then make each bounded invocation re-evaluate authoritative state after every child-operation disposition. Process-level atomicity and process-owned resource ledgers remain prohibited.
