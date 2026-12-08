# BCC115 — Typed D8 maintenance modes and invocation binding

**Date:** 2026-12-07  
**Status:** Implemented and CI-verified as a typed mode/configuration contract; D8 operation planning and biological execution remain open.  
**Authority:** Transformation Matrix Register D8 workload definition and approved process-mode decisions.

## Change

Added the D8MaintenanceMode enum with the four approved modes: baseline maintenance, condition-triggered repair, component replacement, and turnover/dismantling.

Added a versioned D8ProcessDefinition carrying its ProcessDefinition identity/version, selected mode, genome-derived configuration reference and objective-contract reference. ProcessExecution::from_d8_definition creates a bounded invocation that pins the exact definition identity/version, owning organism, selected mode/configuration/objective and caller-supplied baseline reference.

The enum and constructor encode the approved mode vocabulary without inventing triggers, schedules, operation sequences, chemistry or resource costs.

## Verification

CI run **#47892814143** passed Rust formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. Regression coverage checks all four stable mode labels and verifies the selected mode/configuration/objective/baseline are retained on the invocation.

## Boundary

This does not implement the D8 ProcessDefinition's required operation graph, trigger logic, child-operation selection/order, retry/scheduling policy, or maintenance/repair/replacement/turnover effects. Those must be derived from the approved route matrix and evidence-backed transformation definitions.
