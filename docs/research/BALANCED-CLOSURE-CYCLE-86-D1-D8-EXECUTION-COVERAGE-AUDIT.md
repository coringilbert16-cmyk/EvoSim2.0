# Balanced Closure Cycle 86 — D1–D8 execution coverage audit

**Record:** BCC86-D1-D8-EXECUTION-COVERAGE-01  
**Date:** 2026-12-07  
**Scope:** Source-level implementation coverage against the existing Transformation Matrix Register and approved shared execution/transaction architecture.  
**Scientific decisions:** None changed. The matrix and existing decision register remain authoritative.

## Executive finding

The shared execution foundation is now substantially present: run-pinned generic transformation evaluation/commit, independent input/output port effects, multi-owner candidate staging, AUD-089 atomic publication, explicit environmental material-phase allocation, and an initial dynamic phase-volume effect path. This is not equivalent to a complete D1–D8 biological operation network.

Only D1 has a dedicated specialized evaluator/commit path. D2 has a narrow abstract R6-to-product conversion path. D3 has a synthetic generic public transfer regression. D4 has generic material-transfer primitives. D5–D8 lack complete route-specific executable pathways/process coordination.

## D1–D8 coverage

| Operation | Existing executable coverage | What remains before it is a complete biological pathway |
|---|---|---|
| D1 — boundary acquisition | Dedicated read-only evaluator/proposal and specialized SimulationState atomic commit; public success, stale-state, profile/catalog and rollback regressions. | Profile-backed realizer/gradient evidence is represented, but physical uptake law, amount/rate derivation, calibration and actual M1 feasibility remain unresolved. |
| D2 — substrate-to-product energy transformation | Narrow R6-to-product atomic conversion path; shared validator checks declared material composition, extent and ATP specification; public conversion regression. | Complete route-specific evaluator, approved physical/chemical boundary, quantitative route feasibility and operation-level energy closure remain open. |
| D3 — boundary release | Generic public transformation can debit organism product inventory and credit environmental aggregate inventory plus an explicit material phase in one AUD-089 commit; synthetic fixture verified. | Real D3 definition/evaluator, destination phase, product/route compatibility and energy coupling remain unresolved. Synthetic aqueous fixture is not a biological decision. |
| D4 — constituent acquisition | Generic patch-to-acquired-material transfer and independent multi-port staging exist. | No complete finite source-specific N/P/S acquisition/compatibility pathways; co-constituent composition, source availability and route energy boundaries remain open. |
| D5 — constituent processing | Acquired-material ownership and constituent-accounting interfaces exist. | No complete executable N, P or S processing family with source-specific products, intermediates, coproducts, retained inputs and constituent-wise closure. |
| D6 — functional-material synthesis | R1–R10 pools, ATP and shared port/constituent validation can represent effects. | No complete target-specific precursor-to-functional-material recipe/evaluator, complete coproduct/residual accounting or validated energy closure. |
| D7 — assembly/construction | Structure-owned composition and generic material incorporation/staging primitives exist, with lower-level regression coverage. | No complete target assembly definitions/evaluators, compatible component recipes, geometry/interface validation or end-to-end all-or-none construction pathway. |
| D8 — maintenance/repair/turnover | Process execution and attempt-history foundations exist; shared atomic operation machinery is available. | No executable D8 ProcessDefinition coordinator for its approved modes, no complete child-operation request graph, and no verified post-T0 self-maintenance loop. |

## Shared requirements that apply across the chain

- All state-changing operations use the same run-pinned Transformation Engine and AUD-089 commit boundary.
- D8 coordinates underlying atomic requests; it does not create process-wide atomicity or own resource ledgers.
- D4 acquired material is one authoritative inventory; N/P/S are composition metadata, not duplicate spendable pools.
- R1–R10, ATP, acquired stock, products, structures, PG carrier and environmental stock retain their approved distinct ownership semantics.
- Material identity/quantity and physical phase-volume occupancy are distinct authoritative state domains; when both change they publish in the same transaction.
- Unknown chemistry, energy, physical feasibility or volume effects remain unresolved blockers, not zero-valued defaults.
- D9 is M2 and D10 is optional/phase-dependent; neither is a prerequisite for completing the M1 D1–D8 baseline.

## Verification and limits

CI #2178 passed formatting, Clippy with warnings denied, all **277 workspace tests**, and GUI typecheck/build on commit `eb51dccf1460be9250f9751a52c09b1d5ab36ca8`. This includes public paired material-plus-phase-volume success, over-capacity all-or-none rollback, and exact phase-volume state-change-reference matching regressions.

Passing software tests establish conformance to the tested abstractions; they do not establish that unresolved biological routes, physical laws, recipes, coefficients or founder viability are scientifically complete.

## Recommended implementation order

1. Preserve the common engine, owner model and AUD-089 boundary; do not rebuild the matrix or transaction coordinator.
2. Complete D1 physical evidence/feasibility without inventing an uptake law or rate.
3. Close the D2/D3 glucose-product-release chain, including the explicit unresolved D3 phase/energy boundary.
4. Implement finite, source-specific D4/D5 N/P/S acquisition and processing with full constituent accounting.
5. Implement target-specific D6 synthesis and D7 structure assembly, including PG and membrane dependencies and no free-pool/structure double counting.
6. Implement D8's approved child-operation coordination and modes using separate AUD-089 transactions for each underlying operation.
7. Close global/local constituent and ATP conservation, durable causal history, multi-patch/phase-volume invariants and founder/bootstrap validation.
8. Demonstrate finite-horizon M1 self-maintenance before advancing to M2.

**Status:** Audit complete. D1–D8 biological execution network remains incomplete; no milestone exit or viability claim follows.

**Verification follow-through:** The shared phase-volume candidate staging now also has a two-patch all-or-none regression. Latest CI #2185 passed formatting, Clippy with warnings denied, all **278 workspace tests**, and GUI typecheck/build on `67a0a55998fbd2f3b32e31cd5e79bd83894efc5d`. This does not change the D1–D8 route-coverage findings above.


**Verification follow-through:** CI #2193 passed formatting, Clippy with warnings denied, all **279 workspace tests**, and GUI typecheck/build on `528898a39138632ab95d8a7e0e2990d6e6dd5fc8`. Phase-volume verification now also includes an explicit synthetic phase transition and public replay rejection; this does not alter the D1–D8 coverage conclusions.


**Verification follow-through:** CI #2205 passed formatting, Clippy with warnings denied, all **279 workspace tests**, and GUI typecheck/build on `184650e1b4b7ef0fb31a9b3dbc96a5445008cb75`. The AUD-089 transaction now retains the typed phase-volume effect payload and verifies it against the evaluated proposal. This improves shared infrastructure but does not change the D1–D8 route-coverage conclusions.


**Shared infrastructure follow-through:** BCC87 verifies public multi-patch material-plus-volume success and all-owner rollback through one AUD-089 transaction. CI #2223 passed formatting, Clippy with warnings denied, **281 workspace tests**, and GUI typecheck/build on `f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66`. This closes a shared generic-path gap only; it does not alter the D1–D8 biological route-coverage findings.


**Shared D1 boundary update:** BCC88 makes specialized D1 reject phase-volume effect records until its physical contract is established, without inferring volume from molar uptake. The same audit confirms current SpatialOccupancy is only patch-membership/collision indexing, not a physical-volume ledger. CI #2233 passed 282 workspace tests and GUI checks. D1 physical feasibility and organism/structure volumetric non-overlap remain open; see BCC88.


**D1 route qualification:** BCC89 clarifies that D1's evaluator is a prerequisite gate, not a quantitative flux model. The current response-law reference is metadata; the proposed molar extent is supplied separately and not derived by an executable kinetic law. D1 atomic accounting is implemented for the proposal, but predictive physical feasibility is not complete. See BCC89.


**D4 shared-path follow-through:** BCC91 makes the generic environment-to-acquired regression phase-explicit and verifies both aggregate and phase-specific source debit with acquired-inventory credit. CI #2255 passed Rust and GUI checks. This is synthetic generic accounting coverage only; it does not close biological D4 source repertoire, capability, bioavailability, kinetics or energy coupling. See BCC91.


**D5 shared-engine boundary:** BCC92 audits the shared constituent-balanced conversion engine: elemental balance is derived and verified across all ports, but currently only for molar quantities and chemically defined elemental stoichiometry. Mass/count and heterogeneous mass-fraction compositions fail closed. D5 route chemistry, residual/cofactor/energy and D6 handoff remain open. See BCC92.


## Implementation status correction — 2026-12-08

The original audit above predates the D4/D5 public integration work now present in `crates/evosim-core/src/d1_integration_tests.rs`. Update the operation-specific interpretation as follows:

- **D4:** Two public finite-source acquisition proofs now exist: L-glutamate and L-glutamine. Both use demand-bound exact aqueous ID/version matching, exact accepted-substrate/capability checks, ATP debit and the shared atomic transaction path.
- **D5:** Separate public L-glutamate→D-glutamate and L-aspartate→D-aspartate processing tests exist. A connected D4→D5 glutamate run proves finite source debit, acquired-material credit/debit, D-glutamate product credit and ATP accounting.
- **D4/D5 limits:** These are exact-material transaction examples, not complete N/P/S processing families, not a selected production founder route, and not mixed-resolution R1–R10 integration proofs. Test-only material definitions remain test-only.
- **D6–D7:** No complete executable PG precursor or structure assembly pathway. BCC141 now establishes the material/route closure gate; do not infer missing chemistry.
- **D8:** Process-operation history remains a primitive, not a biological maintenance/repair cycle.

The only current connected adaptive mixed-R6 pathway proof remains D1→D2→D3 (PR #23). D4/D5 must still be assessed for mixed-resolution interoperability where their effects touch R1–R10. The next M1 biological-pathway gate is D6 Gate 1 (profile-owned chemotype/target and exact material/source identity closure), not another generic transaction layer or a repeated D4 implementation.
