# Balanced Closure Cycle 2 — M1 Source and Precursor Candidate Inventory

**Date:** 2026-12-04  
**Status:** Candidate inventory and route coverage specification; source species and recipes remain unselected.  
**Authority:** AUD-105–110, AUD-117–130, BCC1-M1-ROUTE-01, BCC2-EN-ROUTE-01.

## 1. Purpose

This inventory identifies the minimum material/source classes that must be covered for the M1 founder to maintain its seven essential viability functions after t0. It is not an environmental recipe, strain specification, or declaration that any source is bioavailable.

The environment remains chemically defined, aqueous, low-oxygen/anaerobic, glucose-containing, and free of undefined yeast extract, peptone, lysate, biomass, detritus or waste inputs. The initial founder may contain a complete t0 inventory under AUD-105. Every post-t0 acquisition or conversion must use ordinary routes and AUD-089 transactions.

## 2. Source and precursor coverage matrix

| Source / precursor family | Required use | Candidate abiotic source class | First owner and route | Critical downstream interfaces | Status |
|---|---|---|---|---|---|
| Water | Solvent, hydration, passive exchange and volume/turgor coupling | Environmental aqueous phase | Patch-owned water → passive membrane exchange → organism-owned R1 | membrane permeability, local patch availability, pressure/solute gradient, patch phase volume | Source class approved; quantitative flux/volume coupling open |
| Carbon / energy | Fermentation ATP; carbon skeletons for precursor synthesis | Glucose as the approved initial carbon source | Patch glucose inventory → selected D1 uptake mechanism → glycolysis/D2 | PTS/GlcU/permease boundary, PEP, pyruvate/lactate, acetyl-CoA, glycerol-3-phosphate, reducing equivalents | Glucose class approved; transport route and full allocation open |
| Nitrogen | Amino acids, amino sugars, nucleotides and other cellular nitrogen | Inorganic nitrogen source class; ammonium is a candidate; nitrate remains a distinct, more machinery-intensive alternative | Patch source → uptake → assimilatory conversion → glutamine/glutamate and other nitrogenous precursors | nitrogen assimilation realizer, ATP/reducing power, glutamine donor, amino-acid biosynthesis/uptake | Class allowed; species and route unselected |
| Phosphorus | ATP/UTP, nucleotides, phospholipids, sugar nucleotides and other phosphorylated materials | Inorganic orthophosphate source class | Patch phosphate → uptake → organism phosphate-containing precursor pools | transport, phosphorylation/activation, nucleotide regeneration, phospholipid synthesis | Class allowed; species/uptake/energy route open |
| Sulfur | Sulfur-containing amino acids and required cofactors | Inorganic sulfur source class; sulfate is a candidate, reduced sulfur forms are alternatives | Patch source → uptake/reduction/assimilation → sulfur-containing precursor pools | sulfur assimilation machinery, reducing equivalents, amino-acid/cofactor synthesis | Class allowed; species and route unselected |
| Magnesium and divalent ions | Enzyme catalysis, nucleotide/ligase function and membrane-associated processes | Defined inorganic ion source classes | Patch ion inventory → compatible uptake or exchange | Mg-dependent Mur ligases/GlmU, transport and ion homeostasis | Required classes identified; exact species/ranges/transport unresolved |
| Potassium / sodium / other inorganic ions | Osmotic balance, membrane potential and enzyme compatibility | Defined inorganic ion source classes | Patch inventory → selective membrane exchange/transport | turgor, membrane electrochemistry, transporter coupling, osmotic constraints | Candidate class only; species and quantitative roles open |
| L-Ala | PG stem, protein synthesis, D-Ala precursor | Environmental amino-acid uptake or internal biosynthesis | Patch amino acid → uptake; or carbon/nitrogen route → L-Ala | MurC, alanine racemase, Ddl, translation | Must be covered; source strategy open |
| L-Lys | Proteinogenic translation; MurE diamino-acid substrate only for alternative profiles | Environmental uptake or internal biosynthesis | D4 acquisition or profile-enabled lysine biosynthesis | R3 translation; optional L-Lys MurE branch in alternative profiles | Translation demand remains; not the first profile's selected PG diamino acid (mDAP) |
| L-Asp | Upstream carbon/nitrogen precursor for first-profile mDAP biosynthesis; metabolism/translation | Approved finite environmental aqueous uptake strategy (BCC174) or internal biosynthesis | D4 exact aqueous L-Asp source match/acquisition → LysC/Asd common spine | LysC (ATP), Asd (NADPH), DapA/DapB and succinylase route; L-Asp also supports other configured metabolism | Lake Zurich evidence: ~2 nM mean, 12–18 nM local peaks (BCC185); user-approved synthetic M1 field is 2 nM background / 15 nM hotspots over 721 patches (BCC192). Finite stock is 2.196e-15 mol using 1.0 nL aqueous volume per patch (BCC193/194). D4 uptake remains blocked by transporter evidence; D-Asp is not the first-profile PG bridge |
| L-Glu / D-Glu or selected D-iGln route | Approved PG stem position 2, nitrogen metabolism and translation | Environmental L-Glu/L-Gln or internal synthesis | Uptake or biosynthesis → racemization/selected amidated form | MurD-compatible precursor, MurI or selected alternative, nitrogen donor | D-Glu vs D-iGln unresolved; no route selected |
| D-Ala / D-Ala-D-Ala | PG stem terminus | L-Ala source plus internal racemization/ligation; direct D-Ala acquisition is an alternative only if justified | L-Ala → alanine racemase → D-Ala; Ddl forms D-Ala-D-Ala | ATP-dependent Ddl and MurF, precursor compatibility | Functional route class identified; exact operation/energy split open |
| UDP-GlcNAc | PG glycan precursor | Not assumed to be environmentally supplied; internal synthesis from central carbon and nitrogen | Fructose-6-phosphate + glutamine → GlmS/GlmM/GlmU route | acetyl-CoA, UTP, Mg2+, UDP-GlcNAc owner | Internal candidate route identified; full precursor/cofactor supply open |
| UDP-MurNAc-pentapeptide | PG stem-bearing precursor with first-profile mDAP stem | Not assumed environmentally supplied; internal synthesis | UDP-GlcNAc + PEP → MurA/MurB → MurC–MurF; MurE receives mDAP | NADPH, D-Glu, mDAP, D-Ala-D-Ala, ATP and divalent-ion support | mDAP identities/route balance partially closed by BCC182; complete MurE context, ATP/cation contract and executable route remain open |
| Undecaprenyl phosphate carrier | Reusable PG precursor transport carrier | Founder-seeded t0 carrier or internally synthesized carrier; no abiotic free supply assumed | t0 inventory or synthesis → free UP → lipid I → lipid II → released UPP → recycled UP | carrier biosynthesis/maintenance, MraY/MurG, translocation, recycling | Carrier cycle approved conceptually; biosynthesis/repair and energy route open |
| Membrane lipid precursors | Cytoplasmic membrane renewal | No complete abiotic phospholipid route selected; possible precursor uptake only if separately validated | Internal fatty-acid/phospholipid synthesis candidate | acetyl-CoA, malonyl-CoA, ACP, NADPH, glycerol-3-phosphate, headgroup precursor, PlsX/Y/C-compatible assembly | Route incomplete; exact chemistry not selected |
| Nucleotide pools | Information storage/expression, UDP sugars and energy transfer | Inorganic phosphate plus internally synthesized nucleotide precursors; direct nucleotide uptake not assumed | De novo/salvage route from carbon, nitrogen, phosphorus and ribose/base precursors | ATP/UTP/GTP/CTP supply, phosphorylation, redox/energy allocation | Required; exact synthesis/salvage strategy open |
| Reducing equivalents | MurB, fatty-acid synthesis and other reductive biosynthesis | Generated internally through selected metabolism; no independent environmental NADPH pool assumed | Metabolic pathway → NAD(P)H pool → reductive operations | carbon allocation, regeneration, redox balance | Required; exact redox regeneration route open |
| Acetyl-CoA | Fatty-acid synthesis and GlmU acetylation | Internal conversion from glucose-derived carbon or another validated substrate | D2/central carbon → acetyl-CoA | ACC/malonyl-CoA, GlmU, carbon partitioning | Candidate internal source; flux and regeneration open |
| PEP | PTS transfer (if selected), MurA and central carbon metabolism | Internal glycolytic intermediate | Glucose-derived glycolysis → PEP → selected consumers | pyruvate/ATP generation, PTS and MurA competition | Required by some candidate routes; shared allocation open |
| ACP | Fatty-acid synthesis and membrane lipid assembly | Founder-seeded functional machinery/carrier; synthesis/maintenance route | Information expression and assembly → ACP functional pool | FASII, acyl-ACP, PlsX/Y/C route | Functional carrier requirement identified; synthesis/replacement route open |

## 3. Route coverage: environmental acquisition versus internal synthesis

No single source strategy is imposed across all materials.

### 3.1 Environmental acquisition

For each environmentally supplied material, the profile must declare:

- exact chemical identity and version;
- abiotic provenance and source mechanism;
- owning patch and finite quantity/basis;
- availability/accessibility condition;
- membrane transport or uptake realizer;
- whether transport is passive, ion-coupled, ATP-coupled or group-translocating;
- post-uptake conversion/activation route;
- elemental/constituent accounting and coproduct disposition;
- spatial and phase-volume effect;
- atomic transaction and acceptance evidence.

A material merely being present in the environment does not make it bioavailable.

### 3.2 Internal biosynthesis

For each internally synthesized material, the profile must declare:

- typed precursor inputs and their source routes;
- functional realizer class and dependency graph;
- ATP and non-ATP cofactor use;
- product and residual/coproduct ownership;
- material/carbon/nitrogen/phosphorus/sulfur conservation;
- structure/compartment access;
- machinery expression, assembly and replacement continuity;
- atomic transaction boundary.

A founder-seeded precursor pool may support initialization but cannot stand in for a sustained post-t0 route.

### 3.3 Hybrid strategy

Environmental uptake and internal biosynthesis may both remain available for the same material if they are independently feasible and preserve one authoritative inventory after acquisition. This preserves evolutionary flexibility without duplicating pools or granting free conversion.

## 4. Shared route dependencies and bottlenecks

| Shared dependency | Routes affected | Consequence |
|---|---|---|
| Glucose-derived carbon allocation | ATP generation, acetyl-CoA, G3P, PEP, nucleotide/amino-sugar precursors | One carbon pool and explicit branch allocation; no duplicate glucose credit |
| Nitrogen assimilation / glutamine | amino acids, UDP-GlcNAc, nucleotide and protein synthesis | Nitrogen source and assimilation machinery are shared essential dependencies |
| ATP and nucleotide triphosphates | LysC and Mur ligases, Ddl, UTP-dependent UDP-sugar synthesis, transport/pH maintenance; AslA only for alternative D-Asp-bridge profiles | ATP and UTP are distinct pools; regeneration and prioritization must be explicit |
| NADPH / redox balance | MurB, fatty-acid synthesis and other anabolic reductions | Reducing equivalents require source and regeneration; do not treat as ATP |
| Membrane transport / PMF | glucose/solute uptake, pH control, ion balance | PMF use must connect to proton pumping and membrane condition |
| PG carrier | lipid I/II delivery and carrier recycling | Carrier scaffold conserved and partitioned; no double ownership |
| Expression / machinery | all post-t0 synthesis and repair routes | Essential realizer replacement must itself be supported by expression, material and energy routes |
| Patch phase volume | water/material transfer and environmental occupancy | Dynamic patch-owned state approved; BCC2-VOL-MAP-01 specifies atomic effect semantics; runtime integration remains open |

## 5. Minimal profile choices still required

These are explicit open decisions, not hidden assumptions:

1. Exact inorganic nitrogen source and assimilation route.
2. Exact inorganic phosphorus source and uptake route.
3. Exact inorganic sulfur source and assimilation route.
4. Which amino acids are supplied environmentally versus synthesized internally.
5. Selected D-Glu versus D-iGln-compatible PG precursor route.
6. Glucose transport mechanism and D1/D2 atomic boundary.
7. Whether PMF is represented explicitly or by a validated aggregate coupling contract.
8. Membrane phospholipid headgroup and assembly route.
9. Nucleotide and NADPH regeneration route.
10. Phase-volume ownership and update convention — RESOLVED at decision/interface level by BCC2-VOL-DEC-01 and BCC2-VOL-MAP-01; runtime integration remains open.

Do not choose all values from one reference strain by convenience. Use the selected functional requirements and complete route evidence to determine the smallest coherent profile that retains evolutionary alternatives.

## 6. Acceptance cases

| ID | Acceptance requirement | Pass condition |
|---|---|---|
| BCC2-SRC-01 | Finite source provenance | Every environmental input has exact identity, patch owner, finite quantity/basis and abiotic provenance |
| BCC2-SRC-02 | Bioavailability | Environmental presence alone never authorizes uptake; compatible realizer/access condition required |
| BCC2-SRC-03 | Required precursor coverage | Every PG, membrane, energy, information and machinery precursor traces to source or internal synthesis |
| BCC2-SRC-04 | Elemental conservation | C/N/P/S constituents reconcile through uptake, transformation, incorporation and residual disposition |
| BCC2-SRC-05 | Hybrid route uniqueness | Multiple routes converge on one authoritative owner/inventory without duplicate credits |
| BCC2-SRC-06 | Founder seed boundary | t0 seed can initialize; post-t0 supply/renewal cannot use a special exemption |
| BCC2-SRC-07 | Shared cofactor continuity | ATP, UTP, PEP, NAD(P)(H), acetyl-CoA and reusable carriers each have explicit owner and supply/regeneration status |
| BCC2-SRC-08 | Spatial/source locality | Environmental source access respects patch topology and organism footprint |
| BCC2-SRC-09 | Transaction closure | Every source transfer and biosynthetic conversion is an AUD-089 atomic effect |
| BCC2-SRC-10 | No unsupported recipe | Unresolved species, concentrations, stoichiometry and uptake kinetics remain explicit rather than guessed |

Specified, not executed.

## 7. Non-claims and disposition

- No inorganic N/P/S chemical species or concentrations are selected.
- No amino-acid medium or universal auxotrophy profile is selected.
- No strain-specific genome or gene inventory is adopted.
- No transport mechanism, PMF coefficient, ATP coefficient, stoichiometric coefficient or kinetic law is selected.
- No membrane lipid headgroup or PG variant beyond the approved AUD-126 chemotype is selected.
- No source route or M1 viability is declared closed.

**Next balanced work:** construct a minimal candidate source set with literature support for each specific species/realizer choice, while keeping the energy, machinery and approved phase-volume transaction-effect mapping synchronized. The current inventory is a coverage checklist, not a recipe.


## 8. BCC25 demand-accounting cross-reference

The [BCC25 aggregate amino-acid demand envelope](BALANCED-CLOSURE-CYCLE-25-M1-AGGREGATE-AMINO-ACID-DEMAND-ENVELOPE.md) defines how source coverage is derived from the selected R3 machinery renewal target plus separate PG precursor obligations. Source deficit is calculated only after compatible initial inventory and complete enabled internal-route output are accounted. D4 whole-source acquisition, D5 conditional processing and explicitly compatible direct D6 consumption remain distinct. This does not select source membership, source quantities or uptake routes.

## 9. BCC130 approved initial-profile source strategy

The first M1 organism profile now adopts the following source direction (BCC130):

- L-glutamine and L-glutamate are the selected defined amino-acid source families, using ATP-coupled GlnPQ-like acquisition.
- Inorganic orthophosphate is the selected phosphorus source family, using ATP-dependent uptake with explicit aqueous speciation. Do not substitute proton-motive-force coupling without new evidence.
- No free-cysteine source pool is assumed. Sulfur acquisition remains blocked pending a supported free-cysteine, cystine or cysteine-containing-peptide route plus redox/persistence accounting.
- Additional amino-acid source membership is derived from the actual aggregate R3 machinery-renewal and PG precursor demand after compatible T0 inventory and complete internal route outputs are reconciled under BCC25. This is not a universal 20-amino-acid medium.

This resolves the source-strategy decision only. Exact material IDs/versions, source patch/phase and stock, profile realizer, accepted-substrate evidence, response law, phosphate speciation and ATP-per-extent coefficients remain required before source-specific D4 operations can execute. Uptake ATP must be debited in the same atomic transaction as source debit and organism credit. D5 remains a separate constituent-balanced processing step. See [BCC130](BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).


## BCC185 — freshwater L-aspartate evidence and finite stock conversion

Lake Zurich field measurements report approximately 2 nM average dissolved free aspartate and 12–18 nM localized peaks. This supports a heterogeneous freshwater source candidate, not a universal concentration. The M1 source strategy is environmental uptake, but the exact finite amount remains `n = concentration × aqueous phase volume`. Production M1 patch geometry/aqueous volume and hotspot distribution are not yet pinned; test fixture volumes are not calibration. See [BCC185](BALANCED-CLOSURE-CYCLE-185-L-ASPARTATE-FINITE-SOURCE-EVIDENCE.md).


## 2026-12-10 implementation reconciliation — source coverage versus configured world

The original matrix describes the required source classes, not a populated production environment. The actual M1 reference world builder currently materializes only the finite L-aspartate field. The canonical M1 material catalog contains L-aspartate, ATP, 4-phospho-L-aspartate and ADP; catalog membership does not create patch stock.

The current production M1 world therefore does **not** yet contain configured finite glucose, glutamine/glutamate, orthophosphate, Mg2+, Zn2+ or other nutrient-source inventories. The approved source directions remain:
- glucose as the initial carbon/energy source class;
- L-glutamine/L-glutamate as defined nitrogen-bearing source families via ATP-coupled GlnPQ-like uptake;
- orthophosphate as the primary phosphorus source via ATP-dependent uptake;
- no free-cysteine pool until a supported reduced-sulfur acquisition/processing route is selected;
- demand-derived additional amino-acid sources rather than a universal amino-acid recipe.

These are source-strategy decisions, not finite patch quantities, exact source realizers, or enabled transfers. The D1–D5 integrated acceptance (Issue #66) uses synthetic fixtures and must not be mistaken for a production source profile. The next source-closure pass must add exact identities, finite patch allocations, source provenance and transporter/response evidence only where supported. No concentration or stock is introduced by this addendum.


## Glucose source evidence screen — 2026-12-10

The approved initial carbon-source class is glucose, but no numeric M1 glucose field has been selected or implemented. Recent and historical freshwater evidence gives a plausible low-nanomolar dissolved-free-glucose range, while emphasizing rapid turnover and spatial/temporal variability:

- Horňák & Pernthaler (2020), mesotrophic Lake Zurich, sampled epilimnetic water during March–April 2014. Reported dissolved free glucose concentrations varied around 4–10 nM in the study samples, with rapid consumption and release; this is not a high-productivity lake calibration and does not establish a 721-patch field. DOI: https://doi.org/10.1002/lno.11360.
- Jørgensen & Jensen (1994), freshwater lake-water carbohydrate study using PAD-HPLC, found individual free saccharides typically at 5–50 nM; glucose was among the dominant DFCHO species. Total DFCHO was 67–224 nM. The 5–50 nM range is for individual saccharides, not a glucose-only range. DOI: https://doi.org/10.1111/j.1574-6941.1994.tb00093.x.
- Meon & Jüttner (1999), shallow eutrophic Lake Au, reported total dissolved aldo-/ketohexoses <1–48 nM (mean 13 nM). The method did not resolve glucose separately from other hexoses; this is an aggregate upper-context observation, not a glucose concentration. DOI: https://doi.org/10.3354/ame016281.

### Finite-stock arithmetic for candidate concentrations

At the approved 1.0 nL aqueous volume per patch, a uniform concentration (C) across 721 patches would imply (n=C\times 1.0\,\mathrm{nL}\times721). For the Lake Zurich 4–10 nM candidate range, this is 4e-18–1e-17 mol per patch and 2.884e-15–7.21e-15 mol total. These are derived candidate totals only; no glucose field is approved or populated.

### Decision boundary

No glucose concentration, hotspot fraction, patch distribution or production stock is selected by this evidence screen. The Lake Zurich observations are mesotrophic, while Lake Au's eutrophic study reports unresolved total hexoses. Do not combine them into a synthetic glucose value or infer that a high-productivity profile should simply use the highest observed value. A future M1 source decision must explicitly choose whether to use a measured mesotrophic reference range, a separately evidenced eutrophic glucose species, or an approved synthetic scenario.

The D1 source-transfer contract remains unchanged: zero direct ATP effect, with the exact non-group-translocating realizer, concentration response and kinetic/capacity evidence still open. A plausible concentration does not establish transporter compatibility or usable carbon flux.


## Glutamate and orthophosphate source evidence screen — 2026-12-10

The following Lake Zurich observations are candidate context for the approved M1 source classes. They are not new M1 source decisions.

### Glutamate / dissolved free amino acids

- Salcher, Posch & Pernthaler (2013), Lake Zurich, describe individual dissolved free amino acids at approximately 10–25 nM and total amino acids around 100 nM in prior in situ measurements. Their natural-community tracer assays added 10 nM final concentrations of aspartate, glucose, glutamate and glutamine; distinct lineages incorporated these substrates, with LD12 Alphaproteobacteria preferring glutamine/glutamate. The 10 nM values are tracer additions, not ambient concentrations. DOI: https://doi.org/10.1038/ismej.2012.162.
- Horňák et al. (2016) measured total Lake Zurich DFAA at 30–330 nM; alanine, serine, glutamic acid, arginine and glycine comprised 65% of the pool. Glutamate was among the most abundant and showed rare spatial peaks, but the accessible abstract does not report an individual glutamate concentration. DOI: https://doi.org/10.1016/j.chroma.2016.02.045.

The 10–25 nM individual-AA range is a **candidate contextual range**, not a glutamate-specific measurement. If uniformly assigned across 721 × 1.0 nL patches, it would imply 7.21e-15–1.8025e-14 mol total glutamate. This is arithmetic only. Do not allocate the total DFAA pool to glutamate or infer glutamine abundance from it.

### Orthophosphate

A Lake Zurich limnological summary reports orthophosphate at 1.6 µg P/L average (0.0–3.2 µg P/L range). Converting elemental phosphorus mass concentration to molar phosphate equivalents using 30.974 g/mol gives approximately 51.6 nM average and 0–103 nM range. Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC8001626/ (Table 1; DOI 10.3390/microorganisms9030549).

At 721 × 1.0 nL, a uniform 51.6 nM field would contain approximately 3.72e-14 mol orthophosphate; the reported 0–103 nM range corresponds to 0–7.43e-14 mol. These are derived candidate totals only. The source is a mesotrophic Lake Zurich summary, not a high-productivity M1 calibration, and does not establish a 721-patch distribution.

### Decision boundary

- Glucose: direct Lake Zurich dissolved-free-glucose observations around 4–10 nM in one sampling period; another Lake Zurich summary describes dissolved carbohydrates around 20 nM, not glucose-specific.
- Glutamate: individual amino acids around 10–25 nM in prior Lake Zurich context; glutamate is a major and spatially skewed DFAA, but no species-specific concentration is available in the accessible source.
- Orthophosphate: mean 51.6 nM with reported 0–103 nM range from the Lake Zurich limnological summary.

No concentration, spatial distribution, hotspot fraction or finite source quantity is approved by this evidence screen. The Lake Zurich reference is mesotrophic; the M1 profile is described as high-productivity lake-like. A deliberate profile decision is still required before materializing these fields. Source presence, transporter compatibility and usable flux remain separate questions.


### Additional glucose context for productive freshwater

Horňák & Pernthaler (2020) summarize prior freshwater studies as commonly observing dissolved free glucose around 5–20 nM, while their Lake Zurich samples measured 4–10 nM. This makes 4–20 nM a defensible **candidate evidence envelope** across the cited freshwater observations, not an M1-selected value. DOI: https://doi.org/10.1002/lno.11360.

At 1.0 nL per patch over 721 patches, a uniform 4–20 nM field would contain 2.884e-15–1.442e-14 mol glucose. The 5–50 nM range for individual free saccharides remains broader and is not glucose-specific. No field or spatial allocation is selected.


### High-productivity freshwater alternative: Lake Au

The Lake Au study is a closer trophic match to the project's “high-productivity lake-like” description than mesotrophic Lake Zurich. Lake Au is described as shallow (maximum depth 4.2 m), polymictic and eutrophic, and is connected to Lake Zurich by a short canal. During the study period, soluble reactive phosphorus (SRP) ranged from <0.03 to 6.6 µM and ammonium from 0.12 to 91 µM. The same study reports total dissolved free aldo-/ketohexoses <1–48 nM (mean 13 nM), but the method did not resolve glucose separately. Source: Meon & Jüttner (1999), DOI https://doi.org/10.3354/ame016281; full text https://www.int-res.com/articles/ame/16/a016p281.pdf.

Interpretation:
- The Lake Au SRP range is an operational phosphorus measurement, not chemically pure orthophosphate. SRP generally consists largely of orthophosphate but can include other reactive forms and colloidal material; do not copy it directly into an exact orthophosphate inventory without an explicit proxy decision.
- The Lake Au hexose result is a combined aldo-/ketohexose pool, not a glucose-specific concentration.
- The very broad SRP range may reflect temporal/depth variability and is not a 721-patch surface-water distribution.

This is a useful alternative environmental reference for a high-productivity M1 scenario, but it does not resolve exact glucose or orthophosphate species stocks. The already approved L-aspartate field remains unchanged and retains its Lake Zurich provenance. A future source-profile decision should state whether M1 is a Lake Zurich mesotrophic baseline, a Lake Au eutrophic baseline, or an explicitly mixed evidence scenario.


## 2026-12-10 source-profile comparison — Lake Zurich vs Lake Au

M1's qualitative "high-productivity lake-like" description does not by itself select a natural-water calibration site. The current source evidence must retain site and analyte specificity.

### Lake Au (eutrophic; Meon & Jüttner 1999)

Lake Au is a shallow, polymictic eutrophic lake connected to Lake Zurich. During the study period, soluble reactive phosphorus (SRP) ranged from below 0.03 to 6.6 µM, while dissolved aldo-/ketohexoses ranged from below 1 to 48 nM (mean 13 nM). The hexose assay reports a combined aldo-/ketohexose fraction, not glucose-specific concentration. SRP is an operational analytical fraction and must not be silently relabeled as chemically pure orthophosphate. The paper describes strong depth, mixing, resuspension and temporal variability; it does not justify a uniform 721-patch M1 field. DOI: https://doi.org/10.3354/ame016281.

The paper therefore improves trophic-context matching but does **not** close either a glucose-specific stock or a chemically resolved orthophosphate stock. Its total hexose and SRP values remain candidate environmental context only.

### Lake Zurich (mesotrophic; source-specific studies)

- Horňák & Pernthaler (2020) report dissolved free glucose around 4–10 nM in sampled Lake Zurich epilimnetic water (DOI: https://doi.org/10.1002/lno.11360). This is glucose-specific but from a mesotrophic setting.
- Horňák et al. (2016) report total dissolved free amino acids of 30–330 nM and identify glutamate among dominant contributors, but the accessible abstract does not provide an individual glutamate concentration (DOI: https://doi.org/10.1016/j.chroma.2016.02.045).
- The 2021 limnological summary's 1.6 µg P/L mean (0–3.2 µg P/L) is elemental-P reporting associated with orthophosphate context; conversion to phosphate-equivalent molarity is a derived comparison, not a directly measured chemical-species distribution (DOI: https://doi.org/10.3390/microorganisms9030549).

### Current source decision

No whole-environment calibration site is selected. Preserve the approved L-aspartate field's Lake Zurich provenance. Treat Lake Au's eutrophic chemistry as a comparative candidate, not a silent replacement or blend. Do not assign a glucose concentration from total hexoses, an orthophosphate concentration from SRP, or a glutamate concentration from total DFAA.

The immediate software task is catalog completeness and explicit per-patch field representation. Scientific stock selection remains a separate profile decision; unresolved source fields must remain unresolved and must not be populated with zero or guessed quantities.


## 2026-12-10 minimum M1 source-class ledger (Issue #88)

This is a classification of current commitments and gaps, not a new stock decision. "Unresolved" is an explicit state; it must not be converted to zero or a free/unlimited pool.

| Material / dependency | Source class for the first-profile ledger | Current state | Remaining closure |
|---|---|---|---|
| D-glucose | Finite environmental carbon/energy source (approved source direction) | Exact material identity already exists; no production M1 stock is populated | Site/profile concentration, patch allocation, finite total, D1 realizer/response law and ATP/redox accounting |
| L-aspartate | Finite environmental stock | Approved 2 nM background / 15 nM synthetic hotspots populated over 721 patches; total 2.196e-15 mol at 1.0 nL per patch | Transport/access remains disabled; do not infer usable flux |
| L-glutamine | Finite environmental candidate; ATP-coupled GlnPQ-like uptake direction approved | Exact identity exists; no production stock or transporter execution is enabled | Species-specific concentration, spatial allocation, GlnPQ-like profile realizer and ATP debit |
| L-glutamate | Finite environmental candidate and DapC substrate; internal synthesis remains a possible route, not selected here | Exact identity exists; no production environmental stock | Individual glutamate concentration, source/route choice, and avoid double-counting with glutamine-derived glutamate |
| Orthophosphate | Finite environmental source direction; ATP-dependent uptake strategy identified | Existing phosphate identity exists in the chemistry catalog; no M1 stock or transport realizer | Environmental concentration/speciation, patch allocation, finite amount and ATP-coupled uptake law |
| ATP / ADP / Pi | Founder-seeded finite T0 nucleotide/energy pools plus internally regenerated pools; split not numerically closed | Identities and reaction accounting exist; no production ATP stock or startup reserve is selected | Derive positive T0 ATP reserve from pre-first-D2 dependency graph; retain approved D1 direct ATP effect = 0 and D2 abstract net +2 ATP/glucose-equivalent |
| NADPH / NADP+ | Internally regenerated redox pool; finite T0 pool only if explicitly approved | Exact identities and oxPPP candidate chemistry exist; no production pool or yield selected | Close oxPPP route, finite redox reserve, glucose allocation and NADP(H) balance |
| Pyruvate | Internally produced central-carbon intermediate | Exact identity exists; no production inventory | Close glucose-to-pyruvate route, amount/flux and competition with other carbon sinks |
| Succinyl-CoA | Internally produced activated intermediate | Exact identity exists; no production inventory | Close precursor route, finite pool and CoA accounting |
| Water | Aqueous environmental solvent / finite patch aqueous phase | 1.0 nL aqueous volume per patch approved; water identity exists | Decide whether reaction-level water inventory is explicitly materialized or represented by the phase solvent contract; avoid double-counting |
| Mg2+ | Retained catalytic cofactor for LysC candidate | Exact identity exists; no selected occupancy or pool | Confirm profile cofactor contract, finite pool, binding/occupancy and renewal |
| PLP(2−) | Retained catalytic cofactor for DapC | Exact identity exists; no finite occupancy/pool | Declare occupancy convention, source/seed class, finite pool and regeneration/renewal |
| Zn2+ | Retained catalytic cofactor for DapE | Exact identity exists; no finite occupancy/pool | Declare mono-/dinuclear occupancy convention, source/seed class and renewal |
| CoA, 2-oxoglutarate, succinate | Reaction coproducts / reusable or accumulating residuals, not free initial stocks by default | Exact identities exist; owners/disposition are not fully closed | Explicit product owner, accumulation/reuse/sink and finite conservation |
| Dap intermediates / mDAP | Internally produced pathway intermediates and product | Exact identities and reaction definitions exist; full executable route is not closed | Close DapD/C/E/F operation, coproducts, cofactor effects, capacities and atomic transaction |

### Important implementation boundary

PR #89 supplies a general 721-patch material-field representation with exact material/version, quantity basis, source provenance and explicit Present / ExplicitlyAbsent / Unresolved patch states. PR #90 composes the existing Glm, glucose, DAP common-spine, oxPPP, succinylase and cofactor chemical identities into the caller-versioned M1 catalog.

Neither PR creates inventory. The catalog remains an identity registry, and the field representation remains a data model. Only the approved L-aspartate field is currently materialized by the production M1 world builder. All other candidate fields remain unpopulated until a source profile and finite budget are selected.

### T0 startup accounting guardrail

Do not add an arbitrary ATP seed or reverse-engineer gross glycolytic investment from the abstract D2 result. The positive T0 ATP reserve must be derived from the actual dependency graph needed before the first D2 transaction can complete. D1's approved direct ATP effect remains zero; D2's approved abstract net effect remains +2 ATP per glucose-equivalent. No extra gross ATP ledger is authorized by those two contracts.


### High-productivity eutrophic-lake dissolved amino-acid context

Jørgensen et al. (1983), studying two eutrophic Danish lakes, measured total dissolved free amino acids (DFAA) at a mean of 275 nM with peaks to 783 nM in Frederiksborg Slotsø, and a mean of 592 nM with a peak of 1,161 nM in Lake Mossø. The five most abundant DFAA included glutamic acid, serine, glycine, alanine and ornithine; the accessible abstract does not report an individual glutamate concentration. The observations also show strong diel variability and rapid turnover (mean pool turnover times 3.2 h and 39 h in the two lakes). Citation: Jørgensen, N.O.G., Søndergaard, M., Hansen, H.J., Bosselmann, S. & Riemann, B. (1983), *Hydrobiologia* 107:107–122.

This is a better trophic-context comparator than mesotrophic Lake Zurich for total DFAA availability, but it does not support a glutamate-specific stock or a static uniform M1 concentration. The total DFAA pool must not be assigned to L-glutamate or L-glutamine. Individual amino-acid composition and the short turnover times reinforce that concentration and bioavailable flux are distinct quantities.

A later study of four productive Swedish lakes found total DFAA values varying by lake/date (approximately 1.9–16.5 µg/L in the reported table), while arginine remained individually low; it likewise supports high productivity and strong community variability, not a glutamate-specific amount (Bertilsson et al. 2007, DOI: https://doi.org/10.1038/ismej.2007.64).

### Source-profile implication

Current evidence supports three separate levels, which must not be collapsed:
1. **M1 approved field:** the synthetic L-aspartate 2 nM / 15 nM field with Lake Zurich provenance remains unchanged.
2. **Eutrophic reference context:** Lake Au total hexoses/SRP and Danish-lake total DFAA measurements are useful high-productivity comparisons, but neither resolves all required molecular source species.
3. **Species-specific source fields:** glucose, glutamine, glutamate and orthophosphate each still require analyte-specific quantities/speciation and a chosen spatial scenario before production fields can be populated.

A source-specific synthetic M1 evidence scenario is a viable future choice if the user prefers not to bind all materials to one natural lake. Such a scenario must state its mixed-site provenance explicitly; it is not a single natural-water sample or a claim that all listed values co-occurred.


### Glucose-specific eutrophic freshwater evidence — Stocksee

Gocke, Dawson & Liebezeit (1981), *Marine Biology* 62:209–216, DOI 10.1007/BF00388184, directly measured dissolved free glucose in five aquatic biotopes. Their table reports 7.20 µg glucose-C/L for eutrophic Lake Stocksee. Converting carbon mass to glucose molarity (6 carbon atoms per glucose molecule) gives approximately **100 nM glucose**. The study also reports a microbiological (K_t + S_n) value of 1.11 µg glucose-C/L for that sample, about 15% of the chemical concentration; the authors discuss that chemically measured dissolved free glucose may include absorbed/complexed fractions that are not equivalently available to heterotrophs.

This is stronger trophic-context evidence for a glucose-specific eutrophic-lake stock than Lake Au's combined dissolved-hexose measurement. It is still one historical sample, not a representative M1 profile or an M1-founder uptake law. The paper found no simple correlation between glucose concentration and trophic character across its five biotopes.

At 100 nM uniformly over 721 × 1.0 nL patches, the arithmetic total would be 7.21e-14 mol. This is a candidate scenario total only; no spatial distribution or production concentration is selected. Environmental glucose stock and biologically accessible glucose remain separate quantities.


### Orthophosphate evidence correction — dissolved bioavailable Pi is not SRP

Hudson, Taylor & Schindler (2000), *Nature* 406:54–56, DOI 10.1038/35017531, used a steady-state radiobioassay across 56 North American lakes. The reported dissolved phosphate range was 27–885 pM (mean 174 pM), approximately 2–3 orders of magnitude below conventional soluble-reactive-phosphorus (SRP) estimates. The authors found phosphate increased with total phosphorus, but its fraction of total phosphorus decreased from oligotrophic to eutrophic lakes. A contemporaneous News & Views summary by Karl (2000) reports the same 27–885 pM range and mean.

This changes the interpretation of prior candidates:
- The Lake Zurich 1.6 µg P/L mean (converted to ~51.6 nM phosphate-equivalents) is an elemental-P mass conversion, **not a direct orthophosphate measurement**. It must not be used as the M1 orthophosphate source concentration.
- Lake Au SRP <0.03–6.6 µM is an operational analytical fraction, not the same as steady-state bioavailable Pi; conventional SRP may substantially overestimate ambient free phosphate.
- The 27–885 pM range is a cross-lake evidence envelope, not a eutrophic-only or M1-specific concentration. It cannot be assigned directly to the M1 founder without profile matching and transport evidence.

**D6 decision:** orthophosphate source quantity remains unresolved. Do not materialize a 51.6 nM or SRP-derived field. The current chemistry catalog's phosphate identity (HPO4²⁻ form) is a chemical definition only; at pH 7.2, species distribution and transporter substrate compatibility still require explicit treatment. Environmental phosphate amount, biological availability and uptake flux remain separate.


## Catalog scope correction — 2026-12-10

PR #90 assembles the existing production chemistry definitions into a caller-versioned M1 catalog. The word "complete" must not be used for the entire D6 or peptidoglycan precursor set. The catalog currently covers the chemistry modules already represented in code: Glm, glucose phosphorylation, oxPPP, DAP common spine, the mDAP succinylase route and selected retained-cofactor identities.

The following D6/PG identities remain absent from the production catalog or not profile-ready, despite candidate records in the research register:
- PEP and the exact ionic/protonation species required by MurA;
- UDP-GlcNAc-enolpyruvate and UDP-MurNAc with profile-compatible aqueous species;
- L-Ala, D-Glu, D-Ala and D-Ala-D-Ala in the selected MurC–MurF reaction convention;
- UDP-MurNAc-L-Ala, UDP-MurNAc-dipeptide, UDP-MurNAc-tripeptide and UDP-MurNAc-pentapeptide;
- undecaprenyl phosphate/carrier, lipid I and lipid II in the selected mDAP envelope topology;
- carrier recycling, translocation and assembly products/coproducts.

The M1-PG identity register has candidate PubChem records for several of these, but parent formulas and named structures are not sufficient: exact charge/speciation, stereochemistry, formula, evidence, and reaction-balanced ionic convention must be independently pinned before runtime admission. The selected mDAP chemotype is approved; the complete PG precursor and envelope route is not.

**Decision:** PR #90 closes composition of existing production identities, not BCC141 Gate 1 for all D6. The next D6 catalog increment must be source-backed MurA/B and MurC–MurF participants, with one consistent pH/speciation convention and formula/charge balance, before any reaction execution.


## D6 / membrane precursor source-class coverage — 2026-12-10

The environmental source ledger alone is not the complete finite-input budget. BCC6 and BCC141 require the following additional internal pools and pathway dependencies. These are source-class assignments and gaps, not claims that their routes or quantities are closed.

| Dependency family | Source class / owner | Current closure |
|---|---|---|
| Fructose-6-phosphate and central carbon intermediates | Internal production candidate from glucose metabolism; organism-owned | GlmS identity exists; D1/D2 executable carbon/energy route and finite precursor allocation remain open |
| PEP | Internal central-carbon intermediate | MurA input identity/speciation and supply route not closed |
| Acetyl-CoA / malonyl-CoA / CoA | Internal metabolic pools and reaction cofactor/coproduct states | GlmU and membrane precursor dependencies identified; finite pools, regeneration and coproduct ownership not closed |
| UTP / GTP / CTP | Founder-seeded finite nucleotide pools plus internal regeneration candidates | UTP is a GlmU substrate; nucleotide species/quantities and regeneration routes not selected |
| NADPH / NADP+ | Finite redox cofactor pool plus internal oxPPP regeneration candidate | OxPPP identities exist; route, yield, pool size and competing biosynthetic allocation remain open |
| UDP-GlcNAc / UDP-MurNAc / UDP-MurNAc-pentapeptide | Internal synthesis products, or explicit finite T0 seed if the profile chooses that alternative | Glm participant identities exist; MurA/B and MurC–F production species and route are incomplete |
| L-Ala / D-Ala / D-Ala-D-Ala / D-Glu | Finite environmental amino-acid inputs and/or internal stereochemical conversions | Aggregate founder demand is symbolic; racemases, Ddl, sources and quantitative routes are not selected |
| mDAP | Internal DapD–DapF succinylase-pathway product in the approved chemotype | Existing Dap route identities/balances are partial; precursor source, complete executable route and MurE context remain open |
| Undecaprenyl phosphate, lipid I and lipid II | Retained membrane carrier plus internally synthesized carrier-loaded intermediates | Exact profile-ready carrier identity, MraY/MurG route, recycling and translocation remain open |
| Fatty acids, glycerol-phosphate and phospholipid headgroups | Internally produced membrane precursors from finite carbon, phosphate and reducing equivalents | Selected coherent membrane synthesis/insertion route remains open |
| Mg2+, PLP and Zn2+ | Retained catalytic cofactors with finite occupancy/pool ownership | Candidate identities exist; quantities, binding/occupancy, renewal and route-specific metal choice remain open |
| Nitrogen and sulfur acquisition | Environmental source or internally synthesized pool, profile-specific | BCC6 requires N/P/S and amino-acid acquisition; no complete source recipe or finite nitrogen/sulfur budget is selected |
| Water / proton equivalents | Aqueous solvent and reaction-specific chemical species | 1.0 nL aqueous phase is approved; reaction water/proton stoichiometry still follows each exact ionic reaction convention |
| Reaction coproducts and reusable carriers | Explicit product/residual owner, not free initial stock by default | ADP, Pi, NADP+, CoA, 2-oxoglutarate, succinate, diphosphate and carrier states need disposition/renewal in their owning routes |

### Scope and implementation boundary

The M1 production catalog now includes current chemistry components from Glm, glucose phosphorylation, oxPPP, DAP common spine, mDAP succinylase and cofactor candidates. It does not yet include all MurA/B, MurC–F, MraY/MurG, carrier, lipid I/II, membrane assembly or D8 remodeling species. Candidate parent records in the identity register remain non-executable until exact ionic/protonation convention, stereochemistry, formula/charge balance and profile ownership are pinned.

**Do not expand this into a molecule-by-molecule inventory of all possible cell chemistry.** The M1 manifest should cover only dependencies of the selected FM/D1–D8 route and its first feasible maintenance target. Unselected branches, universal amino-acid recipes, genome replication, D9/D10 and unrelated metabolic modes remain outside the minimum.
