# M1 Catalytic Kinetics Evidence Audit

**Audit date:** 2026-12-11  
**Scope:** The eleven enzyme capabilities now mapped to the Glm and mDAP precursor transformations.  
**Target environment:** 20 °C, pH 7.2.  
**Purpose:** Determine what can be parameterized from published enzyme evidence without inventing rates or assuming that 37 °C assay values apply unchanged at 20 °C.

## Executive result

The enzyme-to-reaction identities are now mapped, but **the engine still does not calculate enzyme flux**. `TransformationKineticSpecification::EvidenceBoundExtent` means a caller supplies a snapshot-bound reaction extent. It is not a catalytic rate law. A dedicated, mechanism-aware rate evaluator is still required.

Published kinetic data exist for several of the mapped enzymes, but most measurements were made at 25–37 °C and pH values around 7–9. They are not direct measurements at the M1 environment's 20 °C and pH 7.2. Where temperature dependence is not reported, do not apply a guessed Q10 or Arrhenius correction. Retain the measured condition and uncertainty as evidence metadata, and leave the M1-condition rate unresolved until a defensible correction is available.

## Evidence found

| Enzyme / capability | Published evidence found | Assay conditions / caveats | M1 disposition |
|---|---|---|---|
| GlmS | E. coli GlmS reported kcat ≈16.9 s⁻¹; Km ≈0.5 mM for fructose-6-phosphate and ≈0.11 mM for glutamine in the 2014 dataset. | pH 7.2, 37 °C. Values surfaced through a curated kinetic-data record; primary paper DOI 10.1016/j.ab.2014.04.033. | Useful reference point, not a 20 °C rate. Preserve both substrate dependencies. |
| GlmM | Wild-type E. coli GlmM kcat ≈474 min⁻¹ (≈7.9 s⁻¹); Km ≈0.05 mM for GlcN-6-P and ≈0.08 mM for GlcN-1,6-diP. | pH 8, 37 °C. Mechanism is ping-pong bi-bi. GlmM must be phosphorylated; GlcN-1,6-diP is a catalytic activator/phosphate donor. | **Important missing pathway state:** the current net GlmM transformation does not represent the GlcN-1,6-diP activation/phosphorylation cycle. Do not treat it as a simple one-substrate Michaelis–Menten step. |
| GlmU acetyltransferase | Wild-type E. coli GlmU kcat ≈1,500 s⁻¹; Km ≈0.15 mM for GlcN-1-P and ≈0.6 mM for acetyl-CoA. | pH 7.2 buffer; assays at 37 °C. Activity is sensitive to reducing conditions and purification/tag context. | Use the untagged wild-type preparation as a reference; do not merge its acetyltransferase and uridyltransferase kinetics. |
| GlmU uridyltransferase | Wild-type E. coli GlmU kcat ≈350 s⁻¹ in the same study. | 37 °C; the cited table does not provide a complete matched Km set for this activity. Earlier studies reported lower turnover values. | Rate evidence is incomplete; keep the second GlmU domain as a separate catalytic activity. |
| LysC | E. coli aspartokinase III records include Km ≈0.32 mM for aspartate and ≈0.98 mM for ATP. | pH 7.5, 37 °C in the integrated threonine-pathway data. A matched kcat was not available in the retrieved record. Lysine feedback regulation also matters. | Substrate-affinity evidence only; do not infer a complete rate law. |
| Asd | E. coli aspartate-semialdehyde dehydrogenase records include kcat ≈610 s⁻¹ and Km ≈0.17 mM for aspartate-semialdehyde; NADP⁺ Km ≈0.19 mM. | pH 8.6, 25 °C in the cited dataset. The enzyme's cofactor preference and multi-substrate mechanism matter. | Better temperature proximity than 37 °C data, but pH differs and the complete co-substrate mechanism must be represented. |
| DapA | Kinetic data exist for E. coli dihydrodipicolinate synthase, but the retrieved source did not provide a sufficiently verified, complete kcat/Km set for direct M1 use. | Two-substrate reaction: aspartate semialdehyde and pyruvate. | Keep unresolved pending primary-source verification of both substrate parameters and assay conditions. |
| DapB | Kinetic characterization of E. coli dihydrodipicolinate reductase confirms an ordered mechanism in which reduced nucleotide binds before the dihydrodipicolinate substrate. | NADH was reported as about twice as effective as NADPH in that study, while the current pathway definition selects NADPH. | This is a consequential cofactor-choice issue. Reconcile the profile's NADPH route with the primary kinetic evidence before assigning a rate. |
| DapD | E. coli DapD records report kcat ≈2,600 min⁻¹ (≈43.3 s⁻¹), Km ≈15 μM for succinyl-CoA and ≈22 μM for tetrahydrodipicolinate. | pH 7.4; temperature not stated in the retrieved record. | Useful affinity/turnover reference, but no 20 °C correction can be inferred from the record. |
| DapC | E. coli DapC has reported kcat ≈86 ± 5 s⁻¹ and Km ≈0.18 ± 0.04 mM for the succinyl-keto substrate; glutamate Km ≈1.2 mM. | PLP-dependent aminotransferase; assay used a coupled glutamate-dehydrogenase readout. Full assay temperature/pH needs primary-source extraction. | Preserve both substrates and retained PLP; do not reduce to a one-substrate rate. |
| DapE | E. coli DapE records report Km ≈0.40–0.41 mM for N-succinyl-LL-DAP and kcat ≈266 s⁻¹. | pH 7.0, 37 °C; Zn²⁺-dependent metalloenzyme. Metal occupancy affects activity. | Existing retained Zn²⁺ participant is necessary but not sufficient; active metal occupancy must be represented in the rate model. |
| DapF | E. coli DapF data summarized from Hor et al. (2013): Km ≈124 μM and kcat ≈104 s⁻¹ for LL-DAP. | The retrieved summary does not expose the original assay temperature/pH. | Do not treat the secondary summary as a complete assay record; retrieve the primary paper before calibration. |

## DapB cofactor evidence: reconciled interpretation

The earlier cofactor warning needs a narrower conclusion. The 1995 E. coli primary study reports an ordered mechanism and says NADH is about twice as effective as NADPH by relative V/K. A later 2016 study of recombinant His-tagged E. coli DHDPR reports that both NADH and NADPH are accepted and describes similar kinetic properties; its reported DHDP Km and coupled-assay context do not provide a complete matched rate law for both reduced nucleotides.

The profile's NADPH route is therefore still a valid candidate and does not need to be replaced on this evidence alone. The model must not imply NADPH exclusivity, and the kinetic evaluator should preserve the ordered binding requirement and exact nucleotide identity. A future profile decision may select NADPH, NADH, or a competing-pool model only when the corresponding substrate pools and kinetic evidence are explicitly represented.

Sources:
- Reddy, Sacchettini & Blanchard (1995), DOI 10.1021/bi00011a002.
- Trigoso et al. (2016), DOI 10.1371/journal.pone.0146525.

## GlmM activation: refined primary-source finding

The GlmM gap is more specific than a missing Michaelis constant:

- The 1999 primary kinetic study identifies a classical ping-pong bi-bi mechanism. GlcN-1,6-diphosphate is both the first product and the second substrate in the two half-reactions; the enzyme cycles between phosphorylated and dephosphorylated forms.
- The 2000 primary study shows that purified E. coli GlmM can autophosphorylate in vitro from ATP, with a divalent cation required, and identifies Ser102 as the phosphorylation site.
- Crucially, that 2000 study states that the source of the enzyme's initial phosphorylation **in vivo was not known**. The in-vitro ATP result is not sufficient evidence to declare an ATP-driven activation route in the M1 cell.

Therefore the next GlmM implementation must keep three things distinct: (1) the enzyme's phospho-state, (2) the GlcN-1,6-diphosphate intermediate/substrate participating in the ping-pong cycle, and (3) the unresolved biological source of initial enzyme phosphorylation. Do not simply add GlcN-1,6-diphosphate as an ordinary consumed pathway input, and do not silently make ATP autophosphorylation the in-vivo activation route.

A PubChem record exists for glucosamine 1,6-diphosphate (CID 129662371; formula C6H15NO11P2), but this audit has not established a sufficiently curated, pH-7.2 ionic species identity for the run-pinned material catalog. The existing pathway catalog should not receive a guessed formal charge or a synthetic ChEBI identifier. Resolve the exact chemical identity/speciation before admitting it as a material definition.

Primary sources:
- Jolly et al., 1999, *Reaction mechanism of phosphoglucosamine mutase from E. coli*, DOI 10.1046/j.1432-1327.1999.00373.x.
- Jolly et al., 2000, *Autophosphorylation of phosphoglucosamine mutase from E. coli*, DOI 10.1128/JB.182.5.1280-1285.2000.

## Cross-cutting modelling requirements

1. **Temperature correction:** the M1 environment is 20 °C. A 37 °C kcat is not a 20 °C kcat. Use an experimentally supported activation energy or temperature series for the same enzyme; otherwise preserve the rate as unresolved at M1 temperature.
2. **pH correction:** measured optima and assay pH vary. A pH 8–9 assay value cannot be silently applied at pH 7.2. Use an evidence-supported pH response curve or retain uncertainty.
3. **Multi-substrate mechanisms:** GlmS, GlmU, LysC, Asd, DapC and DapB require more than a single-substrate saturation term. GlmM specifically uses a ping-pong bi-bi mechanism and an activating sugar diphosphate.
4. **Cofactor occupancy:** PLP for DapC, Zn²⁺ for DapE, Mg²⁺ for LysC, and the appropriate redox nucleotide for Asd/DapB must be available and, where relevant, bound to the active enzyme.
5. **Enzyme abundance:** current capability expression stores relative abundance, not an absolute number of active enzyme molecules or active-site concentration. kcat alone therefore cannot produce a cell-level flux. The profile/organism needs an evidence-bounded enzyme-copy or active-site abundance representation.
6. **Regulation:** LysC is feedback-regulated by lysine; GlmU is product-inhibited; other enzymes may have substrate/product or allosteric regulation. Ignoring regulation must be an explicit coarse-graining choice, not an accidental omission.
7. **Flux is not just chemistry:** reaction extent must be bounded by all substrates, cofactor states, enzyme abundance, temperature, pH, and the pathway's shared intermediate ownership. The existing transformation accounting should remain the authority for material movement and conservation.

## Recommended implementation order

1. **Completed foundation:** the typed catalytic kinetic-evidence contract now distinguishes mechanism classes and retains exact substrate identities, kinetic parameter evidence, and assay-condition provenance. It remains separate from `TransformationKineticSpecification::EvidenceBoundExtent`.
2. Represent GlmM's enzyme phosphorylation state and its GlcN-1,6-diphosphate ping-pong intermediate separately. Keep the in-vivo initial phosphorylation source unresolved until supported by evidence; do not add an unverified material identity or assume ATP-driven activation.
3. Add evidence-bounded active enzyme abundance to organism machinery instances. Relative expression alone is insufficient to compute flux; do not invent copy numbers.
4. Populate only the kinetic parameters whose primary source, substrate identities, pH, temperature, assay method, and enzyme variant are verified. Keep the rest explicitly unresolved. Preserve DapB's ordered nucleotide-first mechanism and avoid implying NADPH exclusivity.
5. Bind the kinetic evidence records to exact profile/capability/transformation versions, then implement a snapshot-bound catalytic evaluator that computes a proposed extent from the mechanism-specific law and exact substrate/cofactor pools. Pass that extent into the existing transformation engine so its capability-instance, host, material-accounting, and conservation checks remain authoritative.
6. Validate each implemented law against published in-vitro rates at the source's actual assay conditions before using any temperature/pH-adjusted M1 estimates.

## Source register

- GlmU E. coli kinetics and activity context: [Pompeo et al., 1998, Journal of Bacteriology](https://pmc.ncbi.nlm.nih.gov/articles/PMC107502/), DOI 10.1128/JB.180.18.4799-4803.1998.
- GlmM E. coli ping-pong mechanism, active phosphorylation, and kinetic parameters: [Jolly et al., 1999, European Journal of Biochemistry](https://doi.org/10.1046/j.1432-1327.1999.00373.x).
- GlmS E. coli kinetic dataset: [PMID 24814295](https://pubmed.ncbi.nlm.nih.gov/24814295/), DOI 10.1016/j.ab.2014.04.033.
- LysC/Asd integrated kinetic dataset: [PMID 11368768](https://pubmed.ncbi.nlm.nih.gov/11368768/).
- Asd E. coli kinetic data: [PMID 7756269](https://pubmed.ncbi.nlm.nih.gov/7756269/), DOI 10.1021/bi00019a019.
- DapB E. coli ordered mechanism and nucleotide preference: [PMID 7893644](https://pubmed.ncbi.nlm.nih.gov/7893644/).
- DapC E. coli kinetic characterization: [ACS JACS article, DOI 10.1021/ja960640v](https://doi.org/10.1021/ja960640v).
- DapD E. coli kinetic record: [UniProt P0A9D8](https://www.uniprot.org/uniprotkb/P0A9D8/entry).
- DapE E. coli kinetic/cofactor record: [UniProt P0AED7](https://www.uniprot.org/uniprotkb/P0AED7/entry); [Lin et al. primary study reference](https://pubmed.ncbi.nlm.nih.gov/3276674/).
- DapF E. coli kinetic values summarized in [Lamer et al., 2025, Protein Science](https://doi.org/10.1002/pro.70139), citing Hor et al. (2013).

**Conclusion:** Catalytic identity and live machinery gates are connected, and a typed evidence container is implemented and CI-verified. The system still does not calculate enzyme flux. The next blocker is representing required enzyme states and evidence-backed active enzyme abundance, then implementing and validating mechanism-specific rate laws. Do not relabel externally supplied extents as enzyme kinetics, and do not extrapolate assay values to 20 °C without supporting evidence.
