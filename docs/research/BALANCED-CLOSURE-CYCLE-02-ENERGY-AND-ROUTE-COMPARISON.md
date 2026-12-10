# Balanced Closure Cycle 2 — Energy and Cross-Route Comparison

**Date:** 2026-12-04  
**Status:** Evidence-backed comparison and interface refinement; no new biological mechanism or quantitative coefficient selected.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** AUD-089, AUD-105–110, AUD-117–130, BCC1-M1-CAP-01, BCC1-IFC-01 and BCC1-M1-ROUTE-01.

## 1. Purpose and governing rule

This pass advances glucose acquisition, energy accounting, PG precursor synthesis, membrane lipid renewal, amino-acid supply, information expression and lifecycle continuity together. It does not select a complete organism strain or nutrient recipe.

A candidate route is feasible only when all of the following can be reconciled:

1. typed material inputs, outputs, coproducts and constituent conservation;
2. ATP and non-ATP energetic/cofactor requirements;
3. functional realizer and prerequisite capability availability;
4. compatible target structure and lifecycle operation;
5. local spatial access and environmental conditions;
6. one authoritative owner and one AUD-089 atomic commit for each material state effect;
7. explicit unresolved fields where evidence or profile decisions are missing.

Unknown energetic effects are not zero. ATP is the one spendable energy ledger under AUD-109. Other chemically meaningful carriers (e.g. PEP, UTP, NADH/NAD+, NADPH/NADP+) remain typed material/cofactor state unless and until an explicit energy-coupling contract maps their regeneration/use. Do not create shadow ATP balances or count their chemical energy twice.

## 2. Operation-level energy status matrix

| Route / operation | Evidence-backed energy or coupling | Current model disposition | What must be closed |
|---|---|---|---|
| Passive water exchange | No direct ATP hydrolysis in the approved passive exchange contract | Direct ATP effect = 0; physical gradient/permeability/flux unresolved | Water potential/pressure/solute coupling, capacities and flux law |
| Glucose import by mannose/cellobiose PTS | PEP donates phosphate during group translocation; sugar arrives phosphorylated | Not a pure whole-material D1 transfer; PEP is a consumed typed co-substrate and conversion is coupled | Map transport and phosphorylation to one atomic coupled operation or explicit D1+D2 transaction; account PEP and downstream regeneration |
| Glucose import by GlcU | Proton-motive-force dependent; glucose enters without PTS group phosphorylation | D1 transfer may preserve glucose identity, but transport is not energetically free | Explicit PMF/proton-gradient state and transport coupling; do not invent ATP coefficient |
| Glucose import by permease + glucokinase | Permease transfer followed by ATP-dependent glucose phosphorylation | D1 then D2-like conversion boundary; glucokinase ATP debit is distinct from later glycolytic net yield | Select transporter/kinase realizer and define whether approved D2 +2 ATP includes or excludes the uptake phosphorylation investment |
| Homolactic glycolysis/fermentation | Reference homolactic route yields 2 ATP per glucose; NADH produced in glycolysis is reoxidized when pyruvate is reduced to lactate | Approved abstract D2 effect remains +2 ATP per glucose-equivalent reacted | Define exact substrate boundary and ensure uptake investment/transport cost is neither omitted nor double-counted |
| Lactate export (D3) | May be transporter- and gradient-dependent; L. lactis pH homeostasis and proton extrusion can consume ATP through F1Fo ATPase | Direct ATP effect unresolved, not zero | Identify export mechanism, proton stoichiometry/PMF relation, patch destination and transaction |
| UDP-GlcNAc synthesis | GlmS uses glutamine; GlmU uses acetyl-CoA for acetylation and UTP for uridylation | Typed substrates/cofactors; no ATP coefficient assigned solely from UTP consumption | Supply glutamine, acetyl-CoA, UTP and Mg2+; close regeneration/availability and coproduct accounting |
| UDP-MurNAc formation | MurA transfers enolpyruvate from PEP; MurB uses NADPH | PEP and NADPH are explicit co-substrate/redox dependencies | Supply/regenerate PEP and NADPH; map MurA/MurB realizer classes and outputs |
| PG stem ligation (MurC–MurF) | Each Mur ligase uses ATP and forms ADP + Pi; D-Ala-D-Ala formation also requires ATP-dependent Ddl. MurE's first-profile diamino-acid substrate is mDAP. | ATP debit is established qualitatively; exact count/coefficient must follow selected chemistry and reaction stoichiometry | Complete UDP-MurNAc-tripeptide context, mDAP identity/version, D-Glu vs D-iGln choice, all ligase inputs/cations and coproducts |
| mDAP biosynthesis (first profile) | LysC/Asd/DapA/DapB common spine feeds DapD→DapC→DapE→DapF succinylase route; consumes finite L-Asp, pyruvate, ATP, NADPH, succinyl-CoA, L-glutamate/2-oxoglutarate and water. DapC uses the profile-pinned retained PLP(2-) cofactor (BCC183); its finite pool/renewal remains unresolved. DapE uses profile-selected Zn2+ (BCC184); metal occupancy/pool remains unresolved. | Participant identities and net formula/charge balances are covered by BCC179/BCC182; ATP/redox/substrate supply and catalytic support are not closed | Finite precursor stocks, succinyl-CoA production, NADP(H) regeneration, PLP pool/renewal, DapE Zn2+ occupancy/pool, kinetics/capacity and atomic D6 transactions |
| D-Asp bridge installation (alternative profiles only) | RacD interconverts L-Asp/D-Asp; ATP-dependent AslA ligates D-Asp onto a position-3 Lys precursor | ATP-consuming alternative D6 precursor operation; not part of first-profile mDAP branch | L-Asp supply, ATP debit, AslA realizer and exact operation boundary |
| Undecaprenyl carrier cycle / lipid I-II | MraY/MurG transfer/build precursor on reusable carrier; translocation and carrier recycling are required | Carrier is conserved as a scaffold with mutually exclusive state partitions; no per-repeat carrier creation | Exact carrier state transitions, membrane topology/access, energy effects and recycling operation |
| Fatty-acid synthesis | Acetyl-CoA carboxylase uses ATP to form malonyl-CoA; elongation uses ACP and NADPH | ATP and reducing-power dependencies are real; no exact stoichiometric aggregate coefficient selected | Acetyl-CoA, bicarbonate/CO2, ATP, ACP, NADPH supply/regeneration and acyl-chain endpoint |
| Phospholipid assembly | Monoderm reference PlsX/Y/C route: acyl-ACP → acyl-phosphate → lysophosphatidic acid → phosphatidic acid | Functional candidate route only; Lactococcus-specific downstream assignments are incompletely established | Confirm a coherent reference realizer set for the chosen profile, glycerol-3-phosphate supply, headgroup route, insertion and remodeling |
| Information expression / machinery renewal | Translation and polymerization require amino acids and nucleotide triphosphates; exact profile-level energetic coupling not yet selected | Material/cofactor dependencies explicit; ATP/other-work status unresolved | Minimum functional realizer, substrate/energy contract, assembly and old-machinery disposition |
| Repair, replacement, remodeling, loss | Depends on the structure and route; cannot inherit one universal ATP cost | D8 coordinates; underlying atomic operations own all effects | Per-operation route, energy status, recovery/residuals, failure behavior and transaction |

### Energy interpretation guardrails

- The approved D2 value of +2 ATP/glucose-equivalent is the homolactic pathway's abstract net yield, not automatically the net yield after every candidate transport mechanism. The operation boundary must state whether uptake and phosphorylation are inside or outside that yield.
- PTS consumes PEP and couples chemical conversion to transport. Do not charge it as an ATP debit as well as consuming PEP unless an explicit, non-duplicative coupling model justifies both.
- GlcU uses PMF. A model that does not yet represent PMF cannot quantify its cost; do not silently treat it as free.
- UTP and NADPH are not ATP. Their use is represented as typed material/cofactor debit and must have a supply/regeneration route; it does not create an additional ATP ledger.
- ATP hydrolysis by F1Fo ATPase to build PMF is a separate operation from the PMF-consuming transporter. The coupled route must not count the same proton motive force twice.
- ATP effects for D3–D8 remain unknown unless explicitly established above. Unknown is a blocking status for quantitative execution where required.

## 3. Candidate route comparison

### 3.1 Glucose entry

| Candidate | Material identity boundary | Energy/coupling | Interface compatibility | Open risk |
|---|---|---|---|---|
| PTS group translocation | Glucose enters as glucose-phosphate; transfer and conversion coupled | PEP consumed | Requires a coupled D1/D2 mapping; does not fit unmodified whole-material transfer alone | PEP regeneration and exact atomic boundary |
| GlcU proton-coupled permease | Glucose identity preserved during transfer | PMF consumed | Fits D1 material identity more naturally, but requires explicit non-ATP energetic state | PMF representation and ATPase regeneration cost |
| Non-PTS permease + glucokinase | Glucose transfer then separate glucose phosphorylation | ATP used by kinase; transport mechanism separately specified | Cleanest separation of D1 transfer and D2 conversion | Transporter energy coupling and D2 net-yield boundary |

**No winner selected.** The simplest implementation is not automatically the biologically best route. Preserve all candidates until the model decides whether PMF is represented as an explicit state or intentionally abstracted through a validated effective transport cost.

### 3.2 Amino-acid and PG precursor supply

Two coherent broad strategies remain possible and may coexist by substrate:

- **Environmental acquisition:** selected amino acids and precursor compounds exist as defined abiotic environmental materials; each has a named source, finite patch inventory, transporter, typed uptake and any conversion/activation steps.
- **Internal biosynthesis:** the organism synthesizes a required amino acid from available carbon/nitrogen/sulfur precursors; this adds a pathway, machinery, cofactor and energy dependency.

A founder-seeded pool is permitted at t0 under AUD-105 but does not close a post-t0 supply route. A strain/species label cannot be used as evidence that all required amino acids are synthesized internally. Defined-medium studies show substantial strain-dependent amino-acid requirements.

For the first-profile mDAP chemotype, route coverage must explicitly include L-Ala, D-Glu (or a separately approved D-iGln alternative), mDAP, D-Ala/D-Ala-D-Ala, plus UDP-sugar and carrier inputs. L-Lys/D-Asp-bridge chemistry remains a distinct alternative profile and is not interchangeable with the selected mDAP stem.

**No universal nutrient list or medium is selected.** First close the minimal material set needed by the chosen functional realizer graph, then compare environmental acquisition and internal biosynthesis per required material.

### 3.3 PG precursor route

The reference cytoplasmic PG sequence exposes these coupled interfaces:

- UDP-GlcNAc: fructose-6-phosphate, glutamine, acetyl-CoA, UTP and Mg2+ through GlmS/GlmU functions.
- UDP-MurNAc: UDP-GlcNAc and PEP through MurA, then NADPH through MurB.
- Stem assembly: sequential MurC, MurD, MurE and MurF ligations, each ATP-dependent; D-Ala-D-Ala synthesis also has its own Ddl ATP dependency.
- First-profile mDAP branch: L-Asp → LysC/Asd/DapA/DapB common spine → DapD/DapC/DapE/DapF succinylase route → mDAP; MurE incorporates mDAP into the UDP-MurNAc-tripeptide context. BCC182 closes participant identities and net formula/charge balance only.
- Alternative L-Lys/D-Asp-bridge profile: L-Asp → D-Asp by RacD, then ATP-dependent AslA attachment to position-3 L-Lys; not selected for the first profile.
- Carrier loading and membrane delivery: MraY/MurG, translocation, glycan polymerization, cross-linking and carrier recycling.

This route is functionally decomposable without modeling individual enzyme molecules or polymer repeats. Preserve typed aggregate precursor states only where order, chemistry, carrier state or compatibility requires them.

### 3.4 Membrane lipid route

A candidate monoderm glycerophospholipid route requires:

- glycolytic or other source of glycerol-3-phosphate;
- acetyl-CoA and ATP-dependent malonyl-CoA production;
- ACP-linked fatty-acid synthesis with NADPH-dependent reduction;
- a compatible acyl-ACP-to-phosphatidic-acid route;
- downstream headgroup synthesis and phospholipid assembly;
- membrane insertion, composition/condition maintenance and turnover.

The *L. lactis* fatty-acid literature supports the FASII precursor/elongation functions but reports uncertainty in downstream acyl-ACP processing into phospholipids. The broader monoderm PlsX/Y/C route is a plausible reference architecture, not yet a strain/profile selection. Do not silently transplant an *E. coli* PlsB route into the selected monoderm profile.

### 3.5 Shared carbon, energy and reducing-power coupling

Glucose is not merely an ATP source. Its carbon can feed acetyl-CoA, glycerol-3-phosphate, nucleotide/amino-sugar precursors and biomass. Its glycolytic intermediates can also supply PEP and reducing equivalents. Therefore the model must not allocate the same glucose carbon or PEP/NADPH output independently to fermentation, PG and membrane synthesis.

At the current abstraction level, this requires aggregate conserved precursor/cofactor pools with typed identity and explicit debits/credits, not molecular coordinates or a complete atomistic reaction network.

## 4. Cross-workstream capability interfaces

| Capability | Minimum realizer class | Required material/cofactor interfaces | Structure/lifecycle owner | Current status |
|---|---|---|---|---|
| Glucose acquisition | compatible membrane transporter | glucose; PEP or PMF or ATP depending route | cytoplasmic membrane | candidate alternatives open |
| Homolactic energy capture | glycolytic conversion + lactate dehydrogenase functional classes | glucose-phosphate, ADP/Pi, NAD+/NADH | cytosolic metabolic machinery | +2 ATP abstract yield approved; detailed route open |
| PG precursor synthesis | Glm/Mur/Ddl plus LysC/Asd/DapA/DapB/DapD/DapC/DapE/DapF for first-profile mDAP; RacD/AslA only for an alternative D-Asp-bridge profile | listed PG precursor/cofactor materials | precursor machinery; D6 | participant identities/balances partially closed; source, cofactor, capability and operation split open |
| PG assembly | carrier loading, translocation, polymerization, cross-linking and recycling classes | typed lipid II and reusable carrier states | PG sacculus; D7 | assembly interface open |
| Membrane renewal | FASII + phospholipid assembly functional classes | acetyl-CoA, malonyl-CoA, ACP, NADPH, G3P, headgroup precursors | cytoplasmic membrane; D7/D8 | route incomplete |
| Information expression | template access/reading, message handling, monomer activation/delivery, instruction-directed polymerization, maturation/assembly | amino acids, nucleotide triphosphates, cofactors | information and machinery state | functional classes specified; energy and full route open |
| Structure maintenance | target-specific repair/replacement/remodeling/loss realizers | structure-specific precursors and energy | D8 coordination; atomic operations own effects | no post-t0 self-maintenance route closed |

## 5. Material and energy ownership rules

1. One authoritative material inventory per owner/location. Environmental and organism inventories remain distinct; no automatic pooling.
2. PEP, UTP, NAD(P)(H), acetyl-CoA, ACP and undecaprenyl carrier are typed material/cofactor or reusable carrier states, not shadow ATP balances.
3. ATP is debited/credited only by the operation whose approved energy contract owns the effect. D8/D9/D10 do not independently debit material or energy.
4. A reusable carrier's scaffold and its attached cargo are distinct. Carrier state transitions are mutually exclusive; no duplicate free/loaded carrier.
5. Carbon, nitrogen, phosphorus and sulfur are constituent metadata conserved through material transformations, not separately spendable pools.
6. Every conversion declares residuals/coproducts and their owner/disposition. No implicit waste disappearance.
7. A transport operation that changes chemical identity is a coupled transformation, not a pure transfer.
8. A PMF-coupled transporter and the ATP-driven proton pump are distinct operations linked by one explicitly owned gradient state; no double charging.
9. Every operation's unresolved energy/material requirement remains unresolved and blocks quantitative execution when essential.

## 6. Spatial and geometric constraints

- The approved uniform-depth patch and stacked-layer concept is unchanged.
- Single-layer M1 requires no vertical adjacency.
- Horizontal axial neighbors do not imply vertical neighbors or inter-layer transport.
- All source access and material transfer remain local to the organism footprint and extant patch topology; no global pooling.
- The current code audit found horizontal axial topology and an effective depth parameter, but no vertical layer coordinate or vertical transfer contract in the inspected environment module.
- Phase-volume ownership is approved as dynamic patch-owned occupancy state (BCC2-VOL-DEC-01), and its semantic effect mapping to the existing AUD-089 transaction is specified in BCC2-VOL-MAP-01. Runtime mutation/atomic commit integration remains unimplemented. Initial Patch/World configuration currently carries optional phase-volume values and validates geometric capacity; no transaction-facing runtime update API was found. Do not add a standalone mutator or parallel transaction model.
- Material density metadata is not a general conversion rule. Current MaterialQuantity supports amount, mass and count; a density-only property cannot convert all three. Amount-to-volume requires additional molar-mass/solution assumptions; count requires per-item or aggregate-volume data. No generic conversion may be inferred.

## 7. Acceptance cases added for this cycle

| ID | Acceptance requirement | Pass condition |
|---|---|---|
| BCC2-EN-01 | No hidden energetic free transport | Each selected uptake mechanism declares ATP, PEP, PMF or passive coupling; no implicit zero |
| BCC2-EN-02 | D2 boundary consistency | +2 ATP/glucose-equivalent is applied once at a declared pathway boundary; uptake investment/coupling neither omitted nor double-counted |
| BCC2-EN-03 | Non-ATP cofactor conservation | PEP, UTP, NAD(P)(H), acetyl-CoA and ACP have authoritative typed pools and explicit regeneration/supply |
| BCC2-PG-01 | PG precursor closure | Every approved chemotype precursor and carrier state has a source/route, realizer, energy status and coproduct disposition |
| BCC2-MEM-01 | Membrane precursor closure | Fatty-acid, glycerol-phosphate, phospholipid assembly and headgroup inputs all trace to finite sources/routes |
| BCC2-AA-01 | Amino-acid route coverage | Each required amino acid has a selected environmental or internal supply route; strain assumptions explicit |
| BCC2-C-01 | Shared carbon allocation | No duplicate allocation of glucose-derived carbon, PEP or reducing equivalents across fermentation and biosynthesis |
| BCC2-TX-01 | Coupled transport atomicity | Any group-translocation operation commits material conversion and transport effects atomically |
| BCC2-VOL-01 | Phase-volume ownership | Static-vs-dynamic status decided; if dynamic, volume/material effects share one atomic transaction |
| BCC2-SI-01 | Information expression energy | Minimum expression route has typed material/cofactor and energy requirements, or is explicitly blocked |
| BCC2-LC-01 | Lifecycle continuity | Membrane, PG and essential machinery each have target-specific repair/replacement/loss routes or explicit blocked status |

All cases are specified, not executed. No M1 viability or implementation completion is claimed.

## 8. Decisions deliberately not made

- No exact glucose transporter or transport coupling model.
- No universal amino-acid requirement list or abiotic medium recipe.
- No exact MurC–MurF coefficients, D-Glu/D-iGln selection, downstream cross-link topology, DapC PLP identity is selected but pool/renewal remains open; DapE Zn2+ occupancy/pool, D-Asp amidation fraction for alternative profiles, or gene inventory.
- No membrane phospholipid headgroup recipe or exact *L. lactis* assembly assignment.
- No ATP coefficient for D3–D8 beyond the approved D2 abstract +2 and passive-water direct zero.
- No numeric PMF, PEP, UTP, NADPH or carrier regeneration law.
- Dynamic patch-owned phase-volume state is approved; BCC2-VOL-MAP-01 specifies the semantic AUD-089 effect mapping, while runtime integration remains open.
- No vertical layer topology or inter-layer transport.
- No schema/runtime implementation or passing CI claim.

## 9. Evidence base

1. Castro et al. (2009), *Characterization of the individual glucose uptake systems of Lactococcus lactis*: https://pubmed.ncbi.nlm.nih.gov/19054326/ ; https://onlinelibrary.wiley.com/doi/10.1111/j.1365-2958.2008.06564.x
2. Poolman et al. (2005), *Overview on sugar metabolism and its control in Lactococcus lactis*: https://academic.oup.com/femsre/article/29/3/531/546375
3. Cocaign-Bousquet et al. (1995), *Rational development of a simple synthetic medium for the sustained growth of Lactococcus lactis*: https://enviromicro-journals.onlinelibrary.wiley.com/doi/abs/10.1111/j.1365-2672.1995.tb03131.x
4. *Peptidoglycan: Structure, Synthesis, and Regulation*: https://pmc.ncbi.nlm.nih.gov/articles/PMC11168573/ ; Mur ligase ATP coupling review: https://academic.oup.com/femsre/article/32/2/168/2683919
5. Bellais et al. (2006), D-Asp PG bridge ligase; and Veiga et al. (2009), AsnH amidation: https://pubmed.ncbi.nlm.nih.gov/17083466/ ; https://pmc.ncbi.nlm.nih.gov/articles/PMC2681893/
6. *Transcriptional Regulation of Fatty Acid Biosynthesis in Lactococcus lactis*: https://pmc.ncbi.nlm.nih.gov/articles/PMC3571327/
7. *Membrane fluidity adjusts the insertion of the transacylase PlsX to regulate phospholipid biosynthesis in Gram-positive bacteria*: https://pmc.ncbi.nlm.nih.gov/articles/PMC7029129/
8. *The Membrane-Bound H+-ATPase Complex Is Essential for Growth of Lactococcus lactis*: https://pmc.ncbi.nlm.nih.gov/articles/PMC111348/

## 10. Cycle disposition

This pass advances cross-workstream energy and route interfaces but closes no M1 route. The highest-value next work is to build one finite source/precursor candidate inventory and link it to this operation-level matrix, then resolve the phase-volume ownership question before any runtime update API is implemented. CI remains a separate verification blocker because failed jobs still expose no step records or logs.


## 11. Cross-artifact synchronization

The companion source/precursor coverage matrix is [BCC2-M1-SOURCE-01](BALANCED-CLOSURE-CYCLE-02-M1-SOURCE-PRECURSOR-INVENTORY.md). It maps every required precursor/source family against environmental acquisition, internal biosynthesis or hybrid routes. The phase-volume ownership question is separately presented as a pending proposal in [BCC2-VOL-DEC-01](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-OWNERSHIP-PROPOSAL.md). Neither companion artifact selects a recipe or changes an approved biological mechanism.
