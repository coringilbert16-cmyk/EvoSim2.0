# Balanced Closure Cycle 102 — Elemental conservation on a mass basis

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED.  
**Scope:** Extend the shared constituent-accounting contract for source-specific conversion work without introducing molecular-weight assumptions or a separate D5 ledger.

## Gap addressed

BCC92–BCC95 established elemental stoichiometric balancing on a molar basis, complete heterogeneous mass-fraction accounting, exact identity-and-mass conservation for chemically defined leaves, and fail-closed behavior for incomplete compositions and unsupported basis changes. A remaining gap was chemical conversion when quantities are represented by mass and directly characterized elemental mass fractions are available.

## Implementation

### Material definition

`ChemicalComposition` can optionally retain an `ElementalMassComposition`: unique element symbols and directly characterized mass fractions. The composition requires:
- at least one element, with no duplicate symbols;
- finite fractions in [0, 1] through the typed mass-fraction wrapper;
- a complete total of one;
- a non-empty source reference and evidence context.

The source/context are retained on the composition object. This is an independent mass-basis evidence representation; it is not derived from a molecular formula, atomic weights or molar mass.

### Shared transformation accounting

For mass-basis conversions, the shared validator:
1. Checks whether every chemically defined leaf across all input/output ports has a complete elemental mass composition.
2. If so, recursively expands complete heterogeneous mixtures and balances elemental masses across all ports.
3. Checks the declared constituent ledger against those elemental mass totals.
4. If elemental mass compositions are not available, retains the prior exact identity-and-mass behavior for chemically defined leaves. That fallback cannot authorize a chemical identity change.

The same shared Transformation Engine contract is used. No D5-specific ledger or commit boundary was added.

## Regression coverage

- Valid complete elemental mass compositions are accepted and retain source/context.
- Duplicate elements, incomplete totals, empty source and empty context are rejected.
- A mass-basis conversion between different material identities is accepted when C/H/O mass totals are conserved, both through the validator and the public Transformation Engine path.
- A product with a different elemental mass distribution is rejected as imbalanced.
- Existing heterogeneous identity-preserving mass accounting and molar elemental accounting remain covered.

## Boundaries

- No molecular weights, atomic-weight conversions or mass↔mole conversions are introduced.
- No chemical formula is used to infer elemental mass fractions.
- The source/context fields provide traceability metadata; they do not prove that a source is scientifically adequate or that uncertainty is fully characterized.
- This is conservation validation, not a reaction mechanism, kinetics model, bioavailability rule or ATP model.
- Actual D5 N/P/S source identities, compositions, co-inputs, coproducts, redox and energy effects remain open.
- No D4–D7 biological route or M1 viability is claimed.

## Verification

Final verified code/test commit: `6d731b5991cf1270e2c4d8c3b976496a088da283`.

CI #2371 / run #47860964980 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **301 passed, 0 failed**
- GUI typecheck and build

## Next

Use this capability only when selected, version-pinned source and product definitions carry complete sourced elemental mass fractions. The source/context metadata must point to the actual evidence and experimental/measurement basis. Then implement actual source-specific D5 routes and their co-input/coproduct/energy ledgers under the same shared engine and AUD-089 commit.
