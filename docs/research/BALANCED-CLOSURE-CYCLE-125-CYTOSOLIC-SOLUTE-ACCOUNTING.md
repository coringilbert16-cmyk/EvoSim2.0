# BCC125 — Organism-owned cytosolic solute accounting

**Status:** Implemented; CI verified  
**Date:** 2026-12-07  
**Branch:** `implementation/m1-d8-operation-traceability`

## Problem

D3's approved candidate couples outward lactate export to proton movement. The organism state previously had R1–R10 functional resource pools, acquired material, generated products and structure composition, but no distinct owner for dissolved intracellular solutes. Treating cytosolic protons as an R-pool or product would misclassify their physical accounting location.

## Implementation

Added `OrganismCytosolicSoluteInventory` as a separate organism-owned material account. It uses exact material ID/version inventory entries and explicit Present / ExplicitlyAbsent / Unresolved knowledge states. `OrganismMaterialState` now retains this account and validates unique material ownership across it, R1–R10, acquired material and product inventory.

Added `TransformationAccountingLocation::OrganismCytosolicSolutes`, resolved only through the owner reference suffix `/cytosol`. The shared runtime transformation staging path can debit or credit this inventory using the same material-version and quantity checks as the other organism-owned inventories. Rebuilding the aggregate rechecks cross-inventory ownership uniqueness.

This is a physical accounting domain, **not R11**, not a new functional resource category and not a claim that every organism has a cytosol. The generic organism state may leave it explicitly absent or unresolved; an enabled profile must supply its own state and evidence.

## Scope boundary

This change provides the missing state owner and generic staging connection only. It does not implement the D3 operation definition/evaluator, proton:lactate transfer stoichiometry, transporter identity, gradient derivation, pH response, kinetics, energy coupling, or a D3 atomic transaction. Lactate remains in the upstream producer's organism-associated product/intermediate inventory; proton debit is intended to use the cytosolic-solute account. Both are to be credited to the local aqueous phase in one atomic D3 commit once the full evidence and chemistry contract is closed.

## Verification

CI run **47916511968** on head `f6beba487b16bebecd09a1bf9ce9431a8a4e25f1` passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **334 passed, 0 failed**
- GUI typecheck and build

The CI result verifies compilation and existing regression coverage. Dedicated D3 end-to-end transaction tests remain open.
