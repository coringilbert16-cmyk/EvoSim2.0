# BCC206 — Profile-scoped E. coli K-12 MreB reference identity and abundance

**Date:** 2026-12-11  
**Status:** Slow-growth T0 reference condition approved. Total cellular abundance selected from published evidence. Scaffold-incorporated fraction and finite founder inventory realization remain unresolved.  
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

## Approved slow-growth T0 abundance

The founder's initial reference condition is **slow growth**, as approved for this profile.

Quantitative immunoblotting reports approximately 17,000 MreB molecules per cell under slow-growth conditions and approximately 40,000 per cell under rapid-growth conditions. The selected slow-growth reference is therefore:

- Total cellular MreB: approximately **17,000 molecules per founder cell**.
- Molecular mass per molecule: 36,958 Da.
- Derived total cellular MreB mass: approximately **1.04 femtograms per cell**.

Source: [Dysfunctional MreB inhibits chromosome segregation in E. coli, PMC204487](https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/).

The 1.04 fg value is the mass of the **entire cellular MreB pool**, not the mass of the cortical scaffold. The published copy number is approximate, and its original quantitative immunoblot estimate is reported as data not shown; preserve that evidence limitation in provenance. This reference condition selects a baseline for the modeled founder; it does not assert that the simulated organism is literally an E. coli cell in every other respect.

## Critical distinction: total protein versus scaffold-incorporated protein

The total copy number does not establish what fraction is polymerized, membrane-associated, organized into the cortical network, or mechanically load-bearing at the founder's T0 state.

Evidence relevant to this distinction:

- An *E. coli* live-cell single-molecule study separated high- and low-mobility MreB populations; it reported that the high-mobility population was about 29% of the tracked MreB population. This is a mobility classification, not a direct measurement of the fraction of all cellular MreB mass incorporated into the load-bearing scaffold. [Super-resolution imaging and tracking of protein–protein interactions in sub-diffraction cellular space](https://pmc.ncbi.nlm.nih.gov/articles/PMC4109008/).
- An *E. coli* study of growth-dependent MreB patch dynamics found that the fraction of directed patches changes with growth medium. Patch-track classification is not a total-protein polymer-mass assay. [Contrasting mechanisms of growth in two model rod-shaped bacteria](https://pmc.ncbi.nlm.nih.gov/articles/PMC5467245/).
- A frequently cited estimate that at least 50% of MreB was filament-incorporated came from *Bacillus subtilis* MreB orthologs expressed in a heterologous cell system, not native *E. coli* K-12. It is not transferred to this profile. [B. subtilis MreB ortholog study](https://pmc.ncbi.nlm.nih.gov/articles/PMC3206058/).

Therefore the implementation must keep these quantities separate:

1. **Total cellular MreB pool:** approximately 17,000 molecules / 1.04 fg at the approved slow-growth T0 reference.
2. **Scaffold-incorporated fraction:** unresolved; retain as an explicit uncertain profile parameter until evidence directly supports a value or range for the relevant *E. coli* condition.
3. **Non-scaffold MreB pool:** the remainder of total cellular MreB; do not silently count it as load-bearing structure.
4. **Finite T0 inventory:** the selected total-pool reference does not itself seed inventory. The production founder initializer must explicitly materialize the finite amount once, with scaffold allocation referencing that same pool rather than creating duplicate protein inventory.

Do not use 50%, 54%, 71%, or any other mobility/ortholog-derived percentage as an exact *E. coli* K-12 scaffold mass fraction. Do not infer filament mass, filament count, or mechanical resistance from total copy number alone.

## Modeling boundary

The coarse architecture remains the approved discontinuous, membrane-proximal MreB-like cortical filament network, not a continuous ring or a single long helix. Metric filament geometry, polymerized fraction, organization, scaffold mass and independent mechanical resistance remain separate decisions.

The 347-aa / 36,958-Da protein identity is admitted to the canonical M1 material catalog at definition version 1. This catalog admission does not change the existing 721-patch environment, introduce environmental MreB, enable uptake, or alter the finite-source budget.

## Next evidence/implementation gates

1. Represent the approved slow-growth total pool as the founder's profile-scoped T0 reference, with source and uncertainty.
2. Keep scaffold-incorporated share explicit and unresolved; do not fabricate a point estimate.
3. Make finite T0 inventory and scaffold ownership refer to one authoritative MreB pool without double-counting.
4. Establish metric filament organization and connect it to independent scaffold resistance.
5. Keep all resulting values profile-scoped, version-pinned and provenance-bearing.

**M1 remains NOT DEMONSTRATED.**
