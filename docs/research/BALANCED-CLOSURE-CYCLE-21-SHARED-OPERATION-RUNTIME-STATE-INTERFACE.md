# Balanced Closure Cycle 21 — Shared Operation Runtime and State Interface

**Date:** 2026-12-04  
**Status:** IMPLEMENTATION INTERFACE SPECIFIED AT CONTRACT LEVEL; NO CODE OR M1 VIABILITY CLAIM  
**Governing decisions:** AUD-078–AUD-089, AUD-096–AUD-103, AUD-127–AUD-131, BCC1–BCC20  
**Scope:** Backward-derived bridge between the approved M1 operation contracts and an executable runtime. This cycle does not select new biology, routes, source species, quantities, coefficients, kinetic laws, or molecular state.

## 1. Result being enabled

The target is one M1 operating loop in which all enabled biological operations act on one authoritative world/organism state, use finite owned material and usable energy, and commit their complete effects atomically. The same contract must support acquisition, processing, synthesis, assembly, maintenance, repair, information maintenance, and required spatial/environment effects.

This is one shared execution/accounting framework, not a new transaction category or a separate runtime for each workstream.

## 2. Implementation audit — authoritative M1 foundation branch

The authoritative M1 implementation repository is `coringilbert16-cmyk/EvoSim2.0`, branch `implementation/step-0-foundation`, inspected at exact head `9b506333863a97d6c3122f523edf527d80adf817` (2026-12-04). The earlier separate `EvoSim-` repository audit is a legacy-simulator comparison only; it is not the M1 implementation baseline.

Verified M1 source findings:

- `crates/evosim-core/src/lib.rs` defines `SimulationConfig`, `SimulationState` and `SimulationSnapshot`. `SimulationState` owns the run/configuration pins, `World` and tick. Its `step()` increments the checked tick only; it explicitly does not execute biological or environmental processes.
- `environment.rs` implements finite axial-hex world geometry, explicit patches, uniform effective depth, patch-local material inventories and conditions, optional `PatchPhaseVolumes`, and a separate `SpatialOccupancy` index.
- `PatchPhaseVolumes` is initialized on a `Patch` and capacity-checked by `World::new`. The current code exposes construction/getter access but no post-initialization phase-volume update API or atomic runtime transaction integration.
- `material.rs` provides versioned material definitions, catalog, composition/density metadata and patch inventory entries. It does not implement the organism-owned R1–R10 inventory or internal material handoffs.
- `quantity.rs` provides typed SI quantities, including energy, and explicit material quantity bases. It does not implement ATP ownership or metabolism.
- `identity.rs` already defines typed IDs including `RequestId`, `EvaluationId`, `TransactionId`, `TransformationDefinitionId`, `ProcessDefinitionId` and `ProcessInstanceId`. These are identity primitives only; corresponding operation request/evaluation/transaction records and a shared commit coordinator are not implemented in the inspected core.
- The inspected `evosim-core` source contains configuration, environment, identity, material, quantity and state-shell modules. It does not yet contain organism biological state, ATP/material ledgers, functional machinery/membrane/PG owners, information payload state, transformation execution, or lifecycle processes.

The branch implements substantial Step 0.1 foundations, not a working M1 runtime. Its source status is consistent with the BCC1/BCC3 boundary: patch phase-volume and material-density foundations exist; dynamic transaction integration and biological execution do not.

CI on the inspected head ran as workflow #1310. Both Rust engine and GUI typecheck/build jobs failed, but each job has an empty step list and logs are unavailable. Earlier runs #1244, #1248 and #1255 likewise report failed Rust/GUI jobs with empty step records. The cause is undetermined; none establishes a passing CI run or a specific code failure.

## 3. Minimum shared state boundary

The executable model needs one authoritative snapshot and explicit owners for represented state:

1. **World/environment owner:** finite local source inventories, patch geometry/occupancy, environmental conditions and local spatial state.
2. **Organism owner:** aggregate material inventories and typed R1–R10 pools, a distinct usable-ATP balance, opaque heritable information, functioning aggregate realizers/structures, condition/capacity, and required position/footprint state.
3. **Operation/history owner:** immutable request identity/semantics, each execution attempt, successful transaction evidence, and append-only history.

Every physical quantity has one authoritative owner. Derived values and diagnostics are not separately spendable inventories. ATP remains distinct from physical world energy, structural potential, PEP, redox carriers, reusable material carriers, and other energy-bearing state. A legacy scalar or ledger is not promoted to ATP by naming convention.

## 4. Minimum operation contract

Every operation, regardless of biological domain, uses the same conceptual interface:

- **Request:** stable OperationRequest identity; canonical versioned operation definition; requesting process/organism; requested extent; relevant local/environmental target; and the immutable semantics required by AUD-089.
- **State basis:** explicit reference/version for the authoritative state against which the request is evaluated.
- **Capability/preconditions:** functioning realizer and required capacity/condition; compatible owned inputs; local environmental and spatial conditions; and required usable energy.
- **Evaluation/preparation:** evaluate against a read-only snapshot. Produce a complete proposed effect or a defined non-commit outcome. Do not mutate authoritative state during preparation.
- **Effect plan:** declare every applicable material and constituent debit/credit, ATP and other energy effect, ownership transfer, structure/information/condition change, spatial or phase-volume effect, coproduct, residual, work, heat and loss. Omit domains with no effect only when the operation definition establishes that boundary; an unknown required effect remains unresolved, not zero.
- **Commit:** revalidate the state basis and all preconditions; validate finite bounds, ownership, compatibility, conservation and capacity; then commit the complete effect atomically or commit nothing.
- **Evidence/history:** one successful Transaction/Commit per OperationRequest, linked to its OperationExecution and immutable request provenance, with authoritative before/after state references. Preserve AUD-087/AUD-088 outcome and retry semantics.

D8–D10 remain process-level coordinators. A process may issue multiple requests and may retain already committed effects if a later request fails. There is no process-level atomicity and no process-owned material ledger.

## 5. Minimum shared coordinator behavior

The implementation needs one reusable coordinator with these responsibilities:

1. Read a consistent authoritative state basis.
2. Resolve the requested operation definition and its functioning realizer.
3. Check preconditions and source/target ownership.
4. Evaluate the operation without side effects.
5. Produce a complete typed effect plan.
6. Revalidate state/version, bounds, conservation and resource sufficiency.
7. Apply all related owner changes atomically, or apply none.
8. Record the exact request, attempt, outcome, commit and state references.
9. Make duplicate requests, stale state, retries and uncertain commit outcomes follow AUD-087–AUD-089 rather than silently repeating or losing effects.

The coordinator is not a biological mechanism, scheduler policy, or source of resources. It enforces the approved operation contracts.

## 6. Tick integration boundary

The current production tick deliberately excludes biological holders while environmental chemistry continues. M1 integration therefore requires an explicit biological execution phase connected to the same authoritative world/environment state and operation coordinator.

The exact phase ordering, scheduling/fairness policy, concurrent-request resolution, and relationship between environmental and biological substeps remain open implementation decisions. They must be chosen only after mapping the required M1 interactions and ensuring there is no stale-snapshot, double-spend, or hidden transfer path. This cycle does not prescribe an arbitrary ordering or rate law.

The resonance-field/physical-world energy subsystem remains independent. It must not become an ATP source or bypass the M1 usable-energy ledger. Its own conservation roadmap continues separately.

## 7. Minimum acceptance evidence for the shared interface

The following contract tests are required before biological operations can be connected:

- A valid request commits its complete declared effect exactly once.
- An invalid precondition, unavailable input/energy, or invalid effect commits no partial state change.
- A stale state basis is rejected or reconciled under the approved request/execution rules.
- Replaying the same request identity cannot duplicate a successful effect.
- Every material and constituent debit has a corresponding conserved disposition or explicitly modeled loss.
- ATP and other energy effects balance independently; world/structural energy cannot silently fund ATP.
- No quantity has two authoritative owners or two spendable representations.
- Capacity/phase-volume effects are committed atomically with related material/structure changes.
- Multi-request process failure preserves earlier successful transactions and does not invent process-level rollback.
- History can establish committed versus proven non-committed outcomes; indeterminate outcomes are not retried blindly.
- Reproducible tests demonstrate the same state/effect outcome from the same declared starting snapshot.

These are acceptance requirements, not tests claimed to have been executed.

## 8. Nine-workstream closure impact

| Workstream | Shared-interface dependency |
|---|---|
| Environment/world | Local source/patch ownership, access, depletion and occupancy effects |
| Material economy | One authoritative aggregate inventory; compatible transfers and conserved constituents |
| Energy | Distinct ATP balance and explicit operation-level energy effects |
| Structures/interfaces | Structure-owned composition and condition changes in the same commit |
| Information/genetics | Opaque payload ownership and committed integrity/copy effects |
| Transformations/processes | Common request/evaluation/effect/commit path for D1–D10 and supporting operations |
| Evolution/lifecycle | Realizer condition, damage/loss, repair and post-T0 renewal through ordinary requests |
| Spatial representation | Local position, footprint and phase-volume changes with explicit atomic effects |
| Executable architecture/validation | State basis, coordinator, histories, failure semantics and reproducible acceptance tests |

## 9. Disposition and next balanced pass

**Closed by this cycle:** the minimum shared runtime/state interface contract is specified; the implementation baseline and its exact integration boundary are clarified.

**Still open:** concrete Rust state schema and owner mapping; operation/request/execution/commit persistence; coordinator implementation; ATP/material aggregate ledgers; biological tick integration; phase ordering/fairness; operation-specific complete effects; and execution of the acceptance tests.

**Next pass:** map each authoritative M1 state class and each existing AUD-089 record to the actual Rust modules/types, classify reusable versus absent interfaces, and identify the smallest dependency-ordered implementation slice that unlocks all nine workstreams. Do not begin pathway-specific runtime coding or introduce a new ledger before this mapping is complete.

No new biological route, species, quantity, coefficient, kinetic law, or M1 viability claim is approved by this record.


## Historical reconciliation addendum — 2026-12-10

This document is retained as a dated design/interface record, not as a current implementation-status report. Its source audit was performed against `implementation/step-0-foundation` at `9b506333863a97d6c3122f523edf527d80adf817` on 2026-12-04. That baseline has since advanced substantially.

Subsequent work has implemented significant portions of the shared runtime and transaction boundary, including versioned simulation runtime state, operation request/execution/transaction records, atomic transformation effect staging, material and energy effects, founder/organism state, and integrated D1–D5 execution. PR #68's D1–D5 integration and rollback tests are later evidence than the audit in this document. These later changes do not establish complete M1 viability, nor do they close D6–D8 or every AUD-089 obligation.

Use the current Development Roadmap, Decision Status Register, Adaptive-Resolution Foundation Plan, Transformation Matrix Register, and live planning board for present status. Historical statements below about absent runtime components must not be read as current claims.
