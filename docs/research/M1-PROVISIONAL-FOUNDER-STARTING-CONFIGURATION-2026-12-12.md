# M1 Provisional Founder Starting Configuration v0.1

**Date:** 2026-12-12  
**Status:** PROVISIONAL FIRST-RUN CONFIGURATION — not a calibrated biological parameter set and not an M1 pass.  
**Scope:** One concrete T0 Founder candidate in the existing synthetic freshwater world. This is not a universal organism template and does not expand M1 into reproduction or evolution.

## 1. Operating rule

The user approved proceeding with defensible evidence-based estimates rather than waiting for exact measurements. The first configuration is therefore a real experimental candidate:

1. Use direct evidence where available.
2. Use a narrowly relevant biological comparator or transparent calculation where direct M1 evidence does not exist.
3. Record the nominal starting value, plausible evidence interval, provenance, transfer limitation and confidence.
4. Keep exploratory scenario brackets distinct from measured biological ranges.
5. Run the model, inspect the actual failure or success, and revise only the parameters or mechanisms implicated by evidence.

A successful run does not turn a provisional estimate into an experimental fact. A failed run is useful only if material, energy, ownership and causal accounting are preserved so the failure can be diagnosed.

This supersedes the earlier practice of treating every missing M1-specific measurement as an indefinite blocker. It does **not** authorize arbitrary values, hidden replenishment, a new transport mechanism, or the promotion of test fixtures to production evidence.

## 2. Configuration identity and environment

### Founder geometry

| Parameter | First-run value | Basis |
|---|---:|---|
| Total capsule length | 2.0 µm | Approved M1 reference geometry |
| Diameter | 0.8 µm | Approved M1 reference geometry |
| Radius | 0.4 µm | Derived |
| Cylindrical section length | 1.2 µm | Derived |
| Surface area | 5.02655 µm² | Analytic capsule geometry |
| Total geometric volume | 0.87127 µm³ | Analytic capsule geometry |

These are the approved reference dimensions, not a claim that every viable M1 organism must have this geometry. Geometry supplies the physical reference for later material and mechanics calculations; it does not by itself determine PG mass or repair demand.

### World

Retain the existing 721-patch synthetic freshwater world and its current configuration:

| Parameter | First-run value |
|---|---:|
| Patches | 721 |
| Configured aqueous volume per patch | 1 nL |
| Total configured aqueous volume | 721 nL |
| Temperature | 20 °C |
| pH | 7.2 |
| Pressure | 101.325 kPa |
| Founder placement | One sub-grid organism at its engine-owned spatial position |

The existing finite L-aspartate field is retained without modification: 2 nM in 663 background patches and 15 nM in 58 hotspot patches, for approximately 2.196 × 10⁻¹⁵ mol across the world. This is an environmental stock, not an intracellular founder inventory. D4 remains disabled until its compatible uptake mechanism is established.

### Environmental glucose

**Provisional first-run field:** 10 nM free glucose in each patch, with a 5–20 nM sensitivity interval.

- At 10 nM and 1 nL per patch: 1.0 × 10⁻¹⁷ mol per patch.
- Across 721 patches: 7.21 × 10⁻¹⁵ mol total.
- Sensitivity interval for the whole world: 3.605 × 10⁻¹⁵ to 1.442 × 10⁻¹⁴ mol.

**Evidence:** freshwater measurements report total dissolved free monosaccharides from below 20 nM to 440 nM in a mesotrophic lake, with individual free monosaccharides commonly in the low-nanomolar to tens-of-nanomolar range in other freshwater datasets. Glucose is often one of the dominant free sugars, but these data do not establish a universal glucose-only concentration. The 10 nM glucose value is therefore an explicitly provisional first-run allocation within the observed low-concentration freshwater sugar pool, not a direct glucose measurement or a claim about the exact synthetic lake represented by EvoSim. The 5–20 nM sensitivity interval is an exploratory scenario bracket, not a measured glucose-specific confidence interval.

Sources:
- Bunte & Simon (1999), total dissolved free monosaccharides in Lake Constance: https://aslopubs.onlinelibrary.wiley.com/doi/10.4319/lo.1999.44.8.1862
- Gremm & Kaplan (1997), dissolved free monosaccharides in freshwater streams: https://stroudcenter.org/publications/dissolved-carbohydrates-streamwater-determined-hplc-pulsed-amperometric-detection/
- Jørgensen & Jensen (1994), freshwater dissolved free carbohydrates: https://academic.oup.com/femsec/article/14/1/79/569558

This field is a finite initial environmental stock. It is not continuously replenished. **Implemented on 2026-12-12:** the canonical M1 environment-configuration builder now requires the exact glucose material ID/version and materializes one exact-version aqueous glucose inventory in every patch. At 10 nM and 1 nL, that is 1.0 × 10⁻¹⁷ mol per patch and 7.21 × 10⁻¹⁵ mol across the closed world. Regression tests check chemical identity, exact version, per-patch amount and world-total conservation. The authoritative Rust renderer projection now displays the uniform glucose stock as a blue outer marker in every patch, alongside the existing relative L-aspartate layer, and reports per-patch and total molar glucose stock in the inspector. This configures environmental stock only; it does not enable D1 transport or replenish glucose.

**Important D1 limitation:** the source concentration can now be assigned, but the approved passive/facilitated D1 realizer is not yet production-calibrated. The Zymomonas mobilis Glf evidence gives a passive-facilitator precedent, but its reported apparent glucose affinity is in the millimolar range, approximately 110,000–410,000 times higher than the 10 nM environmental concentration. A Glf-like carrier would therefore operate at only about 0.00024–0.00091% of its measured maximum rate under a simple Michaelis-Menten approximation at this concentration. Other high-affinity glucose systems found in the literature may be proton-coupled or otherwise energized and cannot be substituted for the approved ATP-neutral passive route. Therefore the environmental glucose field is resolved provisionally; production D1 flux is not.

## 3. Founder material and energy starting values

### Cytoplasmic membrane

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Total coarse-grained lipid equivalents | 16.8 million molecules | Geometry-derived midpoint |
| Working interval | 14.4–20.1 million | Two leaflets; 0.5–0.7 nm² per lipid footprint |
| PG headgroup-family fraction | 67% | Provisional lactic-acid-bacterium comparator |
| Other lipid-family aggregate | 33% | Explicit aggregate; exact family split and acyl chains unresolved |

The 16.8-million nominal count is calculated from the 5.02655 µm² reference surface area, two leaflets and a 0.6 nm² per-lipid footprint. It is a coarse-grained membrane inventory estimate, not an exact molecular census.

The 67% PG-family fraction is a profile-scoped comparator estimate, not a universal bacterial ratio. The remainder must be represented as an explicit coarse-grained “other membrane lipid families” aggregate rather than silently assigned to PE or cardiolipin. Exact lysyl-PG, cardiolipin, PE and other family proportions, acyl-chain species, molecular masses and membrane-protein allocation remain unresolved.

**Implementation:** the material catalog now contains `material:cg-other-membrane-lipid-family` for this unresolved 33% aggregate. The provisional structural builder assigns 11,256,000 PG-family equivalents and 5,544,000 other-family equivalents (16.8 million total), without assigning the remainder to PE or cardiolipin. No exact lipid species are fabricated.

### Peptidoglycan sacculus

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Whole-wall thickness | 31.9 nm nominal | Lactococcus lactis FM03 at pH 7; secondary LAB comparator |
| Thickness sensitivity | 24.6–39.2 nm | Reported mean ± 1 SD; one biological replicate imaged |
| Secondary mDAP-LAB comparison | 17–45 nm | L. plantarum prepared-section TEM across growth states; low-confidence only |
| PG cross-linking index | 37.5% nominal | L. plantarum comparator during exponential growth |
| Dry cell mass estimate | 105–287 fg | Bacterial dry-mass density range applied to the cell volume |
| Nominal dry cell mass | 200 fg | Provisional midpoint for the first run |
| Amino-sugar component fraction | 8.2% dry mass | Streptococcus thermophilus comparator; measured NAG/NAM-related component sum |
| Approximate full-PG multiplier | 2× amino-sugar mass | Model-derived from an mDAP pentapeptide repeat with peptide-stem mass approximately equal to glycan mass |
| PG mass | 32.8 fg nominal | Derived from 200 fg nominal dry mass × 8.2% × 2 |
| PG mass sensitivity | 17.2–47.1 fg | Propagated dry-mass range with the same provisional 2× conversion |

The 8.2% anchor is the reported sum of amino-sugar components in Streptococcus thermophilus; the paper explicitly says it does not report a complete PG mass fraction for that organism. To estimate total PG mass for the first run, apply an approximate 2× multiplier because an mDAP pentapeptide-bearing repeat has peptide-stem mass of roughly the same order as its NAG/NAM glycan mass. This is a transparent model-derived conversion, not a measurement. The exact stem length, crosslinks, terminal residue and modifications remain unresolved, so the estimate has low-to-moderate confidence. The dry-mass interval is derived from the published bacterial dry-mass density range of 0.12–0.33 g/cm³ applied to the 0.87127 µm³ cell volume. The 1998 bacterial allometry gives a higher alternative estimate (about 386 fg); that value is not selected because, combined with the Lactococcus intracellular-volume conversion used below, it would imply an intracellular aqueous volume greater than the approved total cell volume. The density-bounded interval is retained as the physically coherent first-run range.

For the first typed inventory, represent the sacculus on a **coarse-grained mass basis** using the existing PG-equivalent material identity, with a nominal 32.8 fg and the stated sensitivity interval. The value is a model-derived full-PG estimate built from the measured amino-sugar comparator and an explicit approximate peptide-stem mass conversion; it is not an exact full-sacculus mass. Do not pretend this establishes an exact muropeptide count or molecular formula. The approved mDAP-at-MurE chemotype and DapD→DapC→DapE→DapF succinylase route remain in force.

The 31.9 nm value is a whole-cell wall measurement, not purified PG thickness. The comparator is L. lactis (lysine-type PG), grown anaerobically at 30 °C; the pH 7 condition is close to M1 pH 7.2, but the organism, temperature and wall chemotype differ. Only one biological replicate was imaged per pH. The L. plantarum 17–45 nm values are prepared-section TEM measurements after fixation/dehydration and are retained only as a low-confidence cross-check. Neither measurement is a direct M1 hydrated PG thickness. These values are provisional envelope-geometry inputs only; they must not be used as a shortcut to invent a localized damage deficit. The deficit must still be generated by the actual committed mechanical-damage operation and its material accounting.

Evidence:
- Lactobacillales PG thickness and L. plantarum comparator evidence are reconciled in the 2026-12-12 structural evidence audit.
- Pismennõi et al. (2023), quantitative PG components in Gram-positive and Gram-negative bacteria: https://www.mdpi.com/2076-2607/11/9/2134
- LAB cross-linking index review, including 37.5% for L. plantarum: https://link.springer.com/article/10.1186/1475-2859-13-S1-S9

### MReB-like cortical scaffold

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Total cellular MReB reference pool | 17,000 molecules | Slow-growth E. coli K-12 comparator |
| Detected cortical polymers | 7.3 per cell | Native E. coli MreB-msfGFP imaging comparator |
| Filament contour length | 500 nm nominal | Native E. coli MreB-msfGFP imaging comparator |
| Scaffold monomer equivalents | Approximately 716 | Derived from 7.3 × 500 nm / 5.1 nm axial spacing; single-protofilament contour equivalent |
| Scaffold fraction of 17,000 total pool | Approximately 4.2% | Derived lower-bound working estimate, not a measured fraction |
| Non-scaffold MReB | Approximately 16,284 molecules | Remainder of the one total pool; not a second copy |
| Length sensitivity | 100–500 nm | Literature/model comparison; derived scaffold contour equivalents 143–716 |
| Additional bundle allowance | Not included in nominal | Bundle multiplicity is not quantified; treat 716 as a conservative contour-equivalent estimate, not total polymer mass |
| Protofilament diameter | 3.9 nm | Literature/model comparator |
| Axial monomer spacing | 5.1 nm | Literature-derived structural estimate |
| MReB Young’s modulus | 5 GPa | Model-derived actin-homolog comparator |
| Whole-cell stiffness contribution | Approximately one half in an E. coli model | Comparator check only; not an M1 load-share coefficient |

The nominal 716 scaffold monomer equivalents are an exploratory cross-study estimate derived from the native E. coli imaging comparator's 7.3 detected polymers per cell, 500 nm mean length and the 5.1 nm axial monomer spacing. The measured mean length had an 80% confidence interval of 490–510 nm; MreB mutants in the same study showed 328–690 nm mean polymer lengths, which supplies an exploratory sensitivity bracket. This assumes one protofilament per detected contour and therefore undercounts if the observed structures are bundles. It is a conservative first-run contour-equivalent estimate, not a measured M1 fraction. The 17,000-molecule total pool comes from a separate slow-growth E. coli reference. These distinct datasets are combined only as a low-confidence profile estimate; sensitivity must include the 469–987 contour-equivalent mutant-length bracket and a separate bundle-multiplicity uncertainty. Do not use the heterologous B. subtilis MreB/S2-cell report's “at least 50% polymerized” result as an M1 scaffold fraction; the 2026-12-12 evidence audit explicitly rejects that transfer.

**Initialization gate:** the current approved MReB profile reference deliberately leaves scaffold incorporation and filament organization unresolved. The 716 value is therefore retained as an exploratory sensitivity candidate only; it is not yet an admissible production M1FounderStructureT0Inputs inventory. Do not wire it into the Founder or derive mechanical resistance from it until the MReB evidence gate is explicitly closed. The total 17,000-cellular-pool comparator is not a substitute for a scaffold amount and must not be duplicated across owners.

The model must preserve the discontinuous membrane-proximal network; it must not turn it into a continuous shell.

Evidence:
- BCC206 total-cellular MReB abundance and identity audit.
- BCC207 filament-organization evidence audit.
- Native E. coli polymer count, length, angle and mutant-length study: https://pmc.ncbi.nlm.nih.gov/articles/PMC5018124/
- Heterologous 50% polymerization study, explicitly excluded from the M1 fraction: https://pmc.ncbi.nlm.nih.gov/articles/PMC3206058/
- Dersch et al. (2020), MReB membrane-associated polymerization and bundle structure: https://pmc.ncbi.nlm.nih.gov/articles/PMC7641798/
- MreB filament mechanical model: 3.9 nm protofilament diameter, approximately 5 GPa Young's modulus, and an E. coli model in which the MreB bundle contributes about half of whole-cell stiffness: https://pmc.ncbi.nlm.nih.gov/articles/PMC3136767/

### Provisional PG mechanical properties

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Wet PG tensile strength | 3 MPa nominal | B. subtilis bacterial-thread wet-state comparator |
| PG Young’s modulus | 10 MPa nominal | Same wet bacterial-thread comparator |
| Strength sensitivity | 3–13 MPa | Cross-study exploratory bracket; different preparations and test contexts |

These values are provisional material-property comparators, not M1 measurements. The 3 MPa wet value is the conservative first-run nominal. A separate washed bacterial-thread preparation reports approximately 13 MPa; the preparation difference is why these values are a sensitivity bracket rather than one universal Gram-positive PG strength. The actual mDAP stem, crosslink chemistry, hydration and wall organization can change resistance. Keep the values tagged as literature comparators and do not turn them into a universal material constant.

Sources:
- Wet B. subtilis PG bacterial-thread tensile strength and modulus: https://pubmed.ncbi.nlm.nih.gov/2518734/
- B. subtilis cell-wall tensile strength after removal of residual culture medium: https://pubmed.ncbi.nlm.nih.gov/1898920/

### Reusable PG carrier pool

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Total coarse-grained UndP/UndPP carrier equivalents | 150,000 molecules | Whole-cell bacterial comparator estimate |
| Initially available | 150,000 | T0 convention: no PG precursor is engaged before the first simulated operation |
| Initially engaged | 0 | Derived from the T0 convention |
| Recovery/recycling partition | 0 | Derived from the T0 convention |

The 150,000 value is a provisional comparator, not an exact M1 count. It replaces an unresolved quantity only for the first experimental configuration; it does not become a universal default. The carrier pool is finite and conserved. Available, engaged and recovery/recycling quantities must remain partitions of the same parent pool, never additional material.

### ATP reserve

**First-run nominal concentration:** 3.5 mM intracellular ATP.  
**Active-state comparator interval:** 2.4–3.5 mM.

A Lactococcus lactis fermentation study measured 3.5 mM ATP during its exponential phase at intracellular pH 7.2 and 2.4 mM during early deceleration. The study's conditions (30 °C, glucose-fed anaerobic fermentation) differ from M1's 20 °C synthetic freshwater environment, so this is a close functional comparator, not a direct M1 measurement.

For the amount conversion, use the same study's stated average intracellular volume of approximately 3 mL per g dry cell mass (3 µL per mg). With a 200 fg nominal dry mass, the derived intracellular aqueous volume is approximately 0.600 fL. Therefore:

- Nominal ATP reserve: 3.5 mM × 0.600 fL ≈ 2.10 × 10⁻¹⁸ mol.
- Active-state sensitivity at 2.4 mM: approximately 1.44 × 10⁻¹⁸ mol.
- Propagating the 105–287 fg dry-mass interval through the same 3 µL/mg intracellular-volume conversion and the 2.4–3.5 mM ATP range gives approximately 7.56 × 10⁻¹⁹ to 3.01 × 10⁻¹⁸ mol.

This is one organism-owned ATP reserve, not a second cytosolic ATP pool. ATP remains the single abstract spendable intracellular energy currency. D1 has exactly zero direct ATP effect; D2 retains the approved net yield of 2 ATP equivalents per glucose equivalent.

Sources:
- Even et al. (2002), Lactococcus lactis energetic parameters, ATP concentrations and 3 mL/g intracellular-volume conversion: https://onlinelibrary.wiley.com/doi/full/10.1046/j.1365-2958.2002.03086.x
- Bakken & Olsen (1983), bacterial dry-matter content and cell-volume conversion: https://pubmed.ncbi.nlm.nih.gov/16346263/
- Loferer-Krössbacher et al. (1998), alternative bacterial dry-mass allometry, retained as a high comparator but not used as the first-run upper bound: https://pmc.ncbi.nlm.nih.gov/articles/PMC106103/


**2026-12-12 structural-input integration:** the existing M1 structural T0 builder now assembles the membrane family entries, 32.8 fg nominal coarse-grained PG mass, a one-region `surface:whole` PG allocation that exactly equals the parent PG inventory, and the 150,000-equivalent carrier pool with all stock initially available. A matching profile-scoped parameter-range builder supplies the membrane, PG and carrier bounds. The strict Founder initializer now validates that every actual structural material entry and the carrier total has exactly one required range with matching profile scope, material ID/version, quantity basis and interval membership. The range records are retained in the initialization result.

**2026-12-12 energy integration:** the 3.5 mM ATP comparator and 0.600 fL derived intracellular aqueous volume produce a nominal 2.10 × 10⁻¹⁸ mol reserve. The code now creates the actual organism-owned AtpReserve and its profile-scoped ConfigurationParameter from the same typed value. The strict Founder initializer requires that parameter to be required, resolved, profile-matched and numerically identical to the ATP reserve already held in the organism state. The parameter record is retained with the initialized Founder result; extraction can preserve it alongside the structural ranges. This binds the ATP estimate to actual state without creating a second ATP inventory. The new `M1FounderStructuralEnergyT0Bundle` assembles the membrane/PG/carrier structural inputs, their exact-version material ranges, and this ATP reserve/parameter pair as one profile- and catalog-scoped T0 package. The caller still supplies MReB composition explicitly; passing it as unresolved preserves the strict initializer blocker rather than fabricating a scaffold stock.

**Remaining hard boundary:** the structural helper deliberately requires the caller to supply the MReB composition. The approved MReB profile reference still marks scaffold incorporation and organization unresolved, so the 716-equivalent cross-study value is not silently inserted. Until a defensible MReB T0 composition is selected, strict Founder initialization still fails closed at the MReB structural composition gate. Mechanical resistance must also remain unresolved until the load-bearing geometry/material evidence supports it. The membrane, PG, carrier and ATP candidates are now bound to the existing initializer contracts, but they do not by themselves produce a publishable Founder.

## 4. Process and capability state

Numerical estimates do not replace missing mechanisms or execution-ready capabilities.

| Process / subsystem | First-run configuration | Status |
|---|---|---|
| D1 glucose uptake | Passive/facilitated whole-glucose uptake down inward free-glucose gradient; no conversion; ATP delta = 0 | Mechanism approved; source field assigned; production realizer law/abundance/phase and rate still unresolved |
| D2 homolactic conversion | 1 glucose equivalent → 2 lactate equivalents + 2 ATP equivalents | Stoichiometric abstraction approved; fixture integration exists; production kinetic/maintenance integration not calibrated |
| D3 lactate export | No export route is invented; lactate remains a finite intracellular product until an approved export mechanism is supplied | Unresolved; accumulation must be visible and conserved |
| D4 aspartate acquisition | Existing finite environmental L-aspartate field retained | Disabled pending compatible uptake mechanism |
| D5 glutamate/glutamine processing | Reuse existing transformation and transaction machinery where its profile dependencies are satisfied | Partial integration; not a complete production nutrient route |
| D6 mDAP precursor synthesis | Approved DapD→DapC→DapE→DapF succinylase path; mDAP at MurE | Reaction identities and dependencies established; finite precursor/cofactor budgets and complete production execution remain open |
| D7 PG assembly/incorporation | Uses the finite PG material and carrier pool; no duplicate inventory | Full production lifecycle/stoichiometric closure remains open |
| D8 maintenance coordination | Uses existing damage-derived regional PG repair demand and existing transaction/accounting architecture | Production orchestration and bootstrap closure remain open |
| Damage | Transverse bending; resistance derived from actual material/geometry; localized PG deficit | Damage architecture exists; production-calibrated mechanical response and damage-to-material calibration remain open |
| Repair | Restore the actual damaged PG region from finite D6/D7 products and ATP | Not yet demonstrated end-to-end |
| Genome / R10 | One intact, profile-bound heritable-information carrier is required | Exact production carrier material identity/quantity and genome payload remain open |
| Machinery | Twelve required M1 machinery classes; reuse existing FM06 and other production definitions where available | Eleven non-FM06 production capability definitions/instances and full founder bundle remain incomplete |
| Waste/product handling | Lactate and other coproducts remain explicitly owned and finite | D3 and coproduct disposition integration remain incomplete |

A missing D1 transport law, D3 export mechanism, production capability definition, or D6 precursor source is not an “exact measurement” problem. It cannot be fixed by inventing a number. Those remain genuine mechanism/integration gates.

## 5. Initial owner and conservation rules

The first-run bundle must materialize the values above in existing owners only:

- Environment glucose and aspartate remain patch-owned finite inventories.
- Membrane lipids remain owned by the membrane structure.
- PG remains owned by the PG sacculus and its exact regional partition; regional values sum exactly to the parent PG mass.
- MReB scaffold-associated and non-scaffold quantities are partitions of the one total cellular MReB pool.
- UndP/UndPP available, engaged and recovery quantities are partitions of the one carrier pool.
- ATP remains the single organism ATP reserve.
- Internal precursor, amino-acid, cofactor, genome and machinery materials must be explicit finite owner inventories. No positive stock is created merely because a reaction requires it.
- No material is counted simultaneously as structure, internal resource and acquired stock.
- All transformations retain exact material identity/version, balanced transfers and atomic transaction commits.

The nominal values form one coherent **candidate point**. Before production initialization, the existing validators must check the membrane-family sum, PG parent/regional equality, material ownership uniqueness, quantity-basis compatibility, carrier partition, ATP bootstrap demand, and cross-domain structural/mechanical compatibility. Where the current architecture has no validator for a relationship, record that gap rather than claiming it passes.

## 6. What this configuration closes — and what it does not

**Values now assigned provisionally:** environmental glucose concentration and finite world total; ATP concentration and finite reserve amount; membrane lipid count and coarse headgroup allocation; PG thickness, cross-linking, mass estimate; MReB total/scaffold allocation and coarse filament geometry; PG carrier pool and initial partition.

**Still required before this becomes a production T0 bundle:**
1. Resolve a defensible provisional MReB scaffold composition and bounded organization from the existing comparator evidence, or explicitly record why the current evidence is insufficient. Do not infer load-bearing resistance from the molecule count alone.
2. Retain the existing exact material catalog/profile bindings for membrane, PG, carrier and the new ATP reserve parameter; preserve their evidence and uncertainty.
3. Validate PG regional allocation against the actual profile-owned surface-region geometry, not just the current one-region equality fixture.
4. Connect the provisional D1 passive-facilitated rate law to the scheduler's physical operation duration, validate M1 expression normalization, and compare predicted uptake against actual ATP-maintenance demand at 10 nM. Do not substitute PTS, proton symport or ATP-driven transport.
5. Populate finite D6 precursor/cofactor inputs and establish the D4 source path or another already-approved finite source strategy.
6. Supply the eleven remaining production capability definitions/instances, genome/R10 material and finite acquired-material stock; the D1 rate-law primitive does not create a production capability instance.
7. Complete D3 product export/disposition and D7 PG assembly/turnover.
8. Calibrate the existing transverse-bending damage model from the selected material/geometry inputs, then run a controlled damage-and-repair trace through D6/D7/D8.
9. Initialize the Founder in the real 721-patch world, execute biological operations (not merely advance the clock), and inspect the same authoritative Rust snapshot in the browser renderer.

The browser/WASM bridge for the environment already exists and has passed automated browser smoke testing. It displays the 721-patch world, finite D-glucose and L-aspartate layers, exact glucose quantities, and zero organisms. The remaining renderer task is to initialize and publish the Founder, display its actual body/structures/material state, and reflect committed damage and repair. Do not describe the environment bridge itself as still missing.

**M1 remains NOT DEMONSTRATED** until one Founder operates and maintains itself over a declared physical time interval in this finite world, with no hidden replenishment or free energy, and is visible from authoritative engine state. The current simulation clock counts discrete ticks but does not yet assign physical duration to a tick.


## 6.1 D1 passive-facilitated rate law — provisional first-run candidate

The D1 eligibility gate already checked exact glucose identity/version, an inward chemical-activity gradient, external and internal free-substrate snapshots, membrane area, capability definition/instance, expression and functional realizer. Previously, however, the acquisition proposal still required an independently supplied molar amount; the response-law reference was only a label and did not calculate flux.

**Implemented:** a profile-scoped reversible passive-facilitated rate-law primitive now calculates an amount for an explicit physical operation duration and creates a snapshot-pinned D1 acquisition proposal. The proposal retains the kinetic law and duration. It:
- uses the pinned response-law ID/version;
- requires evidence-backed Km, Vmax-per-dry-mass and dry-mass values;
- uses the measured external/internal free glucose concentrations and the capability's relative expression;
- computes net transport from the difference in fractional occupancy, (C_{out}/(K_m+C_{out})-C_{in}/(K_m+C_{in}));
- caps uptake at the actual finite external free-glucose stock;
- keeps D1 ATP-neutral; and
- allows a physically valid zero internal glucose activity at Founder startup.

The reversible occupancy-difference equation is a **model-derived assumption**, not the exact kinetic equation fitted by the comparator papers. It provides a first executable hypothesis that can be revised from measured simulation traces.

**Parameter evidence:**
- Weisser et al. (1995) measured facilitated diffusion by the Zymomonas mobilis Glf transporter expressed in E. coli: glucose Km 4.1 mM and Vmax 75 nmol/min/mg dry cell mass at 15 °C. Converted Vmax is 1.25 × 10⁻³ mol/(s·kg dry mass). This is the best-case kinetic comparator selected for the first candidate, not a claim that M1 uses the native Zymomonas organism or has the same expression level. https://journals.asm.org/doi/10.1128/jb.177.11.3351-3354.1995
- A monoderm Bifidobacterium animalis subsp. lactis comparator also supports facilitated diffusion without an energetic symport requirement, but its measured Kt was 14.8 ± 3.4 mM and Vmax 130 ± 30 nmol/min/mg cell protein. This supports the mechanism class while showing that known monoderm facilitators can be low-affinity. https://journals.asm.org/doi/10.1128/AEM.01280-08
- The 70 µM GlcP comparator is a glucose-proton symporter and is explicitly excluded; it is not used as a substitute for the approved passive mechanism.

At 10 nM external glucose (1.0 × 10⁻⁵ mol/m³), zero internal glucose, 200 fg nominal dry mass, relative expression 1.0 and a 1-second operation, the provisional law predicts approximately **6.10 × 10⁻²⁵ mol/s**, or **0.37 glucose molecules per second**. At that constant rate, importing the 1.05 × 10⁻¹⁸ mol glucose needed to generate the nominal 2.1 × 10⁻¹⁸ mol ATP reserve at 2 ATP/glucose would take about **20 days**; exhausting one patch's 1.0 × 10⁻¹⁷ mol glucose stock would take about **190 days**. These are model calculations, not measured M1 performance. They signal that 10 nM may be too dilute for practical self-maintenance with known passive-facilitator kinetics.

**Remaining D1 integration:** the simulation clock currently advances integer ticks without a physical duration. The rate law therefore requires an explicit TimeSeconds operation window; the scheduler does not yet supply that window automatically. M1-specific transporter expression is also unresolved. The first production test must measure ATP maintenance demand and compare it with this uptake estimate before changing the environment or mechanism.


## 6.2 D6 precursor and NADPH regeneration route — profile-level integration

The canonical M1 profile builder now composes the existing 12 PG-precursor transformations (four Glm steps plus eight mDAP steps) with the existing four-step oxidative pentose-phosphate NADPH route. It requires **16 transformations, 15 catalytic capability definitions and 18 explicit material handoffs**.

The integrated route now binds:
- ZWF's NADPH output to the aspartate-semialdehyde dehydrogenase NADPH input;
- GND's NADPH output to the DapB reductase NADPH input; and
- GlmS's L-glutamate coproduct to the DapC L-glutamate input.

The four oxidative-PPP enzyme steps (glucokinase, ZWF, PGL and GND) now have exact profile-scoped catalytic capability definitions under FM10. The 11 Glm/mDAP enzyme capabilities remain under FM06. The canonical M1 profile factory supplies these 15 curated catalytic definitions and the approved FM02 passive-glucose capability definition itself. The caller supplies the other nine non-FM02/FM06/FM10 capability definitions. The profile requires 25 capabilities in total.

This is **pathway identity and capability closure**, not a functioning D6 flux demonstration. Remaining finite inputs include:
- Glm route: fructose-6-phosphate, glutamine, acetyl-CoA and UTP;
- mDAP route: L-aspartate, pyruvate and succinyl-CoA;
- cofactor pools: NADP+, Mg2+, PLP and Zn2+;
- water/proton availability and the finite ATP reserve.

GlmS can supply the L-glutamate consumed by DapC once its own glutamine and fructose-6-phosphate inputs are available. The oxidative PPP can supply the two NADPH equivalents consumed by Asd and DapB once glucose and a finite NADP+ pool are available. The 10 nM D1 glucose estimate is very slow, so the NADPH route is likely substrate-limited until the first run is measured.

The GlmU reaction consumes UTP to form UDP-GlcNAc; no UTP synthesis/salvage route or finite UTP starting quantity is yet connected. This is a material and energy-budget gap, not permission to create UTP for free. The route also stops at UDP-GlcNAc and meso-DAP: UDP-MurNAc-pentapeptide assembly, lipid-II carrier loading/cycling, translocation, glycan polymerization and cross-linking remain outside this precursor closure.

**ATP accounting correction:** the earlier audit's possible double-debit concern is resolved by the shared runtime contract. The existing regression test atp_material_stoichiometry_debits_the_single_atp_reserve_once_and_credits_adp verifies that an ATP material input plus its matching per-extent ATP specification debit the authoritative ATP reserve once and credit ADP once. This is software accounting evidence, not proof that the biological pathway is viable.

## 7. First-run failure diagnosis

Record, at minimum, each operation/tick's (including explicit elapsed seconds for kinetic operations):
- environmental glucose/aspartate stocks and local concentrations;
- internal free glucose, lactate and relevant precursor pools;
- ATP reserve and all ATP debits/credits;
- D6 precursor and cofactor availability;
- PG total and regional quantities;
- carrier available/engaged/recovery partitions;
- MReB scaffold and non-scaffold quantities;
- mechanical loads, resistance, stress, damage and repair demand;
- all transaction IDs, state revisions and rejection reasons.

Classify a failed run before changing parameters:
- environmental supply/gradient limitation;
- transporter or capability limitation;
- missing precursor/cofactor or bootstrap budget;
- energy deficit;
- product/waste accumulation;
- mechanical overload;
- repair capacity/stoichiometry deficit;
- invalid or incomplete implementation/transaction.

Change the smallest causal input supported by the trace. Do not tune unrelated parameters or suppress a failure by replenishing a depleted inventory.

## 8. Provenance and confidence ledger

| Parameter group | Evidence class | Confidence | Key transfer limitation |
|---|---|---|---|
| Capsule geometry | Approved profile input / analytic derivation | High for model geometry | Not a universal biological size |
| World patch count, volume, T, pH, pressure, aspartate | Existing synthetic-world profile | High for configured scenario | Synthetic scenario, not a measured lake |
| Glucose 10 nM per 1 nL patch | Provisional freshwater allocation | Low-moderate | 5–20 nM is an exploratory scenario bracket from freshwater free-sugar observations, not a glucose-specific measured interval |
| Membrane lipid count | Model-derived from area and footprint | Moderate-low | Lipid footprint and leaflet organization are approximate |
| PG 67% headgroup fraction | Literature comparator | Low-moderate | Strain and growth-condition specific; remainder aggregate |
| Whole-wall thickness/cross-linking | Literature comparator | Low-moderate | Different LAB strain/chemotype, preparation and growth-state transfer |
| PG mass | Model-derived from dry-mass and PG-component bounds | Low-moderate | Broad allometry and species-level composition uncertainty |
| MReB total pool | Literature comparator | Moderate | E. coli K-12 reference, not M1 |
| MReB scaffold contour-equivalent amount | Exploratory model-derived comparator only; not used in T0 | Low | Combines native E. coli total-pool and polymer-imaging comparators; bundle multiplicity and growth-condition transfer unresolved |
| MReB filament geometry/modulus | Literature/model comparator | Low-moderate | Different species and modeling assumptions; whole-cell stiffness contribution is not a direct M1 load share |
| PG carrier pool | Literature comparator | Low | Whole-cell reference estimate, not direct M1 carrier census |
| ATP 2.4–3.5 mM | Literature comparator | Moderate | L. lactis at 30 °C under glucose-fed fermentation |
| D1 | Provisional passive-facilitated rate law implemented; runtime duration/production capability integration incomplete | Low | Glf comparator kinetics and reversible occupancy-difference law are not M1-fitted |
| D3/D4/D6/D7/D8 execution | Mechanism/integration state | Not a parameter confidence question | Missing execution contracts cannot be filled by numeric estimates |
