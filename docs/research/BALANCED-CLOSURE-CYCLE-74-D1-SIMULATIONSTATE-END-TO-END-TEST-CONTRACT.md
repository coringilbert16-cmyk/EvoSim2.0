# BCC74 — D1 SimulationState end-to-end regression fixture contract

**Date:** 2026-12-06  
**Status:** Public-entry-point regression implemented and verified; D1 scientific feasibility remains open.

## Purpose

BCC72 introduced `SimulationState::commit_d1_acquisition`, and BCC73 covers stale-basis rejection at candidate staging. Neither test calls the public SimulationState entry point with a fully eligible organism in a retained, run-pinned profile. This record defines the minimum valid fixture for that regression so the test does not bypass the actual ownership and evidence boundaries.

## Required fixture composition

The successful-path fixture must construct one internally consistent state across all owners:

1. **Run and profile pins**
   - Environment configuration and run configuration share the same profile and catalog identities.
   - A retained `ProfileCatalog` contains the exact profile version pinned by the run.
   - That profile contains the exact FM-02 capability ID and definition version used by the proposal.
   - The retained capability definition is evidence-complete and its accepted substrate and response-law references exactly match the proposal.

2. **World and environmental source**
   - The source patch is part of the authoritative run world at the proposal's source coordinate.
   - The patch contains a material inventory and a complete phase allocation consistent with its phase-volume accounting.
   - The aqueous phase contains the proposed material identity/version.
   - Independently evidenced free external substrate is no greater than the aqueous inventory and is sufficient for the proposed transfer.
   - The organism's registered footprint includes the source patch.

3. **Organism ownership graph**
   - One organism aggregate is registered in the runtime root and spatial occupancy index.
   - Its information state carries a genome/profile binding to the active run profile.
   - Its structure state contains the exact host structure referenced by the FM-02 realizer.
   - Its machinery state contains a functional FM-02 realizer and the matching versioned capability instance.
   - Its material state contains the R6 usable-carbohydrate pool required to back cytosolic free substrate.
   - Its cytosol contains the same glucose identity/version and a free amount no greater than the corresponding R6 amount.

4. **D1 evidence and proposal**
   - External and internal source evidence are bound to the exact initial SimulationState snapshot revision.
   - The free-substrate gradient, chemical-activity evidence, membrane-area evidence, realizer and capability definition are mutually consistent.
   - `evaluate_d1` returns `Eligible`.
   - `D1AcquisitionProposal::from_evaluation` constructs the proposal; the test must not hand-assemble or bypass proposal validation.

5. **Atomic commit records**
   - A valid operation request, execution record and transaction are constructed for the same operation and state transition.
   - The resulting revision is distinct from and correctly based on the initial revision.
   - Assertions inspect the committed world source, organism R6 destination, receipt, request outcome, execution history and transaction registry.

## Required regression cases

### A. Successful public entry point

Call `SimulationState::commit_d1_acquisition` with the eligible proposal and verify:
- source patch aqueous and aggregate material quantities are debited by exactly the proposal amount;
- organism R6 is credited by the same amount;
- the returned receipt reports matching source and destination deltas;
- the resulting snapshot revision is published;
- request outcome, execution event and transaction are all published together;
- the operation does not change ATP reserve unless an independently specified cost requires it (D1 currently has no established ATP cost).

### B. Stale proposal

Advance or replace the authoritative snapshot basis after proposal construction, then call the public entry point. Require a typed staging rejection and verify:
- world and organism state are unchanged;
- snapshot revision is unchanged;
- request outcome and execution history are unchanged;
- transaction registry is unchanged.

### C. Profile and definition mismatch

Exercise each pre-staging guard with an otherwise eligible proposal:
- proposal profile differs from active run profile;
- retained catalog is absent;
- exact profile version is absent or not pinned;
- capability definition/version is absent from the retained profile;
- proposal substrate or response-law identity/version differs from the retained definition;
- definition evidence is incomplete or machinery class is not FM-02.

Each rejection must occur before authoritative state or history mutation.

## Scientific and abstraction boundary

The test validates orchestration, provenance, ownership, equal-quantity material accounting and atomic publication. It must not invent a transport rate, infer a free fraction, add a kinetic response law, infer an ATP cost, or treat this software regression as evidence of sustained passive transport or M1 viability.

## Completion criteria

BCC74 is complete only when the successful public-entry-point path and failure atomicity paths are implemented and pass formatting, Clippy, workspace tests and GUI checks. Even then, this closes an execution-integration test gap only; it does not close D1 physical feasibility, D1–D3 energy/material closure, or M1 viability.

## Implementation audit — 2026-12-06

The source audit confirms that the existing evaluator fixture and runtime fixture are complementary but cannot be reused unchanged as a public-entry-point fixture:

- `capability.rs` test helpers `d1_ready_definition_and_instance`, `d1_test_gradient`, `patch_with_aqueous_glucose`, and the cytosol-source helper are private to the capability module's unit-test module. They construct evaluator evidence, not a registered runtime organism.
- `runtime.rs` test helpers construct a phase-partitioned world and a membrane-bearing organism, but that organism currently has unresolved information state, a different capability ID, and no D1-matching typed capability instance or cytosolic free-substrate state.
- `SimulationState::commit_d1_acquisition` first checks the active run's retained profile/catalog/capability evidence, then delegates to `SimulationRuntimeState::stage_d1_acquisition_candidate`, which revalidates patch ownership, snapshot-bound external evidence, organism cytosol ownership, functional realizer/host and capability instance before the shared commit coordinator publishes the candidate and records.

### Required implementation boundary

Create a crate-local `#[cfg(test)]` D1 fixture support module. It must compose the existing production constructors and evidence types; it must not expose test helpers in the production API, weaken constructors, hand-assemble a proposal, or bypass `evaluate_d1` / `D1AcquisitionProposal::from_evaluation`.

The fixture must return a complete initialized `SimulationState`, source coordinate, eligible proposal, and valid request/execution/transaction records. Its organism must carry the same profile binding, exact FM-02 capability ID/version, exact membrane host, functional realizer, R6 glucose amount and cytosolic glucose evidence. The proposal and both source-evidence records must be pinned to the initial state revision.

### Sequencing and verification

1. Consolidate only the reusable evaluator evidence constructors into crate-local test support.
2. Build the run-pinned profile/catalog and world configuration in that support module.
3. Build and register the complete organism aggregate, including information/profile binding and cytosol/R6 agreement.
4. Construct the proposal through the evaluator and validated proposal constructor.
5. Add public `SimulationState::commit_d1_acquisition` success and atomic-rejection tests.
6. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`; retain the CI run and diagnostics as the completion evidence.

Do not mark BCC74 complete until these checks pass. The current public commit and candidate-staging code remains unchanged by this audit. This audit does not change the scientific contract, D1 ATP cost, kinetic law, or any M1 viability status.



## Implementation result — BCC78 — 2026-12-06

**Implementation commit:** `ca4e121f8867a55c7be33c4a3bd74ad6dcdb47a9`  
**Verification:** [GitHub Actions run #47698577543](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47698577543) — Rust engine and GUI typecheck/build passed. `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all passed. Workspace result: **229 passed, 0 failed**.

A crate-local `#[cfg(test)]` integration module now composes production constructors, creates a run-pinned profile/catalog and phase-partitioned finite glucose source, registers a complete founder organism with FM-02 host/realizer/capability instance, R6 and matching cytosol evidence, and constructs its proposal through `evaluate_d1` and `D1AcquisitionProposal::from_evaluation`.

Seven public-entry-point regressions now cover:
1. Successful equal source debit and R6 credit, including phase allocation, cytosol, unchanged ATP, receipt, state revision, request outcome, execution event and transaction registry.
2. Stale proposal rejection with no world, organism, revision or history mutation.
3. Commit-coordinator rejection after successful candidate staging, with no partial publication.
4. Proposal profile differing from the active run profile.
5. Missing retained profile catalog.
6. Missing D1 definition in the pinned profile.
7. Retained definition evidence that does not accept the proposal's substrate.

**Scope boundary:** BCC74 is complete as a public D1 orchestration/atomicity test. It does not implement the shared Transformation Engine, establish a D1 transport rate or physical feasibility, close D1–D3 energy/constituent accounting, implement D2–D8, or demonstrate M1 viability. Existing evaluator-level tests continue to cover ineligible D1 machinery and evidence cases.