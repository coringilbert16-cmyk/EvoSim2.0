# BCC138 — D4 ATP-coupled L-glutamine acquisition vertical slice

**Date:** 2026-12-07  
**Status:** Public SimulationState integration regression implemented and CI verified.  
**Authority:** BCC130 approved M1 source strategy; GlnPQ uptake evidence (PMIDs 15795228, 26553850); BCC134 ATP-coupled identity-preserving transfer.

## Implemented route

Added a profile-scoped Fm05 GlnPQ-like uptake capability whose accepted-substrate evidence covers exact L-glutamine and L-glutamate material versions. Added a D4 L-glutamine transformation that:
- debits exact L-glutamine from the local aqueous environmental patch;
- credits the same material ID/version and quantity to organism acquired-material inventory;
- debits ATP through an explicit per-extent ATP specification;
- commits all effects through the shared public SimulationState transaction coordinator.

The regression verifies finite source depletion, acquired-material ownership, ATP reserve debit, request/transaction history and state revision.

## Verification

CI #47953026456 passed formatting, Clippy, all 354 workspace tests and GUI typecheck/build. The test uses 1 mol source and 0.1 mol ATP debit as synthetic fixture values only; they are not M1 concentrations or a calibrated GlnPQ energetic coefficient.

## Remaining D4 closure

The actual M1 profile still requires exact material catalog/speciation, calibrated transporter response and ATP-per-extent evidence, and source amounts in the initial finite environment. Orthophosphate speciation and ATP-dependent uptake remain unimplemented; cysteine remains blocked pending a supported route; other amino-acid source membership must come from BCC131–133 demand/supply reconciliation.
