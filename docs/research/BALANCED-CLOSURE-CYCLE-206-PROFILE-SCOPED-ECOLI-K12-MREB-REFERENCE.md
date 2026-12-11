# BCC206 — Profile-scoped E. coli K-12 MreB reference identity and abundance bounds

**Date:** 2026-12-11  
**Status:** User-approved reference basis; molecular identity admitted to the M1 material catalog. Total cellular abundance is bounded from published evidence. Scaffold-incorporated fraction and finite T0 amount remain unresolved.  
**Scope:** Establish an evidence-traceable reference for the MreB-like cortical network without turning one bacterial species into a universal biological assumption.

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

## Total cellular abundance evidence

Published quantitative immunoblotting reports approximately:

- 17,000 MreB molecules per cell under slow-growth conditions;
- 40,000 MreB molecules per cell under rapid-growth conditions.

Source: [Quantitative MreB abundance study, PMC204487](https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/).

At 36,958 Da per molecule, those reported totals correspond approximately to 1.04–2.45 femtograms of **total cellular MreB protein per cell**. This conversion is a derived upper-bound reference for the total pool, not a scaffold mass assignment.

## Critical distinction: total protein versus scaffold-incorporated protein

The reported copy number is total cellular MreB. It does not establish what fraction is polymerized, membrane-associated, organized into the cortical network, or mechanically load-bearing at a given growth state. MreB filament organization and length are condition-dependent; see [the MreB organization study, PubMed 23783036](https://pubmed.ncbi.nlm.nih.gov/23783036/).

Therefore the implementation must keep these quantities separate:

1. **Total cellular MreB pool:** evidence-bounded by the reported 17,000–40,000 copies/cell range, with growth condition recorded.
2. **Scaffold-incorporated fraction:** unresolved; must be established separately from evidence or retained as an explicit uncertain profile parameter.
3. **Non-scaffold MreB pool:** the remainder of total cellular MreB; it must not be silently counted as load-bearing structure.
4. **Finite T0 inventory:** not yet selected. Catalog membership is not an inventory and does not seed any molecules into the founder.

Do not use the midpoint of the reported range as a default. Do not select slow- or rapid-growth abundance until the founder's initial growth-state assumption is explicit. If a later profile chooses one condition, it must preserve the source, context and uncertainty.

## Modeling boundary

The coarse architecture remains the approved discontinuous, membrane-proximal MreB-like cortical filament network, not a continuous ring or a single long helix. Metric filament geometry, polymerized fraction, organization, scaffold mass and independent mechanical resistance remain separate decisions. The architecture reference does not supply those missing values.

The 347-aa / 36,958-Da protein identity is now admitted to the canonical M1 material catalog at definition version 1. This catalog admission does not change the existing 721-patch environment, introduce environmental MreB, enable uptake, or alter the finite-source budget.

## Next evidence/implementation gates

1. Identify a defensible growth-condition-specific total MreB abundance for the founder's T0 state.
2. Find evidence for, or explicitly model uncertainty in, the scaffold-incorporated fraction.
3. Only then derive a finite T0 total MreB pool and the scaffold-owned share without double-counting.
4. Establish metric filament organization and connect it to independent scaffold resistance.
5. Keep all resulting values profile-scoped, version-pinned and provenance-bearing.

**M1 remains NOT DEMONSTRATED.**
