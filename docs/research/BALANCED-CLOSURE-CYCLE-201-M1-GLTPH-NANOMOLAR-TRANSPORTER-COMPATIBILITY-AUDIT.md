# BCC201 — M1 nanomolar L-aspartate transporter compatibility audit

**Date:** 2026-12-10  
**Status:** Nanomolar-affinity candidate identified; no profile-compatible execution-ready transporter established  
**Scope:** Compare the strongest newly found candidate against the approved M1 environment and first-profile decisions. This is an evidence audit, not a transporter selection or model change.

## 1. M1 constraints that a transporter must satisfy

- External L-aspartate remains the approved finite field: 2 nM background and 15 nM hotspot patches.
- Temperature is 20 °C, pH 7.2, pressure 101.325 kPa.
- The world is finite and closed. No hidden replenishment or intracellular stock is introduced.
- The first profile is a generalized prokaryotic configuration with mDAP-based peptidoglycan chemistry. BCC145 explicitly does not select a named species or a particular envelope architecture.
- BCC130 selects an L. lactis-supported GlnPQ-like uptake direction for glutamine/glutamate source strategy, but does not select L. lactis as the organism species or establish AcaP as a founder capability.
- No external or intracellular sodium concentration/gradient has been approved as part of the initial M1 environment. A pH value does not imply a sodium motive force.

## 2. Strongest concentration match: GltPh from Pyrococcus horikoshii

Ryan, Compton and Mindell (2009) characterized purified GltPh reconstituted into liposomes. Under an inward Na+ gradient, the initial L-aspartate uptake rate followed a fitted response with:
- apparent Km = 120 ± 30 nM;
- Vmax = 3.7 ± 0.3 nmol mg protein−1 min−1;
- Hill coefficient = 1.0 ± 0.1.

The study identifies GltPh as highly selective for aspartate and shows transport coupled to at least two Na+ ions per aspartate. H+ and K+ are not coupled to the transport step. The assay used 100 mM external NaCl, an inwardly directed Na+ gradient, pH 7.5, and 30 °C for the principal transport conditions. In separate sodium-dependence measurements, the apparent Na+ Km was 2.2 ± 0.5 mM at 30 °C (and 3.4 ± 0.4 mM at 40 °C); these are sodium-response measurements, not aspartate Km values. (Ryan et al., 2009, JBC 284:17540–17548, DOI 10.1074/jbc.M109.005926; PMCID PMC2719393: https://pmc.ncbi.nlm.nih.gov/articles/PMC2719393/)

This is the first direct transporter kinetic evidence found in this audit whose apparent Km is in the same nanomolar order as the M1 field. Under the reported assay conditions, the fitted Michaelis-Menten fraction of Vmax would be approximately:
- 1.6% at 2 nM (using Km 120 nM);
- 11.1% at 15 nM (using Km 120 nM).

These fractions are arithmetic illustrations of the published fitted curve, not predicted M1 uptake rates. They cannot be converted into a founder flux without transporter abundance, compatible membrane context, actual ion gradients, and temperature-specific capacity.

### Why GltPh is not yet M1-compatible

1. **Ion gradient not established.** GltPh requires an inward Na+ gradient and couples at least two Na+ ions to each aspartate. The experiment's external 100 mM NaCl is not a universal environmental requirement, but it is the tested condition; neither external sodium concentration nor an intracellular sodium gradient exists in the approved M1 initial conditions. Adding sodium or a sodium-pumping mechanism would be a separate model decision and would require finite ion accounting.
2. **Temperature mismatch.** The source organism, *Pyrococcus horikoshii*, is a hyperthermophilic archaeon with a physiological temperature above 90 °C. The paper reports minimal GltPh uptake at the low end of its measured 0–40 °C range, with activity rising roughly linearly between 20 and 40 °C and Q10 ≈ 3.7. Its 120 nM Km and Vmax were measured under the principal 30 °C assay conditions, not demonstrated as an execution-ready 20 °C M1 response law.
3. **Profile/lineage mismatch.** The first M1 profile is intentionally not assigned to *P. horikoshii*. BCC145 selects mDAP-based PG chemistry but explicitly does not choose a named organism. A transporter from a hyperthermophilic archaeon cannot be silently inserted into the current generic prokaryotic founder profile.
4. **Membrane context and abundance unresolved.** The paper used purified protein reconstituted into artificial liposomes. It does not establish the amount, localization, expression, membrane compatibility, or in-cell capacity of GltPh in the M1 founder.
5. **Transport energy route unresolved.** At least two Na+ ions enter per aspartate. The M1 founder would need a finite, explicit source of the sodium electrochemical gradient and a mechanism/cost to maintain it. No ATP-per-extent coefficient or pump capability is provided by the aspartate transporter study.

**Disposition:** GltPh is a useful nanomolar-kinetics research reference, not an approved M1 realizer. Do not add it to the M1 profile, enable D4 uptake, or infer sodium/ATP costs from the substrate Km.

## 3. Additional mesophilic lead to investigate: Streptomyces hydrogenans system I

Ring et al. (1977) reported two saturable L-aspartate transport components in *Streptomyces hydrogenans* at pH 6.5. Their system I is described as high-affinity and prefers anionic L-aspartate/L-glutamate; uptake against a concentration gradient is inhibited by proton conductors. This is potentially more relevant to a mesophilic bacterial profile than hyperthermophilic GltPh. However, its ion coupling is not a simple, established proton-symport law. The 1977 uptake study reports inhibition by proton conductors, but an earlier 1976 study found that extracellular K+ increased apparent aspartate affinity about threefold, with Rb+ and K+ stimulating uptake while Na+ inhibited it; the authors suggested K+ binding/cotransport. A 1983 follow-up describes anion uptake accompanied by a short membrane hyperpolarization followed by secondary K+ influx. These results establish a potassium/membrane-potential interaction but do not provide a validated stoichiometry or energy law. The accessible 1977 abstract does not expose the system-I aspartate Km/Vmax, the transporter gene/protein identity is not pinned, and no exact strain, 20 °C kinetics, or expression/capacity data are available. The pH optimum reported is 6.5, not the M1 pH 7.2. Treat it as a research lead only; do not infer a nanomolar Km or assume PMF-only coupling.

Evidence: Ring et al. (1977), *Journal of General Microbiology* 103:307–317, DOI 10.1099/00221287-103-2-307; https://pubmed.ncbi.nlm.nih.gov/23409/. Ring, Grimm and Schwarz (1976), *Arzneimittel-Forschung* 26:1195–1201, PMID 989415; https://dbpop1.popline.org/node/104289. Fritsch and Gross (1983), *Zeitschrift für Naturforschung C* 38:617–620, PMID 6138907; https://pubmed.ncbi.nlm.nih.gov/6138907/.

A separate 1983 *S. hydrogenans* study reports a high-affinity glutamate transport carrier (apparent Km 0.081 μM) and L-aspartate as a competitive inhibitor (Ki 0.164 μM). That is evidence of high-affinity interaction with aspartate, not proof that the glutamate carrier transports aspartate. It must not be used as an L-aspartate transport Km. See DOI 10.1515/znc-1983-7-820.

## 4. Other candidates and why they do not close the gate

| Candidate | Organism / evidence | Reported L-aspartate result | M1 assessment |
|---|---|---|---|
| AcaP (YlcA) | *Lactococcus lactis*; whole-cell uptake and deletion evidence | Uptake assay at 2.2 μM; no execution-ready Km/response law at 2–15 nM | More relevant to the selected lactic-acid-bacteria source strategy, but insufficient concentration-range kinetics |
| GltT | *Bacillus subtilis*; whole-cell uptake | Km 41 ± 9 μM; kinetic series 2–100 μM | Mesophilic bacterial precedent, but far too low affinity for the M1 nM field |
| YveA | *Bacillus subtilis*; whole-cell uptake | Apparent Km 25 ± 3 μM; assay at 20 μM | Proton-motive-force driven; concentration mismatch remains large |
| AatJ/AatJQMP | *Pseudomonas putida*; binding protein and ABC uptake system | AatJ affinity constant about 1.5 μM for L-aspartate | Gram-negative periplasmic/ABC architecture and micromolar binding; not selected for M1 |
| GltIJKL | *Escherichia coli* K-12; glutamate/aspartate ABC importer | GltI binding protein Kd 1.2 μM for aspartate in the classic binding study | Binding affinity is not a transport Km; micromolar affinity and Gram-negative periplasmic context do not close M1 |
| DcuA | *Escherichia coli* | Km 43.3 μM | Much too low affinity; alternative dicarboxylate/nitrogen shuttle context |
| *Streptomyces hydrogenans* system I | Mesophilic actinomycete; historical whole-cell kinetics | Described as high-affinity anionic L-aspartate uptake at pH 6.5; numerical Km/Vmax not exposed in accessible abstract | Worth retrieving/identifying; K+ and membrane-potential coupling unresolved, no numeric Asp Km, and no molecular realizer identity |

Sources:
- AcaP: Trip et al. (2013), J Bacteriol, DOI 10.1128/JB.01948-12; https://pmc.ncbi.nlm.nih.gov/articles/PMC3553839/
- GltT: Klewing et al. (2015), Appl Environ Microbiol, DOI 10.1128/AEM.02797-14; https://pmc.ncbi.nlm.nih.gov/articles/PMC4272716/
- YveA: Lorca et al. (2003), J Bacteriol, DOI 10.1128/JB.185.10.3218-3222.2003; https://pmc.ncbi.nlm.nih.gov/articles/PMC154055/
- AatJ: AatJ/AatJQMP characterization in *Pseudomonas putida* KT2440, summarized in https://pmc.ncbi.nlm.nih.gov/articles/PMC7962211/
- GltI: Willis and Furlong (1975), J Biol Chem 250:2574–2580, PMID 1091635; https://pubmed.ncbi.nlm.nih.gov/1091635/
- DcuA: https://onlinelibrary.wiley.com/doi/10.1111/mmi.14074

Binding Kd, transport Km, and whole-cell initial-rate measurements are distinct observables. They must not be treated as interchangeable. In particular, the GltI binding-protein Kd is not an ABC transporter's measured whole-cell uptake Km.

## 5. Decision

**No transporter is currently approved for M1 L-aspartate uptake.** GltPh is the strongest concentration-range lead but fails the current profile/environment compatibility gate. AcaP remains the more relevant lineage lead but lacks kinetic evidence at the M1 nM range.

Keep the 2 nM / 15 nM field, 20 °C, pH 7.2 and closed-world boundary unchanged. Keep D4 acquisition disabled for this substrate. The engine may continue to calculate finite source matches and unmet demand, but the founder must not acquire L-aspartate until a profile-owned transporter capability is evidence-complete.

## 6. Next evidence task

The highest-value next research increment is not to tune a rate. It is to find either:
1. a transporter already compatible with a mesophilic, mDAP-bearing prokaryotic profile and measured at 2–15 nM L-aspartate (including retrieval and molecular identification of the *S. hydrogenans* system-I lead); or
2. an experimentally characterized high-affinity transporter that can be explicitly selected as part of a revised named-founder profile, with measured activity at 20 °C and a fully specified finite sodium/PMF/ATP maintenance route.

If neither exists, preserve the scientifically honest outcome: environmental L-aspartate is present but inaccessible to this founder at T0. The source inventory remains finite and visible; no artificial uptake is granted.


**Retrieval limitation:** The publisher and PubMed records expose the 1977 *S. hydrogenans* abstract and bibliographic details, but the full numerical system-I aspartate kinetic table was not accessible in this review. No value is reconstructed from figures or inferred from the qualitative “high-affinity” label. This remains a concrete literature-retrieval task before the lead can be evaluated quantitatively.


## BCC202 — *Streptomyces hydrogenans* ion-coupling refinement

The 1976 and 1983 follow-up studies add an important constraint to the 1977 high-affinity system-I lead. At neutral pH, K+ and Rb+ stimulated L-aspartate uptake while Na+ inhibited it; extracellular K+ increased apparent affinity by about threefold, and the authors suggested K+ binding/cotransport (Ring et al., 1976; PMID 989415). Fritsch and Gross (1983; PMID 6138907) describe anion transport accompanied by transient membrane hyperpolarization and a secondary K+ influx. Combined with proton-conductor sensitivity in the 1977 study, this points to coupled electrical/ion effects, but does not establish a simple H+ symport stoichiometry or a quantitative K+/aspartate transport law. M1 has no approved extracellular K+/Na+ concentrations, gradients, or ion-pump maintenance budget. Do not encode this transporter as PMF-only or authorize D4. Numeric system-I L-aspartate Km/Vmax and molecular transporter identity remain open.


## 6. Follow-up bacterial transporter screen — 2026-12-10

A broader follow-up search for mesophilic bacterial alternatives did not identify a new transporter that closes the approved 2–15 nM M1 field. Several well-characterized candidates have direct L-aspartate uptake evidence, but their measured apparent Km values are in the micromolar range:

| Candidate | Direct L-aspartate evidence | M1 comparison | Disposition |
|---|---|---|---|
| *Bacillus subtilis* YveA | Apparent Km 25 ± 3 µM; Vmax 1.1 ± 0.1 nmol min−1 mg dry weight−1; uptake blocked by protonophores; evidence supports H+ symport | Km is ~1,667× the 15 nM hotspot and ~12,500× the 2 nM background | Real transporter and measured kinetics, but concentration mismatch; lineage/profile not selected |
| *B. subtilis* GltT | Apparent Km 41 ± 9 µM; Vmax 60 ± 6 nmol min−1 mg protein−1; measured over 2–100 µM | Km is ~2,733× hotspot and ~20,500× background | Real transporter, but no M1-range kinetic validation |
| *Escherichia coli* DcuA | Apparent Km 43.3 µM for L-aspartate; 844 µM for succinate; supports L-aspartate/C4-dicarboxylate antiport and nitrogen acquisition | Km is ~2,887× hotspot and ~21,650× background | Real transporter but micromolar affinity and requires a compatible exchange substrate/context |
| Thin wastewater biofilm system I | Apparent Kt 4.3–4.6 µM; proton-motive-force-coupled high-affinity component | Kt is ~287–307× hotspot and ~2,150–2,300× background | Mixed-community observation, not a molecularly identified M1 realizer |

The numerical ratios compare published apparent kinetic constants with the external scenario concentrations; they do not predict in vivo uptake rates. Kt/Km values, binding Kd values and whole-cell incorporation assays are not interchangeable.

**Sources**
- Lorca, Winnen & Saier (2003), “Identification of the L-aspartate transporter in *Bacillus subtilis*,” *J Bacteriol* 185:3218–3222, DOI 10.1128/JB.185.10.3218-3222.2003; PMCID PMC154055. Reports YveA apparent Km 25 ± 3 µM, Vmax 1.1 ± 0.1 nmol min−1 mg dry weight−1, and proton-motive-force dependence.
- Klewing et al. (2015), “Uptake of amino acids and their metabolic conversion into the compatible solute proline confers osmoprotection to *Bacillus subtilis*,” *Appl Environ Microbiol*, DOI 10.1128/AEM.02797-14. Reports GltT L-aspartate Km 41 ± 9 µM and Vmax 60 ± 6 nmol min−1 mg protein−1, with kinetic measurements over 2–100 µM.
- Strecker et al. (2018), “DcuA of aerobically grown *Escherichia coli* serves as a nitrogen shuttle (L-aspartate/fumarate) for nitrogen uptake,” *Mol Microbiol* 109:801–811, DOI 10.1111/mmi.14074. Reports DcuA L-aspartate Km 43.3 µM and succinate Km 844 µM; DcuA can mediate L-aspartate/C4-dicarboxylate exchange.
- Eighmy & Bishop (1984), “Multiplicity of aspartate transport in thin wastewater biofilms,” *Appl Environ Microbiol* 48:1151–1158, DOI 10.1128/AEM.48.6.1151-1158.1984. Reports a high-affinity low-capacity biofilm system with apparent Kt 4.3–4.6 µM and proton-motive-force coupling; no molecular transporter identity is established.

### Updated D4 disposition

No newly screened mesophilic bacterial candidate closes the M1 nanomolar concentration gap. YveA and GltT establish useful real transporter alternatives but their measured kinetics are micromolar. DcuA is an exchange transporter with a substantial succinate dependency. The wastewater biofilm result is a mixed-community functional observation, not a profile-owned molecular realizer.

The *Streptomyces hydrogenans* system-I lead remains the only current mesophilic candidate in this research set described as high-affinity for anionic L-aspartate without a numerical value exposed in the accessible primary abstract. Its quantitative Km/Vmax and molecular identity still need retrieval. Do not infer either from the word “high-affinity.”

**Decision unchanged:** no D4 aspartate transporter is approved. Preserve the 2 nM / 15 nM field, finite stock, and 20 °C/pH 7.2 conditions. The correct state is finite external material with unproven/inaccessible founder uptake, not zero stock and not an invented transport rate.


## 7. Natural freshwater community uptake context — 2026-12-10

Salcher, Posch & Pernthaler (2013) examined an oligomesotrophic prealpine Lake Zurich community using MAR-FISH with radiolabeled substrates. Each tracer was added at 10 nM final concentration for 2-hour incubations. Bulk incorporation was measured for L-aspartate, glucose, glutamate and glutamine, and multiple natural lineages showed uptake preferences: LD12 Alphaproteobacteria preferentially incorporated glutamine/glutamate; other populations incorporated glucose and/or aspartate. This demonstrates that natural freshwater communities can acquire these compounds under 10 nM tracer-incubation conditions. It does **not** establish ambient concentrations, a specific transporter, a profile-owned capability, or an uptake kinetic law for the synthetic M1 founder. The paper's table reports tracer addition and bulk incorporation rates, not transporter Km/Vmax.

The study's LMW-substrate uptake is useful ecological context for the source strategy but cannot be used as a production D4 realizer. It sampled an oligomesotrophic lake and community assemblage, not the selected M1 organism. DOI: https://doi.org/10.1038/ismej.2012.162.

### Streptomyces system-I pH boundary

The 1977 *S. hydrogenans* paper resolves a high-affinity anionic L-aspartate/L-glutamate system-I component at pH 6.5, with proton-conductor sensitivity. The M1 reference profile is pH 7.2. The primary abstract does not expose numeric system-I Km/Vmax, and no molecular transporter identity or quantitative proton-coupling stoichiometry has been established. Thus the system-I lead is not yet execution-ready even before considering the pH mismatch.

**D4 decision unchanged:** the environmental L-aspartate stock is finite and present; uptake remains inaccessible to the current founder until a profile-compatible realizer, quantitative response law and energetic/ion effect are supported.
