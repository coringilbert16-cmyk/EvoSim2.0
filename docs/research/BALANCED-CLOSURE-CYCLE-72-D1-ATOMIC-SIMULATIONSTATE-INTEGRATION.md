# BCC72 — D1 acquisition through the SimulationState atomic commit boundary

**Date:** 2026-12-06  
**Status:** Implemented and CI-verified. Direct end-to-end coverage of the `SimulationState` commit entry point remains open.

## Finding

The runtime already provided a read-only D1 proposal evaluator, a proposal bounded by independently evidenced external free substrate (BCC71), and a candidate-staging operation that revalidates the proposal against the current authoritative runtime state. The shared versioned-state coordinator already atomically publishes candidate state, request outcome, operation-execution event and transaction record.

The missing integration was a single public entry point on `SimulationState` connecting those pieces. Callers otherwise had to manually stage a D1 candidate and separately invoke the generic commit method, leaving avoidable orchestration responsibility at the call site.

## Implementation

Added `SimulationState::commit_d1_acquisition`. It:

1. Takes a previously constructed `D1AcquisitionProposal`, source patch coordinate, resulting snapshot revision and the request/execution/transaction records.
2. Uses the proposal's snapshot ID as the expected state basis.
3. Stages the candidate through the retained authoritative `VersionedState<SimulationRuntimeState>`; staging rechecks snapshot freshness, source patch identity and patch-bound external free-substrate evidence, internal cytosol state, and the currently bound functional FM-02 realizer/capability instance.
4. Passes the staged candidate and supplied records through the existing AUD-089 atomic commit coordinator.
5. Returns the material-transfer receipt only after the commit succeeds.

A typed `D1AcquisitionCommitError` distinguishes candidate-staging rejection from atomic-commit rejection. No authoritative state or outcome history is published on either failure path; staging works on a cloned candidate and the commit coordinator stages fallible record updates before publication.

## Abstraction and scope

This is orchestration integration, not a new transport model. It does not calculate uptake flux, infer a free fraction, add a kinetic law, choose transporter species/parameters, or resolve the remaining evidence needed to justify an uptake amount. The amount remains explicit execution-ready evidence carried by the proposal. BCC71's external free-substrate upper bound remains mandatory.

The method does not close D1 feasibility or any M1 gate. It does not demonstrate a sustained inward gradient, passive transport response, repeated uptake, complete glucose metabolism, energy closure, or whole-organism viability.

## Validation

The initial implementation CI run exposed two unused imports, which were removed. The next run exposed one Clippy-only redundant-closure warning in the typed error mapping; this was corrected by passing the enum constructor directly. Final source commit `0cb45565b1cba8fae6a617c477a17c8fb3ea035f` passed GitHub Actions run [#47684987275](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47684987275): Rust formatting, Clippy, all 221 workspace tests, and GUI typecheck/build passed.

The run verifies compilation and existing test coverage, but it does not yet include a direct end-to-end test that constructs a fully eligible founder, issues a D1 proposal, and calls this new `SimulationState` entry point. Such a test remains a follow-up, as does runtime evidence of sustained D1 operation.
