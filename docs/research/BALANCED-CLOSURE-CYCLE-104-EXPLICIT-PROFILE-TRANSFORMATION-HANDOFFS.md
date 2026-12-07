# Balanced Closure Cycle 104 — Explicit profile transformation handoffs

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED  
**Code:** `crates/evosim-core/src/profile.rs`

## Gap addressed

BCC103 lets a profile state which exact transformation definitions are required. The remaining interface gap was expressing how required operations hand material from one transformation to another without inferring a pathway from names or silently assuming a compatible output/input.

## Implementation

Added `TransformationDependency`, which identifies an exact producer definition/version and output port, plus an exact consumer definition/version and input port. A profile can retain an explicit list of these required handoffs.

Validation requires:
- both producer and consumer definitions to be included in the profile's required-transformation manifest;
- exact definition versions and existing port IDs;
- both linked ports to be declared required;
- identical material definition ID/version;
- identical quantity basis;
- identical accounting location.

Changing the profile's transformation definitions or required-transformation manifest revalidates existing handoffs. A changed or removed port/definition cannot silently break an established dependency.

## Regression coverage

Tests cover a valid acquired-material handoff, a missing producer output port, and a producer omitted from the required-transformation manifest.

## Verification

Commit: `0a87fb92288e490a9705123290dc881bab4bd0a1`  
CI #2386 / run #47864388080 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **304 passed, 0 failed**
- GUI typecheck and build

## Boundaries

This is an explicit typed handoff contract, not a route solver or proof of route completeness. It does not infer dependency edges, check stoichiometric quantity sufficiency, solve cycles/order, evaluate source bioavailability, establish kinetics or energy effects, or execute transformations. No D4–D7 biological route or M1 viability is claimed.

## Next

Populate handoff edges only from the existing M1 route-feasibility ledger and exact selected profile definitions. Close each D4/D5/D6/D7 path with its source evidence, complete material and coproduct accounting, energy, realizer, target structure, spatial access and AUD-089 transaction evidence. Keep optional or deferred pathways out of the required manifest unless the M1 profile actually depends on them.