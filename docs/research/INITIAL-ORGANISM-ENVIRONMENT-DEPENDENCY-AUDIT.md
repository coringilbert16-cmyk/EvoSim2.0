# Initial Organism–Environment Dependency Audit

**Status:** PRELIMINARY AUDIT — evidence and governing contracts reviewed; no new biological pathway, molecular species, numerical value, or transformation approval is made by this document.

**Scope:** Establish the environmental material/condition dependencies implied by the approved initial MVS profile: one genome-configured heterotrophic prokaryote in a finite, closed freshwater environment. This audit separates (a) requirements already explicit in governing documents, (b) implications that follow at a coarse material/element level, and (c) unresolved details that require the approved genome/capability records and the actual individual transformation definitions.

**Governing sources:** [Master Charter](../EVOSIM-2.0-MASTER-CHARTER.md); [Step 7.8 Configuration and Parameters](../STEP-7.8-CONFIGURATION-AND-PARAMETERS.md); [Step 0.1 Environmental Model and Generation Specification](../STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md); [Decision Status Register](../DECISION-STATUS-REGISTER.md); [Environment-First Blueprint](../ENVIRONMENT-FIRST-BLUEPRINT.md).

## 1. Governing organism profile — established

The initial MVS is one genome-configured heterotrophic prokaryote. Its profile capability intent includes:

- Local acquisition of environmental materials.
- Fermentation of an accessible glucose-based substrate.
- Required biosynthesis and assembly.
- Maintenance and repair.
- Movement.
- Optional growth and conditional reproduction.
- Turnover and recycling where supported by valid transformations.

The organism begins alive, viable and functional, with a configured genome/information state, functional boundary, internal aqueous environment, protein machinery, structural support, internal material reserves and ATP reserve.

Viability is distinct from growth and reproduction. Growth is optional; reproduction is conditional and is not guaranteed. The environment is finite and closed in the initial MVS: no implicit replenishment, atmospheric oxygen exchange or external energy input.

These are profile-level capability intentions, not proof that every detailed transformation, transporter, pathway equation or rate law is already executable.

## 2. Preliminary environmental dependency matrix

| Dependency | Environmental requirement | Organism-side use | Status / qualification |
|---|---|---|---|
| Water | Finite physical water inventory in the local aqueous environment | Internal aqueous medium; transport and biochemical processing | REQUIRED at coarse level. Water availability means physical quantity; acquisition/access depends on organism capabilities. Exact uptake mechanism and amount are open. |
| Fermentable carbon/energy substrate | Accessible glucose-based substrate, represented as an environmental material and acquired into the organism | Fermentation supplies ATP and contributes carbon for biosynthesis | REQUIRED by the approved profile. The internal functional resource mapping includes usable carbohydrate R6. Exact glucose concentration, uptake rule, fermentation pathway, yield and products remain unresolved. |
| Nitrogen | One or more environmental nitrogen-bearing material sources compatible with configured assimilation capabilities | Biomass and synthesis of nitrogen-containing functional materials | REQUIRED according to configured biomass composition. The specific chemical form(s), uptake and assimilation transformations are not yet established by the repository-level organism profile. Do not assume nitrate use or a particular reduced-N pathway. |
| Phosphorus | One or more environmental phosphorus-bearing material sources compatible with configured assimilation capabilities | Biomass and phosphorus-containing functional materials, including information/material-energy machinery as configured | REQUIRED according to configured biomass composition. Exact species, uptake and assimilation route remain open. |
| Sulfur | One or more environmental sulfur-bearing sources if sulfur is present in configured biomass and functional machinery | Biomass and sulfur-containing functional materials | REQUIRED where specified by configured biomass composition. Sulfate versus reduced sulfur use must not be assumed without a compatible capability/transformation. |
| Other essential elements / inorganic constituents | Only those additional elemental or ionic constituents required by the configured biomass, catalysts, cofactors and active transformations | Biosynthesis, catalytic function, structural/material function and maintenance | CONDITIONAL on the approved organism composition and transformations. Do not create a universal exhaustive ion list. |
| Environmental conditions | Initial profile reference conditions include 20 °C, 101.325 kPa and pH 7.2; temperate near-neutral freshwater | Conditions under which active capabilities and transformations operate | Initial reference values are profile-approved. Organism-specific operating ranges, tolerances and transformation-dependent limits still require verification. |
| Oxygen | No oxygen dependency is implied; dissolved oxygen is retained only if an active process requires it | No aerobic metabolism may be silently assumed for the fermentative initial profile | NOT REQUIRED by current profile intent. The closed MVS has no implicit atmospheric oxygen exchange. |
| Environmental energy-source record | No separate external energy source is implied in the closed initial MVS | ATP is generated through valid substrate-coupled transformations | EMPTY unless an explicitly approved active process requires a source. Glucose chemical energy is not a second spendable reserve; ATP is the single intracellular currency. |
| Abiotic organic compounds | May exist only if scientifically justified and relevant to the active profile | Potential source only if the organism has a compatible acquisition/transformation capability | OPTIONAL, not a substitute for a required substrate and not an assumed biomass pool. |
| Biological organic matter / detritus — EVO-MAT-002 | No pre-existing external biological biomass, dead organisms, biological waste or detritus | Biological material enters environmental pools only through the simulated evolutionary tree | EXCLUDED from initial conditions under the approved evolutionary-origin rule. |

## 3. Internal resource synthesis dependencies — do not confuse with environmental inventory

The canonical R1–R10 types are internal functional resource categories, not a list of environmental chemicals. Environmental materials must not be relabeled as R-types merely because they contain the same elements.

The approved functional categories are:

- R1 water.
- R2 amino-acid building blocks.
- R3 functional proteins.
- R4 lipid precursors.
- R5 functional lipids.
- R6 usable carbohydrates.
- R7 stored carbohydrates.
- R8 structural carbohydrates.
- R9 information-material precursors.
- R10 heritable information-bearing material/state.

Preliminary implications:

1. Environmental water and glucose-based substrate are acquired and transformed into organism-owned pools; their environmental quantities remain separately accounted.
2. Nitrogen, phosphorus, sulfur and other required constituents must be acquired in forms compatible with the organism's capabilities, then incorporated through valid transformations into the internal materials needed for biomass and machinery.
3. R2–R5 and R8 are not assumed to be imported as ready-made environmental biological material. The profile intends required biosynthesis/assembly; whether every required precursor and conversion is covered must be checked against the approved transformation definitions.
4. R7 storage is not a prerequisite for baseline viability unless the configured capability/process explicitly makes it one.
5. R9 precursors and the R10 information-bearing state must be available for the configured information system. The initial organism is initialized with its heritable information state; reproduction requires valid copying/inheritance and material/energy accounting. The exact precursor and copying requirements need actual individual transformation definitions and genome-contract review.
6. Functional proteins, lipids, structural materials and information carriers are organism-owned materials/structures once incorporated. They must not also be counted as free environmental inventories.

These are dependency relationships, not new approved biochemical pathways or exact molecular recipes.

## 4. Lifecycle distinction

| Scenario | What must be supported | What must not be assumed |
|---|---|---|
| Initial viable organism | Existing configured organism structures, information state, internal pools and finite ATP reserve; environmental conditions compatible with its active profile | That the environment must immediately provide every material already incorporated into the initial organism |
| Baseline maintenance/viability | Valid maintenance/repair and essential acquisition/energy processes, with finite material and ATP accounting | Growth or reproduction as a condition of viability |
| Growth | Additional acquired constituents, synthesis/assembly capacity, ATP, space and valid growth transformations | Guaranteed growth or unlimited resource access |
| Reproduction | Information copying/inheritance, additional biomass/structures, material acquisition, ATP, space and successful offspring establishment | Guaranteed reproduction, free daughter biomass or unaccounted recycling |
| Turnover/death/recycling | Only transformations and fates explicitly supported by capabilities and approved rules | Automatic release, disappearance, ATP transfer or recycling of all remains |

## 5. Critical unresolved questions

The following prevent this preliminary matrix from becoming a final constituent-by-constituent environmental specification:

1. **Genome/capability inventory:** What exact acquisition, transport, fermentation, biosynthesis, assembly, repair, movement, storage, copying and recycling capabilities are enabled in the initial genome?
2. **Individual transformation-definition audit:** For each approved transformation definition, identify exact inputs, outputs, required catalysts/capabilities, conditions, ATP coupling, material balance, rate/capacity and whether it is needed for baseline viability, growth or reproduction. The supplied foundations establish seven functional categories and a common definition contract, but do not enumerate individual transformation definitions or establish a fixed rule count. The authoritative individual definitions must be identified before finalizing this mapping.
3. **Biomass composition:** What elemental/constituent composition is actually configured for the initial organism and its structures? This determines which N, P, S and additional elements must be supplied.
4. **Chemical-form compatibility:** Which specific environmental forms can the configured organism acquire and assimilate? Do not infer nitrate, sulfate, phosphate or trace-metal uptake solely from their environmental presence.
5. **Membrane/acquisition mechanics:** What selective boundary and transport capabilities are represented? Exact permeability/transport rules remain open and must not be invented in the environmental recipe.
6. **Fermentation accounting:** Which approved pathway is used, and what are its balanced products, ATP yield, material outputs and environmental consequences? No numerical execution should precede this.
7. **Condition limits:** What temperature, pH and other condition ranges are required by the actual active transformations, rather than generic assumptions about prokaryotes?
8. **Local availability:** How do placement, footprint and adjacent-patch distribution affect acquisition opportunities? Movement mechanics and environmental transport laws remain separate unresolved contracts.

## 6. Recommended next audit pass

Proceed in this order:

1. Retrieve/read back the canonical genome and capability records, and inventory actual individual transformation definitions from the authoritative specification.
2. Build a definition-by-definition table for each actually identified transformation: inputs, outputs, elemental constituents, ATP effects, capabilities, conditions, and lifecycle scenario.
3. Crosswalk every required input to an environmental material family/recipe and classify it as mandatory, conditional or unnecessary for the initial profile.
4. Derive the minimum environmental constituent list from the configured organism's actual biomass composition and active transformations.
5. Only then finalize the numerical research-variable matrix and select data sources/analytical forms for each constituent.

**Audit conclusion:** The current evidence establishes a coarse minimum dependency set—water, accessible glucose-based fermentable substrate, nitrogen, phosphorus, sulfur where present in configured biomass, and any additional constituents required by that biomass and its active transformations. It does not yet establish the exact chemical species, molecular pathways, uptake mechanisms, elemental ratios, numerical concentrations or rates. Those remain deliberately open pending the genome/capability and actual transformation-definition crosswalk.
