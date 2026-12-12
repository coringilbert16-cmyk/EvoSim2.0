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

**Evidence:** freshwater studies report individual dissolved free sugars commonly in the low-nanomolar range; a freshwater lake study reports individual free saccharides typically around 5–50 nM, and a broader freshwater review reports glucose commonly around 5–20 nM. This is a freshwater comparator range, not a measurement from the exact synthetic lake represented by EvoSim.

Sources:
- Jørgensen & Jensen (1994), freshwater dissolved free carbohydrates: https://academic.oup.com/femsec/article/14/1/79/569558
- Review of low-molecular-weight compounds in lakes and oceans: https://www.frontiersin.org/journals/microbiology/articles/10.3389/fmicb.2013.00324/full
- Freshwater lake glucose concentrations and turnover: https://aslopubs.onlinelibrary.wiley.com/doi/abs/10.1002/lno.11360

This field is a finite initial environmental stock. It is not continuously replenished. The world builder must materialize it as exact patch-owned glucose inventories with the configured phase and volume semantics; a concentration label alone is not an inventory.

**Important D1 limitation:** the source concentration can now be assigned, but the approved passive/facilitated D1 realizer is not yet production-calibrated. The Zymomonas mobilis Glf evidence gives a passive-facilitator precedent, but its reported apparent glucose affinity is in the millimolar range, far above this nanomolar environment. Other high-affinity glucose systems found in the literature may be proton-coupled or otherwise energized and cannot be substituted for the approved ATP-neutral passive route. Therefore the environmental glucose field is resolved provisionally; production D1 flux is not.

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

**Implementation consequence:** the material catalog needs an explicit coarse-grained other-lipid identity if the current PE/PG/cardiolipin tokens cannot represent the aggregate without mislabeling it. No exact lipid species should be fabricated.

### Peptidoglycan sacculus

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Wall thickness | 17 nm nominal | Early-growth Lactiplantibacillus plantarum comparator |
| Thickness sensitivity | 17–45 nm | Reported growth-state range; not a universal interval |
| PG cross-linking index | 37.5% nominal | L. plantarum comparator during exponential growth |
| Dry cell mass estimate | 105–386 fg | Broad bacterial dry-mass comparator/allometry |
| PG mass fraction | 8.2–14% dry mass | Provisional Gram-positive/Lactobacillales comparator bounds |
| PG mass | 22 fg nominal | Derived from 200 fg nominal dry mass × 11% |
| PG mass sensitivity | 8.6–54 fg | Propagated broad dry-mass and PG-fraction bounds |

The 8.2% lower anchor is the reported sum of amino-sugar components in a Gram-positive comparator, while the 14% upper anchor is the reported upper PG-component mass fraction in the quantitative assay. These are not direct measurements of the M1 mDAP wall. The broad dry-mass range is derived from published bacterial cell dry-mass/volume relationships and is deliberately retained as uncertain.

For the first typed inventory, represent PG on a **mass basis** using the existing coarse-grained PG repeat-unit-equivalent identity, with a nominal 22 fg and the stated sensitivity interval. Do not pretend this establishes an exact muropeptide count or molecular formula. The approved mDAP-at-MurE chemotype and DapD→DapC→DapE→DapF succinylase route remain in force.

The 17 nm wall thickness is a geometry/mechanics input. It must not be used as a shortcut to invent a localized damage deficit. The deficit must still be generated by the actual committed mechanical-damage operation and its material accounting.

Evidence:
- Lactobacillales PG thickness and L. plantarum comparator evidence are reconciled in the 2026-12-12 structural evidence audit.
- Pismennõi et al. (2023), quantitative PG components in Gram-positive and Gram-negative bacteria: https://www.mdpi.com/2076-2607/11/9/2134
- LAB cross-linking index review, including 37.5% for L. plantarum: https://link.springer.com/article/10.1186/1475-2859-13-S1-S9

### MReB-like cortical scaffold

| Parameter | First-run value | Evidence and limits |
|---|---:|---|
| Total cellular MReB reference pool | 17,000 molecules | Slow-growth E. coli K-12 comparator |
| Scaffold-incorporated fraction | 50% nominal | Explicit provisional hypothesis from a heterologous MReB polymerization comparator |
| Scaffold MReB | 8,500 molecules | Derived |
| Non-scaffold MReB | 8,500 molecules | Derived; remains an organism-owned pool, not a second copy |
| Sensitivity scenarios | 25%, 50%, 75% scaffold fraction | Exploratory scenario bracket, not a measured biological interval |
| Filament contour length | 220 nm nominal | Literature/model comparator; use 100–500 nm for sensitivity |
| Protofilament radius | 3.2 nm | Literature-derived structural estimate |
| Axial monomer spacing | 5.1 nm | Literature-derived structural estimate |
| MReB Young’s modulus | 2 GPa | Model-derived actin-homolog comparator |

At the nominal point, 8,500 scaffold-associated monomers at 5.1 nm axial spacing and 220 nm nominal filament length imply approximately 197 protofilament-length equivalents. The 100–500 nm length sensitivity gives approximately 87–434 equivalents. These are derived coarse-grained geometry counts, not observed M1 filament counts. The model must preserve the discontinuous membrane-proximal network; it must not turn it into a continuous shell.

The 50% scaffold fraction is deliberately provisional. Its supporting polymerization result comes from a heterologous system and is not a direct M1 measurement. It is now permitted as a first-run hypothesis under the user's approved estimate-and-test approach, but must remain tagged as low-confidence and be varied during sensitivity testing. The total 17,000-molecule pool must not be assigned wholly to the scaffold.

Evidence:
- BCC206 total-cellular MReB abundance and identity audit.
- BCC207 filament-organization evidence audit.
- Dersch et al. (2020), MReB membrane-associated polymerization and bundle structure: https://pmc.ncbi.nlm.nih.gov/articles/PMC7641798/
- MreB filament mechanical model and protofilament diameter/elasticity assumptions: https://pmc.ncbi.nlm.nih.gov/articles/PMC3136767/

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

For the amount conversion, use the same study's intracellular-volume relationship of approximately 1.67 µL per mg dry cell mass. With a 200 fg nominal dry mass, the derived intracellular aqueous volume is approximately 0.334 fL. Therefore:

- Nominal ATP reserve: 3.5 mM × 0.334 fL ≈ 1.17 × 10⁻¹⁸ mol.
- Active-state sensitivity at 2.4 mM: approximately 8.02 × 10⁻¹⁹ mol.

This is one organism-owned ATP reserve, not a second cytosolic ATP pool. ATP remains the single abstract spendable intracellular energy currency. D1 has exactly zero direct ATP effect; D2 retains the approved net yield of 2 ATP equivalents per glucose equivalent.

Source: Even et al. (2002), Lactococcus lactis energetic parameters and intracellular ATP concentrations: https://onlinelibrary.wiley.com/doi/full/10.1046/j.1365-2958.2002.03086.x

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
1. Add/confirm the coarse-grained “other membrane lipid family” material identity and bind all estimated structural values to exact catalog/profile versions.
2. Bind the selected membrane, PG, MReB and carrier values into the existing M1 founder structure inputs; preserve each parameter's evidence and uncertainty.
3. Derive the exact PG regional partition from the existing profile-owned surface-region geometry and validate its sum against the parent inventory.
4. Close the D1 passive-realizer law at the chosen freshwater glucose concentration without substituting PTS, proton symport or ATP-driven transport.
5. Populate finite D6 precursor/cofactor inputs and establish the D4 source path or another already-approved finite source strategy.
6. Supply the eleven missing production capability definitions/instances, genome/R10 material, and finite acquired-material stock.
7. Complete D3 product export/disposition and D7 PG assembly/turnover.
8. Calibrate the existing transverse-bending damage model from the selected material/geometry inputs, then run a controlled damage-and-repair trace through D6/D7/D8.
9. Initialize the Founder in the real 721-patch world, execute biological operations (not merely advance the clock), and inspect the same authoritative Rust snapshot in the browser renderer.

The browser/WASM bridge for the environment already exists and has passed automated browser smoke testing. It currently displays the 721-patch world and zero organisms. The remaining renderer task is to initialize and publish the Founder, display its actual body/structures/material state, and reflect committed damage and repair. Do not describe the environment bridge itself as still missing.

**M1 remains NOT DEMONSTRATED** until one Founder operates and maintains itself over simulation time in this finite world, with no hidden replenishment or free energy, and is visible from authoritative engine state.

## 7. First-run failure diagnosis

Record, at minimum, each tick's:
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
| Glucose 5–20 nM | Literature comparator | Moderate | Freshwater studies differ by lake, season and assay |
| Membrane lipid count | Model-derived from area and footprint | Moderate-low | Lipid footprint and leaflet organization are approximate |
| PG 67% headgroup fraction | Literature comparator | Low-moderate | Strain and growth-condition specific; remainder aggregate |
| PG thickness/cross-linking | Literature comparator | Moderate | Other LAB strain and growth-state transfer |
| PG mass | Model-derived from dry-mass and PG-component bounds | Low-moderate | Broad allometry and species-level composition uncertainty |
| MReB total pool | Literature comparator | Moderate | E. coli K-12 reference, not M1 |
| MReB scaffold fraction | Provisional estimate | Low | Heterologous polymerization evidence, not direct M1 measurement |
| MReB filament geometry/modulus | Literature/model comparator | Low-moderate | Different species and modeling assumptions |
| PG carrier pool | Literature comparator | Low | Whole-cell reference estimate, not direct M1 carrier census |
| ATP 2.4–3.5 mM | Literature comparator | Moderate | L. lactis at 30 °C under glucose-fed fermentation |
| D1/D3/D4/D6/D7/D8 execution | Mechanism/integration state | Not a parameter confidence question | Missing execution contracts cannot be filled by numeric estimates |
