# Balanced Closure Cycle 4 — integrated source-to-function and lifecycle route comparison

**Record:** BCC4-SOURCE-LIFECYCLE-01  
**Date:** 2026-12-04  
**Status:** Evidence-backed candidate comparison; no new biological mechanism, source species, nutrient recipe, strain or numerical parameter approved.  
**Authority:** AUD-117–130, AUD-126; BCC145; BCC182; BCC4-D1-D10-MATRIX-01; BCC2 source/precursor inventory and energy comparison.

> **PG chemotype supersession — 2026-12-12:** The PG stem/bridge demand statements in this document predate BCC145 and are not valid for the first M1 profile. BCC145 selects mDAP at MurE; BCC182 selects the succinylase mDAP route at the identity/balance level. The older L-Lys³ plus D-Asp bridge/AslA demand is superseded (see AUD-126 and BCC182). D-Asp is not mDAP. No D-Asp bridge, L-Lys stem position, D-Lac terminal residue, mDAP amidation, O-acetylation or specific crosslink architecture is selected by BCC145. The exact remaining stem/terminal chemistry and crosslink configuration must be closed separately.


## 1. Purpose and decision rule

Compare complete paths from finite abiotic environmental sources to functional cell materials, then to structures and maintenance. The candidate route is not closed merely because a substrate or enzyme is known. Every path must connect:

environmental source → local acquisition → typed precursor → conversion/synthesis → structure-owned incorporation → maintenance/replacement → explicit waste/carrier disposition.

The comparison uses aggregate functional pools and state transitions, not molecule-by-molecule simulation. It preserves evolutionary flexibility by keeping alternative routes possible where biologically supported, but does not give the initial profile every route at once.

No environmental biomass, lysate, detritus, undefined peptone or yeast extract is introduced. Defined organic compounds may be abiotic environmental inputs if their identity, provenance, finite quantity and uptake route are explicit.

## 2. Integrated candidate source-to-function matrix

| Required family | Candidate source strategy | Functional route to cell use | Cross-system dependencies | Main unresolved blockers |
|---|---|---|---|---|
| Water | Local environmental aqueous phase | AUD-124 passive exchange → R1 | membrane permeability; osmotic/water-potential state; patch volume; PG/turgor mechanics | quantity basis, water activity/osmotic law, permeability, volume/turgor coupling and calibration |
| Carbon and ATP | Glucose is the approved initial carbon source | selective passive non-group-translocating uptake → R6 → homolactic pathway; branch carbon to precursor synthesis | D1/D2 boundary; glucose phosphorylation inside aggregate glycolytic yield; PEP, acetyl-CoA, G3P, alpha-ketoglutarate and redox allocation | exact transporter realizer; flux law; carbon partition; ensure +2 ATP is applied once and includes glycolytic investment |
| Nitrogen | Ammonium is the leading simple inorganic candidate; glutamine/glutamate are possible direct organic supplements, not yet selected | uptake → GS/GOGAT-like assimilation candidate → glutamine/glutamate donor pools; direct amino-acid uptake can supplement | alpha-ketoglutarate carbon skeleton; ATP for glutamine synthesis; reducing equivalents; GlmS, nucleotide and protein synthesis | exact assimilatory realizer and ATP/redox accounting; source species/transport; profile-specific route evidence |
| Phosphorus | Inorganic orthophosphate is the leading abiotic source class | selective uptake → phosphate pool → phosphorylation/activation → ATP/UTP/nucleotide and phospholipid precursors | transporter; Mg2+; nucleotide regeneration; sugar-nucleotide and phospholipid routes | transporter choice, quantitative basis, phosphate allocation and regeneration |
| Sulfur | Reduced sulfur compounds (candidate cysteine and methionine) are more coherent initial candidates than assuming sulfate assimilation | direct uptake → sulfur amino-acid/protein/cofactor use; internal interconversion only where a realizer is present | sulfur-containing protein residues and cofactors; transport; amino-acid supply | exact source set and quantities; selected profile's sulfur interconversion capabilities |
| Amino acids | Defined abiotic free amino-acid source set, with uptake and internal biosynthesis retained as alternative/hybrid routes | D4 uptake → acquired-material inventory → precursor use/protein expression; selected biosynthesis routes can be added independently | translation; BCC145 mDAP-at-MurE PG precursor route; nitrogen/carbon allocation; transporters | minimum amino-acid coverage for selected machinery and mDAP PG precursor chemistry; no universal Lactococcus auxotrophy assumption |
| PG sugars | Internal synthesis candidate from glucose-derived fructose-6-phosphate and glutamine | GlmS/GlmM/GlmU functions → UDP-GlcNAc; MurA/MurB → UDP-MurNAc | glutamine, acetyl-CoA, UTP, PEP, NADPH, Mg2+ | complete stoichiometry, ATP/cofactor ledgers, machinery, precursor owner and rate laws |
| PG stem/bridge | First-profile mDAP at MurE; other stem/terminal and crosslink chemistry open | L-Ala, γ-D-Glu, mDAP, D-Ala-D-Ala candidate; mDAP supply via selected DapD–DapF succinylase route | finite DapD–DapF precursor inputs; MurE/MurF context; carrier, polymerization and crosslinking machinery | exact source/speciation, stem/terminal configuration, modifications, crosslink architecture and execution |
| PG carrier and assembly | Founder-seeded undecaprenyl carrier at T0 is permitted; post-T0 carrier maintenance/replacement must have an ordinary route | UP → lipid I → lipid II → translocated lipid II → UPP → recycled UP; polymerization/crosslinking into one aggregate sacculus | membrane machinery, carrier state exclusivity, MraY/MurG, flippase, PBPs, hydrolase/remodeling | carrier biosynthesis/repair, exact transitions and energy effects, assembly/remodeling equations and D8 maintenance |
| Membrane lipid | Internal FASII plus phospholipid assembly is the main candidate; exogenous fatty-acid incorporation is an alternative to evaluate | acetyl-CoA → malonyl-CoA (ATP); ACP-linked fatty-acid synthesis (NADPH); compatible acyl transfer → phosphatidic acid → selected phospholipids | acetyl-CoA, bicarbonate, ATP, ACP, NADPH, G3P, headgroup precursor, PlsX/Y/C compatibility | Lactococcus-specific downstream acyl-ACP processing is incompletely assigned; headgroup, assembly/insertion and turnover remain open |
| Nucleotides | Internal de novo synthesis from carbon/nitrogen/phosphate is candidate; selected bases/nucleosides may be external only if separately justified | precursor synthesis → NTP/NDP/NMP pools → information expression and UDP-sugar functions | ATP/UTP/GTP/CTP are distinct; ribose, bases, phosphate, N assimilation and redox | minimum nucleotide set, biosynthesis/salvage route, energy and regeneration |
| Redox/cofactors | Regenerate internally from selected carbon metabolism; do not assume environmental NADPH | metabolic redox reactions → NAD(P)H pools; typed cofactors support MurB and FASII | carbon allocation, oxygen/anaerobic conditions, fermentation balance | exact regeneration route and quantitative cofactor balance |
| Machinery/protein | Defined amino-acid supply plus inherited information and aggregate expression capability | template expression/translation → functional proteins; D6 synthesis and D8 replacement | amino acids, NTPs, ATP/GTP, tRNA charging, cofactors, membrane/PG assembly | minimum expression mechanism and energy/material contract; no gene-by-gene or molecule-agent simulation required |
| Ions | Defined inorganic Mg, K, Na, Ca, Fe, Mn and trace-metal classes as needed | selective uptake/exchange → typed ion pools and enzyme/membrane functions | osmotic balance, Mg-dependent ligases, membrane potential, enzyme specificity | exact required set, oxidation states, species, concentrations, uptake and homeostasis |

## 3. Route comparisons and evidence interpretation

### 3.1 Glucose uptake and D2 boundary

The approved D1 contract is selective passive glucose uptake with equal environmental debit/R6 credit and zero direct ATP effect. Therefore:

- PTS group translocation is not a drop-in D1 realizer: it imports phosphorylated glucose and consumes PEP, changing chemical identity during transport.
- Proton-coupled GlcU is not passive in the approved sense: it consumes proton motive force.
- A non-group-translocating passive permease is the candidate class most compatible with the approved D1 abstraction. The exact transporter and glucose-specific driving relation remain unselected.
- Glucose phosphorylation belongs within the aggregate glycolytic/fermentation boundary for purposes of interpreting the approved +2 ATP net yield. The +2 must be applied once to the declared glucose-equivalent boundary, not added on top of an unaccounted phosphorylation debit.

This is a compatibility screen, not a new transporter decision.

### 3.2 Nitrogen source and assimilation

Ammonium is a plausible low-complexity inorganic nitrogen candidate. A GS/GOGAT-like route connects ammonium, glutamate, glutamine, alpha-ketoglutarate, ATP and reducing equivalents. The source is not sufficient by itself: the organism needs the carbon skeleton and machinery, and the ATP/redox cost must be represented.

Direct glutamine/glutamate uptake could reduce the initial assimilation burden, but it adds finite organic environmental source pools and transport dependencies. A hybrid can be evolutionarily flexible, but each path must converge on one authoritative typed intracellular pool.

No nitrogen source species or assimilation pathway is selected here.

### 3.3 Sulfur source: avoid assuming sulfate reduction

This is a particularly important route constraint. Published *Lactococcus lactis* work reports absence of the canonical sulfate-reduction pathway in studied strains and identifies alternative reduced-sulfur metabolism. A 2025 comparative analysis across 439 *Lactococcus* strains reports that only 11% of modeled strains could grow without cysteine when sulfate was the sole sulfur source, due to lack of sulfate reduction in most models.

**Implication:** do not make sulfate the only M1 sulfur source merely because sulfate is an easy inorganic salt to add to a recipe. A defined abiotic reduced-sulfur source strategy (for example cysteine and/or methionine) is a stronger candidate for the current Lactococcus-like reference direction. Exact compounds, quantities and whether either can be internally regenerated remain open.

This does not prohibit future evolution of sulfate assimilation; it prevents an unclosed pathway from being a hidden baseline dependency.

### 3.4 Amino-acid acquisition versus biosynthesis

Amino-acid requirements are strongly strain/profile dependent. Published defined media and genome-scale comparisons show variation in auxotrophies; a generic Lactococcus-like label cannot guarantee autonomous synthesis of every amino acid.

The current candidate strategy is **hybrid and route-by-route**:
- Supply a defined abiotic amino-acid set sufficient for the actual initial protein/machinery and approved PG precursor demands.
- Keep internal biosynthesis as an evolvable alternative where its complete precursor, cofactor, energy and machinery path is feasible.
- Do not import peptides, proteins, biomass or undefined biological extracts.
- Do not lock in a universal auxotrophy list or select a complete amino-acid recipe before the minimum functional machinery set is specified.

This preserves a simple M1 founder while avoiding an unsupported claim that all amino acids can be made internally.

### 3.5 Peptidoglycan route

The earlier L-Lys/D-Asp bridge reference is superseded for the first M1 profile by BCC145/AUD-126. D-Asp is not mDAP and no D-Asp bridge/AslA requirement is selected. BCC182 instead closes the identity/balance level of the DapD→DapC→DapE→DapF mDAP succinylase route; finite supply and execution remain open.

The full chain is:
1. glucose-derived carbon and nitrogen → UDP-GlcNAc;
2. UDP-GlcNAc + PEP/NADPH → UDP-MurNAc;
3. amino-acid supply and ATP-dependent stem ligations;
4. Profile-specific mDAP supply and the remaining stem/terminal/crosslink precursor route; the old D-Asp/AslA branch is superseded.
5. D-Ala-D-Ala synthesis and final stem completion;
6. carrier loading, lipid I/II formation, translocation, polymerization and crosslinking;
7. carrier recycling;
8. controlled hydrolase remodeling and D8 repair/maintenance.

The aggregate sacculus remains one structure-owned representation. No individual glycan strands or enzyme molecules need to be spatially simulated. The required detail is the typed precursor and carrier state sequence, composition and lifecycle effects.

### 3.6 Membrane lipid route

The *L. lactis* fatty-acid synthesis literature supports acetyl-CoA carboxylase, ACP-linked elongation and NADPH-dependent reduction. However, downstream conversion of acyl-ACP into phospholipids is incompletely assigned in the cited *L. lactis* work. A PlsX/Y/C route is well-supported in other Gram-positive reference organisms, but that does not automatically prove the full route for the chosen profile.

Therefore:
- FASII + a compatible phospholipid assembly route is a candidate, not a closed route.
- Exogenous fatty-acid uptake/activation is a separate candidate and cannot be treated as free passive incorporation.
- The M1 profile must choose a coherent reference route for acyl transfer, headgroup synthesis, membrane insertion and remodeling before membrane renewal is closed.

## 4. Lifecycle continuity and founder dependency map

| Target | T0 may be seeded? | Required post-T0 route | D-category ownership | Critical continuity test |
|---|---|---|---|---|
| Cytoplasmic membrane | Yes, fully formed | lipid precursor supply → synthesis/assembly → insertion/expansion → repair/turnover | D4–D7 child operations; D8 coordinates | membrane function persists after a real renewal/repair event |
| PG sacculus | Yes, fully formed | precursor/carrier supply → lipid II → assembly → remodeling/repair | D4–D7 child operations; D8 coordinates | wall integrity and material ownership remain valid after remodeling/repair |
| Transport/synthesis machinery | Yes | amino acids/cofactors/NTPs → expression → functional material assembly → replacement | D4–D6; D8 coordinates | at least one essential realizer can be renewed without founder-only exemption |
| Information payload | Yes | retained as inherited state in M1; copying/offspring only M2 | D9 coordinates M2 | no reproductive claim in M1 |
| ATP/cofactor reserves | Yes | substrate conversion and explicit regeneration/replenishment | underlying operations own effects | first action and maintenance remain feasible; no hidden free carrier |
| Patch-local environment | Initialized with finite sources | every uptake/export/phase-volume change uses the same atomic ownership contract | D1/D3/D4 and AUD-089 | no duplicate or negative source inventory; phase capacity invariant |

**Key point:** the founder can begin with a complete membrane, wall, transporter set and information system. But if those are indispensable to all future material acquisition and synthesis, at least one post-T0 route must renew or repair essential machinery/structure before M1 can claim self-maintenance. Initialization is not a continuing supply mechanism.

## 5. Current route maturity by integrated workstream

| Workstream | Most mature candidate | Blocking gap |
|---|---|---|
| Environment/source | finite patch-local water and glucose; defined abiotic chemistry | exact source species and quantities; spatial accessibility |
| Carbon/energy | homolactic D2 +2 abstract ATP; passive D1 contract | transporter realizer, flux law, carbon branch allocation, D3/pH energy |
| Nitrogen | ammonium + GS/GOGAT candidate; direct glutamine/glutamate alternative | exact source/assimilation and ATP/redox equation |
| Phosphorus | orthophosphate candidate | uptake/activation and allocation |
| Sulfur | reduced-sulfur amino-acid candidate | selected source and interconversion |
| Amino acids | defined abiotic uptake plus optional internal biosynthesis | minimum set for actual founder machinery and PG |
| PG | approved chemotype and aggregate sacculus; precursor route mapped qualitatively | exact stoichiometry, carrier lifecycle, assembly and D8 remodeling |
| Membrane | FASII + compatible phospholipid assembly candidate | *L. lactis* downstream route confirmation and complete lipid chemistry |
| Nucleotides/cofactors | internal synthesis/regeneration candidate | exact route and owner/energy equations |
| Expression/machinery | aggregate functional expression classes | minimum machinery/material/energy contract |
| Spatial/phase volume | approved uniform-depth patches and dynamic patch-owned occupancy | transaction runtime integration and quantitative physical effect basis |
| Executable architecture | AUD-089 canonical transaction contract | operation/state-owner mapping, evaluator, commit runtime, CI diagnostics/tests |

## 6. Integrated minimum viable route graph (candidate, not selected)

The least-assumptive graph that currently appears internally coherent is:

- Environmental water → passive exchange → R1.
- Environmental glucose → selective passive uptake → R6 → homolactic fermentation → lactate + abstract ATP.
- Environmental orthophosphate → phosphate pool → nucleotide/ATP and phosphorylated precursor synthesis.
- Ammonium (or direct glutamine/glutamate supplementation) → assimilated nitrogen donor pool.
- Defined reduced-sulfur source(s) → sulfur amino-acid/cofactor needs.
- Defined amino-acid sources → PG stem and translation substrate pools; internal synthesis routes added only when fully supported.
- Glucose-derived carbon + glutamine/acetyl-CoA/UTP/PEP/NADPH + amino acids → PG precursors.
- Reusable undecaprenyl carrier → lipid I/II → aggregate PG sacculus.
- Glucose-derived acetyl-CoA + ACP + NADPH + G3P + phosphate/headgroup sources → membrane phospholipid precursor → membrane.
- NTP/amino-acid/cofactor supply + inherited information → functional machinery renewal.
- D8 coordinates at least one complete membrane, PG or machinery maintenance graph; each child operation owns its AUD-089 commit.

This graph is a candidate architecture only. Its edges are not all closed, no quantities or rates are assigned, and it does not establish founder viability.

## 7. Evidence and limitations

1. *Lactococcus lactis* sulfur amino-acid metabolism study: reports missing sulfate-reduction genes in the examined reference and identifies reduced-sulfur metabolism. <https://journals.asm.org/doi/10.1128/jb.187.11.3762-3778.2005>
2. *Regulation of the metC-cysK operon in Lactococcus lactis*: sulfate/sulfite/thiosulfate response does not establish assimilation; the paper notes lack of the sulfate reduction pathway. <https://pmc.ncbi.nlm.nih.gov/articles/PMC134770/>
3. 2025 comparative genome-scale study across 439 *Lactococcus* strains: sulfate assimilation and amino-acid auxotrophies vary substantially by strain. <https://journals.asm.org/doi/10.1128/msystems.01517-25>
4. *Lactococcus lactis* amino-acid import and defined-medium study: documents a defined amino-acid mixture and transporter-dependent import. <https://journals.asm.org/doi/10.1128/jb.00685-15>
5. *Transcriptional Regulation of Fatty Acid Biosynthesis in Lactococcus lactis*: describes FASII precursor/elongation route and notes uncertainty in downstream acyl-ACP-to-phospholipid processing. <https://pmc.ncbi.nlm.nih.gov/articles/PMC3571327/>
6. *Exogenous Fatty Acid Metabolism in Bacteria*: reviews PlsX/PlsY/PlsC and fatty-acid-kinase-dependent incorporation in Gram-positive bacteria. <https://pmc.ncbi.nlm.nih.gov/articles/PMC5665373/>
7. Historical AslA/D-Asp bridge evidence is not a selected first-profile route; BCC145 and BCC182 govern the current mDAP configuration.

Evidence is reference guidance, not a complete strain-specific genome or biochemical reconstruction. A route supported in another Gram-positive species is not automatically adopted for the chosen M1 profile.

## 8. Approval boundary and next balanced work

No new route or species is approved by this record. The comparison narrows the next decision packets to:

1. **Source strategy packet:** ammonium versus direct glutamine/glutamate for nitrogen; orthophosphate source/uptake; reduced-sulfur compound strategy; minimum amino-acid acquisition set.
2. **Carbon/energy packet:** preserve passive D1 and define its compatible realizer; define the D2 substrate boundary so +2 ATP is net and applied once; D3 lactate retention/export and pH/energy consequences.
3. **Structure lifecycle packet:** PG precursor/carrier/assembly/remodeling equations and membrane phospholipid route, compared together.
4. **Expression/maintenance packet:** minimum machinery renewal route and D8 target-specific graph, with T0 seed vs post-T0 continuity.
5. **Executable trace packet:** bind each selected effect to AUD-089 state owners, Rust types and acceptance tests; CI diagnostics remain a separate blocker.

The next pass should close these packets at a balanced rate. No one source family should be declared complete while its downstream energy, structure, machinery or maintenance route remains impossible.

**Disposition:** candidate source-to-function graph assembled; no nutrient recipe, strain, transporter, pathway variant, kinetic constant or M1 viability claim selected.


## 2026-12-12 PG chemotype correction

The first-profile PG precursor row now follows BCC145 (mDAP at MurE) and BCC182 (DapD–DapF succinylase identity/balance closure). This supersedes the prior L-Lys/D-Asp bridge and AslA route language. The route does not yet close finite precursor stocks, MurE/MurF, full stem/terminal chemistry, crosslinking, carrier recycling, D7 assembly or D8 maintenance.
