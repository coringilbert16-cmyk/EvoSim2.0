# Balanced Closure Cycle 89 — D1 transport extent and response-law execution audit

**Record:** BCC89-D1-TRANSPORT-EXTENT-01  
**Date:** 2026-12-07  
**Scope:** Audit whether D1's current eligibility evaluator and proposal construction actually calculate transport extent from the run-pinned response law.

## Findings

The D1 evaluator currently verifies:
- exact capability/instance/realizer identity and FM-02 class;
- execution-ready expression and accepted substrate;
- snapshot-bound external aqueous and internal cytosolic free-substrate states;
- matching material identity/version and profile;
- a positive external-minus-internal chemical-activity gradient;
- resolved, positive membrane area with m² provenance;
- an execution-ready transport response-law reference.

This is a strong evidence/prerequisite gate. It is not yet a transport-rate or flux calculation.

The current `TransportResponseLawReference` stores a law identifier, version and supported-domain string. It does not contain an executable response function, parameterized kinetic model or evaluation result. `D1AcquisitionProposal::from_evaluation` accepts a separately supplied, execution-ready derived molar amount. It verifies positivity, profile/unit provenance and that the amount does not exceed the observed external free-substrate amount, but does not prove that this amount was computed from the referenced response law, activity gradient, membrane area, time interval or transporter capacity.

Consequently, D1's current `Eligible` status means its configured evidence/prerequisites pass; it must not be interpreted as a quantitatively predicted uptake rate or physically complete transport operation. The specialized runtime commit still performs exact aqueous inventory debit, R6 credit and cytosolic increment atomically, with ATP neutral. That verifies accounting of the proposed amount, not the biological correctness of the amount.

## Decision / boundary

Do not invent a kinetic equation, transporter turnover number, time step, capacity, or parameter value. Those require an approved scientific response-law definition and run-pinned parameters.

Before D1 can be called quantitatively executable, the response-law contract must define:
1. its mathematical/function form and supported domain;
2. required inputs, units and provenance (including activity/concentration, membrane area, time interval and any transporter abundance/capacity terms);
3. the evaluated flux/extent output and its derivation record;
4. bounds and failure behavior when the law is outside its domain;
5. how the derived extent is bound into the D1 proposal and audited by the shared engine before AUD-089 commit.

Until then, D1 remains a bounded evidence-driven proposal/commit pathway, not a complete predictive transport model. This does not undo the existing atomic inventory accounting or the BCC88 phase-volume fail-closed guard.

## Verification context

The code verification for the adjacent BCC88 hardening passed CI #2233: **282 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `99ec2e8a9a49be4d88cec20e653201896675fc96`. BCC89 is an audit of the existing D1 model boundary; it introduces no new kinetic assumptions or executable code.
