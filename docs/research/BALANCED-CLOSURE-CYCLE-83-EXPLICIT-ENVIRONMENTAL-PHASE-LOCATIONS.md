# BCC83 — Explicit environmental phase-qualified transformation locations — 2026-12-07

**Status: typed phase-qualified environmental location and candidate application implemented; CI verified.** This closes a schema/runtime capability gap needed to express an environmental destination without guessing its phase. It does not select a phase for D3 or implement the D3 pathway.

## Contract

`TransformationAccountingLocation::EnvironmentalMaterialInPhase(PatchMaterialPhase)` makes phase selection part of the exact transformation port definition. The location resolves to the named environmental patch, while retaining the explicitly declared phase for staging.

The phase-qualified applier:

- requires a complete, reconciled patch phase-material partition;
- debits only the exact material/version allocation in the declared phase;
- credits the exact declared phase, creating that phase allocation when necessary;
- updates the aggregate patch inventory and phase allocation together;
- rebuilds the Patch and validates the full phase partition before accepting the candidate;
- rejects missing phase ledgers, wrong material versions, underflow and invalid partition reconstruction without publishing a partial candidate.

This preserves one authoritative aggregate inventory plus its reconciled phase allocation view. The phase allocation is not an independently spendable duplicate stock.

The existing unqualified locations retain their previous fail-closed behaviour. In particular, environmental output into a phase-partitioned patch still rejects when no destination phase is declared.

## Regression and verification

A runtime integration regression transfers acquired material into an explicitly declared aqueous environmental phase. It verifies that the acquired inventory is debited and the same material/version/quantity appears in both the aggregate patch inventory and the exact phase allocation.

CI [run #2142](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47825825189), commit `0dc093f60c61963cd3b2a3b48fdb03de17a032e8`, passed formatting, Clippy with warnings denied, all **272 workspace tests**, and GUI typecheck/build.

## Remaining work

- D3 still needs its route-specific proposal/evaluator and approved environmental destination phase. This implementation supplies the typed mechanism; it does not choose Aqueous, MineralSolid, OrganicParticles or OtherOccupied.
- D1–D8 public route construction/evaluation and process coordination remain open as recorded in BCC82.
- Global/local material, constituent and ATP conservation; append-only causal ledgers; product capacity/provenance; specialized sub-ledger reconciliation; founder initialization and M1 viability remain open.

The D1–D10 relationship matrix and all existing biological pathway decisions remain unchanged.
