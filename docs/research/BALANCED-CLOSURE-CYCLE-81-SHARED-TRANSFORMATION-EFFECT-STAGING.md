# BCC81 — Shared transformation effect staging and atomic commit path

**Date:** 2026-12-07  
**Status:** Implemented and CI verified as a generic runtime staging/commit foundation. Full M1 transformation-network closure, material-ledger provenance, catalog admission, global conservation and per-definition biological execution remain open.  
**Scope:** Implements the existing Universal Transformation Specification, Step 7.4 port contract and AUD-089 transaction boundary. It does not add or approve pathway chemistry, coefficients, rates, ATP stoichiometry, resource destinations or biological feasibility.

## Governing architecture

- Board page **14.4–14.5 — Transformations & Processes**.
- Board audit cards **STEP 7.4.5 — Material & Energy Accounting** and **AUD-096 — D1–D7 Transaction-Contract Reconciliation**.
- Existing typed port/effect model: [BCC79](BALANCED-CLOSURE-CYCLE-79-INDEPENDENT-TRANSFORMATION-PORT-EFFECTS.md).
- Typed owner resolution: [BCC80](BALANCED-CLOSURE-CYCLE-80-TYPED-TRANSFORMATION-OWNER-RESOLUTION.md).
- Universal per-operation atomic boundary: AUD-089. Each concrete OperationRequest commits its own complete state change. D8–D10 coordinate child operations and do not create one process-wide transaction.

## Implementation

The shared runtime now stages independently declared material effects on an isolated clone of SimulationRuntimeState. The receiver is replaced only after every requested owner update and aggregate reconstruction succeeds.

Supported material owners:

- Environmental patch aggregate inventories. When a complete phase partition exists, an input debit also updates its one matching phase allocation. If the material is split across multiple phases, staging rejects the ambiguous debit. Environmental output into a phase-partitioned patch rejects because the current port contract does not declare an output phase; no phase is guessed.
- Organism acquired-material inventory.
- Each of R1–R10, using the exact typed resource-pool location.
- Product/intermediate inventory, with exact-version, execution-ready molar capacity evidence required for credits.
- Existing assembled-structure composition, with organism structure/machinery/information/cytosol aggregate revalidation.

Input dispositions Consumed and Transferred debit their declared source. Retained and Observed inputs are resolved and checked but do not debit material. Every declared output credits its declared owner. Material identity/version and quantity basis remain exact; underflow, overflow, mismatched versions, unresolved owners, duplicate ownership and invalid aggregate reconstructions reject the candidate.

ATP is staged in the organism's single ATP reserve through an explicit canonical owner reference, organism:<id>/atp. Non-neutral ATP effects require this owner; it is never inferred from the first material effect. ATP debit is checked before ATP credit, consistent with the existing specialized conversion behavior.

The VersionedState shared entry point now joins candidate staging to the existing AUD-089 commit coordinator. It verifies the request/proposal/definition identity, pins the expected snapshot, and publishes the candidate together with the request outcome, execution-history event and transaction record. It does not create a parallel ledger or transaction mechanism.

## Regression coverage and verification

Focused tests cover:
- acquired-material debit plus R1 credit as one staged transfer;
- failed/insufficient debit leaving all receiver owners unchanged;
- environmental aggregate and single-phase debit plus R6 and ATP credit;
- acquired-material incorporation into an existing structure;
- shared stage-and-commit publication of state, request outcome, execution history and transaction;
- the earlier BCC80 owner-resolution and multi-port resolution cases.

**CI:** [Run #2101](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47817040020), commit `70577c0beb3e77efb2b4e99bb36f9f642f610428`. `cargo fmt --all`, Clippy with warnings denied, all **265 workspace tests**, and GUI typecheck/build passed.

## Explicit remaining gaps

- The generic public `SimulationState::commit_transformation` entry point now evaluates proposals through the shared Transformation Engine and enforces the run-pinned profile/material catalogs and transaction coverage; see [BCC82](BALANCED-CLOSURE-CYCLE-82-RUN-PINNED-GENERIC-TRANSFORMATION-COMMIT.md). The remaining dispatcher work is route-specific proposal construction/evaluation and D1–D8 integration, not a missing generic engine-to-runtime bridge.
- Environmental phase choice remains intentionally unresolved when a debit has multiple phase allocations or an output needs a phase destination. The current transformation port schema has no phase selector; staging fails closed.
- Product capacity evidence is enforced for credits, but full product-capacity configuration/admission and provenance reconciliation remain part of the run-pinned profile/catalog path.
- The runtime candidate applier does not yet create append-only material/energy ledger entries or a complete causal event record for every owner delta.
- Global/local constituent and ATP conservation must be tied to the validated evaluation and committed transaction evidence, not inferred from successful owner reconstruction.
- Cross-owner reconciliation for all material categories, cytosol/R6 backing in every relevant transformation, PG carrier partitions and other specialized sub-ledgers needs definition-specific coverage.
- Add public-path multi-owner success, insufficient-source, capacity, phase-ambiguity, stale-snapshot, transaction-conflict and all-or-none rollback tests across the actual D1–D8 dispatcher.
- D1's specialized public route and the R6-to-product staging primitive remain available; this shared adapter does not mean D2–D8 biological pathways are implemented or that M1 viability is established.

No D-number completion, milestone exit, checklist count or scientific decision changes as a result of this implementation slice. The Development Roadmap remains the sole implementation checklist.
