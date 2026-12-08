# BCC130 — Approved M1 D4 source strategy

**Date:** 2026-12-07  
**Status:** Source-strategy decision approved; profile-specific executable route definitions remain evidence-gated.  
**Authority:** User approval in project conversation; M1 source inventory BCC2; amino-acid demand envelope BCC25; D4/D5 route gate BCC106; D4 evidence review BCC129.

## Approved initial-profile source strategy

The initial M1 organism profile adopts the following source-route direction:

1. **Nitrogen-bearing amino-acid sources:** defined L-glutamine and L-glutamate source families, acquired through an ATP-coupled GlnPQ-like uptake realizer. The literature supports this transport class in *Lactococcus lactis*. The exact material-definition identities/versions, selected profile realizer identity, response law, substrate range, environmental availability and ATP-per-extent coefficient must be pinned before execution.
2. **Phosphorus:** a defined inorganic orthophosphate source family with ATP-dependent uptake. The selected contract must represent aqueous phosphate speciation and exact material identity. It must not silently substitute proton-motive-force coupling for the evidence-supported ATP-dependent route. The exact phosphate species/speciation model, transporter identity, response law and ATP coefficient remain unresolved.
3. **Sulfur/cysteine:** no free-cysteine environmental pool is assumed. The route remains blocked until a supported free-cysteine, cystine, or cysteine-containing-peptide acquisition strategy is selected together with persistence, oxidation/redox and downstream processing accounting. This is a deliberate exclusion of an unsupported default, not a declaration that the cell has no sulfur requirement.
4. **Other amino acids:** source membership is demand-derived, not a universal 20-amino-acid medium. Derive compatible L-form source deficits only after the selected aggregate R3 machinery-renewal demand, separate PG precursor demand, compatible T0 inventory and complete internal D5/D6 route outputs are reconciled under BCC25. D-form PG precursors remain distinct typed obligations and cannot be satisfied by L-form uptake alone.

## Runtime and accounting rules

- The generic D4 environmental-to-organism acquired-material transfer and atomic transaction path is reused. Do not create a second D4 coordinator.
- A source transfer must debit the exact finite local environmental owner and credit the same exact material ID/version to the organism acquired-material owner in one AUD-089 commit.
- Uptake energy is a distinct ATP input in the same evaluated proposal/atomic commit. No zero-cost uptake may be inferred from a generic transfer primitive.
- A route is execution-ready only when exact material IDs/versions, source patch/phase and finite quantity, profile-scoped capability/realizer, accepted-substrate evidence, versioned response law, and ATP-per-extent coefficient are pinned and validated against the active run catalogs.
- Orthophosphate speciation and pH coupling cannot be guessed. No pH law, proton coupling, concentration, kinetics, source amount or ATP coefficient is selected here.
- D5 conversion remains separate from D4 acquisition. Constituent accounting must retain all elemental/material constituents, cofactors, coproducts and residuals. BCC92–94 accounting boundaries remain authoritative.
- The shared simulation engine remains architecture-neutral; these are constraints of the first M1 organism profile only.

## Closure status

This approval resolves the **source-strategy choice**, not the executable biological pathways. D4 generic transfer mechanics are implemented and tested. The source-specific routes remain blocked pending exact profile/catalog definitions and evidence. D5 source processing, demand-based amino-acid allocation, sulfur route, and integrated finite-resource feasibility remain open. No M1 viability or D4 closure claim is made.

## Acceptance tests required for route closure

- L-glutamine and L-glutamate exact-version acquisition with ATP debit in the same atomic commit.
- Orthophosphate exact-version acquisition with validated speciation and ATP debit in the same atomic commit.
- Rejection of unsupported/unknown material versions, wrong profile, wrong phase, stale source snapshot, insufficient source stock, insufficient ATP, or unapproved response-law evidence with no mutation to inventories, ATP, request/operation history or revision.
- No cysteine acquisition until the selected cysteine/cystine/peptide route and redox/persistence accounting are complete.
- Demand-derived amino-acid source set equals the reconciled per-identity source deficit; no hardcoded universal amino-acid list and no L/D stereochemical substitution.


## BCC137 implementation proof

The approved L-glutamate acquisition direction now has a connected public D4→D5 runtime regression: finite local aqueous source debit, acquired-material credit and ATP debit commit together; the next revision consumes that exact acquired L-glutamate and produces D-glutamate through a MurI-like processing capability with elemental balance. This proves the shared transaction path connects the selected source family to a downstream PG precursor form. It does not calibrate or approve the synthetic source amount, ATP coefficient, response law or aqueous speciation. See [BCC137](BALANCED-CLOSURE-CYCLE-137-SEQUENTIAL-D4-D5-GLUTAMATE-PATHWAY.md).


## BCC138 implementation proof — L-glutamine acquisition

The approved L-glutamine source direction now has a public D4 SimulationState integration regression through the profile-scoped GlnPQ-like Fm05 capability. It debits finite local aqueous L-glutamine, credits the exact material to acquired inventory and debits ATP in one atomic commit. CI #47953026456 passed 354 workspace tests, Clippy, formatting and GUI build/typecheck. The synthetic 1 mol source and 0.1 mol ATP debit are test-only; exact M1 material/speciation, response law, calibrated ATP coefficient and initial stock remain unresolved. See [BCC138](BALANCED-CLOSURE-CYCLE-138-D4-GLUTAMINE-ACQUISITION.md).
