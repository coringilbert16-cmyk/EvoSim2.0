# BCC200 — M1 L-aspartate D4 uptake evidence gate

**Date:** 2026-12-10  
**Status:** AcaP lineage candidate and GltPh nanomolar-kinetics lead identified; M1 execution gate remains unresolved  
**Scope:** Evidence audit for uptake of the exact L-aspartate(1−) material in the approved M1 finite environmental field. This note does not select a transporter, add a capability, set kinetics, or change the approved field.

## 1. Current M1 source and engine boundary

The approved M1 reference field remains:
- 663 patches at 2 nM L-aspartate.
- 58 hotspot patches at 15 nM L-aspartate.
- 1.0 nL aqueous volume per patch.
- Exact material identity CHEBI:29991, material definition version 1.
- Closed finite world; no replenishment or hidden stock.

The engine now has the pieces needed to account for a future D4 acquisition:
- `D4AqueousSourceMatch::derive` matches a demand deficit to the exact material ID/version in the patch's aqueous phase and calculates the finite matched/unmet amounts.
- `authorize_acquisition` caps a proposed transfer at the matched amount.
- `SimulationState::commit_d4_aqueous_acquisition` checks exact source identity, output destination, profile-owned transformation, required capability, accepted substrate identity/version, and execution-ready response law before using the shared atomic transaction path.

These are accounting and validation contracts. They do not establish that the M1 founder has a compatible transporter or can import L-aspartate at the approved environmental concentrations.

## 2. AcaP: direct uptake candidate in Lactococcus lactis, not a selected M1 species

Trip et al. (2013) characterized AcaP (formerly YlcA) in *Lactococcus lactis*:
- AcaP is an acidic-amino-acid transporter with experimentally demonstrated aspartate and glutamate uptake.
- Overexpression increased initial aspartate uptake; the `acaP` deletion mutant showed strongly reduced initial aspartate uptake.
- The reported aspartate uptake comparison used 2.2 μM substrate and measured the initial uptake over the first 10 seconds.
- The authors identify AcaP as a major aspartate uptake system in the tested *L. lactis* strains, while noting additional low-affinity systems.

Evidence:
- Trip et al. (2013), *Journal of Bacteriology*, “Cloning, Expression, and Functional Characterization of Secondary Amino Acid Transporters of Lactococcus lactis,” DOI: https://doi.org/10.1128/JB.01948-12
- Full text: https://pmc.ncbi.nlm.nih.gov/articles/PMC3553839/

**Critical mismatch:** the AcaP aspartate assay concentration of 2.2 μM is 2,200 nM. The approved M1 field is 15 nM in hotspots and 2 nM in background patches. Those concentrations are approximately 147-fold and 1,100-fold below the reported assay concentration, respectively. The cited study does not provide an AcaP Michaelis constant or a validated response law at the M1 nanomolar concentrations. The evidence establishes substrate compatibility in *L. lactis*, not an execution-ready uptake rate at M1 T0.

The available evidence also does not pin an exact *L. lactis* strain/genotype, AcaP abundance, M1 membrane expression level, energetic coupling parameters, or a quantitative capacity at pH 7.2. These must not be filled with guessed values.

## 3. Stronger kinetic lead found, but not M1-compatible: GltPh

A subsequent search found GltPh from *Pyrococcus horikoshii*, with apparent L-aspartate transport Km 120 ± 30 nM and Vmax 3.7 ± 0.3 nmol mg protein−1 min−1. It is the first direct kinetic candidate whose apparent Km is in the same order as the approved field. However, it is coupled to at least two Na+ ions per aspartate, was measured using an inward Na+ gradient (100 mM external NaCl), pH 7.5 and 30 °C, and its uptake is reported as minimal at the low end of 0–40 °C. The source organism is a hyperthermophilic archaeon; M1 is 20 °C, and its initial conditions specify no sodium concentration/gradient or maintenance machinery. The first M1 profile also does not select a named species. Therefore GltPh is a research lead, not an authorized M1 capability. See BCC201.

## 4. Nearby alternatives do not close the gap

### Bacillus subtilis YveA

YveA is an experimentally identified L-aspartate uptake system in *Bacillus subtilis*. Reported uptake is proton-motive-force dependent and the apparent (K_m) is 25 ± 3 μM. This provides useful monoderm transport evidence but is a different organism and its apparent affinity is still far above the M1 nM field (about 1,667-fold above the 15 nM hotspot and 12,500-fold above the 2 nM background).

Evidence: *Identification of the L-Aspartate Transporter in Bacillus subtilis* (2003), https://pmc.ncbi.nlm.nih.gov/articles/PMC154055/

### Tetragenococcus halophilus AspT

AspT is an L-aspartate:L-alanine antiporter characterized in *Tetragenococcus halophilus*. Its measured (K_m) for L-aspartate in reconstituted liposomes is 0.35 ± 0.03 mM, and uptake requires the corresponding alanine exchange partner. It is not an interchangeable substitute for AcaP and does not match the selected M1 reference lineage or source conditions.

Evidence: https://pmc.ncbi.nlm.nih.gov/articles/PMC3190712/

## 5. Decision and implementation boundary

**Do not enable M1 L-aspartate D4 uptake yet.** Keep the approved 2 nM / 15 nM environmental field unchanged. AcaP is the closer lineage candidate for the lactic-acid-bacteria transport strategy, but the available data do not justify an execution-ready response law at M1 concentrations. GltPh has nanomolar kinetics but fails temperature, sodium-gradient and selected-profile compatibility.

The next work should be narrowly targeted:
1. Search for a source-backed, M1-compatible transporter with measured L-aspartate uptake in the nM range, or obtain evidence extending AcaP kinetics into that range.
2. Pin the transporter's exact identity/strain context and energetic coupling only when supported.
3. Add its accepted-substrate and response-law evidence to the profile.
4. Only then enable the existing D4 acquisition/atomic commit path for exact CHEBI:29991 version 1.

If no suitable transporter evidence exists, the model must retain the finite external aspartate inventory but report it as inaccessible to the founder. Raising the environmental concentration would be a separate scientific model change requiring explicit approval; it must not be used as an implementation workaround.

## 6. Acceptance boundary

- D4 source matching may report the finite available stock and unmet demand.
- No D4 acquisition commit may occur until the profile has an exact-version-compatible, execution-ready transporter capability and transformation definition.
- The uptake path must debit the environmental aqueous and aggregate ledgers and credit exactly one organism-owned destination atomically.
- No transporter rate, ATP cost, ion coupling, or membrane capacity is inferred from AcaP substrate specificity alone.
