# BCC134 — ATP-coupled identity-preserving acquisition

**Date:** 2026-12-07  
**Status:** Implemented; CI verification pending.  
**Authority:** BCC130 approved D4 source strategy; shared AUD-089 transformation contract.

## Gap closed

The shared transformation validator previously required every identity-preserving transfer to have a neutral ATP effect. That made an ATP-coupled uptake route impossible to express without falsely classifying an unchanged source molecule as a chemical conversion.

The validator now treats material identity and ATP accounting as separate dimensions:
- identity-preserving transfer still requires exact same material ID/version and quantity at input and output;
- the transformation's ATP specification independently determines whether ATP must be neutral or follow an explicit per-extent debit/credit;
- unresolved ATP specification remains deferred by the existing evaluator gate;
- multi-material identity-preserving transfers likewise use the declared ATP specification rather than an unconditional neutral-ATP rule.

## Regression coverage

- Shared-engine regression accepts identity-preserving acquisition with an explicit per-extent ATP debit.
- Existing regression continues to reject non-neutral ATP when the definition declares neutral ATP.
- Public SimulationState integration regression commits environmental source debit, acquired-material credit and ATP debit in one atomic transaction, checking the resulting source/acquired quantities, ATP reserve, request history and state revision.
- Test coefficients/materials are synthetic fixture values only; no M1 uptake cost is selected.

## M1 relevance and boundary

This enables the approved L-glutamine/L-glutamate and orthophosphate D4 strategy to be represented correctly once exact source materials, profile realizer evidence, response laws, phosphate speciation and ATP-per-extent coefficients are supplied. It does not select those missing biological values or close source-specific D4 routes.


## CI verification

CI run #47950983539 passed `cargo fmt`, Clippy, all 350 workspace tests and GUI typecheck/build. The public acquisition regression verifies exact environmental debit, acquired-material credit and ATP debit in one committed state revision.
