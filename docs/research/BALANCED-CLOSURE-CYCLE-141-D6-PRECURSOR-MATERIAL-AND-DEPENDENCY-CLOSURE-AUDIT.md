# BCC141 — D6 precursor dependency and material-catalog closure audit

Date: 2026-12-08  
Status: dependency audit completed; executable D6 chemistry remains blocked  
Scope: first profile-scoped peptidoglycan target only. This is not a universal biological requirement.

## Decision

The next implementation step is **not** to add a speculative MurC–MurF reaction or seed a hidden UDP-MurNAc pool. The current codebase has the generic material and transaction machinery, but the inspected D1 integration material catalog is explicitly a test fixture. It contains glucose/lactate-equivalent, proton-equivalent, L-/D-glutamate, L-glutamine, L-/D-aspartate and a generic ATP test product. It does not define the chemically specific PG intermediates and coproducts needed for a real D6 route. The D1/D5 fixture itself labels several definitions as test materials and its glucose/lactate formulas as synthetic conservation-test equivalents.

Therefore the first concrete D6 work is to close the **profile's exact material identity and route declaration**, with provenance and evidence, before adding executable reactions. Reusing test-only materials as production chemistry would silently promote abstractions into biological claims.

## Audited existing substrate

- `crates/evosim-core/src/material.rs`: versioned material definitions support chemical identity, optional elemental stoichiometry, elemental mass composition and evidence metadata. This is sufficient infrastructure for explicit species identities; it does not provide a production catalog automatically.
- `crates/evosim-core/src/d1_integration_tests.rs`: `material_catalog()` builds a test catalog. Its comments explicitly call the glucose/lactate formulae synthetic conservation-test fixtures. Existing glutamate, glutamine and aspartate entries are named test materials.
- `crates/evosim-core/src/transformation.rs`: typed material ports, transformation accounting rules, constituent balances, ATP effects and shared validation are already available. A generic transaction does not establish the biochemical identity or stoichiometry of a reaction.
- `crates/evosim-core/src/profile.rs`: profiles can own transformations, required transformations, dependency/handoff declarations and target-demand route bindings. Exact profile wiring is possible but the chemistry/ports must be populated.
- `docs/research/M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md`: the reviewed pathway boundary covers GlmS/GlmM/GlmU, MurA/B, MurC–F, MraY, MurG, carrier recycling, translocation, polymerization and cross-linking. It correctly disallows treating D-glutamate as a complete precursor or D-aspartate as mDAP.

## Dependency ledger

| Branch | Required exact material identities | Required route/dependency | Current status |
|---|---|---|---|
| UDP-GlcNAc supply | fructose-6-phosphate, L-glutamine, UDP-GlcNAc and all intermediate/coproduct species | GlmS, GlmM, GlmU, or a finite explicitly seeded UDP-GlcNAc stock with provenance | No production material set or executable route identified in the inspected D1/D5 catalog |
| UDP-MurNAc | UDP-GlcNAc, PEP, UDP-GlcNAc-enolpyruvate, UDP-MurNAc, phosphate, NADPH/NADP+ and proton-equivalent species | MurA and MurB separately, with complete balances | Open |
| Stem assembly | UDP-MurNAc, L-alanine, D-glutamate, profile-selected mDAP or L-lysine, D-alanine, D-Ala-D-Ala, nucleotide/energy coproducts | MurC, MurD, MurE and MurF with divalent-cation requirements | D-glutamate production example exists; all other complete precursor requirements and ligase reactions remain open |
| Lipid I / II | UDP-MurNAc-pentapeptide, undecaprenyl phosphate, lipid I, UDP-GlcNAc, lipid II and nucleotide coproducts | MraY, MurG, carrier recycling | Open |
| Delivery to D7 | lipid II and profile-specific membrane topology/transport machinery | Supported translocation/flippase and envelope architecture | Open |
| Structure assembly | glycan precursor, peptide stem, structure-owned PG composition and any released carrier/product species | polymerization and cross-linking machinery with explicit bonds/constituent effects | Open |
| D8 renewal | existing structure inventory, cleavage/remodelling products, replacement precursors and energy | profile-specific hydrolase/remodelling, repair and carrier recycling | Open |

## Profile choices that must remain explicit

1. **Stem diamino acid:** choose mDAP, L-lysine or another evidenced profile-specific alternative. Do not let D-aspartate satisfy this slot.
2. **UDP-GlcNAc supply:** implement the Glm route or explicitly declare a finite T0/environmental seed with source, amount, provenance and depletion. No implicit stock.
3. **Envelope route:** declare the membrane topology, carrier pool, flippase/translocation mechanism and compatible assembly machinery for the selected profile.
4. **Species/protonation conventions:** every material identity must specify the chemical species/protonation convention used by its formula and balance. Do not mix ionic forms or omit proton/water terms to force an apparent balance.
5. **Energy/cofactor accounting:** every reaction must state ATP/ADP/AMP/Pi, NAD(P)H/NAD(P)+, metal-ion and other cofactor dependencies/products where chemically applicable. No generic ATP cost or inferred kinetic coefficient.
6. **Evidence:** exact formulas and reaction stoichiometry require independent source-backed review before entering the executable catalog. A pathway diagram or enzyme name alone is insufficient.

## Implementation gates and order

**Gate 1 — Material identity ledger.** Add versioned, source-traceable definitions for the selected profile's substrates, intermediates, products, coproducts and carrier species. Store verified chemical identity and elemental stoichiometry. Add formula/elemental-balance regression tests. Do not create production entries using the current test-only equivalence labels.

**Gate 2 — Profile route declaration.** Populate exact transformation definitions, capability/machinery requirements, producer-output/consumer-input handoffs, and source/seed bindings. Reject unbound required inputs and ambiguous producers.

**Gate 3 — Cytosolic precursor synthesis.** Implement one reaction at a time with all inputs, outputs, constituent balances, ATP/cofactor effects and evidence-backed response parameters. The first end-to-end acceptance product is profile-owned UDP-MurNAc-pentapeptide.

**Gate 4 — Membrane precursor cycle.** Implement MraY/MurG, lipid-II translocation, and undecaprenyl carrier recycling. Verify the carrier is returned rather than consumed as structural mass.

**Gate 5 — D7 and D8.** Connect lipid-II-like substrate to a specific structure inventory, then connect explicit turnover/loss to repair and replacement using ordinary post-T0 transactions.

## Acceptance tests

- Every material resolves by exact ID and catalog version; no fixture alias or latest-version fallback.
- Every reaction has chemically balanced elemental constituents under a consistent ionic/protonation convention.
- All coproducts, cofactor changes, ATP effects and carrier transfers are represented.
- Missing substrate, capability, machinery, cofactor or source evidence fails closed.
- Finite source/seed quantities are debited; no hidden substrate appears.
- Every intermediate is credited/debited through the same run-pinned profile and atomic transaction boundary.
- Stale snapshots and late-stage failures roll back all material, energy and structure effects.
- UDP-MurNAc-pentapeptide is produced in an owned cytosolic inventory and can be consumed by the declared membrane route.
- Lipid carrier is recycled and reconciled.
- D7 incorporation changes the identified structure's composition; D8 repair restores documented losses without founder-only exceptions.

## Current conclusion

The shared architecture is ready to host these reactions. The biological definitions and exact material catalog are not. BCC141 closes the audit of that gap and sets the implementation gates; it does **not** claim D6 chemistry has been implemented. The next code change should begin only after Gate 1 has exact reviewed identities and the selected profile's route/chemotype is explicit.

## References retained from the D6 boundary

- Barreteau et al., “Cytoplasmic steps of peptidoglycan biosynthesis,” FEMS Microbiology Reviews (2008), https://academic.oup.com/femsre/article/32/2/168/2683919
- “Peptidoglycan: Structure, Synthesis, and Regulation,” EcoSal Plus (2020), https://journals.asm.org/doi/full/10.1128/ecosalplus.esp-0010-2020
- “The biosynthesis of the peptidoglycan lipid-linked intermediates,” FEMS Microbiology Reviews (2008), https://academic.oup.com/femsre/article/32/2/208/2683939
- “Peptidoglycan biosynthesis is driven by lipid transfer along enzyme-substrate affinity gradients,” Nature Communications (2022), https://www.nature.com/articles/s41467-022-29836-x
