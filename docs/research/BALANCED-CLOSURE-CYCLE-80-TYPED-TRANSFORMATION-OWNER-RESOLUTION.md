# BCC80 — Typed transformation effect-owner resolution

**Date:** 2026-12-07  
**Status:** Owner-resolution foundation implemented and CI verified; generalized effect staging/application remains open.  
**Scope:** Implementation of the existing Step 7.4 transformation-port and AUD-089 contracts. No new biological or resource-pathway decision is introduced.

## Governing contract

- Board page **14.4–14.5 — Transformations & Processes**.
- Board cards: **STEP 7.4.5 — Material & Energy Accounting** and **AUD-096 — D1–D7 Transaction-Contract Reconciliation**.
- Existing source register: [Transformation Matrix Register §10.26](TRANSFORMATION-MATRIX-REGISTER.md).
- Existing shared proposal/validation implementation: [BCC79](BALANCED-CLOSURE-CYCLE-79-INDEPENDENT-TRANSFORMATION-PORT-EFFECTS.md).
- Universal commit contract: AUD-089. Each OperationRequest has one atomic transaction containing all authoritative changes belonging to that operation. D8–D10 coordinate separate child-operation transactions; no process-wide atomic boundary is introduced.

## Implementation added

crates/evosim-core/src/runtime.rs now provides a read-only resolution layer between independently represented proposal effects and their declared definition ports.

- ResolvedTransformationOwner identifies the authoritative runtime owner class: environmental patch, organism aggregate, or a specific structure together with its organism.
- SimulationRuntimeState::resolve_transformation_owner resolves owner references against the candidate runtime and enforces the port's TransformationAccountingLocation.
- Canonical organism sublocations are explicit: /acquired, /R1–/R10, and /products. Environmental patch references resolve to existing patch IDs; structure references must resolve uniquely.
- resolve_transformation_effect_owners joins each input/output effect to its exact declared port, checks definition ID/version, material identity/version and quantity basis, then resolves the port's owner reference.
- Blank, missing, wrong-location, unsupported-sublocation and ambiguous structure references fail closed. The resolver does not infer or create owners.

## Regression coverage and verification

Tests cover valid patch, acquired-inventory, R-pool, product-inventory and structure resolution; wrong-location and blank-reference rejection; and a two-input/two-output proposal resolving through its declared ports.

The source passed GitHub Actions **CI #2084** on commit 958733e48f1cc29ee08539a8df918d36904dd154: Rust engine checks and GUI typecheck/build both succeeded. The same source was then copied to the existing implementation/step-0-foundation branch in commit 8710194ad2a36ad13d78c06a06a673d1c92c6fb0. The CI result is for the identical source content; the foundation-branch commit should receive its own CI verification.

## Explicit non-claims

This closes owner resolution only. It does **not** yet apply or stage the effects. In particular, the following remain open:

- Build all affected owner replacements in one isolated candidate without mutating authoritative state.
- Apply all declared material debits/credits across environmental inventories, acquired material, R1–R10 pools, product inventories and structure composition.
- Reconcile phase-partitioned environmental stock and all relevant owner-specific constraints/capacities.
- Bind ATP effects to the correct authoritative organism owner and stage ATP with the material effects.
- Revalidate cross-owner uniqueness, cytosol/R6 backing, constituent and energy balances, and complete commit-record correspondence.
- Publish candidate state, request outcome, execution history and transaction together through the existing AUD-089 boundary.
- Add public-path multi-owner success, insufficiency, conflict and all-or-none rejection regressions.

D1's specialized environmental-to-R6 path and the specialized R6-to-product staging method remain unchanged. D2–D8 are not thereby implemented. No pathway chemistry, quantity, coefficient, ATP cost/yield, kinetic law or destination is newly approved. The existing Development Roadmap remains the sole implementation checklist.
