# BCC82 — Run-pinned generic transformation evaluation and commit — 2026-12-07

**Status: generic public SimulationState transformation entry point implemented and CI verified.** This closes the generic engine-to-runtime bridge for proposals whose declared owners are supported by the shared staging adapter. It does not close the D1–D8 biological execution network or M1.

## Implementation

`SimulationState::commit_transformation` now performs the following in one public call:

1. Checks request/proposal identity and exact definition version agreement.
2. Resolves the exact active profile version and transformation definition from the run-retained ProfileCatalog.
3. Normalizes legacy paired material transfers into the independent input/output port-effect representation.
4. Requires exact material definition versions from the run-retained MaterialCatalog.
5. Requires an explicit capability-owner organism when the transformation definition declares capability requirements; rejects an unnecessary capability owner.
6. Evaluates the proposal with the shared TransformationEngine against the run-pinned profile, material catalog and proposal snapshot.
7. Resolves all affected owners and checks that the Transaction covers every affected environment/organism scope and required material, constituent, structure and energy state-change domains.
8. Delegates candidate staging and publication to the shared AUD-089 VersionedState commit path.

This is a proposal-evaluation-and-commit entry point. It does not yet construct every D1–D8 proposal from its biological realizer, process attempt, spatial evidence or route-specific kinetic evaluator.

## Specialized accounting guard

R6 usable carbohydrates are backed by the organism's cytosolic free-substrate view. The generic owner applier cannot update that specialized derived state by itself. Any R6 debit/credit through this generic entry point is therefore rejected with an explicit specialized-adapter-required result. Existing D1/R6 specialized routes remain responsible for reconciling the R6 and cytosol records together.

This is an intentional invariant guard, not a new pathway rule.

## Regression coverage

Four public-path integration tests exercise:

- successful environmental material debit and acquired-material credit;
- two independent input ports and two independent output ports committed as one operation, with both environmental phase allocations debited and one authoritative acquired-material entry updated;
- insufficient source material rejected without changing state, request or execution history;
- a constituent-balanced test conversion that credits the explicitly named organism ATP reserve;
- insufficient ATP rejected without publishing the otherwise valid material debit/credit.

The ATP conversion uses synthetic, test-only material definitions and a test-only balanced ledger. It does not establish a biological reaction, ATP yield or D-number pathway.

## Verification

CI [run #2129](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47824190920), commit `b2200fbe798e62c19e9ecdd8909e91a9286f1761`, passed:

- `cargo fmt --all`;
- Clippy with warnings denied;
- all **270 workspace tests**;
- GUI typecheck and build.

## Remaining work

- Build the route-specific D1–D8 proposal/evaluation adapters against the established matrix and founder ownership contracts.
- Route D1 and R6-backed conversions through their specialized adapters while preserving the common AUD-089 request/transaction publication boundary.
- Resolve environmental output phase only when the port contract explicitly declares a destination phase; ambiguous phase selection remains fail-closed.
- Complete execution-ready product-capacity admission and cross-domain provenance.
- Add append-only causal material/energy ledger records and tie them to transaction evidence.
- Prove complete global/local constituent and ATP conservation across all affected owners.
- Reconcile cytosol/R6, PG-carrier and other specialized sub-ledgers.
- Expand public-path stale-snapshot, transaction-conflict, capacity, unsupported-owner and rollback tests.
- Complete founder initialization and the finite-horizon M1 viability requirements.

The D1–D10 resource relationship matrix remains authoritative and unchanged. No pathway chemistry, quantity, coefficient, kinetic law, ATP yield, destination or milestone completion has been newly approved by this implementation.
