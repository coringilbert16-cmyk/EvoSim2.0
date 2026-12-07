# Balanced Closure Cycle 105 — Unambiguous transformation handoff endpoints

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED  
**Code:** `crates/evosim-core/src/profile.rs`

## Gap addressed

BCC104 validated exact producer-output to consumer-input material compatibility, but it did not prevent one output port from being declared as the source of multiple handoffs or one input port from being assigned multiple producers. Without an explicit allocation/split or aggregation/merge contract, those declarations can make material ownership ambiguous and can imply duplicated or underspecified material flow.

## Implementation

Profile dependency-set validation now enforces endpoint uniqueness:

- An exact producer definition/version/output-port endpoint can participate in at most one declared handoff.
- An exact consumer definition/version/input-port endpoint can receive at most one declared handoff.
- The constraints are revalidated when transformation definitions, required transformation manifests, or dependency declarations are replaced.
- Existing exact-version, required-port, material identity/version, quantity-basis and accounting-location checks remain in force.

This deliberately does not forbid cycles between distinct transformation operations. Metabolic and maintenance networks may legitimately be cyclic; this contract only prevents ambiguous endpoint reuse.

## Regression coverage

Added public profile-construction regressions for:
- rejecting producer-output fanout to two consumers without a declared split/allocation contract;
- rejecting consumer-input fan-in from two producers without a declared merge/aggregation contract.

## Verification

Code commit: `f206b9fac450e030c4695b4c979400588203c6e7`  
CI #2388 / run #47865337701 completed successfully:
- Rust formatting, Clippy and workspace tests passed;
- GUI typecheck and build passed.

## Boundaries

This is a profile graph-integrity safeguard, not a route solver. It does not calculate split fractions, merge quantities, stoichiometric sufficiency, operation order, cycles, chemistry, kinetics, source availability, ATP/other energy, or biological viability. If a future route requires a genuine split or merge, that behavior must be represented by explicit operations and typed allocation/aggregation semantics rather than reusing an endpoint implicitly.

No D4–D7 biological pathway or M1 viability claim is made.

## Next

Continue using the existing M1 route-feasibility ledger to identify the minimum exact D4/D5/D6/D7 route instances that can be instantiated from already-approved material definitions and target contracts. Keep unresolved target compositions, source identities, and energy effects as blockers rather than defaults.
