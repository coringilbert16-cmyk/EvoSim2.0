# BCC204 — Causal regional PG damage and repair trace audit

**Date:** 2026-12-10  
**Status:** Source audit complete; typed regional condition/material transaction trace is the next implementation dependency. No damage or repair runtime is claimed.

## 1. Question

Can D8 identify the exact material deficit created by one committed regional PG damage operation, then request repair of that same region and amount without introducing a second wall ledger?

## 2. Verified source state

### Structure owner

`crates/evosim-core/src/organism.rs` currently provides:

- `StructureSurfaceRegionState` with region ID, `StructuralIntegrity` and `StructuralFunction`;
- `StructureRegionMaterialAllocation` with region-owned material inventory entries;
- `StructureState::with_regional_material_allocations`, which proves that regional material allocations sum exactly to the parent PG composition;
- `StructureState::apply_regional_material_change`, which creates a replacement PG structure and updates the selected region allocation and parent composition together;
- fail-closed behavior for unknown regions, missing material, wrong versions, basis mismatch and overdraw.

These are sound state primitives. They do not by themselves publish an operation or retain its causal history.

### Runtime material application

`crates/evosim-core/src/runtime/transformation_effects.rs` resolves `TransformationAccountingLocation::AssembledStructure`. A structure owner reference may include a region suffix (`structure-id/region-id`). Regional material outputs/inputs are applied through `apply_regional_material_change` while constructing the candidate organism state. This reuses the existing structure owner and runtime candidate path.

### Transaction and operation history

`crates/evosim-core/src/transaction.rs` currently retains:

- the transaction's operation/definition identity and commit references;
- state-change references by domain, including `StateChangeDomain::Structure`;
- an optional detailed `AggregateChemicalEffectRecord`, whose port records retain exact owner, material ID/version, accounting location, disposition and bounded quantity.

However, the ordinary `TransformationProposal` input/output effects applied by the shared runtime adapter are not copied into a typed structure-material effect record on `Transaction`. Their request/operation history retains opaque references; `OperationExecutionEventKind::ProposalRecorded` and `OperationRequest` input/target references do not contain the material delta payload. The transaction registry retains transactions and can enumerate them, but the ordinary structural transaction does not currently expose a typed region/material/quantity delta for D8 to query.

The aggregate-chemistry record is a useful existing precedent, but it only covers that specific effect path. It must not be assumed to cover every generic structural transformation.

### Condition mutation

The current generic runtime material-effect application updates PG composition/allocation but has no paired typed regional condition effect. `StructureSurfaceRegionState` has no targeted replacement/update method. Therefore a material insertion/removal can be represented, but a damage/repair operation cannot yet atomically assert the matching Damaged/Impaired or restored condition through the same shared proposal/commit path.

## 3. Required minimal extension

The next implementation slice should add a **typed regional structure-effect record to the existing transformation proposal/transaction contract**, not a second ledger.

At minimum, one committed regional PG effect must retain:

- organism ID and exact structure ID/definition version;
- exact region ID;
- exact material ID/version and quantity basis;
- direction (material removed or incorporated) and exact positive quantity;
- expected prior and resulting regional integrity/function when the operation changes condition;
- the originating request, operation execution and transaction identity already retained by AUD-089.

The shared runtime must validate and stage the material delta and any regional condition delta on one candidate organism state. The resulting `StructureState` must still prove exact parent/regional conservation. The transaction must retain a typed immutable record that D8 can resolve by the damage transaction reference.

The record is a causal description of the committed state change, not a second owner or inventory. Current structure state remains authoritative for present material quantities; the transaction record explains which committed operation caused the deficit.

## 4. Damage and repair symmetry

The same contract should support both directions:

- **Damage fixture:** remove a positive, explicitly supplied test quantity from one PG region and atomically change that region from Intact/Functional to Damaged/Impaired. The test quantity is not a production damage rate or calibration.
- **Repair:** insert no more than the exact deficit linked to the damage transaction and atomically restore the region condition only to the extent actually repaired.

The first M1 repair target remains the BCC203 condition-triggered, single-region workload. No periodic damage/repair schedule, wall mass, thickness, areal density, bridge occupancy, repeat count or repair rate is introduced.

## 5. Required regressions

1. Regional damage material removal and condition impairment commit together.
2. The transaction retains the exact region, material ID/version, basis, quantity and before/after condition.
3. D8-style lookup from the recorded damage transaction recovers exactly the deficit, without scanning or reconstructing a parallel inventory.
4. Regional repair inserts the same compatible material up to the recorded deficit and restores condition in the same candidate commit.
5. Partial repair, if enabled, leaves the remaining deficit and impaired condition explicit.
6. Wrong region/material version, basis mismatch, overdraw, missing transaction, stale snapshot and invalid condition transition reject without changing state, request/execution history or transaction registry.
7. Multiple unrelated regional effects remain isolated; parent composition always equals the sum of all regional allocations.

## 6. Explicit boundaries

- This is not a D6 chemistry or D7 polymerization specification. Production repair cannot run until the selected finite D6 precursor path and D7 assembly path are executable.
- Synthetic damage quantities are test-only.
- A D8 process coordinates independently atomic child operations; it does not make the multi-step process atomic.
- No new maintenance engine, wall-material ledger, molecular simulation or renderer-owned state is allowed.
- BCC26's separate FM-02/FM-03 first machinery-renewal comparison remains unresolved.

## 7. Traceability

- Approved workload: [BCC203](BALANCED-CLOSURE-CYCLE-203-FIRST-M1-CONDITION-TRIGGERED-PG-REPAIR-TARGET.md).
- Scientific authority: tldraw board, page `08 — Viability & Maintenance`, approved Step 3 and the M1 first-maintenance-target card.
- Implementation: `organism.rs`, `runtime/transformation_effects.rs`, `transformation.rs`, `transaction.rs`, `operation_execution.rs`, `execution.rs`.
- Related GitHub work: Issues #94, #88 and #67.

**Closure statement:** BCC204 identifies the missing causal link between existing regional PG material mutations and D8 repair planning. It defines the smallest shared transaction-contract extension needed to preserve and query that link. It does not implement the extension or claim an executable damage/repair cycle.
