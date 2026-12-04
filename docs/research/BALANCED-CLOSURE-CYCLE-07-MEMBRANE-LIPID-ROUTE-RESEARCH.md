# BCC7 Research Note — Candidate Membrane-Lipid Renewal Routes

**Record:** BCC7-RN-01  
**Date:** 2026-12-04  
**Status:** Evidence assessment and proposed decision only. No pathway, source chemistry, reaction equation, membrane composition or founder capability is approved by this note. No runtime implementation or tests performed.  
**Scope:** Evidence relevant to the approved synthetic monoderm, lactic-acid-bacterium-like heterotroph in a low-oxygen/anaerobic M1 environment.

## 1. Decision question

What membrane-lipid renewal route should be selected as the M1 baseline while preserving evolutionary flexibility and the existing carbon/energy, material-ownership and transaction architecture?

The route must account for:
- fatty-acyl chain supply;
- glycerol backbone supply;
- phosphatidic-acid and headgroup formation;
- ATP and reducing-equivalent demand;
- carbon allocation and redox balance under anaerobic glucose fermentation;
- source provenance and D4/D5/D6/D7 ownership transitions;
- assembly, insertion, turnover and repair;
- machinery/cofactor renewal.

## 2. Evidence summary

### 2.1 Endogenous type-II fatty-acid synthesis (FASII)

The L. lactis MG1363 literature describes a likely FASII route:
- AccABCD acetyl-CoA carboxylase converts acetyl-CoA to malonyl-CoA.
- FabD transfers malonyl groups from malonyl-CoA to ACP.
- FabH initiates elongation; FabG performs a reductive step; FabZ dehydrates; FabI performs a second reduction; FabF supports further elongation.
- FabT regulates fatty-acid-biosynthesis genes.
- PlsX is annotated as a likely acyltransferase/ACP-to-acyl-phosphate component.

Important qualification: the 2013 L. lactis study explicitly says that the enzymes processing acyl-ACP into phospholipids were not fully identified in that organism; PlsX was the only identified candidate component in that study. Thus the complete downstream acyl-transfer interface must be verified before treating the route as closed.

Evidence:
- Eckhardt et al. (2013), *Transcriptional Regulation of Fatty Acid Biosynthesis in Lactococcus lactis*, Journal of Bacteriology: https://doi.org/10.1128/JB.02043-12
- White et al. (2005), *The structural biology of type II fatty acid biosynthesis*, Annual Review of Biochemistry: https://doi.org/10.1146/annurev.biochem.74.082803.133524

### 2.2 Glycerol backbone and phosphatidic acid

Glycolytic DHAP can be reduced to glycerol-3-phosphate (G3P), providing a glucose-derived glycerol backbone. In Gram-positive bacteria, the PlsX/PlsY/PlsC system is a strong candidate for converting acyl-ACP/acyl-phosphate and G3P through lysophosphatidic acid (LPA) to phosphatidic acid (PA):
- PlsX converts acyl-ACP to acyl-phosphate.
- PlsY uses acyl-phosphate to acylate G3P and form LPA.
- PlsC uses acyl-ACP to add the second acyl chain and form PA.

This pathway is supported broadly in Gram-positive bacteria and is consistent with the Lactobacillales fatty-acid salvage literature. The exact enzyme identities, specificity and completeness in the selected synthetic founder still require confirmation; do not silently copy B. subtilis enzymes into the L. lactis-like reference bundle.

Evidence:
- Parsons & Rock (2013), *Bacterial Lipids: Metabolism and Membrane Homeostasis*: https://pmc.ncbi.nlm.nih.gov/articles/PMC3665635/
- Yao & Rock (2017), *Exogenous Fatty Acid Metabolism in Bacteria*: https://pmc.ncbi.nlm.nih.gov/articles/PMC5665373/
- Paoletti et al. (2007), *Coupling of Fatty Acid and Phospholipid Synthesis in Bacillus subtilis*: https://doi.org/10.1128/JB.00602-07

### 2.3 Exogenous fatty-acid salvage is a genuine alternative

Lactobacillales can activate environmental fatty acids through a FakA/FakB fatty-acid-kinase system. In the reviewed Gram-positive pathway, fatty acids are converted to acyl-phosphate; PlsX can interconvert acyl-phosphate and acyl-ACP, allowing exogenous fatty acids to enter phospholipid synthesis. The review reports that Lactobacillales can, under suitable conditions, bypass endogenous FASII when exogenous fatty acids are available.

This is biologically relevant evolutionary flexibility, but it is not free material:
- M1 would need explicitly declared abiotic environmental fatty-acid source species and provenance.
- D4 must acquire the whole source material.
- D5 must activate/process it with full coproduct and energy accounting.
- D6 must synthesize the target functional lipid material.
- D7 must assemble it into the membrane.
- Uptake/activation machinery and route-specific energetic costs must be included.
No fatty-acid source is currently approved in the M1 environment.

Evidence:
- Yao & Rock (2017), *Exogenous Fatty Acid Metabolism in Bacteria*: https://pmc.ncbi.nlm.nih.gov/articles/PMC5665373/

### 2.4 The homolactic carbon/redox coupling is the principal unresolved constraint

L. lactis uses LDH to reduce pyruvate to lactate and regenerate NAD+ during rapid anaerobic glucose metabolism. Under those conditions, most pyruvate is directed to lactate. The same literature documents an anaerobic alternative: PFL converts pyruvate plus CoA to formate plus acetyl-CoA. PFL can therefore provide acetyl-CoA for biosynthesis under anaerobic conditions, but its activity competes with LDH and changes fermentation-product distribution. PDH is associated with aeration in the cited L. lactis reference and must not be assumed to be the anaerobic acetyl-CoA route.

FASII reductive steps require NADPH. The oxidative pentose-phosphate pathway can supply NADPH, but carbon routed through it changes the glucose carbon budget and competes with other biosynthetic demands.

Consequently:
- An exclusively homolactic fate for every pyruvate molecule cannot be assumed alongside an unbounded endogenous acetyl-CoA supply.
- A PFL anabolic branch must account for formate and its effects on the carbon balance and redox state.
- A NADPH-producing branch must be explicit and share glucose/precursor resources with other biosynthesis.
- NADH and NADPH must remain distinct unless a supported conversion mechanism is selected.
- Do not invent a transhydrogenase or assume NADH can directly satisfy FASII NADPH demand.
- The current D2 homolactic equation and its +2 ATP result must not be silently altered or credited twice. A separate, explicitly balanced anabolic flux representation may be needed.

Evidence:
- Garrigues et al. (2001), *Molecular Physiology of Sugar Catabolism in Lactococcus lactis IL1403*: https://doi.org/10.1128/JB.183.13.3817-3824.2001
- Solem et al. / Gaudu et al. review, *Genetics of Lactococci* (2019): https://doi.org/10.1128/microbiolspec.gpp3-0035-2018
- *The Pool of ADP and ATP Regulates Anaerobic Product Formation in Resting Cells of Lactococcus lactis* (2004): https://doi.org/10.1128/AEM.70.9.5477-5484.2004
- *Regulating the Intersection of Metabolism and Pathogenesis in Gram-positive Bacteria* (2015): https://pmc.ncbi.nlm.nih.gov/articles/PMC4540601/
- 13C metabolic-flux analysis of L. lactis and pentose-phosphate pathway response: https://pmc.ncbi.nlm.nih.gov/articles/PMC5501154/

### 2.5 Membrane composition should remain aggregate and target-specific

Available comparative data for L. lactis indicate a membrane containing cardiolipin, phosphatidylglycerol and glycolipid/glycerophosphoglycolipid classes, with a fatty-acid profile that includes saturated and unsaturated chains. The cited composition dataset is not sufficient to select an exact universal ratio for the synthetic founder. Membrane composition is condition- and strain-dependent.

Therefore the simulator should initially represent:
- one aggregate cytoplasmic membrane;
- typed aggregate lipid classes or functional composition only where needed by a defined process;
- aggregate acyl-chain properties only if a modeled membrane property requires them;
- no individual lipid molecules or spatially resolved protein/lipid agents.

Evidence:
- Comparative L. lactis/E. coli membrane lipid composition table: https://pure.rug.nl/ws/files/14449390/06_c6.pdf (thesis chapter; secondary comparative source; use as indicative, not definitive).
- Eckhardt et al. (2013), https://doi.org/10.1128/JB.02043-12

## 3. Candidate architecture comparison

| Candidate | Advantages | Costs / unresolved dependencies | Assessment |
|---|---|---|---|
| A. Endogenous FASII + glucose-derived G3P | Fits the glucose-fed baseline; supported FASII gene set in L. lactis; no environmental lipid source required | Must close acetyl-CoA source, NADPH supply, ATP/carbon allocation, and the incompletely resolved L. lactis acyl-transfer interface | Best baseline candidate, but not yet chemically closed |
| B. Exogenous fatty-acid salvage | Documented Lactobacillales capability; can reduce dependence on endogenous FASII and provide an alternate route under suitable source conditions | Requires defined abiotic fatty-acid source, uptake/activation machinery, FakA/FakB/PlsX interface, and complete D4/D5/energy accounting | Strong optional route for later evolution; not a default M1 capability without source approval |
| C. Both A and B | Maximizes route flexibility and allows source-dependent regulation/selection | More initial machinery, source chemistry and interactions to close; risks overcomplicating the founder before the minimal route is viable | Preserve as evolutionary option; do not require both at T0 |

## 4. Proposed decision for approval

**Proposed direction:** Select Candidate A as the M1 baseline route family: endogenous FASII plus glucose-derived G3P, with an explicit, bounded anabolic carbon/redox allocation that must be closed before quantitative execution. Preserve exogenous fatty-acid salvage (Candidate B) as a biologically supported future/evolvable alternative, not an assumed initial capability.

This does NOT approve:
- a particular fatty-acid species, phospholipid headgroup or membrane ratio;
- a precise source compound or environmental recipe;
- a PFL flux fraction, NADPH-generation flux, ATP cost or reaction stoichiometry;
- an assumption that strict homolactic fermentation can supply all lipid precursors without a branch;
- any unverified PlsX/PlsY/PlsC enzyme complement;
- an executable D4–D8 route.

### Consequences if approved

1. D4/D5 source acquisition and processing will initially supply non-lipid organic precursors for acetyl-CoA/malonyl-CoA and G3P routes from the approved abiotic glucose environment; exact precursor states remain to be mapped.
2. D6 must include FASII acyl-chain synthesis, glycerol-backbone formation and PA/headgroup synthesis as separately balanced functional-material operations or clearly defined substeps.
3. D7 transfers the synthesized aggregate lipid material into membrane ownership; it does not synthesize lipid.
4. Carbon/energy closure must explicitly resolve a viable anaerobic acetyl-CoA source and NADPH supply while preserving the D2 +2 ATP accounting exactly once.
5. The founder's baseline may remain lactate-dominant, but absolute all-pyruvate-to-lactate behavior cannot be assumed if an anabolic pyruvate diversion is needed. The actual allowed flux and its consequences remain a separate quantitative decision.
6. Optional environmental fatty-acid uptake/salvage remains a later evolutionary capability requiring its own source, transport, activation, energy and transaction closure.
7. The same balanced-closure cycle continues in parallel on PG precursor/carrier/sacculus, nutrient acquisition, machinery renewal and local spatial/material constraints.

## 5. Next closure gates after approval

1. Resolve the L. lactis-like anaerobic acetyl-CoA supply with evidence and a complete carbon coproduct balance.
2. Resolve the NADPH source and redox balance; do not substitute NADH for NADPH.
3. Verify the actual PlsX/PlsY/PlsC or alternative acyl-transfer route compatible with the selected reference bundle.
4. Select only the minimum membrane lipid classes needed for a coherent functional membrane; defer exact ratios unless a process requires them.
5. Construct symbolic reaction equations with explicit material, ATP, NAD(P)H/cofactor and coproduct terms; only quantify when the route evidence supports quantities.
6. Reconcile the resulting shared carbon, ATP, amino-acid, nucleotide and cofactor demand against PG and machinery renewal.
7. Specify AUD-089 acceptance cases and execute them only after implementation.

## 6. Decision boundary

This note is a literature-backed recommendation for the next design decision. It is not an approved architecture change, closed pathway, tested implementation or claim of M1 viability. User approval is required before adopting Candidate A as the baseline route family.
