# BCC127 — D3 electrochemical work derivation

**Status:** Derived quantity implemented; CI verified  
**Date:** 2026-12-07

## Implementation

Extended `D3ProtonElectrochemicalGradientState` with `available_work_for_export`. Given the same profile/contract and current snapshot-bound, approved/derived outward-favourable inside-minus-external proton electrochemical potential (J/mol), it calculates the work released for an explicitly supplied positive proton amount:

`W = Δμ(H⁺) × n(H⁺)`

The result is returned as the canonical `EnergyJoule` quantity. Stale snapshots, non-execution-ready driving-force evidence and non-positive proton amounts fail closed. The regression uses synthetic test-only values to verify dimensional multiplication and guards; those values are not M1 parameters.

## Boundary

This computes a per-operation energy quantity from existing evidence. It does **not** create or debit a quantity-bearing electrochemical-gradient energy reserve, change authoritative simulation state, or prove that the reserve contains enough energy. A D3 transaction must remain blocked until that reserve is represented as an explicit state owner and its debit is staged and committed atomically with lactate/proton inventory transfers. The new work result must not be treated as an ATP debit/credit or silently discarded.

No transporter, coupling ratio, pH response, rate law, gradient constitutive model or numeric M1 parameter is inferred.

## Verification

CI run **47918247695** on head `2202b371ec298d22d5226523cc6bacbfcee7f6b3` passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **337 passed, 0 failed**
- GUI typecheck and build
