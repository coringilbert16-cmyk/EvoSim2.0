# Balanced Closure Cycle 123 — Integrated D1-to-D2 Carbon/Energy Pathway

**Date:** 2026-12-07  
**Status:** Executed integration regression verified by CI; this is a test-fixture pathway, not a calibrated biological run or M1 viability claim.

## Closed in this increment

Added a public-entry-point integration regression that runs D1 and D2 sequentially against the same authoritative `SimulationState`, founder, run-pinned profile/material catalogs and transaction history.

1. D1 evaluates facilitated passive glucose uptake against snapshot-bound external aqueous free-glucose evidence and the founder's cytosolic free-glucose state.
2. D1 commits an identity-preserving transfer: environmental glucose is debited and the same glucose material/version is credited to R6 and the derived cytosolic free-substrate state. ATP is unchanged.
3. D2 then evaluates against the new state revision, consumes glucose from that exact R6 inventory, debits the corresponding cytosolic free-substrate amount, credits lactate product inventory and credits the declared ATP yield.
4. Both child operations publish through the existing transaction boundary. The test verifies the final material and ATP balances and the ordered transaction history.

The regression uses synthetic quantities solely to exercise integration. It verifies the approved stoichiometric boundary (one glucose-equivalent produces two lactate-equivalents and two ATP-equivalents) without selecting biological concentrations, rates, capacities or observation horizons.

## Verification

CI run **47909005652** passed:
- `cargo fmt`
- Clippy with warnings denied
- **330 workspace tests**
- GUI typecheck and build

The integrated regression `d1_integration_tests::integrated_d1_uptake_feeds_d2_fermentation_through_the_same_authoritative_state` passed.

## What this does and does not close

**Closed:** one executable D1 → R6 → D2 pathway in a single version-pinned run, including environmental debit, organism credit, intracellular substrate decrement, lactate product credit, ATP credit, state revision progression and two distinct atomic child commits.

**Not closed:** calibrated D1/D2 kinetics or capacity; a production M1 profile recipe; D3 lactate export; coupling of lactate disposition to local patch chemistry; D4 source uptake; D5 processing; D6 synthesis; D7 structural incorporation; D8 target-specific maintenance; machinery renewal; quantitative bootstrap; sustained self-maintenance.

The D2 fixture definition is deliberately test-scoped. This increment does not silently promote test-only material amounts or test fixture configuration into approved M1 biological parameters.

## Next connected pathway work

Continue from the same shared state and transaction model:
- close D3 only when the approved physical driving-force and coupling contract is fully specified; do not treat unresolved coupling as zero;
- build D4–D7 as complete source-to-structure paths using the already approved source strategy and the exact founder constituent-demand matrix;
- connect those child operations into target-specific D8 maintenance without duplicating material effects or creating process-wide atomicity.
