# BCC109 — Explicit T0 seed-stock target allocations

Date: 2026-12-07

## Implementation

Added profile-scoped `TargetDemandSeedStockBinding` in `crates/evosim-core/src/profile.rs`. A binding pins one independently required constituent-material target slot to an exact material ID/version, a positive finite stock allocation with explicit material quantity basis, and a nonempty evidence reference. A target cannot be assigned to both a transformation output and seed stock. Existing profile builder mutations revalidate these bindings.

Integrated founder preflight now accepts either BCC107's exact required transformation-output binding or a BCC109 seed-stock binding for each required constituent slot. For each candidate founder, it sums allocations by exact material ID/version and requires:

- The exact material to exist in the founder's acquired-material inventory.
- Founder provenance to classify that exact inventory item as `AbioticCompositeStock`, not biological founder seed.
- The summed allocation to be available from that one authoritative inventory entry using the same quantity basis; incompatible bases and over-allocation fail closed.

No inventory is created or transferred by preflight. The existing acquired-material inventory remains the sole stock owner, and environmental source-phase presence is not treated as acquired stock.

## Regression

Added a founder-preflight regression using an exact required constituent target, a positive mass allocation, matching catalog material, abiotic provenance, and a sufficient acquired-stock inventory entry.

## Limits retained

- Evidence references must be present, but the external scientific evidence they point to is not adjudicated by this contract.
- Constituent target declarations currently pin material identity but do not carry a required numeric target amount. The stock allocation is therefore checked for inventory availability, not proven sufficient for the complete biological target.
- Usability, accessibility, composition/residual disposition, transformation yields, kinetics, ATP/redox coupling, and D4–D7 closure remain open.
- No biological material identities, recipes, or quantities have been inferred.

## Verification

BCC108's final CI run #2408 passed. BCC109 CI run #2411 was queued at the time this record was written; no BCC109 test/build pass is claimed yet.

## Commits

- Profile seed-stock binding: `4f8c00e7a189ef1d6960443e3ec2c032d25ee775`
- Founder preflight integration: `c98156bc1f22c9dce6dccc2e505a8ec373ace5a0`
- Founder regression: `65a047ae4fd8179f8a6adfd9c00fc20b4287ebc2`


**BCC109 CI correction:** Initial CI #2411 failed because the new founder-preflight helper gained a seed-envelope argument and five older unit-test call sites had not yet been updated. Those call sites now explicitly pass an empty seed slice; the new seed-stock regression supplies its candidate envelope. This was a test-call integration error, not a biological route or inventory validation failure. A fresh CI run for the corrected code is pending.


**BCC109 test extension:** Added a second founder-preflight assertion proving an allocation larger than the candidate's acquired stock inventory is rejected with `TargetDemandSeedStockUnavailable`. The CI #2411 failure was limited to five older test call sites not yet passing the new seed-envelope argument; those call sites were corrected, and the over-allocation regression was added afterward. A fresh workflow result for the final code commits has not yet appeared.


**BCC109 verification complete:** CI run #2424 / run ID 47874451117 passed on the branch after the corrected founder test call sites and over-allocation regression were present. Rust engine checks and GUI typecheck/build both succeeded. This verifies implementation and regression suite execution, not biological target sufficiency or D4–D7 closure.
