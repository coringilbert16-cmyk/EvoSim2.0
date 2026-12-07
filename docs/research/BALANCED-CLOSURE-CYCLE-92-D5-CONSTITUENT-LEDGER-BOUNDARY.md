# Balanced Closure Cycle 92 — D5 constituent-accounting resolution boundary

**Record:** BCC92-D5-CONSTITUENT-LEDGER-BOUNDARY-01  
**Date:** 2026-12-07  
**Scope:** Audit the shared transformation engine's current constituent-balanced conversion contract against D5's source-processing requirements.

## Verified shared capability

The shared transformation engine already provides a single constituent-balanced conversion rule for all functional categories. It resolves the pinned material definitions from the retained material catalog, sums represented elemental stoichiometry across every declared input and output port, requires exact equality of input/output elemental totals, and checks that the proposal's explicit constituent-balance records match the derived totals. Missing material definitions or unresolved composition fail closed.

This is reusable D5 infrastructure. It does not create a D5-specific ledger or coordinator.

## Current resolution boundary

The elemental ledger currently accepts only `MaterialQuantity::Amount` paired with `MaterialComposition::ChemicallyDefined` and explicit elemental stoichiometry. Other quantity bases (mass and count), heterogeneous mass-fraction composition, partial/unknown composition and non-elemental represented constituents are rejected as unresolved composition.

That is an intentional fail-closed boundary in the current implementation, but it limits which source materials and processing routes can be executed. D5 cannot yet claim a general solution for particulate/composite or mass-based constituent-bearing material merely because the material model can describe heterogeneous mass fractions.

The current elemental ledger also does not itself define route chemistry, cofactor/redox transformations, ATP coupling, processing kinetics, product usability, residual disposition, or D5-to-D6 compatibility. Those remain definition/evaluator contracts and must be supplied explicitly.

## Required next work

1. Keep one shared accounting rule; do not create an independent D5 constituent ledger.
2. Decide the canonical resolution for each selected material family: molar elemental stoichiometry, mass-fraction constituent composition, count-based units, or another explicitly supported basis.
3. Where mass fractions are used, define how constituent quantities are derived and balanced without silently converting mass to moles or inventing molecular weights.
4. Ensure every unprocessed remainder, coproduct and residual is represented as an output or retained source balance.
5. Bind any required cofactors, redox carriers, ATP/energy and capacities into the same evaluated proposal and AUD-089 commit.
6. Only then add profile-specific D5 source/product routes and prove their handoff to configured D6 consumers.

## Verification context

This is a source audit of the shared engine and material model. Adjacent code verification: CI #2255 passed Rust engine checks and GUI typecheck/build for phase-explicit acquisition. BCC92 adds no code and claims no D5 route completion.

No source species, chemical reaction, coefficients, energy values or quantity conversions are selected here.


## Resolution follow-through — BCC93

BCC93 extends the shared validator with a narrow heterogeneous mass-fraction basis: complete heterogeneous material definitions paired with mass quantities are decomposed into declared, version-pinned constituent material identities and mass quantities, then balanced across all ports. The existing molar elemental basis remains unchanged. This is not mass-to-mole conversion or elemental mass inference. Partial composition, mixed bases, count quantities and chemically defined mass quantities without a declared mass-fraction representation remain unresolved. See [BCC93](BALANCED-CLOSURE-CYCLE-93-SHARED-MASS-FRACTION-ACCOUNTING.md).


## Source-chemistry follow-through — BCC94

BCC94 checks the BCC92/BCC93 accounting boundary against the approved M1 source directions. The heterogeneous mass-fraction path is not a chemical-reaction ledger and cannot derive molar elemental totals for chemically defined mass quantities. The shared validator now explicitly tests rejection of chemically defined mass quantities and mixed mass/molar ledgers. Exact species/forms, elemental composition and sourced molar-mass basis remain prerequisites; see [BCC94](BALANCED-CLOSURE-CYCLE-94-D5-SOURCE-CHEMISTRY-ACCOUNTING-BOUNDARY.md).
