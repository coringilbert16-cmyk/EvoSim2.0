# Documentation Guide

This is the short navigation layer for the EvoSim2.0 documentation. Detailed historical research remains versioned; this page points to the current authorities rather than duplicating their content.

## Sources of truth

1. **[EvoSim2.0 tldraw planning board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW)** — approved scientific direction, rationale, open questions and planning.
2. **[Decision Status Register](DECISION-STATUS-REGISTER.md)** — repository-side decision IDs, status and boundaries.
3. **[Development Roadmap](DEVELOPMENT-ROADMAP.md)** — implementation tasks, acceptance gates and verification evidence.
4. **[Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md)** — adaptive-resolution architecture, invariants, staged sequence and remaining gates.
5. **[Traceability and Synchronization Protocol](TRACEABILITY-AND-SYNCHRONIZATION.md)** — required reconciliation between board, register, roadmap, code and tests.
6. **[Cross-Artifact Synchronization Audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md)** — chronological record of documentation and tracking discrepancies.
7. **Source code and tests** — executable behavior and verification; they do not independently approve scientific requirements.

When records disagree, do not silently choose one. Follow the board's decision authority, reconcile the repository register and roadmap, and record the correction.

## Repository maintenance

- [Repository Reorganization Baseline Audit](REPOSITORY-REORGANIZATION-AUDIT.md) — current read-only baseline, branch inventory and cleanup boundaries.

## Start here

| Need | Document |
|---|---|
| Project purpose and repository layout | [Root README](../README.md) |
| Current decisions and unresolved boundaries | [Decision Status Register](DECISION-STATUS-REGISTER.md) |
| Remaining work and evidence | [Development Roadmap](DEVELOPMENT-ROADMAP.md) |
| Adaptive-resolution architecture and acceptance | [Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md) |
| Software boundaries | [Architecture](ARCHITECTURE.md) |
| Scientific model and initial MVS | [Master Charter](EVOSIM-2.0-MASTER-CHARTER.md) |
| Biological parameter ranges, viability and environmental fit | [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md) |
| Provisional first-run M1 Founder values and evidence | [M1 Provisional Founder Starting Configuration](research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md) |
| Specification-to-code responsibilities | [Specification-Implementation Map](SPECIFICATION-IMPLEMENTATION-MAP.md) |
| Cross-artifact update procedure | [Traceability Protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) |
| Repository cleanup decisions | [Repository Cleanup Record](REPOSITORY-CLEANUP.md) |

## Specifications and implementation references

- [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md)
- [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md)
- [Environment Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md)
- [Environment Schema Closure](STEP-0.1-ENVIRONMENT-SCHEMA-CLOSURE.md)
- [Executable Foundation Contract Design](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md)
- [Quantity and Material Implementation](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md)
- [Configuration Implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md)
- [Environment Foundation Implementation](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md)
- [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md)
- [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md)
- [BCC162 Aggregate Chemical Effect Contract](design/BCC162-AGGREGATE-CHEMICAL-EFFECT-CONTRACT.md)
- [Uniform Patch Depth and Stacked Layers](EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md)

## Research archive

The numbered Balanced Closure Cycle records are an append-only engineering/research history, not competing current specifications. Use the [Research Archive Index](research/README.md) to locate a record. Prefer the current Decision Status Register, roadmap and linked contract when determining present status; a later correction supersedes an earlier finding only where explicitly recorded.

## Development

- [Development Workflow](DEVELOPMENT.md)
- [Windows Local Development](LOCAL-DEVELOPMENT-WINDOWS.md)
- [Control Center](../control-center/README.md)

## Maintenance rules

- Maintain one current status per stable decision ID in the Decision Status Register.
- Keep detailed requirements in their specification or contract; link to them instead of copying them into checklists.
- Keep the roadmap task-focused and evidence-backed.
- Preserve historical research, but label superseded conclusions and link to their correction.
- Distinguish evidence, analysis, recommendation and approved decision.
- Do not infer missing equations, coefficients, pathways, scientific values or completion.
- Update links and cross-references when a file or contract changes.
- Work from the current implementation branch and verify its head before editing. The default `main` branch is not assumed to contain the complete implementation.


## Historical implementation records

- [BCC21 — Shared operation/runtime state interface](research/BALANCED-CLOSURE-CYCLE-21-SHARED-OPERATION-RUNTIME-STATE-INTERFACE.md) — 2026-12-04 interface and source-audit snapshot; see its 2026-12-10 reconciliation addendum before using implementation-status statements.
- [BCC22 — M1 authoritative state-to-Rust map](research/BALANCED-CLOSURE-CYCLE-22-M1-AUTHORITATIVE-STATE-TO-RUST-IMPLEMENTATION-MAP.md) — 2026-12-04 source map retained for traceability; its missing-capability inventory is historical and superseded by later runtime work.
