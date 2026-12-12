# EvoSim2.0 — Balanced Closure Cycle 05: Source Strategy and Cross-System Dependencies

**Record:** BCC5-SOURCE-STRATEGY-01  
**Date:** 2026-12-04  
**Branch:** `implementation/step-0-foundation`  
**Status:** Evidence-backed packet with user-approved nitrogen, primary phosphorus and primary reduced-sulfur source directions; exact transport realizers, routes, quantities and validation remain open.

## 1. Purpose and boundary

This packet advances the nutrient-source workstream while explicitly connecting it to carbon/energy, structure renewal, machinery, lifecycle, spatial access and executable transaction ownership. It is a proposal/evidence record, not an approved nutrient recipe, strain selection, transporter selection, kinetic model, or M1 viability result.

The governing rule remains: maximize heritable evolutionary options where biologically plausible, while requiring every selected route to close its material, constituent, energy, structure, spatial and transaction effects. A source being chemically present does not make it biologically accessible or usable.

## 2. Nitrogen source strategy

### Evidence
- *Lactococcus lactis* has a documented ammonium-capture system associated with AmtB/GlnK and a glutamine-synthetase route; GlnR regulation responds to extracellular ammonium and glutamine. The same literature documents glutamine/glutamate transport through GlnPQ. This supports more than one plausible nitrogen acquisition route, but does not establish their exact energetic or kinetic behavior for the synthetic M1 profile. (Larsen et al., 2006, DOI: https://doi.org/10.1128/JB.00025-06)
- GS converts glutamate plus ammonium to glutamine at an ATP cost; GOGAT transfers the amide nitrogen to alpha-ketoglutarate, yielding glutamate. This ties nitrogen assimilation to carbon precursor and reducing-equivalent availability. (Comparative and functional genomics of lactococci, FEMS Microbiology Reviews, DOI: https://doi.org/10.1111/j.1574-6976.2005.00020.x)
- The reference organism's amino-acid requirements are strain-dependent; therefore an ammonium-only recipe cannot be presumed to support every required amino-acid pool or all founder machinery.

### Candidate strategies (not approved)
A. Inorganic ammonium as the principal N source, with a selected uptake realizer and GS/GOGAT-like assimilation. Requires closure of alpha-ketoglutarate supply, reducing equivalents, ATP cost, glutamine/glutamate allocation and all downstream amino-acid synthesis routes.

B. Direct acquisition of defined glutamine and/or glutamate as organic N precursors. Avoids assuming complete ammonium assimilation at initialization, but requires explicit abiotic provenance, uptake/transport energy, source depletion, and downstream nitrogen allocation. It does not eliminate the need for other amino acids unless their biosynthesis is closed.

C. A hybrid, genetically extensible profile: direct glutamine/glutamate acquisition is available as a source route, while ammonium uptake and assimilation remain an optional alternative capability. This preserves route diversity but increases initial environmental-source and capability requirements.

**Cross-system constraint:** do not count nitrogen twice. Imported amino acids/glutamine/glutamate carry their nitrogen in acquired-material inventories; N constituent accounting follows those materials. GS/GOGAT transfers nitrogen among typed compounds and must account for ATP, carbon skeletons and reducing equivalents. N is not a separately spendable pool.

## 3. Phosphorus source strategy

### Evidence
- Historical *Streptococcus lactis* (now classified within *Lactococcus*) work found phosphate uptake could proceed without proton motive force but required ATP synthesis by metabolism, and uptake was affected by internal phosphate and pH. This is direct evidence against assuming phosphate import is automatically passive or energy-free. (Poolman et al., 1987, DOI: https://doi.org/10.1128/jb.169.12.5373-5378.1987)
- *L. lactis* gene-expression studies report induction of high-affinity phosphate transport genes under phosphate-limiting conditions and acidification-associated impairment of phosphate uptake. (Luesink et al., 2005, DOI: https://doi.org/10.1128/AEM.71.12.8016-8023.2005)

### Approved source direction
Use inorganic orthophosphate as the primary defined environmental phosphorus source for M1. Alternative phosphate-acquisition routes remain available as evolvable heritable capabilities; this does not require them to be enabled in the initial founder.

Phosphate uptake must not be assumed passive or energy-free. Evidence supports energy-coupled uptake in a Lactococcus reference, but the exact transporter, coupling mechanism and quantitative energy effect are unresolved. Do not assign a direct ATP debit, PMF debit or zero-cost effect until the selected realizer is closed. Any eventual uptake operation must debit environmental orthophosphate and credit the organism's acquired-material inventory equally. Subsequent processing/allocation must distinguish free phosphate, activated phosphate-bearing intermediates, nucleotide pools, membrane/structural incorporation and waste.

The finite T0 composite stock may also contain phosphorus-bearing constituents. These are accounted as part of the seeded heterogeneous composite and can exercise ordinary selective D5/D6 processing/recovery. They do not replace orthophosphate as the primary environmental source strategy, and do not become usable merely because phosphorus is present.

**Cross-system constraint:** phosphate is required across nucleotides, energy-transfer chemistry, membrane components and other functional materials. Its acquisition cannot be modeled as an isolated nutrient flag. Acidification from lactate retention/export can affect availability and transporter performance; this links D3 to phosphate uptake and must be represented only when the relevant physical/kinetic model is selected.

## 4. Sulfur source strategy

### Evidence
- A 2026 comparative study generated 439 *Lactococcus lactis* and *Lactococcus cremoris* genome-scale models. Cysteine was predicted essential in 89% of strains, methionine in about 2%; only 11% of models could grow without cysteine when sulfate was the sole sulfur source, largely because sulfate-to-sulfide assimilation was absent in 89% of models. Amino-acid auxotrophies ranged from 1 to 9. These are model predictions across a strain collection, not universal biological laws, but they expose a major risk in assuming sulfate reduction. (Bras et al., 2026, DOI: https://doi.org/10.1128/msystems.01517-25)
- Earlier *Lactococcus* studies likewise describe strain-dependent amino-acid requirements and strong reliance on exogenous amino acids/peptides in dairy environments.

### Approved source direction
Use cysteine as the primary defined environmental reduced-sulfur source for M1. Methionine acquisition and other sulfur-acquisition routes remain available as evolvable heritable capabilities; their inclusion does not imply that they are enabled in the initial founder. Do not make sulfate reduction a hidden prerequisite of M1. Sulfate assimilation remains an optional heritable capability if a complete route is later selected and closed.

The approval selects the source direction only. It does not approve a cysteine transporter, uptake-energy effect, concentration, kinetics, or internal conversion route. Any enabled uptake must debit environmental cysteine and credit the authoritative acquired-material inventory equally, with sulfur constituent accounting preserved. Downstream conversion/allocation to protein and sulfur-containing cofactors requires explicit route-specific material, energy and coproduct accounting.

**Cross-system constraint:** sulfur is present in cysteine, methionine, cofactors and other compounds. A source strategy must close all enabled sulfur-containing products and distinguish direct uptake from biosynthesis. Do not infer that supplying one sulfur amino acid automatically supplies the other or all sulfur-containing cofactors.

## 5. Amino-acid coverage

### Evidence
- A defined-medium study of *L. lactis* IL1403 found glutamine and asparagine important for biomass yield and branched-chain amino acids important for growth rate. (Passerini et al., 2014, PMID: 24626960)
- A study of the GlnPQ transporter reports strain-dependent amino-acid requirements and identifies glutamine/glutamate and several other amino acids as important for growth. (PMCID: PMC4719449)
- The 439-strain comparative modeling study reports 1–9 predicted amino-acid auxotrophies and notes defined media commonly include 9–20 amino acids. (Bras et al., 2026, DOI above)

### Candidate strategy (not approved)
Use a finite, chemically defined abiotic amino-acid source set sufficient for the selected founder's actual machinery and PG chemotype, while retaining internal biosynthesis wherever a complete route is supported. Do not impose one universal auxotrophy list or supply all amino acids without checking their actual role in the founder and its enabled pathways.

The minimum source set cannot be finalized until the founder's aggregate protein/machinery composition, PG precursor requirements, nucleotide/cofactor needs and selected biosynthesis routes are cross-checked. A T0 founder may be fully seeded, but post-T0 renewal must consume valid source or precursor inventories through ordinary D4–D8 operations.

## 6. Cross-system dependency matrix

| Source / route | Material and constituent effects | Energy / redox dependencies | Structural / lifecycle coupling | Transaction and validation requirement |
|---|---|---|---|---|
| Ammonium uptake + assimilation | Environmental N source → acquired ammonium → glutamine/glutamate and downstream N compounds | Uptake coupling unknown; GS ATP cost; GOGAT reducing equivalents and alpha-ketoglutarate | Protein, nucleotide and cofactor renewal | D4 acquisition + D5 processing; exact atomic material/ATP effects; no unaccounted N |
| Glutamine/glutamate uptake | Environmental organic N debit → acquired amino-acid inventory | Transport coupling unknown; subsequent conversion costs route-specific | Protein/machinery and precursor renewal | D4 acquisition; typed material and constituent accounting; source provenance |
| Orthophosphate uptake | Environmental Pi debit → acquired Pi | Uptake is known to be energy-coupled in a historical Lactococcus reference; exact ATP/PMF mechanism unresolved | Nucleotide, phospholipid and phosphate-bearing intermediate renewal | D4 acquisition; explicit energy effect; pH-sensitive access only if modeled |
| Reduced-sulfur amino acids | Environmental cysteine/methionine debit → acquired material | Transport coupling and downstream conversion costs unresolved | Protein and sulfur-cofactor renewal | D4 acquisition; exact source and constituent accounting |
| Other amino acids | Environmental amino-acid debit → acquired inventory | Transport and conversion coupling vary by substrate/realizer | Machinery and PG precursor renewal | D4 acquisition; only required/selected species; explicit abiotic provenance |
| Internal biosynthesis | Precursor conversion; no free elemental N/P/S pool | Route-specific ATP, reducing equivalents and carbon skeletons | Enables post-T0 machinery/structure renewal | D5/D6 child operations; exact route and stoichiometry required |

## 7. Other balanced workstreams advanced by this packet

### Carbon and energy
- Preserve D1's approved unchanged glucose transfer and zero direct ATP effect. A non-group-translocating permease is the best compatibility candidate; exact realizer and kinetics remain open.
- Preserve D2's +2 abstract ATP net yield exactly once across the aggregate homolactic boundary.
- Keep D3 lactate export ATP coupling unknown. Lactate retention/export changes local chemistry and pH; any effects on phosphate transport, osmotic state or viability need explicit mechanisms, not hidden modifiers.

### Structures and lifecycle
- PG precursor supply must cover UDP-GlcNAc, UDP-MurNAc, the approved stem/bridge chemistry and conserved undecaprenyl-carrier states. Carrier is conserved across exclusive states and cannot be consumed per repeat.
- Historical alternative-profile D-Asp bridge formation would include L-Asp-to-D-Asp conversion and ATP-dependent ligation. This is not a first-profile M1 dependency after BCC145/AUD-126.
- Membrane renewal requires a closed lipid synthesis and phospholipid assembly route; upstream FASII evidence does not by itself close downstream acyl-ACP processing and headgroup assembly.
- D8 coordinates maintenance; each child operation owns its material, energy and structure effects under AUD-089. T0 seeding does not close post-T0 maintenance.

### Information and machinery
- Founder expression/translation machinery can be initialized at T0, but post-T0 protein/machinery renewal must have explicit amino-acid, nucleotide, energy and cofactor dependencies.
- Keep information payload distinct from its physical R10 carrier. Do not introduce molecule-by-molecule translation or molecular spatial coordinates unless required by a concrete modeled outcome.

### Spatial and environmental
- Source availability remains patch-local and follows organism footprint/access rules; no implicit global pooling.
- Uniform patch depth and one-layer M1 remain compatible with this source work. No molecular-scale intracellular geometry is implied.

### Executable architecture
- Every uptake, conversion, synthesis, assembly, repair and export effect must map to an operation request, evaluation against one consistent snapshot, and atomic AUD-089 commit.
- Failed evaluation or commit cannot debit source material, credit intermediates, alter ATP or change structure state.
- Acceptance cases must check equal source debit/acquired credit, constituent conservation, energy effects, pH/locality coupling where enabled, idempotency and rollback-free failure.
- Existing CI diagnostics remain a separate blocker; this packet does not claim code implementation or test execution.

## 8. Proposed next approval sequence

Present one scientific decision at a time:
1. Close the approved staged-hybrid nitrogen direction at the level of exact source species, transport and route chemistry.
2. Close the approved orthophosphate-primary phosphorus direction at the level of transporter, energetic coupling and route equations.
3. Close the approved cysteine-primary reduced-sulfur direction at the level of transporter, energetic coupling and route equations, without assuming sulfate reduction.
4. Define amino-acid source coverage only after checking actual founder machinery and PG precursor needs.
5. Reconcile all choices with D1–D8, structure renewal, spatial access and executable ownership.

No option is pre-approved by this sequence.

## 9. Acceptance criteria for eventual closure

- Every enabled source species has explicit abiotic provenance, environmental ownership, local accessibility and an acquisition realizer.
- Every uptake route has balanced source debit/acquired credit and a declared energy effect or explicitly justified zero.
- Every internal conversion has typed inputs, outputs, coproducts, constituent balance, ATP/redox effects and operating constraints.
- No required amino acid, sulfur compound, phosphate-bearing intermediate, nucleotide or cofactor is silently supplied.
- Founder T0 contents are explicit; post-T0 renewal uses ordinary operations.
- D8 maintenance graph reaches at least one real structure target with all dependencies closed.
- Acceptance tests are implemented and executed before M1 viability is claimed.

## 10. Evidence references

1. Larsen R, Kloosterman TG, Kok J, Kuipers OP. 2006. GlnR-Mediated Regulation of Nitrogen Metabolism in *Lactococcus lactis*. Journal of Bacteriology. https://doi.org/10.1128/JB.00025-06
2. Poolman B, Nijssen RM, Konings WN. 1987. Dependence of *Streptococcus lactis* phosphate transport on internal phosphate concentration and internal pH. Journal of Bacteriology. https://doi.org/10.1128/jb.169.12.5373-5378.1987
3. Luesink EJ et al. 2005. Metabolic and Transcriptomic Adaptation of *Lactococcus lactis* subsp. lactis Biovar diacetylactis in Response to Autoacidification and Temperature Downshift in Skim Milk. Applied and Environmental Microbiology. https://doi.org/10.1128/AEM.71.12.8016-8023.2005
4. Bras JE et al. 2026. High-throughput generation and comparison of genome-scale metabolic models reveal strain-specific metabolic diversity in 439 *Lactococcus* strains. mSystems. https://doi.org/10.1128/msystems.01517-25
5. Passerini D et al. 2014. Nutritional requirements and media development for *Lactococcus lactis* IL1403. PMID: 24626960. https://pubmed.ncbi.nlm.nih.gov/24626960/
6. Relative Rates of Amino Acid Import via the ABC Transporter GlnPQ Determine the Growth Performance of *Lactococcus lactis*. https://pmc.ncbi.nlm.nih.gov/articles/PMC4719449/
7. Comparative and functional genomics of lactococci. FEMS Microbiology Reviews. https://doi.org/10.1111/j.1574-6976.2005.00020.x


## 11. Approved decision — staged hybrid nitrogen strategy and T0 composite founder stock

**Status:** APPROVED BY USER · 2026-12-04. This approval selects a source-strategy direction, not exact species quantities, transporter realizers, kinetics or complete metabolic routes.

### Nitrogen strategy
Adopt the staged hybrid direction:
- Defined abiotic glutamine and/or glutamate sources are candidate direct nitrogen inputs for the M1 environment and founder source strategy.
- Ammonium uptake and GS/GOGAT-like assimilation remain an alternative heritable capability to be supported when its carbon-skeleton, ATP, reducing-equivalent and downstream amino-acid dependencies are closed.
- This is not permission to enable either route before its transport, material, constituent, energy and transaction effects are specified.
- No universal amino-acid auxotrophy list or complete nitrogen recipe is implied.

### T0 composite material stock
The M1 founder may be initialized at T0 with finite, aggregate composite-material stock inside the cell. The stock must contain:
1. constituents that the founder's enabled D5/D6 processing capabilities can actually convert into required usable materials; and
2. constituents that the founder cannot currently use, process or acquire through any enabled route, so that partial selectivity and residual handling are exercised.

The composite is a heterogeneous material with an explicit constituent composition and provenance, not a new R-type and not a bag of automatically usable resources. Composition describes what is physically present; usability depends on a compatible organism capability and valid transformation route.

### Ownership and accounting rules
- Represent the T0 stock in the founder's authoritative acquired-material inventory as a finite seeded initial condition. Do not create a duplicate copy in a second free pool.
- Processing is performed through ordinary D5/D6 operations after T0. T0 initialization itself is not falsely recorded as a post-T0 D4 uptake transaction.
- A processing operation may transform only the compatible constituents for which it has a valid route. It must not convert the whole composite merely because one fraction is usable.
- Every consumed constituent is debited once; every product, coproduct and residual is credited to its authoritative owner once. Constituents that remain unusable must remain accounted for as unprocessed composite/residual material or undergo an explicit, separately supported disposition.
- No non-usable fraction may silently disappear, become an acquired usable resource, or be discarded as automatic cleanup.
- Failed evaluation/commit leaves the entire authoritative state unchanged under AUD-089. Retries remain idempotent.
- T0 seeding is a founder manifest condition only. Descendants and all post-T0 acquisitions/processing use ordinary rules; no founder-only processing exemption is introduced.

### Why this is part of the M1 test
The mixed stock exercises the distinction between total composition and biological usability, partial processing, constituent conservation, residual ownership, insufficient/unsupported route handling, atomic failure and idempotent retry. It also lets the initial founder test its ordinary processing machinery without requiring a modeled prehistory.

### Still open
Exact composite identities, constituent fractions, quantity basis and amounts; which constituents are usable by the selected founder; minimum resource sufficiency; coproduct/residual representation; D5/D6 route chemistry and energy effects; T0 manifest schema and executable acceptance tests. The stock must eventually be sufficient for the selected test transactions, but no numeric amount is approved here.


## 12. Approved decision — primary environmental orthophosphate source (2026-12-04)

**Status:** APPROVED BY USER · source-direction decision only. Exact uptake realizer, energetic mechanism/effect, concentrations, kinetics and executable route remain open.

- Inorganic orthophosphate is the primary defined environmental phosphorus source for M1.
- Alternative phosphate-acquisition routes remain evolvable heritable capabilities; their inclusion does not mean they are enabled in the initial founder.
- Uptake is not presumed passive or energy-free. Lactococcus evidence supports energy-coupled uptake, but the exact transporter and coupling mechanism are unresolved. Do not assign a direct ATP debit, PMF debit or zero-cost effect before realizer closure.
- Any eventual uptake transaction must debit environmental orthophosphate and credit the authoritative acquired-material inventory equally, with constituent accounting preserved.
- The finite T0 composite stock may include phosphorus-bearing constituents for selective processing/recovery tests. This stock is separately accounted and does not replace the primary environmental orthophosphate strategy.
- Phosphate allocation across nucleotide, membrane and other functional/structural requirements remains route-specific and open. Acidification/pH effects are represented only if supported by the selected transport/environment model.

This decision does not approve a transporter, energetic coefficient, concentration, complete P recipe, route chemistry, runtime implementation, test pass or M1 viability.


## 13. Approved decision — primary environmental reduced-sulfur source (2026-12-04)

**Status:** APPROVED BY USER · source-direction decision only. Exact uptake realizer, energetic mechanism/effect, concentration, kinetics and internal conversion routes remain open.

- Cysteine is the primary defined environmental reduced-sulfur source for M1.
- Methionine acquisition and other sulfur-acquisition routes remain evolvable heritable capabilities; this does not mean they are enabled in the initial founder.
- Sulfate reduction is not a hidden M1 prerequisite. Sulfate assimilation remains an optional evolvable capability if a complete route is later selected and closed.
- No transporter, direct ATP/PMF effect, concentration, kinetic law or conversion route is selected by this approval. Required energetic effects must not be silently treated as zero.
- Any eventual uptake transaction must debit environmental cysteine and credit the authoritative acquired-material inventory equally, preserving sulfur constituent accounting.
- Downstream sulfur allocation to protein, methionine (if synthesized), and sulfur-containing cofactors requires explicit route-specific inputs, outputs, coproducts and energy/redox effects.

This decision does not approve a complete sulfur recipe, executable route, runtime implementation, test pass or M1 viability.

## 12. Approved decision — selective hybrid amino-acid source strategy

**Record:** BCC5-AA-DEC-01  
**Status:** APPROVED BY USER · 2026-12-04 · source-policy direction only.

Adopt a selective hybrid amino-acid strategy for M1:

- Provide a finite, chemically defined abiotic environmental amino-acid source set sufficient for the actual amino-acid requirements of the selected founder functional machinery and the approved peptidoglycan chemotype.
- Retain internal amino-acid biosynthesis as an evolvable heritable capability wherever a complete, materially and energetically closed route can be supported. This does not imply every biosynthetic route is enabled in the initial founder.
- Do not assume all 20 proteinogenic amino acids must be supplied externally, and do not impose a universal Lactococcus auxotrophy list. Requirements must be derived from the actual selected machinery, structural chemistry and enabled biosynthesis routes.
- Represent amino-acid demand and supply at an aggregate/coarse-grained level. Individual proteins, peptides or amino-acid molecules do not need to be spatially simulated to preserve the required material and transaction accounting.

**Peptidoglycan dependency reminder (corrected 2026-12-12):** BCC145 selects mDAP at MurE for the first profile; BCC182 closes DapD–DapF succinylase participant identities/balances. The full stem/terminal configuration, bridge/crosslink architecture, modifications, source quantities and execution remain open. The old L-Lys³/D-Asp bridge/AslA requirement is an alternative-profile branch only, not first-profile demand. GlcNAc/MurNAc sugar precursors remain separate carbon/nitrogen-bearing precursor requirements.

**Open closure work:** the exact amino-acid source species and amounts depend on the minimum founder machinery composition, PG precursor demand, selected biosynthesis routes and source transport realizers. Uptake energy, route stoichiometry, carbon/nitrogen/sulfur constituent balance, cofactors, provenance and AUD-089 transaction effects remain to be closed. T0 composite material may contain amino-acid-bearing constituents, but only valid enabled D5/D6 routes make a fraction usable; this does not create a founder-only post-T0 rule.

This approval does not claim an exact recipe, complete synthesis network, runtime implementation, executed tests or M1 viability.



### BCC94 shared-accounting applicability clarification — 2026-12-07

The approved staged-hybrid nitrogen, orthophosphate-primary phosphorus, cysteine-primary reduced-sulfur, selective amino-acid and T0-composite directions were checked against the BCC93 shared mass-fraction extension. BCC93 is applicable to complete heterogeneous physical mixtures, not chemical reaction balancing for the chemically defined source species. Exact chemical identities/forms, compositions and sourced molar-mass bases where needed remain unselected; no chemical mass↔mole conversion is inferred. See BCC94.


### BCC130 supersession — initial-profile source selection (2026-12-07)

The prior staged-hybrid nitrogen and cysteine-primary reduced-sulfur wording is superseded for the first M1 organism profile by the user's BCC130 approval: defined L-glutamine/L-glutamate via ATP-coupled GlnPQ-like uptake; inorganic orthophosphate via ATP-dependent uptake with explicit aqueous speciation; no assumed free-cysteine pool until a supported cysteine/cystine/peptide route and redox/persistence ledger are selected; remaining amino-acid source membership derived from actual R3/PG/T0/internal-route deficits. This is a first-profile choice only, not a universal kernel constraint. Exact chemical definitions, transport response evidence and ATP coefficients remain open. See [BCC130](BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).
