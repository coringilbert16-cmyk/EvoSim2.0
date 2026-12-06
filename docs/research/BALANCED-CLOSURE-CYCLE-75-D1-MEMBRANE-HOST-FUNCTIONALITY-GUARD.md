# BCC75 — D1 membrane-host functionality guard

**Status:** Source and focused regression verified by GitHub Actions.

## Gap

The D1 runtime staging path revalidated that the proposal's FM-02 realizer was functional and referenced the proposal's host structure ID. It did not independently verify that the referenced host structure was itself a functional cytoplasmic membrane in the current organism state. A stale or inconsistent structure condition could therefore satisfy the realizer-level check.

## Change

`VersionedState<SimulationRuntimeState>::stage_d1_acquisition_candidate` now requires the exact proposal host structure to resolve in the organism-owned structure collection and to have all three properties:

- structure kind is `CytoplasmicMembrane`;
- structural integrity is `Intact`;
- structural function is `Functional`.

Unresolved structure collections, absent hosts, wrong structure kinds, damaged/degraded integrity, and impaired/nonfunctional structure function fail closed through the existing D1 capability-realizer mismatch path.

A focused regression covers the valid host and rejects damaged, impaired, and wrong-kind hosts.

## Boundary

This closes one runtime prerequisite only. It does not establish passive-transport feasibility, derive an uptake rate, validate membrane area or permeability against a numerical model, prove the complete public `SimulationState` D1 commit path, or demonstrate sustained acquisition/M1 viability. The D1 SimulationState end-to-end fixture and test remain open.

## Verification

The source commits are:
- `7f14d575ade609bba2d2aeab45bd5c56ee9b3f3b` — runtime host guard.
- `99ebce2515fcb1051b53466f4fd428bb5d6701aa` — focused regression.

**Verification:** GitHub Actions run [#47688836506](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47688836506) completed successfully for source commit `99ebce2515fcb1051b53466f4fd428bb5d6701aa`. The Rust engine job and GUI typecheck/build job both passed.