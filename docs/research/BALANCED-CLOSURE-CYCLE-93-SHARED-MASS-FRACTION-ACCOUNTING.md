# Balanced Closure Cycle 93 — shared heterogeneous mass-fraction accounting

**Record:** BCC93-SHARED-MASS-FRACTION-ACCOUNTING-01  
**Date:** 2026-12-07  
**Scope:** Extend the shared transformation constituent validator for a narrowly defined, explicitly represented mass-based composition family identified by BCC92.

## Implemented shared capability

The shared TransformationEngine constituent-accounting rule now supports a second explicit accounting basis alongside the existing molar elemental-stoichiometry basis:

- **Molar elemental basis:** Amount quantities with chemically defined material composition and explicit elemental stoichiometry. Existing behavior is unchanged.
- **Heterogeneous mass-fraction basis:** Mass quantities with complete heterogeneous material compositions. For each input/output material, the validator multiplies its mass quantity by each declared constituent mass fraction, aggregates by the constituent material's exact ID and version, and checks equality across the full input/output set. The proposal's declared constituent-balance records must use mass quantities and match those derived totals.

The rule is shared by legacy paired material transfers and the independent multi-input/multi-output port-effect path. It remains part of the existing shared conversion validator and does not introduce a D5-specific ledger or transaction path.

## Deliberate resolution boundary

This is **mass-fraction constituent accounting**, not a conversion from mass to moles and not a new elemental-mass model. It conserves the declared constituent material identities and their mass quantities across the conversion boundary.

The following remain unresolved and fail closed:

- Partial heterogeneous composition, because uncharacterized mass cannot be silently allocated.
- Mass quantities paired with chemically defined compositions that do not declare a mass-fraction constituent representation.
- Mixed mass/molar effects in one constituent ledger.
- Count-based composition accounting.
- Any implicit mass↔mole conversion, inferred molecular weight, or elemental derivation from mass.
- Transformations that chemically change a constituent identity without an explicitly supported composition mapping.

This extension therefore supports explicit partitioning/recombination of fully characterized heterogeneous material where the same pinned constituent identities remain represented. It does not by itself prove elemental conservation for arbitrary chemical reactions or close a biological D5 pathway.

## Regression coverage

The shared-engine regression exercises a complete composite source split into separately accounted product and coproduct outputs. It verifies the mass-fraction-derived constituent totals and rejects a mismatched declared ledger. The same test verifies that partial heterogeneous composition is rejected as unresolved.

## Verification

CI run [#47846843802](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47846843802) passed on code commit cb876bae5380bc8a8b20fbff35aeb993475f8038:

- cargo fmt
- Clippy with warnings denied
- 283 workspace Rust tests
- GUI typecheck and build

## Still open

No D5 source repertoire, biological acquisition/processing route, chemical reaction, molecular-weight model, cofactor/redox mapping, ATP coupling, kinetics, capacities, residual disposition beyond explicit proposal outputs, product-usability rule, or D5→D6 handoff is established by BCC93. M1 remains open and no viability claim follows.


## Candidate-source applicability audit — BCC94

BCC94 confirms this extension applies to complete heterogeneous physical-mixture partition/recombination only. It is not the accounting basis for chemical reactions of the approved N/P/S/amino-acid source species and does not enable mass↔mole conversion. Regression guards reject chemically defined mass quantities and mixed mass/molar ledgers. See [BCC94](BALANCED-CLOSURE-CYCLE-94-D5-SOURCE-CHEMISTRY-ACCOUNTING-BOUNDARY.md).
