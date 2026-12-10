# BCC203 — First M1 condition-triggered PG repair target

**Date:** 2026-12-10  
**Status:** User-approved bounded M1 maintenance workload; specification closure only. No executable D8 repair cycle or quantitative PG demand is claimed.

## 1. Decision and scope

The first M1 D8 maintenance workload is **condition-triggered repair of one localized region of the founder's mDAP-containing peptidoglycan (PG) sacculus**.

This is a profile-scoped first demonstration target, not a universal maintenance rule. It instantiates the already-approved D8 `ConditionTriggeredRepair` mode and the approved Step 3 maintenance principle: repair is a resource-dependent biological process, not a guaranteed integrity reset.

The workload is intentionally narrower than full sacculus renewal:

- One founder organism; no growth, division or reproduction.
- One already-declared PG surface region per repair attempt.
- Repair only; no whole-wall replacement, turnover/dismantling, or general prophylactic maintenance.
- Reuse the existing Transformation Engine, structure/material owners, operation history and AUD-089 child-operation commit boundary.
- No separate maintenance engine, PG ledger, molecular agent simulation or renderer-authored biology.

This selection does **not** resolve BCC26's separate comparison of the first post-T0 essential-machinery renewal target (FM-02 versus FM-03, with FM-11 as a shared enabling dependency). It also does not close the mDAP D6 precursor route, D7 assembly pathway, or finite startup budget.

## 2. Trigger and eligibility

A repair request is eligible only when the selected profile-defined PG surface region has both:

- `StructuralIntegrity::Damaged`; and
- `StructuralFunction::Impaired`.

An intact/functional region does not trigger repair. A region classified as `Degraded` or `Nonfunctional` is outside this first repair mode and must not be silently reset by repair; it remains a candidate for a separately specified replacement/turnover path.

The trigger is condition-based. No periodic schedule, elapsed-time threshold, universal damage score, or assumed repair rate is introduced. The selected region ID is explicit and must exist in the PG structure's declared surface-region set.

This is the initial M1 operation eligibility rule, not a claim that all biological repair requires both enum states in every future profile.

## 3. Damage and repair demand basis

Repair demand is the **explicit, typed material deficit created by the causally recorded damage operation in the selected region**.

For each affected material, retain its exact material ID, version, quantity basis and positive removed quantity. The deficit must be traceable to the committed damage operation and its authoritative state/transaction record. Do not reconstruct it from capsule surface area, patch count, patch volume, generic wall thickness, assumed areal density, or a guessed repeat-unit/cross-link count.

The repair target is bounded by that recorded deficit. A repair attempt may restore only the recorded amount, or a smaller explicitly proposed amount if the configured operation supports partial repair. It must not overfill the region or silently replace unaffected material.

The existing regional PG allocation is the authoritative location of incorporated material. The parent sacculus composition must remain the exact sum of its regional allocations. The existing `StructureRegionMaterialAllocation`, `RegionalMaterialChange` and `StructureState::apply_regional_material_change` primitives are the intended structure-state boundary; no parallel wall-material inventory is permitted.

A durable, queryable link from the damage transaction to the repair target is a required implementation seam. If the existing transaction/state-change record cannot expose the exact region and material deficit to D8, extend that existing causal record/reference contract. Do not add a second material ledger.

## 4. D6 → D7 → D8 responsibilities

The selected maintenance mode coordinates existing biological operations; it does not perform chemistry or assembly itself.

1. **Damage record:** A supported damage operation removes a declared positive quantity from one region, updates that region to Damaged/Impaired, and records the exact material deficit through the existing state/transaction authority. Test fixtures may supply explicit quantities; they are not production calibration.
2. **D8 evaluation:** The version-pinned condition-triggered-repair process checks the region state, exact deficit provenance, required capabilities, and current authoritative resource/ATP state. It requests only work still required.
3. **D6 synthesis:** The selected profile's mDAP PG precursor pathway must produce compatible, typed assembly inputs from finite, owned sources. The currently approved succinylase mDAP route is not yet a complete production-executable PG precursor chain. Unknown substrates, coefficients, cofactors, coproducts, ATP/NADPH effects and quantities remain blockers.
4. **D7 assembly:** The configured assembly route converts complete, compatible precursors into the actual PG structural material and incorporates it into the selected region. Precursor availability alone is not completed wall material. Carrier use/recycling and any topology/remodeling effects must follow their own declared operations.
5. **Repair completion:** Only after committed D6/D7 child operations and the region-targeted incorporation operation does the selected region's condition transition toward Intact/Functional. The condition change must be part of the same atomic commit as the structural/material effects it asserts.

D8 stores references to child operation requests, executions, outcomes and transaction IDs. Material, ATP, cofactor and structural effects remain owned by the child operations and their existing transactions. A D8 process is not a multi-operation atomic transaction: already committed child operations remain committed if a later child is deferred or rejected.

## 5. Required outcomes

- **No work required:** the region is not eligible; no biological effects are published.
- **Completed:** all required child operations commit and the region's material deficit and condition are reconciled.
- **Deferred:** a required finite input, ATP, cofactor, capability or compatible condition is temporarily unavailable; no uncommitted child effects are published. Any earlier committed child operations remain in history and are not silently rolled back.
- **Rejected/failed:** identity/version, region, provenance, profile, chemistry, ownership, balance or transaction validation fails. The failed child operation has no partial effects.
- **Out of scope for repair:** the region is Degraded/Nonfunctional or the damage exceeds the configured repair contract. D8 must not relabel it as repaired; replacement/turnover remains a later mode.

No outcome grants survival. Viability remains an assessment of the organism's essential functions and supported recovery capacity.

## 6. Implementation sequence

1. **Causal deficit trace:** prove a committed region-targeted damage operation retains the exact regional material removal and condition change, and that D8 can resolve that record without a second ledger.
2. **Repair request contract:** define the version-pinned target reference (organism, PG structure/version, region, damage transaction, exact deficit vector, configured mode/objective).
3. **Structure transition primitive:** apply the compatible material insertion and region condition update as one candidate structure, preserving parent/regional conservation and existing snapshot semantics.
4. **D7 integration:** connect the repair incorporation to the real PG assembly operation; reject incomplete precursors and unsupported carrier/topology effects.
5. **D8 coordinator:** coordinate and trace independently atomic D6/D7/repair child operations, re-evaluating authoritative state after each disposition.
6. **Verification:** add positive repair, partial repair if supported, no-op, insufficient-material/ATP/cofactor deferral, incompatible-region rejection, stale-snapshot rejection, conservation and failure-atomicity regressions.

Do not implement a synthetic D6 chemistry bypass merely to make the repair test pass. Until D6/D7 are executable, test the coordinator and structure contract with explicitly labeled synthetic fixtures only.

## 7. Explicit non-decisions

This target does not establish:

- PG wall mass, wall thickness, areal density, repeat-unit count, bridge occupancy or cross-link density;
- a periodic maintenance interval, damage frequency, repair rate or universal trigger threshold;
- the amount of material lost in production (it is supplied by the causal damage operation);
- D6 stoichiometric/kinetic values or D7 polymerization/cross-linking chemistry not already supported and selected;
- an automatic repair priority over other biological demands;
- whole-wall turnover, replacement, growth, division, molecular-level wall modeling or environmental aqueous displacement.

The approved profile-scoped 2.0 × 0.8 µm capsule geometry remains a geometry reference only. Its derived surface area is not a PG demand coefficient.

## 8. Acceptance boundary and traceability

**Scientific authority:** Board page `08 — Viability & Maintenance`, Step 3 (approved maintenance principles), plus the user-approved M1 first-target selection recorded alongside this BCC.

**Implementation contracts:** `crates/evosim-core/src/organism.rs` (PG regional allocations and condition state), `execution.rs` (typed D8 mode/process invocation/history), `transformation.rs` and `runtime.rs` (shared transformation and owner effects), `transaction.rs` (AUD-089 child-operation commits).

**Related work:** Issue #94 (authoritative envelope geometry and localized wall state), Issue #88 (finite source/D6 input budget), Issue #67 (engine-backed renderer); BCC26 (PG demand semantics and separate machinery-renewal comparison), BCC27 (stereochemical PG precursor route boundaries), BCC113–116 (D8 history, invocation, modes and completion contract), and the M1 D6 precursor implementation boundary.

**Closure statement:** BCC203 selects the first M1 maintenance workload and defines its bounded trigger, deficit basis, operation ownership and acceptance path. It does not implement damage, D6 synthesis, D7 assembly, D8 coordination, a production quantity, finite-horizon viability, or M1 completion.
