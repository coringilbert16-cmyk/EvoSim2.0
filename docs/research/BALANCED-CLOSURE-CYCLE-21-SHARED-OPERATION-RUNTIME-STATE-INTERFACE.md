# Balanced Closure Cycle 21 — Shared Operation Runtime and State Interface

**Date:** 2026-12-04  
**Status:** IMPLEMENTATION INTERFACE SPECIFIED AT CONTRACT LEVEL; NO CODE OR M1 VIABILITY CLAIM  
**Governing decisions:** AUD-078–AUD-089, AUD-096–AUD-103, AUD-127–AUD-131, BCC1–BCC20  
**Scope:** Backward-derived bridge between the approved M1 operation contracts and an executable runtime. This cycle does not select new biology, routes, source species, quantities, coefficients, kinetic laws, or molecular state.

## 1. Result being enabled

The target is one M1 operating loop in which all enabled biological operations act on one authoritative world/organism state, use finite owned material and usable energy, and commit their complete effects atomically. The same contract must support acquisition, processing, synthesis, assembly, maintenance, repair, information maintenance, and required spatial/environment effects.

This is one shared execution/accounting framework, not a new transaction category or a separate runtime for each workstream.

## 2. Implementation audit — current Rust baseline

The inspected implementation repository is `coringilbert16-cmyk/EvoSim-`, default-branch head `182028dfbca430494ab0eff0c772b63856fd52bb` (2026-11-28).

Verified source findings:

- `RuntimeState::step()` calls `Simulation::step()` and records history. The simulation tick is not clock-only: it advances environmental chemistry, transport and ambient/spatial-field state.
- `Simulation::step_with_transport_reuse()` explicitly removes organism holders, active transformations and decomposing bodies from the active tick, runs the environmental tick, then restores those holders. Its comments state that organism lifecycle, organism-owned reactions, decisions, movement, reproduction, maintenance and death do not execute during this chemistry-first phase.
- A legacy `Organism` record exists with genome, physical structure, physical-material storage, position/occupancy, stress and a scalar `usable_energy`. These holders are dormant in the active tick and do not constitute the approved M1 aggregate state model.
- The existing `EnergyLedger` and `EnergyLedgerAuthority` support physical/structural/usable-energy settlement and environmental energy accounting. They are not an authoritative cellular ATP ledger.
- Existing `MaterialStorage` stores physical material entries. It is not the single aggregate R1–R10 acquired/usable/structure-owned material economy specified for M1.
- Existing chemistry/transformation code contains local staged and atomic settlement patterns, but the inspected crate has no generic implementation module for the AUD-089 OperationRequest → OperationExecution → Transaction/Commit record hierarchy or a shared biological effect coordinator.
- The existing organism viability validator checks realized structural/genome-cavity conditions. It does not establish M1 metabolic viability or post-T0 self-maintenance.

This is a bounded source audit, not a claim that no reusable code exists. Reuse existing geometry, chemistry, material identity, energy validation, serialization, and rollback mechanisms where they satisfy the M1 contracts. Do not equate similarly named legacy state with the new authoritative M1 state without a semantic mapping.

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
