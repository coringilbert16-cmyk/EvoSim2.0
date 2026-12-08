# BCC128 — D3 gradient-energy ownership and atomic debit

**Date:** 2026-12-07  
**Status:** Contract boundary specified; runtime implementation remains open.

## Problem

BCC127 derives the electrochemical work associated with an outward proton amount:

`W = Δμ(H⁺) × n(H⁺)`

The result is currently a proposal-time quantity only. It is not owned by authoritative simulation state and cannot yet be debited by the transaction coordinator. Therefore the D3 lactate/proton material transfer must not be committed while silently discarding the associated electrochemical work.

## Required state contract

The D3 energy quantity must be represented as a distinct, finite, organism-owned electrochemical-gradient energy reserve, denominated in joules. It is not:

- the ATP reserve (mol ATP);
- an R1–R10 material pool;
- a generic unlimited energy source;
- an inferred ATP-equivalent or universal conversion factor.

The reserve must be tied to the exact organism, profile, proton material definition/version, and authoritative snapshot/state revision from which the driving-force evidence was evaluated. Its quantity must be explicitly initialized or derived from approved profile/runtime evidence. Missing or unresolved initialization is a hard execution blocker, not zero-cost permission.

## Atomic D3 commit requirements

One D3 operation must stage and commit together:

1. the declared lactate debit from the organism product/intermediate inventory;
2. the declared proton debit from the cytosolic-solute inventory;
3. equal identity/version-preserving lactate and proton credits to the same local environmental aqueous phase;
4. the electrochemical-gradient energy debit, bounded by the current snapshot's evidence-derived available work;
5. the matching request, execution, transaction, and state-revision publication.

All effects must be staged against one candidate state and published all-or-none. Underflow, stale snapshot/evidence, material-version mismatch, phase mismatch, unsupported energy ownership, or any failed validation must publish none of them.

## Evidence and refresh boundary

The current `Δμ` evidence is snapshot-bound. A successful proton transfer changes the physical state to which that evidence applies. The same pre-commit value must not be reused for a subsequent export. A later D3 attempt requires refreshed post-commit driving-force evidence from the new state revision.

This contract does not select a transporter, proton:lactate ratio, kinetic law, pH response, energy destination, or numerical reserve. Those remain profile-specific and require evidence. No energy conversion to ATP is implied.

## Acceptance tests required before D3 is called executable

- Positive, correctly pinned reserve permits only a debit no greater than evidenced available work.
- Missing, unresolved, zero/insufficient, or stale reserve blocks execution.
- Lactate and proton underflow each reject the whole candidate.
- Material version, profile, organism, snapshot, and aqueous-phase mismatches reject the whole candidate.
- Successful commit debits both intracellular owners, credits both exact environmental phase inventories, debits the energy reserve, and advances one shared state revision.
- Every failed case leaves material inventories, energy reserve, request outcome, execution history, transaction registry, and state revision unchanged.
- A second operation cannot reuse the first operation's stale gradient evidence.

## Scope

BCC128 specifies the missing owner and transaction boundary only. It does not claim D3 runtime execution, local pH/chemistry response, or M1 viability. The next implementation is the quantity-bearing state owner and its integration into the shared candidate-staging/atomic-commit path, followed by the acceptance tests above.


### BCC128 implementation update — gradient reserve state owner

Added a finite joule-denominated reserve owner to organism material state, pinned to organism/profile/proton material version/snapshot and validated against the containing organism/profile. Explicit debit creates a positive remaining balance at the resulting snapshot; no ATP conversion or replenishment is implied. This closes the typed owner representation only. D3's reserve initialization, coupled material/energy staging, stale-evidence check at operation entry and all-or-none transaction remain open; D3 is not executable.


### BCC128 implementation update — atomic D3 candidate path

A specialized public D3 commit path now stages the finite gradient reserve debit into the same candidate as the paired lactate/proton material and local aqueous-phase effects, then publishes once through AUD-089. Entry checks require run-pinned exact material/capability definitions, execution-ready profile evidence, matching proton ratio, one local aqueous destination, and declared energy/organism/environment transaction scopes. Exact reserve depletion to zero is explicit; no replenishment or ATP conversion is inferred. End-to-end commit/rollback/stale-evidence regressions and founder reserve initialization remain open, so D3 is not yet verified executable.


### BCC128 evidence-initialization refinement

Added `D3GradientEnergyReserve::from_evidence`: initialization requires an explicit joule-valued reserve with Approved/Derived status and provenance scoped to the selected profile. Provisional/unresolved evidence and incompatible units fail closed. The low-level explicit constructor remains available for controlled construction/tests, but founder/profile initialization does not yet call the evidence-gated constructor. A reserve may be exactly depleted to an explicit zero balance; subsequent positive debit fails. CI run 47929937973 passed Rust engine checks, workspace tests/Clippy and GUI typecheck/build at this code head. End-to-end D3 transaction regressions and T0 reserve initialization remain open.


### BCC128 atomic commit regression

Added a runtime-level success regression through `VersionedState::commit_d3_transformation_candidate`. It stages and commits the paired identity-preserving lactate/proton transfer into one organism-occupied aqueous patch together with the snapshot-bound gradient-energy debit. Assertions verify both organism inventories are debited, both environmental aqueous inventories receive the exact material quantities, the finite reserve decreases by the derived work and is rebound to the resulting snapshot, one transaction is recorded, and the request is committed at the new revision. Separate candidate-stage tests verify insufficient reserve and stale gradient evidence fail without mutating runtime state. CI run 47931282834 passed Rust formatting, Clippy, all 342 workspace tests and GUI typecheck/build.

**Remaining D3 blockers:** the public `SimulationState::commit_d3_transformation` wrapper still needs a full run-pinned integration regression; reserve evidence is not yet wired into T0 founder initialization; destination-capacity/chemistry limits and fresh-gradient evidence after non-D3 state changes need explicit treatment. D3 is not yet closed or claimed as M1-viable.


### BCC128 public SimulationState integration — verified

Added a test-only, run-pinned profile/material-catalog fixture that exercises the public `SimulationState::commit_d3_transformation` entry point. The test registers a profile-bound founder with the Fm04 lactate-disposition capability instance, exact lactate/proton material definitions, a finite evidence-initialized gradient reserve and a local aqueous destination. The public wrapper resolves the exact run-pinned transformation/capability/material versions, evaluates the proposal against the current organism/snapshot, and commits the complete D3 operation through the shared candidate/transaction boundary. Assertions verify both organism debits, both environmental credits, work debit, request/transaction history and revision update.

CI run 47932189487 passed formatting, Clippy, all 343 workspace tests and GUI typecheck/build. D3's runtime path is now integrated end-to-end in a synthetic profile fixture. The synthetic values/evidence are test-only and are not M1 defaults. Actual M1 execution remains blocked until the selected profile supplies approved transporter/response-law evidence and T0 gradient-reserve evidence; no biological value was invented.
