# BCC73 — D1 stale-proposal candidate-staging regression

**Date:** 2026-12-06  
**Status:** Implemented and CI-verified.

## Purpose

BCC72 connected D1 candidate staging to the SimulationState atomic commit coordinator. A direct negative-path regression was added to ensure a D1 proposal cannot be staged after the authoritative runtime revision has advanced.

## Test behavior

The existing eligible D1 proposal fixture is reused. The test constructs a runtime state pinned to a different snapshot revision, invokes `VersionedState<SimulationRuntimeState>::stage_d1_acquisition_candidate`, and requires the exact `StaleSnapshot` rejection. It also confirms that the runtime revision remains unchanged.

This exercises the earliest stale-basis guard in the candidate-staging path without needing to materialize organism state: the method must reject the revision mismatch before inspecting the proposal's source owner or attempting any candidate mutation.

## Validation

The first test commit failed because the synthetic patch's aqueous phase volume exceeded the test world's geometric capacity; the failure was in test fixture geometry, not the D1 logic. The fixture geometry was enlarged in the follow-up commit `c32c41ae360a67fbda86b3f93813dd355ae9def8`. The corrected branch state passed GitHub Actions run [#47685377338](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47685377338): formatting, Clippy, all 221 workspace tests, and GUI typecheck/build.

## Boundary

This is a negative-path regression for stale revision rejection. It is not a full end-to-end D1 execution/commit test, does not establish uptake kinetics, and does not close any M1 biological gate.
