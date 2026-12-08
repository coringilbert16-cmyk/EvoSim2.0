# BCC137 — Sequential D4 L-glutamate acquisition → D5 MurI processing

**Date:** 2026-12-07  
**Status:** Public end-to-end resource-path regression implemented and CI verified.  
**Authority:** BCC130 approved source strategy; BCC135 MurI processing; BCC134 ATP-coupled identity-preserving acquisition.

## Connected pathway

One public `SimulationState` run now executes two linked, independently atomic operations:

1. **D4 source acquisition:** finite L-glutamate in the local aqueous environment patch is debited and the exact L-glutamate ID/version/quantity is credited to the organism acquired-material inventory. The profile-scoped GlnPQ-like Fm05 capability is validated and an explicit ATP-per-extent debit is committed in the same transaction.
2. **D5 processing:** the exact acquired L-glutamate is consumed by the profile-scoped MurI-like Fm06 capability; D-glutamate is credited to the organism product inventory with explicit C/H/N/O constituent balance.

The second operation runs against the state revision produced by the first. The regression verifies source depletion, acquired-material handoff and consumption, D-glutamate product ownership, ATP reserve change, two operation outcomes, transaction history and final revision. The pathway uses no duplicated source/material ownership.

## Verification

CI #47952666370 passed formatting, Clippy, all 353 workspace tests and GUI typecheck/build. The sequential D4→D5 regression is included in the 353-test run.

## Synthetic fixture boundary

The test's source stock (1 mol), ATP coefficient (0.1 mol ATP per mol L-glutamate), response-law reference, capability expression, material formula and host composition are synthetic integration-fixture values. They are not selected M1 environmental concentrations, kinetics or uptake costs. The route demonstrates that the approved ATP-coupled source-acquisition contract and downstream cofactor-independent stereochemical processing connect through the real transaction coordinator.

## Remaining M1 work

- Replace synthetic L-glutamate material/speciation and source stock with exact run-pinned M1 material definitions and calibrated environment values.
- Supply approved transporter/response-law evidence and an empirically grounded ATP-per-extent coefficient for the selected initial profile.
- Bind actual R3/PG target demand and compatible T0/internal-route supply to the BCC131–133 deficit set.
- Complete D5 alanine and other required precursor processing, respecting PLP/cofactor requirements.
- Implement D6 MurD/AslA and D-Ala-D-Ala precursor synthesis, then D7 membrane/PG assembly.
