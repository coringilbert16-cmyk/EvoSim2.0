# Balanced Closure Cycle 95 — hierarchical heterogeneous mass-fraction accounting

**Record:** BCC95-HIERARCHICAL-MASS-FRACTION-ACCOUNTING-01  
**Date:** 2026-12-07  
**Status:** Implemented and CI verified; shared physical-mixture accounting refinement only.

## 1. Gap found in the BCC93 implementation

The first BCC93 implementation expanded only one composition level and required every output material to itself have a heterogeneous composition. That meant a fully characterized composite could not be physically partitioned directly into its declared chemically defined constituent materials. It also made the regression use artificial one-constituent wrapper materials rather than the actual leaf identities.

## 2. Shared-engine refinement

The shared mass-fraction constituent validator now recursively traverses complete nested heterogeneous material definitions:

1. Resolve each exact material ID/version from the run-pinned MaterialCatalog.
2. For a complete heterogeneous composition, multiply the current mass by each declared constituent mass fraction and recursively resolve that constituent.
3. For a chemically defined leaf, aggregate the derived mass under that exact leaf material ID/version.
4. Reject partial heterogeneous definitions and materials with no declared composition as unresolved.
5. Compare complete input/output leaf-identity mass totals and the proposal's declared constituent ledger.

The material catalog's hierarchical definitions are not flattened or mutated. Recursive expansion is a derived accounting view used only by the shared validator.

## 3. Chemical boundary

A chemically defined leaf is terminal for this mass-fraction accounting basis. Its exact identity and mass may be conserved when the same material ID/version appears in the outputs. The validator does not derive elemental totals from its mass, infer molecular weight, or permit conversion to another chemical identity. An identity-changing reaction remains a separate chemical-accounting problem and is rejected as a constituent imbalance unless a future shared contract explicitly supports its composition mapping.

This supports physical separation/recombination of a fully characterized mixture into its declared constituent materials. It does not solve D5 chemical transformations of cysteine, glutamine/glutamate, ammonium, orthophosphate or amino acids.

## 4. Regression coverage

The shared-engine positive regression now uses a nested composite: the source contains a nested heterogeneous constituent and a direct constituent; the nested constituent itself contains two chemical leaves. The operation outputs the exact leaf material identities and checks their derived mass quantities. Existing mismatched-ledger and partial-composition rejection checks remain.

Additional fail-closed checks verify:

- chemically defined source identity cannot be changed to a different product identity through mass-fraction accounting;
- mixed mass and molar quantities in one constituent ledger are rejected;
- a material with no declared composition cannot be assumed to be a characterized leaf.

## 5. Verification

CI run [#47849346808](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47849346808) passed on code commit `73672552cccb092992ca0b8b1594201f6152bc46`: 

- `cargo fmt`
- Clippy with warnings denied
- 284 workspace Rust tests
- GUI typecheck and build

## 6. Still open

No D5 chemical reaction, molecular-mass basis, source-specific elemental balance, transporter, ATP/redox coupling, kinetic capacity, residual/usability policy, selected founder target-demand vector, complete D4/D5/D6 pathway or M1 viability demonstration is established by BCC95.
