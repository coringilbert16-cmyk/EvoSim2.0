# BCC53 — Exact Patch-to-R6 Material Transfer Accounting Primitive

**Date:** 2026-12-05  
**Status:** SOURCE IMPLEMENTED — UNVERIFIED  
**Scope:** A candidate-state accounting primitive for an equal-quantity local-patch-to-R6 material transfer. It is not the complete D1 biological operation and is not authoritative until committed through AUD-089.

## 1. Governing transfer invariant

The approved D1 accounting effect is one exact local patch inventory debit and an equal organism R6 credit:

- Same material definition ID and exact version at source and destination.
- Same typed quantity and basis; no conversion or transformation.
- Source debit equals destination credit.
- D1 does not credit the separate acquired-material inventory.
- Direct ATP delta is zero; the existing reserve is retained unchanged.
- If any source/destination validation fails, neither owner in the candidate is changed.
- The candidate is published only through the BCC51/AUD-089 SimulationState transaction boundary.

## 2. Source implementation

Added validated replacement APIs:
- `Patch::with_material_inventories` preserves patch identity, coordinate, conditions and phase-volume state while revalidating duplicate inventory ownership.
- `World::replace_patch` replaces one existing patch with the same identity/coordinate and reconstructs the World through its existing validation.
- `OrganismResourceState::with_pool_contents` rebuilds one resource category while preserving ATP and rechecking R1–R10 completeness and unique ownership.
- `OrganismMaterialState::with_resources` and `OrganismStateAggregate::with_materials` rebuild and revalidate the organism's material/structure/machinery/information links.

Added `SimulationRuntimeState::stage_material_transfer_to_r6`:
- Requires a positive typed quantity and an extant organism, patch and exact source material.
- Checks exact material version and source sufficiency using checked typed subtraction.
- Removes a fully depleted source entry or retains its exact residual.
- Credits the same material ID/version and quantity into R6, merging only with an exact-version entry of a compatible quantity basis.
- Explicitly absent R6 may become Present; unresolved R6 blocks the operation.
- Preserves ATP and acquired-material inventory without duplicate credit.
- Rebuilds both owners before assigning either, so every returned error leaves the candidate unchanged.
- Returns a receipt containing source/destination before-and-after quantities and ATP before/after values for transaction evidence construction.

## 3. Tests authored

Added tests for:
1. Equal typed debit/credit and unchanged ATP/acquired-material inventory.
2. Insufficient source leaves the candidate unchanged.
3. Unresolved R6 blocks transfer without source debit.
4. Incompatible destination quantity basis leaves the candidate unchanged.
5. Nonpositive quantity and wrong material version are rejected without mutation.

Tests are authored but **not verified**.

## 4. Explicit limits — not yet D1 execution

This primitive intentionally does not:
- Establish that the selected material definition is biologically glucose; the caller must resolve the exact pinned definition through the catalog/operation definition.
- Evaluate FM-01/FM-02 realizer eligibility or its required structural host.
- Evaluate local concentration/activity gradient, passive-entry conditions, uptake capacity or other physical feasibility.
- Select a quantity, environmental concentration, rate or uptake coefficient.
- Create OperationRequest, OperationExecution, Transaction or commit evidence automatically.
- Apply the candidate to authoritative SimulationState without a successful AUD-089 commit.
- Validate broader elemental/constituent balances beyond exact identity-and-quantity conservation for this transfer.
- Reconcile the patch phase-volume ledger with material removal; material-to-phase mapping and density evidence are not yet connected.

Accordingly this closes an accounting/state-owner primitive only. It does not mark D1 implemented, runnable or biologically feasible, and does not change M1 checklist/viability status.

## 5. Next closure target

Connect the transfer receipt to complete transaction state-change references and add a single end-to-end SimulationState commit test proving the source debit, R6 credit, unchanged ATP, request outcome, execution history and unique Transaction publish together or not at all. Separately close the D1 physical realizer/gradient/capacity contract before allowing biological execution.


## 6. CI and source read-back

The source push triggered CI run [#47474503714](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47474503714) (run 1627). Both GUI typecheck/build and Rust engine jobs report failure with null step lists and null log URLs; direct Rust job-log retrieval returns HTTP 404 / `BlobNotFound`. It is unknown whether compilation/tests started, so no build/test pass or source defect is established. Direct read-back confirms the replacement APIs, candidate transfer method, before/after receipt fields and five focused runtime tests are present. This is source-presence evidence only.


**End-to-end candidate/commit test follow-up:** Added a sixth runtime regression test that stages the equal patch-to-R6 transfer, constructs the corresponding request/execution/transaction references, and publishes the candidate through `VersionedState::commit`. It asserts the source residual, R6 credit, state revision, transaction registry and Committed request outcome together. The test is authored but unverified.

**Latest CI:** Push run [#47474650802](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47474650802) (run 1634) reports Rust engine and GUI typecheck/build jobs failed with null step lists and log URLs. Direct Rust log retrieval returns HTTP 404 / `BlobNotFound`. It remains unknown whether compilation or tests started; no pass or source defect is established.
