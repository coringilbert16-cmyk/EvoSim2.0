# M1 Founder T0 Structural Baseline (provisional)

Status: architecture and geometry are retained. Evidence-backed provisional T0 values for membrane, PG, carrier, ATP and MReB scaffold now have a typed structural-energy bundle and profile-scoped parameter ranges. The MReB point is 1,432 monomer-equivalents (938–1,974 range), using a two-strand comparator model; no soluble MReB pool is seeded. Filament organization and mechanical load share remain unresolved. These inputs do not yet produce a published Founder or M1 demonstration.

## Provisional first-run values — 2026-12-12

The earlier unresolved-only baseline is superseded for the purpose of preparing one experimental T0 candidate by [M1 Provisional Founder Starting Configuration v0.1](research/M1-PROVISIONAL-FOUNDER-STARTING-CONFIGURATION-2026-12-12.md). That configuration records evidence, transfer limitations and uncertainty for each provisional value. It does not establish universal ranges or claim that the candidate is biologically calibrated.

Key provisional values include a 16.8-million coarse-grained membrane lipid count (11,256,000 PG-family plus 5,544,000 other-family equivalents); 32.8 fg model-derived PG mass; 31.9 nm whole-wall comparator thickness; a 150,000-equivalent UndP/UndPP carrier pool; an ATP reserve derived from 3.5 mM intracellular ATP and estimated intracellular volume; and a 1,432-equivalent MReB scaffold point with 938–1,974 sensitivity. The former 716 single-strand estimate is superseded by the two-strand conversion; the heterologous 50% polymerization figure remains excluded.

The provisional structural-energy bundle now materializes membrane, PG, carrier, ATP and MReB scaffold values and matching ranges. The strict initializer checks exact material identities/versions, profile scope, quantity basis, interval membership and PG regional equality. Acquired stock, genome, machinery instances, MReB filament organization and bootstrap constraints remain incomplete. The original evidence boundaries remain in force: no geometry-derived repair deficit, no invented lipid species, and no claim that a comparator is an M1 measurement.

## Scope

This baseline applies to the selected synthetic monoderm, lactic-acid-bacterium-like heterotroph and its capsule reference geometry: total length 2.0 µm, diameter 0.8 µm. The environmental reference is 20 °C, pH 7.2 and freshwater-like. The founder is not a reconstruction of *E. coli* K-12. Evidence from other organisms is admitted only for narrowly scoped traits with explicit provenance and applicability limits; it does not select the whole organism.

The structural architecture is deliberately coarse-grained. Geometry and architecture declarations do not, by themselves, establish material quantity, composition, thickness, filament organization, mechanical resistance or repair demand.

## Parameter ranges and founder-instance interpretation

This baseline records unresolved quantities as unresolved; it must not be read as a demand to choose one universal founder inventory. Under the approved EVO-BIO-002 principle, the eventual founder configuration should be selected from an evidence-backed, physically admissible parameter space. A concrete T0 founder is one realized instance, not the definition of all viable founders.

Where evidence supports bounds, record a profile-scoped interval with source, rationale, assumptions and uncertainty. Where it does not, retain an unresolved value. Do not substitute a guessed midpoint, a comparator organism's inventory, or an arbitrary positive default. Composition totals, PG regional allocation, scaffold geometry, carrier availability, ATP reserve and bootstrap demand must be validated as coupled constraints where their governing relationships are established.

The physical interval is not itself a viability guarantee or probability distribution. M1 viability still requires successful operation and sustained maintenance under the specified finite environment. See [Biological Parameter Ranges and Viability](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md) for the governing distinction and implementation requirements.

## Geometry-derived quantities

For a capsule with total length L = 2.0 µm and diameter d = 0.8 µm, radius r = 0.4 µm and cylindrical length L-d = 1.2 µm:

- Surface area: A = π d (L-d) + 4πr² = 5.02655 µm².
- Volume: V = πr²(L-d) + (4/3)πr³ = 0.87127 µm³.

These are analytic geometry values, not measured cell dimensions. The area is a reference geometry input; it does not determine membrane dry mass, PG amount, wall thickness or a damage deficit.

## Cytoplasmic membrane

The approved coarse architecture is one cytoplasmic-membrane bilayer. A provisional coarse-grained positive material composition is now assigned; exact lipid species, acyl chains and membrane-protein allocation remain unresolved.

### Candidate geometry estimate — not a T0 allocation

Using both bilayer leaflets and an illustrative phospholipid footprint interval of 0.5–0.7 nm² gives a geometry-scaled candidate range of approximately 14.4–20.1 million lipid molecules. The midpoint calculation using 0.6 nm² is approximately 16.8 million molecules.

This is a provisional first-run inventory estimate, not a calibrated membrane measurement. BCC98 and the board's Step 7.11B.3N still leave effective membrane dry areal mass (σ_m), exact membrane composition and material coefficients unresolved. The geometry-derived area is not itself a material coefficient.

### Lipid-family composition

PE/PG/cardiolipin ratios drawn from *E. coli* literature are comparator data, not the synthetic founder's approved membrane composition. BCC7's lactic-acid-bacterium-like research also notes that available comparative data do not support an exact universal ratio. No 75/20/5 ratio, alternative ratio, acyl-chain species or exact molecular mass is selected for M1.

The catalog's coarse PE, PG and cardiolipin identifiers remain identity tokens only. Catalog membership does not create founder stock.

**Implementation state:** the provisional builder now supplies two coarse-grained membrane lipid-family entries (PG family and other-lipid family) with exact catalog versions and parameter ranges. This is not an exact PE/PG/cardiolipin species allocation; the architecture-only builder still leaves composition unresolved.

## Peptidoglycan sacculus

The approved first-profile chemotype is mDAP-containing peptidoglycan (BCC145). The first-profile succinylase mDAP supply route is selected (BCC170), but its finite precursor dependencies and complete executable route remain open.

The sacculus architecture is retained. A provisional 32.8 fg PG-equivalent mass and a matching sensitivity interval are now assigned; exact polymer chemistry, thickness and cross-link distribution remain unresolved:
- no approved PG repeat-unit count;
- no approved PG mass, wall thickness or areal density;
- no approved cross-link/bridge occupancy or complete muropeptide distribution;
- no inferred repair demand from capsule area, patch count, generic wall thickness or a guessed repeat-unit count.

Wientjes, Woldringh and Nanninga provide useful *E. coli* evidence about sacculus areal density, but BCC203 explicitly does not authorize applying that density to calculate the M1 founder's repeat-unit count or a damage deficit. The measurement remains comparative evidence, not an M1 material coefficient.

**Implementation state:** the provisional builder supplies a positive PG-equivalent mass and an exact `surface:whole` regional allocation that sums to the parent amount. The strict initializer validates the exact sum. The architecture-only builder still leaves composition and regional allocation unresolved.

## MReB-like cortical architecture

The coarse architecture is an approved, discontinuous, membrane-proximal MReB-like cortical filament/patch network. This is a structural-family declaration, not a resolved material inventory or a continuous load-bearing shell.

### Profile-scoped reference identity and total pool

The current profile uses the *E. coli* K-12 MreB identity as a narrowly scoped molecular reference:
- Material ID: `material:ecoli-k12-mreb-protein`
- Material-definition version: `1`
- Protein length: 347 amino acids
- Molecular mass: 36,958 Da

BCC206 selects approximately 17,000 total cellular MreB molecules per cell as a slow-growth reference estimate (approximately 1.04 fg total cellular protein). This value belongs to the profile's evidence/reference record. It is **not** a finite T0 founder inventory and must not be assigned wholesale or partially to the scaffold.

### Scaffold composition and organization

The first-run scaffold point is now 1,432 MReB monomer-equivalents, with a 938–1,974 sensitivity range. It is derived from 7.3 detected E. coli polymers per cell, 500 nm mean contour length, 5.1 nm axial spacing and two antiparallel strands. The 17,000 total-pool comparator is not initialized, so no soluble MReB pool is seeded. BCC207 still leaves detailed metric organization unresolved: segment locations, pitch, cross-section, spacing, coverage and load share have not been selected.

**Implementation state:** the evidence-bounded T0 builder now creates one positive MReB reference-material inventory entry (1,432 count-equivalents) and a profile-scoped 938–1,974 range. The architecture-only builder remains unresolved. The selected quantity does not establish filament geometry, section modulus, resistance or mechanical load share.

## Reusable peptidoglycan carrier pool

Undecaprenyl phosphate/pyrophosphate (UndP/UndPP) is the relevant C55 carrier family for PG precursor transport and assembly. The original structural baseline left the carrier amount unresolved. Under the user-approved 2026-12-12 estimate-and-test approach, the first-run candidate now uses 150,000 equivalents as a low-confidence whole-cell comparator hypothesis (see the provisional configuration). This is not a universal or permanent M1 default. It is now wired only as an explicit provisional caller-supplied T0 candidate, with the low-confidence evidence label retained.

The M1 structural/readiness contract requires a positive carrier pool before a publishable founder can be initialized, but BCC98 leaves its quantitative amount unresolved. The coarse-grained catalog token `material:cg-undecaprenyl-carrier` is an identity candidate, not an inventory.

**Implementation state:** the architecture-only builder still leaves `PeptidoglycanCarrierContents::Unresolved`. The strict initializer must receive an explicit caller-supplied carrier state and its provenance; it must not manufacture the 150,000-equivalent candidate as a hidden default. The provisional structural builder selects 150,000 total equivalents with an explicit T0 partition only for the first experimental candidate. The architecture-only builder remains unresolved and never supplies this value as a hidden default.

## Initial structural state summary

| Owner | Architecture | T0 material composition | Status |
|---|---|---|---|
| Cytoplasmic membrane | Cytoplasmic membrane bilayer | Provisional coarse-grained inventory assigned | 16.8 million lipid-family equivalents; exact species/acyl chains/protein allocation unresolved |
| PG sacculus | Peptidoglycan sacculus shell | Provisional mass and region allocation assigned | 32.8 fg nominal mass candidate; exact polymer chemistry, thickness and areal density unresolved |
| Internal assembly | MReB-like cortical filament network | Provisional scaffold inventory assigned | 1,432 count-equivalents; 938–1,974 range; detailed filament geometry/load share unresolved |
| PG carrier subsystem | Separate reusable carrier pool | Provisional finite total assigned | 150,000-equivalent low-confidence point candidate; lifecycle/phosphorylation evidence unresolved |

The architecture-only builder preserves approved structures without inventing positive material quantities. The separate evidence-backed structural-energy T0 bundle now supplies membrane, PG, carrier, ATP and MReB candidates with matching ranges. The result is still not a complete or publishable Founder.

## Strict founder initializer contract

The strict initializer consumes the existing organism/material/structure aggregates. It does not create missing biological facts.

The caller must supply:
- exact run, organism, profile and profile-version identifiers;
- spatial placement;
- a complete existing `OrganismMaterialState` with positive ATP reserve and positive finite acquired stock;
- explicit `M1FounderStructureT0Inputs` plus matching profile-scoped material parameter ranges: provisional positive membrane composition, positive PG composition, an exact PG regional material partition, resolved positive MReB scaffold composition, and a positive finite PG carrier pool;
- intact heritable-information identity and carrier references;
- execution-ready profile capability definitions, all required machinery realizers and exact capability instances;
- a living biological condition;
- complete founder material provenance.

The strict structural builder rejects unresolved or non-positive structure compositions, missing PG regional allocations, and unresolved/absent/non-positive PG carrier stock. The provisional builder supplies only the user-approved first-run candidate values and the initializer validates every structural material/carrier quantity against exactly one required range with exact profile/material identity/version and interval membership. It does not substitute hidden defaults. The existing regional allocation constructor verifies that the regional sum exactly matches the parent PG composition.

The initializer verifies exact profile and material catalog revisions, required M1 structure declarations, all 12 required M1 machinery classes and their execution-ready capability definitions, genome/profile binding, geometry and provenance. A successful local seed is still not an M1 demonstration: run-level world occupancy, bootstrap feasibility, biological operation execution, maintenance and renderer publication remain separate acceptance gates.

## Explicitly unresolved

1. Effective membrane dry areal mass, exact acyl-chain species, PE/CL species allocation and membrane protein allocation; the current 67% PG-family and 33% other-family counts are coarse provisional aggregates.
2. Exact PG repeat-unit chemistry, wall mass calibration, thickness, areal density, bridge/cross-link occupancy and full muropeptide distribution; 32.8 fg is a model-derived candidate, not a measured M1 wall mass.
3. PG carrier phosphorylation-state composition, real available/engaged/recycling fractions and complete lifecycle route; 150,000 total equivalents and the all-available T0 partition are provisional test inputs.
4. MReB scaffold-incorporated fraction, non-scaffold remainder, filament count/length/locations, membrane attachment and mechanical contribution.
5. Mechanical failure strengths, bending section moduli and load-sharing calibration.
6. Full PG biosynthesis/turnover route, finite precursor stocks and machinery capacity.
7. Founder ATP, NADPH and other bootstrap resources.

The renderer may show the approved geometry and the actual provisional material inventories from Rust state, while retaining unresolved detail for wall thickness, exact membrane species, MReB segment geometry and load share. It must not invent scaffold segments or material quantities. M1 remains NOT DEMONSTRATED.

## Sources

- Rowlett et al. (2017), “Impact of Membrane Phospholipid Alterations in Escherichia coli on Cellular Function and Bacterial Stress Adaptation,” *Journal of Bacteriology*. https://doi.org/10.1128/JB.00849-16
- Wientjes, Woldringh & Nanninga (1991), “Amount of peptidoglycan in cell walls of gram-negative bacteria,” *Journal of Bacteriology*. https://doi.org/10.1128/jb.173.23.7684-7691.1991
- Resource sharing between central metabolism and cell envelope synthesis (2021), review reporting approximately 1.5 × 10^5 UndP(P) carriers per E. coli cell. https://pmc.ncbi.nlm.nih.gov/articles/PMC7988295/\n- El Ghachi et al. (2009), quantitative HPLC analysis of UndP and UndPP pools in bacterial membranes. https://pubmed.ncbi.nlm.nih.gov/19110475/\n- Vollmer et al. (2008), “Cell shape and cell-wall organization in Gram-negative bacteria,” *Molecular Microbiology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC2592989/
- Egan et al. (2020), “Peptidoglycan: Structure, Synthesis, and Regulation,” *EcoSal Plus*. https://doi.org/10.1128/ecosalplus.esp-0010-2020
- Defeu Soufo & Graumann (2003), “Dysfunctional MreB inhibits chromosome segregation in Escherichia coli,” *Molecular Microbiology*. https://pmc.ncbi.nlm.nih.gov/articles/PMC204487/
- “Membrane molecular crowding enhances MreB polymerization to shape synthetic cells from spheres to rods” (2020). https://pmc.ncbi.nlm.nih.gov/articles/PMC6994999/
- “Role of Membrane Fluidity in Pressure Resistance of Escherichia coli NCTC 8164” (2002), temperature-dependent fatty-acid table. https://pmc.ncbi.nlm.nih.gov/articles/PMC134404/


## 2026-12-12 decision history — MReB scaffold allocation

The former 8,000-molecule MReB cortical-assembly allocation is superseded and was not supported by the admitted evidence. BCC206 approves approximately 17,000 total cellular E. coli K-12 MreB molecules as a profile-scoped reference, but explicitly leaves the scaffold-incorporated fraction unresolved. Total abundance cannot be assigned wholesale or partially to the scaffold without evidence. The implementation correction below removes the former code allocation and retains unresolved composition.


## 2026-12-12 implementation correction — unresolved MReB T0 composition

The code-level 8,000-molecule scaffold allocation is removed. The structural builder now retains the approved MReB-like architecture with `StructureComposition::Unresolved`; it does not seed 8,000 or 17,000 molecules, or any other positive scaffold quantity. The existing founder structural-readiness contract explicitly blocks an unresolved required internal-assembly composition, and regression coverage verifies that the resulting structure aggregate is not locally resolved.

This correction does not resolve the membrane-family ratio, PG carrier applicability, or MReB filament geometry. It does not make the founder publishable or demonstrate M1.


## 2026-12-12 implementation alignment

The architecture-only structural baseline does not seed PE/PG/CL counts, a geometry-scaled PG repeat-unit count, an MReB scaffold count or a fixed carrier pool. The separate provisional T0 builder now accepts the user-approved first-run estimates for membrane family counts, PG mass and carrier pool, with matching parameter ranges and exact catalog checks. It still requires caller-supplied MReB composition and does not infer a scaffold amount. The architecture-only path remains unresolved and supplies no hidden defaults.

## 2026-12-12 provisional structural T0 integration

The canonical material catalog now includes an explicit coarse-grained `material:cg-other-membrane-lipid-family` identity. The provisional builder assigns the 16.8-million membrane-lipid point as 11,256,000 PG-family equivalents plus 5,544,000 other-family equivalents; it does not invent a PE/cardiolipin split.

The same builder creates the 32.8 fg nominal PG mass entry, allocates that exact parent quantity to the current `surface:whole` PG region, and partitions the 150,000-equivalent carrier pool as 150,000 available, zero engaged and zero recovery/recycling. The associated parameter-range builder supplies evidence-bearing ranges for both membrane families and PG mass, plus a 150,000 point candidate for the carrier (explicitly low confidence).

The strict Founder initializer now checks that each actual structural inventory entry and the carrier total is covered by exactly one required range scoped to the selected profile and exact material ID/version. It checks quantity basis and interval membership. The range records remain accessible on the initialization result.

**MReB remains unresolved.** The helper requires caller-supplied MReB composition and does not use the exploratory 716-equivalent cross-study calculation. The approved MReB reference still lacks a condition-matched scaffold fraction/organization, so the strict initializer correctly remains blocked until that evidence gate is resolved. These changes make the assignable structural quantities executable inputs; they do not claim a complete Founder or M1 pass.

## 2026-12-12 — ATP reserve is now bound to the strict T0 initializer

The provisional nominal ATP reserve is 2.10 × 10⁻¹⁸ mol (3.5 mM × 0.600 fL). `m1_provisional_founder_atp_reserve` constructs both the authoritative `AtpReserve` and a profile-scoped provisional `ConfigurationParameter` from the same amount. `M1FounderT0Inputs` now requires that parameter, and `initialize_m1_founder_t0` rejects it if it is optional, unresolved, scoped to another profile, or different from the ATP amount in the organism's existing resource state. The initialization result retains the parameter so the provenance is not discarded when the Founder is assembled.

This binds the ATP starting estimate to actual state. It does not prove the ATP reserve can be regenerated, that startup precursor budgets close, or that the Founder is self-maintaining.

## 2026-12-12 current implementation update — MReB provisional T0 value assigned

The earlier historical notes in this document stating that MReB had no admissible positive T0 scaffold value are superseded for the first experimental T0 candidate.

The evidence-bounded candidate is now:
- 1,432 MReB monomer-equivalents in the structural scaffold;
- profile-scoped sensitivity range 938–1,974;
- derived from 7.3 detected polymers per E. coli cell × 500 nm mean contour length ÷ 5.1 nm axial spacing × two antiparallel strands;
- exact catalog identity material:ecoli-k12-mreb-protein version 1, used only as a single-protein mechanism comparator for synthetic M1;
- no soluble/non-scaffold MReB pool initialized. The separate 17,000-molecule total-cellular comparator is not seeded wholesale; only the 1,432-equivalent scaffold portion is initialized, with no soluble remainder owner.

The provisional structural-energy T0 builder now creates this MReB composition and matching range alongside the membrane, PG, carrier and ATP candidates. The strict initializer validates the MReB entry against exact material identity/version and interval membership. The M1 profile reference still records the comparator's scaffold fraction as unresolved; the selected T0 quantity is a separate explicit provisional assumption.

This closes the question “what positive MReB scaffold amount should the first run start with?” It does **not** close filament segment geometry, higher-order bundle multiplicity, membrane attachment, load share, resistance or repair. The MReB molecule count must not be used by itself to infer mechanical strength.
