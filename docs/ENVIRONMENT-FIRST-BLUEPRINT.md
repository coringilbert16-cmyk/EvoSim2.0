# Environment-First Blueprint — High-Productivity Lake-Like Reference Environment

> **Purpose:** Define what the initial reference environment represents before selecting numerical resource values. This blueprint constrains subsequent research to information needed by the simulation.
>
> **Status:** The three environment-character decisions in §1 are user-approved and ESTABLISHED (2026-12-02). The conceptual organization in §§2–7 is the working environment definition derived from those decisions and existing project contracts. Items explicitly marked OPEN are not silently decided.
>
> **Governing sources:** [Decision Status Register](DECISION-STATUS-REGISTER.md); [Step 0.1 Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md).

## 1. Approved identity and scope

| Dimension | Approved definition | Status |
|---|---|---|
| Ecological character | **High-productivity freshwater lake-like environment.** The reference is deliberately selected as a scientifically plausible high-productivity case, not a global average. | ESTABLISHED |
| Physical structure | **Mixed structure:** represent the water column, sediment, and shoreline/nearshore variation as relevant environmental domains. | ESTABLISHED |
| Research scope | **Essential only:** investigate and represent what is needed for the simulation's environmental state, organism survival, resource acquisition, interactions and required environmental processes. Exclude nonessential ecological detail. | ESTABLISHED |
| Reference typicality | A deliberately selected, scientifically plausible baseline. “High productivity” is the selected ecological character; “typical” does not mean global average. | ESTABLISHED |
| Reference class | Lake-like. Reservoir observations contribute as a separately traceable evidence stratum; rivers remain comparative and are not silently pooled. | ESTABLISHED |

High productivity is an ecological characterization, not a numerical nutrient prescription. It does not automatically assert a specific lake subtype, exact trophic index, permanent algal bloom, hypoxia, cyanobacterial dominance, or a particular climate or season. Those would require separate evidence and, where they alter the model, explicit decisions.

## 2. Conceptual environment

The environment is a finite, spatially heterogeneous freshwater lake system. It is not a uniform tank of water and not a full hydrological digital twin.

Its essential structure has three connected domains:

1. **Water column** — the aquatic medium in which dissolved materials, suspended/particulate material, gases and organisms can be present. Water-column conditions and inventories are local to the relevant world patches.
2. **Sediment** — a distinct bottom-associated material domain. It can contain mineral material and deposited organic/particulate material. Sediment-associated material is not automatically dissolved or biologically available.
3. **Shoreline/nearshore** — spatial transition areas where water, bottom material and adjacent shallow-water conditions differ from open-water patches. These areas support spatial variation; they are not a separate terrestrial biome in this initial environment.

These domains are connected, but their material pools and states must not be conflated. For example, suspended particulate matter, deposited sediment material and dissolved species are different environmental states even if material can move between them through later modeled processes.

The finite axial-hex patch tessellation remains the horizontal spatial foundation. Under EVO-WORLD-002 the world is three-dimensional: every patch has the same invariant depth h and patches stack vertically. BCC193 establishes the first-profile M1 geometry at centre spacing `d = 107.4569931823542 µm`, nominal effective depth `h = 100 µm`, and geometric volume 1.0 nL per patch; these values are profile-scoped. This supersedes BCC186's earlier centre spacing. The first M1 reference world has a user-approved regular pointy-top axial-hex horizontal footprint of radius 15 patches (721 patches) and is initially exactly one patch thick: one occupied patch at every horizontal (q,r) coordinate. This is a profile choice, not an engine limit. The world representation must continue to support future vertical stacks, including differing explicit patch counts per column. This is a layered axial-hex prism world, not a permanently two-dimensional grid and not an unrestricted cubic voxel grid.

## 3. Spatial and physical representation

### 3.1 Patch-based representation

Each hex patch is the local spatial accounting unit. Its environment may contain the applicable water-column state, sediment-associated state and shoreline/nearshore classification or properties. A patch need not contain every domain or every material.

The world should support:
- open-water patches;
- nearshore/shallow-water patches;
- bottom/sediment-associated state;
- spatial variation in material inventories and relevant conditions.

The categories describe environmental context, not a required fixed map layout. A recipe or user-authored configuration determines where those contexts occur.

### 3.2 Uniform patch depth and stacked water-column representation — EVO-WORLD-002 ESTABLISHED; HYDROLOGY MECHANICS OPEN

- Every individual patch is a uniform-depth prism with the same world-configured depth h. No patch has its own independently variable geometric depth.
- Three-dimensional space is represented by vertically stacking explicitly present patches at the same horizontal axial coordinate (q,r), distinguished by layer index k.
- The number of stacked patches may differ by horizontal column. Local vertical extent is therefore represented by patch count × h, not by a continuous per-patch depth field.
- The initial single-cell MVS uses one patch depth. This is sufficient for the initial ecosystem and is not a permanent one-layer limit.
- Patch volume is derived from planar hex area and uniform depth: A=(√3/2)d² and V=A·h. BCC193 establishes first-profile M1 values d = 107.4569931823542 µm, h = 100 µm, and V = 1.0 nL per patch; the radius-15 horizontal footprint and one-layer initial M1 stack count are approved; future profiles may configure explicit multi-layer stacks.
- The 2026-12-02 continuous nonuniform per-patch bathymetry field and 2D-only aggregated water-column representation are superseded. The approved connected-water equalization by water-surface elevation remains a high-level target, but it must be reconciled to discrete stacked columns.
- Bed datum, water-surface derivation, wet/dry semantics, partial occupancy of the top patch, and whether gaps/overhangs/disconnected columns are permitted remain open. Do not invent them.

### 3.3 Connected-water equalization and hydrological scope — ESTABLISHED PRINCIPLE; MECHANICS OPEN

Water-bearing patches that are connected through adjacent hex edges exchange water and tend toward equalization of **water-surface elevation**. Connected water-bearing columns retain the approved tendency toward a common water-surface elevation, subject to their base elevations and any explicitly modeled barriers or disconnected components. Local vertical extent is represented by differing counts of uniform-depth patches; exact equalization mechanics in the discrete model remain open.

Water transfers must:
- occur only between adjacent patches under the existing spatial-transfer constraint;
- conserve total water within a closed world, except for separately configured and accounted boundary fluxes;
- change the donor and receiving patches' local water quantities/depths consistently;
- respect whether patches are water-connected and any explicit barriers or dry/land state.

This is an approved high-level hydrological behavior and equalization target, **not** approval of a particular flow equation, rate, timestep, stability method, or fluid-dynamics model. The exact surface-gradient calculation, flow capacity/rate, update order, wetting/drying behavior and numerical treatment remain open. Do not silently select a detailed hydrodynamic solver.

The reference environment remains a static **initial condition** at generation time. Water equalization is a runtime environmental process to be specified for the appropriate simulation milestone; it does not mean the initial recipe must automatically flatten all water depths or mutate the world during configuration. Seasonal succession, storms, lake-level schedules and external inflow/outflow remain outside this initial definition unless separately approved. The existing boundary-condition contracts remain authoritative; no implicit external replenishment or atmospheric exchange is authorized.

## 4. Essential environmental state domains

The following is the proposed minimum inventory/state taxonomy. It is a model-facing grouping, not a claim that every listed pool must be populated in every patch or that every constituent must be tracked separately.

| Domain | What it represents | Modeling treatment |
|---|---|---|
| Physical water | Water quantity and the volume basis needed for concentration/phase calculations | Explicit physical quantity; do not add a separate accessibility score |
| Dissolved inorganic materials | Major dissolved ions and the selected dissolved inorganic nutrient/carbon species required by the profile | Identified aggregate material/species inventories; retain composition only to the resolution required for derived properties and organism processes |
| Dissolved organic materials | Dissolved organic substrates/materials that an organism may acquire or transform | Aggregate material pools unless a specific species distinction is necessary |
| Particulate organic materials | Suspended or particulate organic matter that is not dissolved | Separate from dissolved organic material; retain only distinctions required for deposition, consumption or transformation |
| Mineral/solid materials | Mineral and other solid environmental materials, including sediment-associated inventories | Aggregate material identities with composition where needed; do not infer bioavailability from composition |
| Dissolved gases | Gas species needed by active biological processes or environmental derivations, especially oxygen and inorganic carbon species where applicable | Optional/profile-dependent; do not require oxygen universally or add unused gases |
| Biological material and detritus | Biomass, remains or other biological material pools only where active organism capabilities/processes use them | Include only when they participate in a defined resource, transformation or accounting pathway |
| Environmental energy inputs | External environmental energy sources, such as light, if an enabled organism capability uses them | Optional source records; distinct from substrate inventory and intracellular ATP |

**Conditions and derived properties** are not additional material inventories. Temperature, pH and other conditions are represented only where needed by an active process, profile requirement or derivation. Salinity remains derived from dissolved composition using an approved metric and basis; it is not an independent arbitrary resource.

### 4.1 Essential-versus-conditional rule

A domain is included in the initial profile only if at least one of the following is true:
- an approved organism capability or transformation requires it;
- it is needed to represent a selected physical compartment or material phase;
- it is an input to a required derived property or validation rule;
- it is necessary to preserve material/energy accounting or an explicitly modeled environmental process.

If none applies, it is excluded from the essential profile or left as an optional extensibility point. “Scientifically measurable” alone is not sufficient reason to add a field.



### 4.2 Initial-MVS dependency crosswalk

The existing initial-MVS contract provides a more specific dependency filter than a generic lake ecosystem inventory. Apply it without turning MVS-only requirements into universal environment rules:

| Initial-MVS dependency | Environmental representation implied | Boundary |
|---|---|---|
| Glucose-based fermentable substrate (R6) | A finite, configurable environmental substrate inventory with local acquisition access | Substrate is material inventory, not an environmental ATP reserve |
| Nitrogen-bearing constituents | Environmental source material sufficient for the configured organism's required biomass composition | Exact chemical species and amounts remain unresolved |
| Phosphorus-bearing constituents | Environmental source material sufficient for the configured organism's required biomass composition | Exact chemical species and amounts remain unresolved |
| Sulfur and other essential constituents | Include only those required by the configured biomass composition and active transformations | Do not invent a universal exhaustive list |
| Physical water | Explicit water quantity and the relevant aqueous-volume basis | No separate environmental accessibility score |
| Dissolved oxygen | Optional; include only if an active initial-MVS process actually uses it | The fermentative organism must not silently depend on aerobic metabolism |
| Environmental energy source | None is implicitly present in the closed initial-MVS overlay | No implicit external energy input; substrate chemistry and ATP remain separately accounted |

The initial MVS does not require complex dissolved organic matter or particulate detritus by default. Mineral solids may be omitted or represented in aggregate unless a distinct active behavior requires more detail. The initial environment must not be populated with these pools merely because they occur in real lakes.

The reference lake's **high-productivity character** and the initial organism's **heterotrophic fermentative capability profile** are separate layers of the model. Do not invent an autotrophic community or primary-production process to make the environment appear productive. The configured environmental resource profile can express the selected ecological character; simulated production/turnover processes are included only when an active organism capability and approved process require them.

## 5. Ecological character: high productivity

The reference should express high biological production potential through the availability and cycling of resources relevant to primary production and heterotrophic use. At the conceptual level this means:
- nutrient-bearing dissolved material pools are represented where required;
- organic material production/availability and particulate/dissolved distinctions can be represented;
- sediment and water-column material pools remain distinct where relevant;
- the environment can express spatial heterogeneity rather than forcing one uniform condition;
- conditions that materially constrain active processes can be represented without hard-coding universal biological thresholds.

High productivity does **not** require pre-populating the world with a particular organism community, forcing a bloom, assuming persistent oxygen depletion, or assigning an arbitrary high value to every resource. The organism community and resulting ecological dynamics must arise from the configured state and modeled processes.

## 6. Essential environmental processes to support conceptually

The environment definition needs to leave room for the following process classes, but this blueprint does not select equations, coefficients, rates or implementation milestones:

- **Local availability and spatial redistribution:** materials can be distributed heterogeneously; later transport remains material-specific and limited to adjacent hex patches under the established constraints.
- **Water-column/sediment exchange:** deposition and, if required by an active process, resuspension or other transfers between suspended and sediment-associated pools.
- **Dissolved/particulate distinction:** phase changes or transfers are explicit processes, not silent relabeling or double-counting.
- **Gas exchange:** represented only if the selected boundary and active process require it; no implicit atmospheric exchange is introduced.
- **Biological material transformation:** organisms may acquire and transform environmental materials through their capabilities and valid transformations; the environment does not assign universal usability.
- **Environmental energy capture:** only for enabled energy-dependent capabilities, with external supply kept distinct from internal ATP accounting.

The first environment blueprint is a configuration/state definition. It does not authorize implementing these runtime processes under Step 0.1.

## 7. Explicit exclusions

To keep the model essential and tractable, the initial environment does not require:
- molecule-by-molecule or ion-by-ion agents;
- a complete taxonomic or food-web model;
- full hydrodynamic circulation or fluid mechanics;
- a complete geochemical equilibrium/speciation solver as a prerequisite;
- exhaustive trace-element or contaminant panels without an active simulation need;
- detailed microbial community composition preloaded into the environment;
- automatic seasonal, weather or watershed simulation;
- universal biological suitability scores or material “usable fractions”.

These exclusions do not prevent later extensions when a defined simulation requirement justifies them.

## 8. Open design gates before numerical research

The environment's conceptual identity, spatial representation principles, material catalogue and eight recipe structures are now established. The following details remain open; they constrain final schema and profile selection but do not all block broad evidence gathering:

1. **Patch-domain mapping:** water, sediment and shoreline domains are conceptually distinguished on the existing 2D hex world. Exact field/schema mapping and the allocation of every material domain to patches remain open.
2. **Water-flow mechanics:** the water-surface elevation equalization target is approved. The gradient calculation, adjacent-patch transfer rule, rate/capacity, wetting/drying behavior, update timing and numerical stability remain runtime mechanics for a later milestone.
3. **Essential organism dependency map:** map the active initial organism capabilities and transformations to the minimum environmental materials, conditions and phases they actually require. This is needed before finalizing which constituents are mandatory in the numerical profile.
4. **Material-pool granularity:** Levels 1–12 establish the conceptual catalogue and recipe structures. The final profile-specific material fields, composition members and derived properties still need to be mapped against the dependency requirements.
5. **High-productivity evidence interpretation:** identify defensible ecological indicators for the selected high-productivity character without equating it automatically with blooms, hypoxia or a fixed trophic class.
6. **Boundary applicability:** preserve the closed finite-world MVS overlay and its explicit boundary semantics; do not imply external inflow, atmospheric exchange or energy input without an approved profile rule.
7. **Initial map layout:** decide which spatial patterns are required for the first profile; retain user-authored recipe flexibility and do not force a single lake morphology.

## 9. Next workflow — evidence gathering and calibration

1. Continue the organism-to-environment dependency map and remaining structural decisions so the final required/optional variable set is grounded in the configured organism.
2. In parallel, continue source-level evidence retrieval and constituent-by-source coverage analysis for the approved lake-like target. The limited AWQDFGL extraction is already recorded; NLA 2022, SWatCh, PHALK and other complementary sources remain to be extracted or resolved.
3. For each candidate constituent, preserve source identity, lake/reservoir/river class, lineage, sampling context, phase/fraction, analytical method, reporting limits, censoring and uncertainty.
4. Compare class-stratified and lake-balanced distributions; do not treat pooled rows or derivative datasets as independent observations.
5. Select profile-specific ranges, nominal values and proportions only after the evidence and organism dependency map support them. No numerical baseline or recipe proportions are approved yet.

**Current status:** Environment identity and Levels 1–12 conceptual material structures are established. The organism-to-environment dependency map, detailed schema mapping and selected runtime mechanics remain open. Freshwater source research and limited raw-data extraction are underway; no calibrated numerical environmental profile has been approved.


## 10. Approved environmental material catalogue and composition architecture — Levels 1–11 (2026-12-02)

**Status:** Levels 1–11 are explicitly user-approved conceptual decisions. They establish a reusable environmental material-description, recipe, patch-profile and generation framework. They do **not** establish numerical concentrations, fixed recipe proportions, mandatory inclusion of every listed material, detailed chemical pathways, or runtime transport equations. The next phase is the separate research-backed composition assessment (Level 12), beginning with typical lake water.

### Level 1 — Environmental base materials

Environmental base materials are independently existing environmental identities/families, not R1–R10 internal resource types.

**Biologically relevant candidate families**
- Water (H₂O).
- Fermentable organic compounds, including glucose and other compatible carbohydrates.
- Nitrogen-bearing compounds, including ammonium, nitrate and amino-containing compounds.
- Phosphorus-bearing compounds, including phosphate and phosphorus-containing organic compounds.
- Sulfur-bearing compounds, including sulfate and sulfur-containing organic compounds.
- Other essential inorganic constituents, such as calcium, magnesium, potassium and iron in suitable compounds.

**Other environmental base-material families**
- Dissolved background minerals and ions, including sodium, chloride and bicarbonate.
- Carbonate minerals, including calcite and dolomite.
- Silicate minerals, including quartz and feldspar.
- Fine mineral particles, including clay minerals and fine silt.
- Coarse mineral particles, including sand, gravel and larger mineral grains.
- Dissolved organic matter.
- Organic particulate matter, including detritus, dead biomass and organic fragments.
- Dissolved gases, including oxygen, carbon dioxide and nitrogen where relevant.

These are candidate families, not claims that every material is required or usable by the initial organism. Organism-specific acquisition and processing capabilities govern usability. Describe materials at simulation-appropriate resolution; do not track every ion, molecule or mineral species unless a distinction affects chemical validity, physical behavior, accessibility, transformation compatibility, behavior or conservation.

### Level 2 — Basic environmental composites

The reusable composite families are:
1. Mineral sediment — mixtures of mineral particles such as sand, silt, clay and grains.
2. Mixed sediment — mineral sediment combined with organic material or other constituents.
3. Carbonate-rich sediment — sediment with a significant carbonate-mineral component.
4. Suspended particulate material — suspended mineral particles, organic fragments, or both.
5. Dissolved material mixture — mixtures of dissolved mineral and/or organic constituents.

These are compositional groupings, not new irreducible substances, mandatory ingredients or mutually exclusive labels. A composite retains its constituent identities and can participate in other classifications.

### Level 3 — Higher-level environmental material formations

Reusable arrangements are:
1. Lakebed sediment formation — accumulated mineral sediment, potentially carbonate-rich and/or organic.
2. Shoreline substrate formation — coarse/fine mineral materials, potentially organic, in shallow-margin and water/land transition areas.
3. Organic-rich sediment deposit — mineral sediment with accumulated detritus/organic particulate matter.
4. Water-column particulate distribution — suspended particulate material distributed through the patch water column.
5. Dissolved water-column composition — water containing dissolved mineral and organic constituents.

These describe arrangement and distribution, not new material identities. Composition and extent remain configurable.

### Level 4 — Patch coexistence and material organization

A patch supports the following related domains/descriptors:
- **Water column:** patch water inventory and local depth.
- **Dissolved constituents:** materials dissolved within the water column.
- **Suspended particles:** particulate materials carried within the water column.
- **Bed substrate:** solid materials accumulated beneath the water.
- **Shoreline/nearshore substrate:** solid materials in shallow-water and water-edge zones, including areas that may become exposed.

Dissolved constituents and suspended particles are descriptions of material within the water column, not additional water inventories. Shoreline status is determined by the relationship between substrate elevation and water level; it is not an independently additive inventory. Material can move between domains without changing identity, and transfers remain subject to the established conservation and adjacency constraints. Do not double-count water or material across descriptors.

### Level 5 — Patch material accounting

Each patch material entry distinguishes, as relevant:
1. Identity.
2. Composition at simulation-appropriate resolution.
3. Quantity.
4. Physical state (for example dissolved, suspended, solid, gaseous or bound).
5. Location/domain (water column, bed or shoreline substrate).
6. Organism-relative biological usability, including whether configured organisms can acquire and process it.

Not every entry requires every descriptor at maximum detail. Representation is proportional to what affects the simulation. Environmental presence does not imply usability. Internal R1–R10 pools arise only through compatible acquisition/transformation; environmental identities are not forced into R1–R10 categories.

### Level 6 — Representative environmental material recipe library

The initial reusable recipe templates are:
1. Typical lake water.
2. Nutrient-bearing water.
3. Suspended particulate mixture.
4. Mineral lakebed sediment.
5. Mixed lakebed sediment.
6. Organic-rich sediment.
7. Shoreline substrate.
8. Carbonate-rich sediment.

Recipes are configurable and composable, not mutually exclusive patch types or fixed compositions. Constituents retain their identities for accounting and valid transformations. Quantities and compositions will be evidence-based and remain unselected until the research assessment.

### Level 7 — Spatial assignment of recipes

The generation system supports three complementary assignment methods:
1. Direct patch-level assignment.
2. Regional assignment across selected patches, optionally with variation.
3. Procedural spatial distribution.

Procedural distribution may use the already-approved recipe families: uniform, spatial gradient, localized deposit, explicit patch-by-patch and seeded stochastic distribution. A regional rule does not imply identical quantities in every patch. These are assignment mechanisms, not new material types.

### Level 8 — Representative patch-profile library

The initial reusable patch profiles are:
1. Deep-water patch.
2. Shallow-water patch.
3. Open-water patch.
4. Sediment-rich patch.
5. Shoreline patch.
6. Exposed-bed patch.

Profiles are configurable templates, not mutually exclusive environmental categories. Actual composition follows assigned recipes, local water depth and environmental conditions. A profile does not require every possible material domain to be populated.

### Level 9 — Environmental transitions between patches

- Neighboring patches may differ gradually in depth, sediment composition and dissolved-material concentrations.
- Sharp spatial boundaries are permitted where supported by geography or localized material deposits.
- Materials may transfer between adjacent patches according to material-specific physical properties and applicable processes.
- Lake-wide uniformity is not assumed; heterogeneous inventories are allowed.
- Transfers obey material conservation unless an explicitly modeled source, sink or transformation applies.

These principles do not select transport laws, coefficients, rates or runtime algorithms. Existing adjacency and conservation constraints remain authoritative.

### Level 10 — Initial environmental generation order

The conceptual construction sequence is:
1. Generate finite hex-world geometry and patch elevations.
2. Establish initial water distribution.
3. Assign substrate materials.
4. Assign dissolved water composition.
5. Assign suspended materials.
6. Apply spatial variation and recipe-assignment rules.
7. Validate material accounting, conservation, physical states and consistency between water depth and geometry.

This is a dependency/order contract, not a requirement for separate software subsystems. Initial-world generation remains distinct from runtime environmental dynamics.

### Level 11 — Environmental material requirement categories

The initial environmental inventory distinguishes:
- **Core biological inputs:** materials needed by the configured organism's biology.
- **Environmental structure and context:** materials establishing the lake's physical and chemical character.
- **Conditional materials:** materials included when supported by the selected environmental or organism configuration.

Environmental presence does not imply biological usability. A biological requirement does not dictate one universal environmental compound as its source if a valid acquisition and transformation pathway exists. The configured organism's actual biomass composition and active capabilities determine the required sources; do not invent an exhaustive universal list.

### Scope and unresolved items

The approved framework does not select concentrations, quantities, composition fractions, recipe proportions, sediment thicknesses, exact mineralogy, comprehensive ion/species inventories, numerical environmental ranges, optional metabolism, detailed chemical pathways or runtime transport laws. These remain open for research or later specification. The eight recipes and six profiles are templates, not a claim that all must appear in every generated world.



## 2026-12-02 approval — Level 12 recipe assessments and evolutionary-origin rule

The user approved the conceptual assessments for Level 12 Recipes 1–5 and the revised Recipe 6 framework. These are composition structures only; no numerical concentrations, fixed proportions, recipe calibration, or runtime process rates are established.

### Approved Level 12 recipe structures

1. **Recipe 1 — Typical lake water:** background freshwater matrix comprising water; major dissolved cations (calcium, magnesium, sodium, potassium); major anions (bicarbonate/carbonate, sulfate, chloride); dissolved silica; dissolved organic material where justified; dissolved nitrogen and phosphorus constituents; other essential constituents; and dissolved gases where relevant. ANC/buffering is a chemical property, not an additional inventory. pH is not interchangeable with ANC. Dissolved and total nutrient measurements are distinct. This is a scientifically plausible background matrix, not a universal lake composition or a numerical baseline.
2. **Recipe 2 — Nutrient-bearing water:** an additive enrichment layer over the background water matrix. Distinguish dissolved inorganic nitrogen (ammonium/ammonia, nitrate, and nitrite where useful), dissolved organic nitrogen, particulate/bound nitrogen, dissolved inorganic phosphorus (orthophosphate), dissolved organic phosphorus, and particulate/bound phosphorus. Total N/P are aggregate accounting/measurement views, not extra inventories. Nutrient presence does not imply biological availability, a bloom, hypoxia, or contamination.
3. **Recipe 3 — Suspended particulate mixture:** fine inorganic particles; organic detrital particles; biological particulate material; and mixed particulate aggregates/flocs. Aggregation is organization of existing material, not an additional inventory. Turbidity is not a direct mass measure. Settling and resuspension transfer existing material between water-column and bed domains. Biological particles require an eligible source within the simulation's evolutionary tree under the later-approved provenance rule.
4. **Recipe 4 — Mineral lakebed sediment:** silicate mineral material; carbonate mineral material; reactive iron/manganese minerals; and conditional other secondary inorganic minerals. Particle size is an independent physical descriptor, not another material inventory. Porewater is distinct from solid sediment and is not double-counted.
5. **Recipe 5 — Mixed lakebed sediment:** mineral fraction; coarse organic detritus; fine decomposed organic matter; and mixed organomineral aggregates. Organic source provenance (inside/outside lake) and mineral association are descriptors, not additional inventories. This recipe is subject to the evolutionary-origin restriction below: biological organic matter cannot be imported from an assumed external ecosystem.
6. **Recipe 6 — Organic-rich sediment:** the initial independently populated recipe is withdrawn/reframed. It is not a required initial environmental recipe. Organic-rich sediment is an emergent formation that may develop through material generated by organisms in the simulated evolutionary tree. Its composition, provenance, decomposition state and associated mineral fraction remain traceable; no substantial pre-existing biological biomass is assumed.

### Governing evolutionary-origin rule for biological organic matter — EVO-MAT-002 — APPROVED

All **biological organic matter** in the simulated environment must originate from organisms belonging to the evolutionary tree being simulated.

- The initial environment contains no assumed pre-existing biological biomass, dead organisms, biological detritus, biological waste, or biological organic deposits from an external/pre-existing ecosystem.
- Biological material enters environmental inventories through simulated organisms' growth, metabolism, waste, death, turnover and decomposition, as supported by configured capabilities and modeled processes.
- Biological material and its transformed products retain traceable provenance to their simulated biological source where relevant to accounting.
- Abiotic organic compounds may exist only where scientifically justified and relevant. They are explicitly distinguished from biologically produced material and do not imply an external biological community.
- The environment must not spontaneously generate biological organic matter or replenish it to sustain organisms.
- Biological particulate matter in Recipe 3 and biological organic components of Recipe 5 must obey this rule.
- Recipe 6 is an emergent sediment formation, not an independently seeded initial recipe. Organic-rich deposits can accumulate only through permitted, traceable sources and transformations.
- This rule does not prohibit inorganic mineral material or scientifically justified abiotic organic compounds.

### Recipe 7 — Shoreline substrate — APPROVED

Shoreline substrate represents geological material at the submerged, partially submerged and exposed transition around the lake. Shoreline is a physical location/condition, not a separate biological ecosystem.

Four components:
1. **Consolidated mineral substrate:** exposed rock and bedrock.
2. **Coarse unconsolidated mineral material:** boulders, cobbles, gravel and sand.
3. **Fine unconsolidated mineral material:** silt and clay.
4. **Mixed mineral deposits:** mixtures of the preceding mineral materials.

Particle size, compaction, slope and exposure are descriptors, not additional inventories. Component distribution depends on local geology, wave exposure, fetch, slope, shelter and water-level variation; sheltered settings may accumulate finer material while exposed settings may retain coarser material, but these are tendencies rather than universal rules.

The shoreline may be submerged, partially submerged or exposed according to bed elevation and water-surface elevation. Material may exchange with adjacent lakebed and suspended inventories through erosion, transport and deposition. No separate terrestrial ecosystem or initial vegetation/biological debris is assumed. Biological material remains subject to the approved evolutionary-origin rule. No universal shoreline composition or numerical proportions are established.

### Recipe 8 — Carbonate-rich sediment — APPROVED

Carbonate-rich sediment is an optional geological/environmental formation, not a mandatory feature of every lakebed and not inherently a biological deposit.

Four components:
1. **Calcite-rich material:** calcite and magnesium-bearing calcite, including fine carbonate mud and larger mineral grains.
2. **Other calcium carbonate forms:** aragonite, included conditionally where the environmental chemistry and geological setting justify it.
3. **Calcium-magnesium carbonate material:** dolomite and related forms, conditional rather than assumed in every freshwater setting.
4. **Mixed carbonate sediment:** carbonate minerals combined with silicate, clay and other inorganic sediment, including marl-like mixtures.

Mineral identity and particle size are descriptors of these components, not additional inventories. Carbonate may enter as detrital geological material or form through abiotic precipitation under suitable chemical conditions. Dissolution and precipitation transfer material between solid sediment and dissolved environmental inventories; the same material must not be double-counted as both mineral and dissolved ions. Carbonate minerals may influence water chemistry and buffering through modeled dissolution/precipitation, but alkalinity or dissolved ions are not duplicate sediment inventories.

Geological/detrital and abiotic carbonate are permitted where scientifically justified. Biological carbonate, including shells and skeletal structures, is excluded from the initial environment and may appear only if produced by organisms in the simulated evolutionary tree. No universal carbonate composition, precipitation mechanism/rate or numerical proportion is established.

### Shared accounting and scope constraints

- Material identity, composition, quantity, physical state, location and organism-relative usability remain distinct as applicable.
- Dissolved, suspended, particulate, deposited, bound and porewater states must not be conflated.
- Aggregate measurements/totals do not create additional material inventories.
- Nutrient-bearing particles and organic compounds must not be double-counted as freely dissolved nutrients.
- Presence does not imply biological usability; configured organism capabilities and valid acquisition/transformation pathways govern usability.
- The recipe structures are reusable and configurable. They do not require every recipe or component to be present in every initial world.
- Numerical values, proportions, chemical pathways, sediment dimensions, transport laws/rates and runtime implementation remain open.

