# BCC206 — Profile-scoped E. coli K-12 MreB reference identity and abundance

**Date:** 2026-12-11  
**Status:** Slow-growth total cellular reference approved; scaffold-incorporated fraction remains explicitly unresolved.  
**Scope:** Establish an evidence-traceable MreB reference for the current M1 founder without turning one bacterial species or one growth condition into a universal biological assumption.

## Approved reference basis

For the current M1 founder profile, use *Escherichia coli* K-12 MreB as the profile-scoped molecular identity reference. This is an implementation reference for the first modeled organism, not a rule for all organisms and not a claim that the coarse MreB-like architecture is itself species-specific.

The admitted material identity is:

- Material ID: `material:ecoli-k12-mreb-protein`
- Material-definition version: `1`
- Display name: `E. coli K-12 MreB protein (reference identity)`
- Protein length: 347 amino acids
- Molecular mass: 36,958 Da
- Evidence: [PubMed 3049542](https://pubmed.ncbi.nlm.nih.gov/3049542/)

The material catalog entry records identity only. It does not assign an inventory quantity, scaffold fraction, polymer mass, filament count, filament length, spatial arrangement, failure strength or mechanical load share.

## Approved slow-growth T0 total-pool reference

The founder's initial reference condition is **slow growth**. Use the published estimate of approximately **17,000 total MreB molecules per cell** from quantitative immunoblotting as the profile's reference total-cellular pool.

Source: [Kruse et al., 2003 — Dysfunctional MreB inhibits chromosome segregation in Escherichia coli](https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/).

At a molecular mass of 36,958 Da, this corresponds to approximately **1.04 femtograms of total cellular MreB protein per cell**:

`17,000 molecules × 36,958 Da ÷ Avogadro's constant ≈ 1.04 fg`

This is the total protein pool, not the amount in the cortical scaffold. The source reports an approximate condition-specific abundance, not a universal invariant or a measured confidence interval. Preserve it as an evidence-backed reference estimate with its slow-growth context; do not present the rounded value as exact biological truth.

The same study reports approximately 40,000 molecules/cell under rapid growth. That higher-growth observation remains comparative evidence and is not the selected T0 state. Do not average the two conditions.

## Scaffold-incorporated fraction: evidence review and decision

**No defensible numeric E. coli K-12 scaffold-incorporated fraction is established by the evidence reviewed for this profile. Keep the fraction unresolved.**

Relevant evidence and limits:

- E. coli MreB forms filaments and can form bundles in vitro; this establishes polymerization capability, not the fraction polymerized inside a living slow-growing K-12 founder. [Purification and Characterization of Escherichia coli MreB](https://pmc.ncbi.nlm.nih.gov/articles/PMC3561565/).
- Live-cell work describes filamentous, membrane-proximal MreB alongside a substantial cytoplasmic monomer population. It does not supply a transferable, condition-matched percentage for the slow-growth T0 profile. [Lipid-linked cell wall precursors regulate membrane association of bacterial actin MreB](https://pmc.ncbi.nlm.nih.gov/articles/PMC4270829/).
- A frequently cited result reporting at least 50% assembled MreB concerns *Bacillus subtilis* MreB expressed in a heterologous system. It is not an E. coli K-12 slow-growth measurement and must not be copied into this profile. [PLOS ONE study](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0027035).
- MreB membrane association and filament organization vary with molecular and cellular conditions; membrane association must not be treated as synonymous with polymerization or mechanical load-bearing. [MreB membrane association study](https://pmc.ncbi.nlm.nih.gov/articles/PMC4270829/).

Accordingly, the profile must retain three distinct concepts:

1. **Total cellular MreB:** selected reference estimate of ~17,000 molecules/cell under slow-growth conditions (~1.04 fg total protein).
2. **Scaffold-incorporated MreB:** unresolved quantity/fraction. Do not infer a percentage from another species, an in-vitro assay, membrane localization alone, or filament images.
3. **Non-scaffold MreB:** total pool not assigned to the scaffold. Its amount is also unresolved until the scaffold fraction is evidenced; it must not be silently counted as load-bearing structure.

A numeric scaffold amount, scaffold mass, filament count, or mechanical contribution cannot be derived until the fraction and its measurement context are established. The unresolved state is intentional and must fail closed for any calculation that requires scaffold mass or scaffold resistance.

## Modeling boundary

The coarse architecture remains the approved discontinuous, membrane-proximal MreB-like cortical filament network, not a continuous ring or a single long helix. Metric filament geometry, polymerized fraction, membrane association, scaffold incorporation, scaffold mass and independent mechanical resistance remain separate concepts.

The current work selects only the slow-growth total-pool reference. It does **not** seed 17,000 molecules into a founder inventory, allocate any amount to the scaffold, add environmental MreB, enable uptake, or alter the existing 721-patch environment and finite-source budget. A finite T0 inventory and scaffold-owned share still require explicit profile implementation and accounting.

## Implementation gates

1. Record the slow-growth T0 context and ~17,000-molecule total-pool reference as a profile-scoped, provenance-bearing estimate.
2. Represent scaffold incorporation as an explicit unresolved value, not a hidden default or numeric placeholder.
3. Block derivation of scaffold mass, filament quantity and scaffold mechanical resistance while that value is unresolved.
4. When suitable E. coli K-12, condition-matched evidence is available, replace the unresolved value with a sourced estimate and uncertainty; then derive scaffold and non-scaffold shares from the one total pool without duplicate inventory.
5. Establish metric filament organization and connect it to independent scaffold resistance only after the relevant evidence and profile inputs exist.

**M1 remains NOT DEMONSTRATED.**
