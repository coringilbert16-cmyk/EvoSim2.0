# Balanced Closure Cycle 124 — Evidence-gated proton-coupled D3 export contract

**Date:** 2026-12-07  
**Status:** D3 physical-realizer contract implemented; runtime material-transfer integration remains open.

## Approved direction

M1 D3 uses a profile-selected proton-coupled lactate export candidate. The transporter's identity, exact proton:lactate stoichiometry, proton electrochemical driving direction and versioned response law are profile-scoped evidence. These are not universal constants and are not inferred from the M1 organism label.

## Implemented

Added `crates/evosim-core/src/d3.rs` with:
- exact, positive, profile-configurable proton:lactate molar ratio;
- exact lactate and proton material identity/version references;
- profile-scoped evidence for transporter identity, stoichiometric ratio, proton-gradient direction and versioned response law;
- fail-closed readiness: all evidence must be Approved or Derived, and the proton gradient must be outward-favourable;
- regression tests for provisional evidence, approved/derived evidence, inward or absent driving force, and invalid ratios.

This is a capability/physical-contract gate. It does not choose a transporter, proton:lactate ratio, response kinetics, membrane potential, proton motive force, ATP cost, or pH effect. It does not execute D3 or alter inventory.

## Still required before D3 can execute

1. Select a profile-supported transporter identity and exact evidence.
2. Resolve the proton:lactate ratio and supported operating domain.
3. Supply state-bound electrochemical-gradient evidence, not just a direction label.
4. Resolve proton and lactate exact material definitions in the run-pinned catalog.
5. Connect D3 to the shared transformation proposal and transaction path, debiting organism lactate and proton accounts and crediting the local aqueous phase with both transported materials.
6. Account for the proton transfer's effect on local chemistry and any associated energetic coupling. No zero-cost assumption is permitted.

The readiness predicate in this increment is a configuration-level prerequisite, not a runtime proof that the current gradient is outward-favourable. The state-bound evaluator and atomic D3 commit remain open.


## Follow-up — snapshot-bound driving-force evidence

Added `D3ProtonElectrochemicalGradientState`. It binds exact proton material version and profile to a specific snapshot, with a signed inside-minus-external proton electrochemical potential difference in J/mol. D3 export is supported only when evidence is Approved/Derived, the snapshot and material/profile match the selected contract, and the signed difference is positive. Regression covers positive, negative, zero, provisional and stale-snapshot cases. This remains an evidence-fed state gate, not a derived thermodynamic calculation; pH, concentration and membrane voltage are not used to invent Δμ.
