# BCC71 — D1 proposal bound to independently evidenced free substrate

**Date:** 2026-12-06  
**Status:** Source implementation verified by GitHub CI on 2026-12-06.

## Finding

The D1 evidence path already distinguishes (1) aggregate patch inventory, (2) aqueous-phase allocation, and (3) an independently evidenced free-substrate amount. `PatchBoundExternalFreeSubstrate` verifies material identity/version, aqueous-phase membership, compatible molar basis, the represented aqueous volume, and that the free amount does not exceed aqueous stock.

However, `D1AcquisitionProposal::from_evaluation` previously checked only that the proposed uptake amount was positive, finite, profile-scoped, and execution-ready. It did not bound the proposed debit by the independently evidenced free external amount. A proposal could therefore exceed the free pool while remaining below the larger aqueous inventory total.

## Implementation

The proposal constructor now rejects an uptake amount greater than the external free-substrate amount with `D1ProposalError::QuantityExceedsFreeExternalSubstrate`.

The regression extends the eligible D1 proposal test: the patch has 5 mol aqueous glucose, the independent free-substrate evidence is 1 mol, and a proposed 1.01 mol uptake is rejected. The already-valid smaller proposal remains accepted.

This is a conservative accounting bound, not a transport-rate law. It does not infer the free fraction, calculate flux, prove that the inward activity gradient persists over the entire transfer, mutate the patch or organism, or execute/commit D1. Those remain separate evidence and transaction responsibilities.

## Abstraction and scope

No transporter species, kinetic coefficient, membrane area, biological quantity, or new route is selected. The check uses only the independently represented free amount already present in the pinned evaluation context. It preserves the approved separation between total inventory, phase allocation, free substrate, and committed transfer.

## Validation

A focused regression test was added. Commit `dae2efe0e5adc4a2b0062141b93b580df353808e` passed GitHub Actions run [#47683720759](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47683720759): Rust engine (including formatting, Clippy and workspace tests) and GUI typecheck/build jobs both completed successfully. The documentation-only follow-up does not change the tested source. No M1 gate or checklist item is closed by this change.
