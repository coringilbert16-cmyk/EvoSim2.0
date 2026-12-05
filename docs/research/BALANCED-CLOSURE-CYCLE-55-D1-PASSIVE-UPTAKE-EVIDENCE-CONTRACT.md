# BCC55 — D1 Passive-Uptake Evidence Contract and Evaluator Boundary

**Date:** 2026-12-05  
**Status:** Evidence contract reconciled; implementation deliberately gated on profile evidence  
**Scope:** Close the minimum source-backed data contract between D1's approved passive glucose-uptake definition and the existing candidate transfer primitive. This cycle does not choose a transporter, add numerical profile values, or enable D1 execution.

## 1. Outcome

BCC54 established that the source model cannot currently prove physical eligibility for D1. This cycle converts that audit into a precise evidence contract and implementation boundary.

The selected route remains **selective passive/facilitated glucose uptake down an inward free-glucose activity gradient**. It remains ATP-neutral exactly as approved by the D1 definition. No PTS, proton-coupled uptake, active transport, or gradient-building substitute is introduced.

Existing source structures establish patch material inventory by catalog-pinned material identity/version and typed amount; patch temperature, pH and optional pressure; optional phase-volume accounting; organism-owned R6; membrane composition, integrity and function; and an FM-02 glucose-acquisition realizer with host structure, condition and dependencies. They do not encode the physical evidence below. A capability class, intact membrane, finite source inventory, or successful equal debit/credit is not itself proof of passive transport.

## 2. Minimum evidence contract

A D1 evaluation requires one consistent evaluation context pinned to one immutable SimulationState revision and one selected organism/source patch.

### 2.1 Source-side substrate state
1. Exact glucose material definition ID/version accepted by the D1 profile.
2. Validated mapping from that material to the locally accessible aqueous phase (or another explicitly approved phase); bulk patch inventory alone is insufficient.
3. Local external free-glucose concentration/activity on a declared basis, with source and uncertainty/status.
4. Finite source inventory and quantity basis required for the eventual debit.
5. Actual accessible phase volume when concentration is derived from amount; never infer it from total patch volume, nominal geometry, or unassigned phase volume.

### 2.2 Organism-side substrate state
1. Distinct internal **free-glucose** concentration/activity state on a compatible basis.
2. Explicit relationship to R6. R6 total is not a proxy when it includes other usable carbohydrates, bound/processed glucose, storage or other species.
3. Explicit internal accessible volume/compartment basis if deriving concentration from amount.
4. Destination inventory/headroom and material-version compatibility sufficient for the proposed transfer.

### 2.3 Membrane and passive-realizer state
1. Exact membrane structure reference, with intact integrity and functional condition.
2. Source-backed membrane area or effective exchange-area representation, including measurement/abstraction basis.
3. Selective permeability/transport compatibility for the exact glucose definition, including exclusion/selectivity semantics.
4. FM-02 realizer reference hosted by the membrane, functional condition, expression/abundance, and supported dependence on membrane state.
5. Source-backed affinity/response and turnover/rate representation for the selected passive realizer, including units and applicable operating range.
6. Required temperature/pH/other condition limits and observed evaluation-context values.

A scalar, independently assigned “uptake capacity” is not a substitute for these traits. If the selected biological abstraction supports a directly measured permeability/transport coefficient rather than explicit transporter kinetics, it may be used only when the evidence source defines that coefficient and its relationship to area, gradient, selectivity and time. Do not mix both representations or double-count capacity.

### 2.4 Gradient and direction
- External and internal free-glucose activity/concentration must be comparable under the same declared convention.
- The evaluator must establish an inward driving difference using the approved passive model.
- If only total inventories are known, phases are unresolved, the activity basis differs, or gradient direction cannot be established, evaluation is Unresolved/Blocked; it must not infer inward transport from source abundance.
- Do not infer a thermodynamic activity coefficient or ideal-solution behavior without a source-backed profile rule.

## 3. Derived uptake, not a guessed cap

The evaluator's output is a proposed amount over an explicit evaluation interval. It must be derived from the selected source-backed passive transport law; inward free-glucose activity/concentration difference; effective membrane area; expressed transporter abundance/functional state; affinity/response, turnover and selectivity; applicable condition range; source availability and destination headroom; and interval duration.

The selected transport law and parameters must be tied to a cited biological/profile source and pinned version. This document does not select a universal rate law or supply parameter values. The model may represent a coarse-grained effective law if the evidence defines it; it need not simulate individual transporter molecules.

The proposed amount is bounded by available source stock and valid destination headroom after the physical rate calculation. These accounting bounds are safeguards, not the biological capacity model. The transfer quantity must preserve exact catalog identity/version and compatible typed quantity basis.

## 4. Evaluator contract

The first implementation after evidence is populated should be a **read-only D1 feasibility evaluator**. It must not mutate the candidate or commit state.

Inputs:
- one pinned SimulationState revision/snapshot;
- selected organism and source patch;
- pinned D1 definition/profile version;
- catalog-backed material identity and profile acceptance rule;
- evidence records described in §2;
- explicit evaluation interval and conditions.

Outputs:
- **Eligible** with derived proposed transfer quantity and trace of source inputs/law/version;
- **Blocked** where evidence is known to contradict a required condition (e.g. no inward passive driving difference, nonfunctional realizer, incompatible material, zero source/headroom);
- **Unresolved** where required evidence, units, phase mapping, source authority, or compatibility is missing or incomparable.

No evaluator result may be silently upgraded from Unresolved to Eligible. A successful evaluation is still only a proposal; BCC53 candidate transfer and BCC51/BCC52 transaction publication remain separate steps.

## 5. Transaction and conservation boundary

Once the evaluator is source-backed and returns Eligible:
1. Reconfirm the evaluation basis revision is still current.
2. Stage exact patch debit and equal organism free-glucose/R6 credit in one candidate.
3. Update the distinct internal free-glucose activity/concentration state consistently with the accepted destination representation.
4. Reconcile any phase-volume ledger only if material-to-phase and volume-change semantics are explicitly defined. Do not invent volume displacement or silently leave an invalidated ledger.
5. Construct linked OperationRequest, OperationExecution and Transaction evidence with exact D1 definition version and evaluation trace.
6. Commit the complete runtime root atomically.
7. Preserve ATP unchanged for this passive D1 route; do not credit acquired-material inventory a second time.

BCC53 currently performs only the typed source debit/R6 credit staging and does not perform steps 3–6. It must not be called proof that D1 is physically executable.

## 6. Explicitly unresolved profile evidence

The following remain unselected and must be sourced before evaluator implementation can produce Eligible results:
- exact glucose catalog ID/version and D1 acceptance mapping;
- source and destination phase/compartment assignments and accessible volumes;
- external and internal free-glucose concentration/activity evidence and common basis;
- membrane effective area and selective permeability/transport compatibility;
- selected passive-realizer identity/profile, expression/abundance, affinity/response and turnover;
- supported transport law, units, condition range and evidence provenance;
- evaluation interval/time-step contract;
- quantitative D1 uptake target/operating range and profile calibration;
- phase-volume reconciliation semantics for the chosen abstraction.

Uniform dissolved external glucose is a board-proposed initialization strategy, not a numeric specification. Its target concentration and actual aqueous volume remain unresolved. No number is filled here.

## 7. Source-code disposition

**No new runtime fields or evaluator are added in this cycle.** Current code has no approved source values or stable material/phase/kinetic contract from which to instantiate them. Adding empty fields or arbitrary defaults would create the appearance of physical capability without evidence.

The next implementation should introduce the smallest profile-pinned evidence records necessary to hold §2 inputs, validate dimensional/basis consistency, and expose the read-only tri-state evaluator. It should reuse existing material, structure, FM-02, environment and versioned-state identities rather than duplicate ownership.

## 8. Status

- D1 route choice: **approved, unchanged**.
- Exact source debit/R6 credit primitive: **implemented, tests authored but unverified** (BCC53).
- Physical evidence contract: **specified** (this cycle).
- Evidence populated for selected M1 profile: **unresolved**.
- Read-only D1 evaluator: **not implemented**.
- D1 transaction execution: **not enabled**.
- M1 checklist completion/viability: **unchanged; not demonstrated**.
- CI: prior latest run has null steps/logs and no inspectable test result; no test pass is claimed.

## 9. Next closure actions

1. Reconcile the D1 source card and Step 7.11B.3 initialization rule against this contract and attach explicit scientific references for each chosen evidence field.
2. Identify selected M1 glucose catalog entry and source/destination phase abstraction without guessing.
3. Populate profile evidence for membrane/realizer transport traits and operating conditions.
4. Implement evidence types and dimensional/identity validation.
5. Implement and test the read-only evaluator's Eligible/Blocked/Unresolved outcomes.
6. Integrate Eligible proposals with BCC53 staging and BCC51/BCC52 atomic publication, including free-glucose and phase-volume reconciliation.
7. Only then enable D1 execution and update the M1 checklist.
