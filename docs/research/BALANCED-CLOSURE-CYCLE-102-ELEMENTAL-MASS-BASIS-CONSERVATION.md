# Balanced Closure Cycle 102 — Elemental conservation on a mass basis

**Date:** 2026-12-07  
**Status:** IMPLEMENTED · CI VERIFIED.  
**Scope:** Extend the shared constituent-accounting contract for source-specific conversion work without introducing molecular-weight assumptions or a separate D5 ledger.

## Gap addressed

BCC92–BCC95 established:
- elemental stoichiometric balancing for chemically defined materials on a molar quantity basis;
- complete heterogeneous mass-fraction accounting for physical mixtures;
- exact identity-and-mass conservation for chemically defined leaves when no chemical conversion is being represented;
- fail-closed behavior for incomplete compositions, mixed quantity bases and unsupported identity changes.

A remaining gap was chemical conversion when all material quantities are legitimately represented by mass and direct elemental mass fractions are available. Requiring molar quantities would otherwise force a molecular-mass conversion that may not be sourced.

## Implementation

### Material definition

`ChemicalComposition` can now optionally retain an `ElementalMassComposition` consisting of unique element symbols and directly characterized mass fractions.

The constructor requires:
- at least one element;
- no duplicate element symbols;
- finite fractions in [0, 1] through the existing typed mass-fraction wrapper;
- a complete total of one.

This is an independent mass-basis evidence representation. The engine does not derive it from a molecular formula, atomic weights or molar mass.

### Shared transformation accounting

For mass-basis conversions, the shared validator now:
1. Detects whether every chemically defined leaf across all input/output ports has a complete elemental mass composition.
2. If so, recursively expands complete heterogeneous mixtures and balances elemental masses across all ports.
3. Checks the declared constituent ledger against those elemental mass totals.
4. If elemental mass compositions are not available, retains the prior exact identity-and-mass behavior for chemically defined leaves. That fallback cannot authorize a chemical identity change.

The same shared Transformation Engine contract is used. No D5-specific ledger or commit boundary was added.

## Regression coverage

- Valid complete elemental mass compositions are accepted.
- Duplicate elements and incomplete totals are rejected.
- A mass-basis chemical conversion between different material identities is accepted when C/H/O mass totals are conserved.
- A product with a different elemental mass distribution is rejected as imbalanced.
- Existing heterogeneous identity-preserving mass accounting and molar elemental accounting remain covered.

## Boundaries

- No molecular weights, atomic-weight conversions or mass↔mole conversions are introduced.
- No chemical formula is used to infer elemental mass fractions.
- This is conservation validation, not a reaction mechanism, kinetics model, bioavailability rule or ATP model.
- Actual D5 N/P/S source identities, compositions, co-inputs, coproducts, redox and energy effects remain open.
- No D4–D7 biological route or M1 viability is claimed.

## Verification

Code commit: `ca4ec07b930d5b2b37b6d65dee5535798e6aa2d9`.

CI #2350 / run #47859505764 passed:
- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: **301 passed, 0 failed**
- GUI typecheck and build

## Next

Use this capability only when selected, version-pinned source and product definitions carry complete sourced elemental mass fractions. Then implement the actual source-specific D5 routes and their co-input/coproduct/energy ledgers under the same shared engine and AUD-089 commit.
