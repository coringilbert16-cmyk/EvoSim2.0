# EvoSim2.0 — Transformation Matrix Register

**Status:** STRUCTURE ESTABLISHED; definition-level relationship population IN PROGRESS.  
**Scientific authority:** Live tldraw board, especially **03 — Reactions Foundation**, **02 — Shared Material System**, **14.4–14.5 — Transformations & Processes**, and the initial MVS transformation cards.  
**Decision IDs:** EVO-TRANS-001, EVO-TRANS-HIER-001, EVO-MAT-001, EVO-MAT-002, EVO-ENER-001, EVO-EVOL-001.

**Profile wiring implementation note (2026-12-07):** BCC103–BCC105 now provide generic profile-owned required-transformation manifests, exact producer-output → consumer-input handoff declarations, and unique handoff endpoint enforcement. These contracts can express and validate an approved route graph when exact definitions and ports are populated. They do not populate the D1–D7 matrix, choose source identities, resolve input origins, or establish quantity/energy sufficiency. The register remains **definition-level relationship population IN PROGRESS**; no biological route closure is implied. See [BCC103](BALANCED-CLOSURE-CYCLE-103-PROFILE-OWNED-REQUIRED-TRANSFORMATIONS.md), [BCC104](BALANCED-CLOSURE-CYCLE-104-EXPLICIT-PROFILE-TRANSFORMATION-HANDOFFS.md), and [BCC105](BALANCED-CLOSURE-CYCLE-105-UNAMBIGUOUS-TRANSFORMATION-HANDOFF-ENDPOINTS.md).

## 1. Purpose and scope

This is the working register for connecting the approved transformation architecture to material resources, biological capabilities/dependencies, structures, ATP, environmental conditions and higher-level processes. It is a linked matrix, not a second specification or execution engine. The universal transformation contract remains authoritative for every individual definition.

The initial MVS has ten registered D1–D10 operation/process entries, identified in Step 7.10.9 and Step 7.11B.3O: seven Fundamental Transformation definitions (D1–D7) and three biological ProcessDefinitions (D8–D10). Each D-number is a stable initial-profile shorthand mapped to a canonical, versioned mvs.* definition ID. D1–D10 are initial-profile identifiers, not dependency types, and do not establish a universal fixed count for all organisms or future profiles. The canonical definition IDs remain the authoritative identity.

## 2. Approved hierarchy — EVO-TRANS-HIER-001

1. **Fundamental transformations:** individual, explicitly defined operations that change material location/form, energy state, information state, structural organization or another declared state.
2. **Composite transformations:** coordinated combinations/sequences of fundamental transformations, with explicit dependencies, intermediates, conditions and complete accounting across the sequence.
3. **Biological processes:** higher-level biological functions composed from fundamental and/or composite transformations and coordinated over time by ProcessDefinitions.

All three levels use the same shared Transformation Engine and common transaction boundary. ProcessDefinitions orchestrate work; they are not atomic transformations or state owners. Seven functional categories are orthogonal classifications, not hierarchy levels. A biological process may invoke a fundamental transformation directly where appropriate. Do not assume every fundamental transformation must belong to a composite, or every composite belongs to only one process.

## 3. Common transformation record

Every identified definition is progressively populated with:

| Field | Required content |
|---|---|
| Identity | Canonical definition ID, version, name, source board card |
| Hierarchy level | Fundamental / composite / biological process / not yet classified |
| Functional category | One primary category (1–7); cross-category dependencies separately referenced |
| Purpose | Biological or environmental effect |
| Inputs | Material identities, R1–R10 pools, structures, information templates, ATP, source domain/location, quantities and conditions |
| Outputs | Products, destinations, pool/structure/information state changes, ATP changes, intermediates, residuals and waste |
| Dependencies | Required prior transformations, capabilities, machinery, templates and state prerequisites |
| Conditions | Environmental/internal conditions, compatibility and operating limits |
| Energy | ATP yield/cost/coupling; substrate-derived products remain material-accounted |
| Kinetics/capacity | Rate law family, limiting inputs, capacity, units and calibration status |
| Conservation | Constituent/material balance and ownership/location transfers |
| Execution | Evaluation snapshot, feasibility, proposal, arbitration, atomic commit and failure behavior |
| Evolution | Mutable inherited rule/capability properties; validity is not fitness |
| Status | Established scope, unresolved detail, implementation and verification status kept separate |

## 4. Identified initial-MVS transformation definitions

These ten named operation/process cards are present on board page **14.4–14.5 — Transformations & Processes**. Their approved hierarchy classification is recorded in §10. D1–D7 are Fundamental Transformation definitions; D8–D10 are biological ProcessDefinitions. The existing D-identifiers and canonical mvs.* IDs are retained as source identities for traceability pending any future schema-level identity migration.

| D-ID | Canonical definition ID | Category | Board card | Current scope/status |
|---|---|---:|---|---|
| D1 | `mvs.glucose.selective_passive_uptake` | 1 — Acquisition & Release | `shape:mvs-tx-glucose-selective-uptake-v1` | Passive route and evidence contract specified (BCC55); profile values, phase mapping, transport law/kinetics and evaluator unresolved |
| D2 | `mvs.glucose.homolactic_fermentation` | 3 — Energy Transformation | `shape:mvs-tx-homolactic-fermentation-v1` | Pathway and net stoichiometry approved; executable kinetics, product handling and costs unresolved |
| D3 | `mvs.lactate.release_export` | 1 — Acquisition & Release | `shape:mvs-tx-lactate-release-export-v1` | Release function and conserved transfer defined; transport mechanism, coupling, kinetics and capacity unresolved |
| D4 | `mvs.essential_constituent.selective_uptake` | 1 — Acquisition & Release | `shape:mvs-tx-essential-constituent-uptake-v1` | Generic acquisition contract established; element-specific source mappings, transport capabilities and kinetics unresolved |
| D5 | `mvs.essential_constituent.processing_conversion` | 2 — Breakdown & Conversion | `shape:mvs-tx-essential-constituent-processing-conversion-v1` | Functional contract established; source-specific chemistry, mappings, stoichiometry and kinetics unresolved |
| D6 | `mvs.functional_material.biosynthesis` | 4 — Synthesis | `shape:mvs-tx-functional-material-biosynthesis-v1` | General synthesis contract established; target-specific routes, input mappings, stoichiometry and costs unresolved |
| D7 | `mvs.functional_structure.assembly_construction` | 5 — Assembly & Construction | `shape:mvs-tx-functional-structure-assembly-construction-v1` | General assembly contract established; target-specific organization, material requirements and kinetics unresolved |
| D8 | `mvs.functional_structure.maintenance_repair_turnover` | 7 — Turnover, Recycling & Repair | `shape:mvs-tx-structural-maintenance-repair-turnover-v1` | General maintenance contract established; damage, turnover, recovery and kinetic parameters unresolved |
| D9 | `mvs.heritable_state.copy_inherit_offspring_establishment` | 6 — Information Copying, Inheritance & Reproduction | `shape:mvs-tx-heritable-copy-inherit-offspring-v1` | General lifecycle contract established; copying fidelity, allocation, material requirements and event parameters unresolved |
| D10 | `mvs.functional_structure.conditional_growth` | 5 — Assembly & Construction | `shape:mvs-tx-conditional-growth-v1` | General optional growth contract established; target extent, material requirements and kinetics unresolved |

This is the complete ten-entry initial-profile register specified by the current board's Step 7.10.9 and Step 7.11B.3O. D1–D10 map one-to-one to the canonical definition IDs above; the entries comprise seven atomic transformation definitions and three coordinating process definitions. The wider evolutionary model remains extensible and may acquire additional definitions or variants.

## 5. R1–R10 resource relationship register

| Resource | Functional identity |
|---|---|
| R1 | Water |
| R2 | Amino-acid building blocks |
| R3 | Functional proteins |
| R4 | Lipid precursors |
| R5 | Functional lipids |
| R6 | Usable carbohydrates |
| R7 | Stored carbohydrates |
| R8 | Structural carbohydrates |
| R9 | Information-material precursors |
| R10 | Heritable information-bearing material/state |

ATP is E, the separate single intracellular spendable energy currency, not an R-type.

The seven-category × R1–R10 relationships and general balance equations are maintained in [Transformation-Category and R1–R10 Relationship and Equation Audit](TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md). This register links those category-level relationships to named definitions. Do not infer exact coefficients or stoichiometry from category-level arrows.

## 6. Biological dependencies and capability mapping

D1–D10 identify the ten initial-profile transformations; they are not dependency-type labels. The dependency map records the prerequisites of each D-definition: required capabilities/machinery, prerequisite transformations/processes, structures, information/templates, materials and conditions. Each dependency must be sourced from an approved definition or separately approved decision. Keep unknown mappings UNDECIDED.

## 7. Material provenance — EVO-MAT-002

Biological organic matter must originate from organisms within the modeled evolutionary tree. This excludes pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits from an assumed external ecosystem. Abiotic organic compounds may be included only when scientifically justified and relevant; they must be explicitly distinguished from biological material and do not imply an external biological community. If an organic material is biogenic, its lineage/organism or originating transformation must be traceable. Provenance does not make biological material automatically accessible or usable; acquisition and processing still require compatible capabilities and valid transformations. Non-organic environmental materials are unaffected.

## 8. Matrix completion sequence

1. **Inventory reconciliation:** verify each named transformation definition against the board; distinguish fundamental operations from coordinated composites and processes.
2. **Definition extraction:** complete inputs, outputs, intermediates, residuals, conditions, capabilities and ATP consequences from the actual card text.
3. **R1–R10 links:** record direct consumed/moved/produced/assembled/recovered effects per definition; mark no-effect and unknown separately.
4. **Dependency links:** connect prerequisites, machinery/capabilities, structures, information and environmental conditions to the correct D1–D10 definition.
5. **Composite mapping:** identify which fundamental transformations are coordinated in a composite, and account for intermediate material/ATP/state across the complete sequence.
6. **Process mapping:** connect ProcessDefinitions and their activation/scheduling/lifecycle contracts to the transformations they request.
7. **Equation audit:** only derive equations when the source definition establishes the relationship and its accounting basis. Keep kinetics, stoichiometry and coefficients unresolved where not approved.
8. **Gap review:** identify missing inputs/outputs, orphan resources, unsupported capabilities, circular dependencies, unaccounted intermediates and unresolved environmental provenance.

## 9. Governing contracts and boundaries

- [Shared Material and Transformation Architecture](SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md)
- [Transformation-category and R1–R10 relationship/equation audit](TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md)
- Board: **03 — Reactions Foundation**, especially shape:universal-transformation-specification-draft and shape:reaction-resource-matrix-draft.
- Board: **14.4–14.5 — Transformations & Processes**, especially Step 7.4.1–7.4.8 and Step 7.5.1–7.5.8.

No numerical parameter, detailed molecular pathway, universal stoichiometry, fixed dependency catalogue or evolutionary advantage is approved by this register.


### 5.1 Initial-profile D1–D10 × R1–R10 direct relationship pass

This is a first-pass extraction from the individual transformation cards and the Step 7.11B.3O workload matrix. “Direct” identifies an explicit card-level relationship. “Conditional/unspecified” is not a zero; it means the exact R-pool mapping is not defined. ATP is shown separately as E.

| D-ID | Explicit R1–R10 relationship | Material location / structural effect | ATP (E) | Definition-level gap |
|---|---|---|---|---|
| D1 | R6 receives glucose-equivalent material; internal free-glucose state must remain separately identifiable from aggregate R6 | Equal environmental glucose debit and organism-owned R6 credit; transport only | **0 exactly** for the selected passive uptake definition | External/internal free-glucose activity, phase accessibility/volumes, membrane area and selectivity, FM-02 expression/abundance and sourced affinity/turnover/response, transport law, evaluation interval and operating range; see BCC55 |
| D2 | R6 consumed; lactate product is not an R1–R10 type | R6 glucose-equivalent converted to two lactate-equivalent material products | **+2 abstract ATP per glucose-equivalent** reacted; approved net yield | Rate/capacity, product tolerance/handling, operating range and kinetics |
| D3 | No R-type conversion or creation | Equal lactate-equivalent debit from organism-associated product/intermediate inventory and credit to local environmental output | Unresolved; only changes if configured route explicitly declares coupling | Transport mechanism, direction/gradient, ATP coupling, kinetics, destination capacity and tolerance |
| D4 | No canonical R-type mapping is yet fixed; selected N, P or S remains separately identified in an organism-owned constituent/precursor inventory | Environmental source material is debited and credited to the one authoritative organism-owned acquired-material inventory; constituent identities and co-constituents are retained; no conversion | ATP effect unresolved until the D4 transport strategy is selected; passive and energy-coupled strategies remain distinct, so neither a universal zero nor a fixed cost is assumed | Element-specific source compounds, receiving-pool mapping, transport strategy and rates |
| D5 | Outputs may map to established R1–R10 pools only where the compatible usable precursor function is defined; exact R mapping unresolved | Acquired constituent-bearing source material is converted to usable constituent-bearing intermediates/precursors; all coproducts/residuals remain accounted | Rule-specific; no cost or yield assumed | Source-specific chemistry, product mappings, stoichiometry, ATP and kinetics |
| D6 | Explicit target mappings: R2→R3; R4→R5; R9→R10; R6→R7 (if storage configured); R6→R8. Other inputs may include R1 and additional constituents | Synthesizes functional materials into organism-owned pools; does not assemble structures | Rule-specific; generally energy-coupled but exact costs/yields unresolved | Target-specific combinations, co-inputs, constituent balances, coproducts, ATP and kinetics |
| D7 | Target inputs include R4/R5 for the selective membrane, R8 for external support, and R2/R3 for machinery; exact combinations/quantities unresolved | Transfers compatible free pools into newly organized or modified structures; no matter creation and no duplicate free-pool count | Only where a target rule explicitly requires it | Target-specific organization, compatibility, quantities, interfaces, incomplete assembly and kinetics |
| D8 | Acts on existing structures; recovered material may return to compatible pools, but exact R mappings are unresolved | Maintains/repairs/replaces/dismantles structural material; removed material cannot remain counted as incorporated; residuals/recovery are explicit | Only as declared by the particular maintenance/repair/turnover rule | Damage model, targets, recovery fractions, residual mapping, replacement materials, ATP and rates |
| D9 | Uses a valid R10-associated heritable template/state; R9 and other R2–R8 material inputs may be required by configured stages; exact quantities/mappings unresolved | Copies/transmits heritable state, allocates material and establishes candidate offspring; parent/offspring/environment/residual accounting required | As required by configured copying, allocation and establishment rules; unresolved | Copy fidelity, variation, material mapping, allocation, strategy, ATP and event parameters |
| D10 | Uses compatible synthesized materials from configured R-pools; exact target-specific R mappings unresolved | Net structural additions only when organized, functioning structure increases; matching pool debits and occupancy updates | Only where configured; unresolved | Growth targets, material/constituent requirements, thresholds, spatial tolerances, ATP and kinetics |

**Interpretation constraints:** D1–D10 are initial-profile transformation definitions. A row's unspecified mapping must remain open, not be filled by category-level examples alone. A transformation can affect structures, intermediates or ATP without changing an R-pool. ATP is E, not an R-type. The exact molecular/constituent composition needed for conservation must be drawn from the relevant material definition and transformation card.

### 5.3 D4–D7 route-instantiation gate — BCC106 (2026-12-07)

The D4→D5→D6→D7 workload dependency is established, but it is not yet a populated executable route graph. The following distinction is binding: an approved source *direction* is not an exact material definition; a material definition is not a transport realizer; a target category is not a target-demand vector; and a graph edge is not proof of stoichiometric or energetic sufficiency.

| Route area | Existing approved direction / contract | Exact route-instance blockers before profile wiring |
|---|---|---|
| D4 nitrogen acquisition | Staged hybrid policy. Defined abiotic glutamine and/or glutamate are candidate direct N inputs. Ammonium + GS/GOGAT remains optional only if the complete heritable capability/dependency set is configured. | Exact selected species/forms and pinned material IDs/versions; source provenance and local accessibility; receiving inventory and constituent retention; transport realizer/capability and boundary compatibility; rate/capacity; ATP/coupling where applicable. |
| D4 phosphorus acquisition | Inorganic orthophosphate is the primary environmental P candidate. | Exact species/form and pinned material definition; uptake realizer, source accessibility, receiving pool, transport capability, coupling/ATP and operating limits. Presence in the environment alone is not uptake or usable-P credit. |
| D4 reduced sulfur acquisition | Cysteine is the primary environmental reduced-S candidate and a distinct amino-acid candidate. | Exact species/form and pinned material definition; transporter/uptake realizer, source provenance/accessibility, receiving inventory, coupling/ATP and downstream allocation. Do not infer sulfate reduction, cystine reduction or cysteine-to-methionine conversion. |
| D4 amino-acid acquisition | Selective hybrid policy; external membership is the subset not supplied by complete explicitly enabled internal routes. L-proteinogenic identities are a reference envelope, not a 20-source prescription. | Selected founder R3 and PG target compositions; internal synthesis capability set; derived external subset; exact accepted source material identities/forms and compatibility. Avoid double-counting N or other co-constituents already carried by acquired amino acids. |
| D4 finite T0 stock | A finite heterogeneous founder-seeded acquired-material stock is an approved test direction. | Exact component identities/versions, fractions, quantity basis, total amount, usable constituent declarations, provenance, residual disposition and route compatibility. |
| D5 source processing | Processing is a distinct conversion operation, not D4 acquisition. All intermediates, coproducts and residuals remain accounted. | For each selected source: chemically exact reactant/product forms, elemental stoichiometry, all coproducts/unreacted source/residuals, route-specific ATP/redox/cofactor effects, quantity basis and evidence-backed kinetics. BCC93/BCC95 physical-mixture mass accounting and BCC102 elemental mass-basis accounting do not infer chemical reactions or mass↔mole conversions. |
| D6 functional-material synthesis | Target families include R2→R3, R4→R5, R9→R10, optional R6→R7 and R6→R8. Each target synthesis is independently configured. | Approved aggregate R3 composition; PG support chemotype/precursor vector including stereochemistry and bridge obligations; membrane lipid configuration; exact precursor/co-input mappings, coefficients, coproducts and ATP costs/yields. |
| D7 structure assembly | Assembly transfers compatible free material into membrane, support-layer or machinery structures; it does not create matter or count incorporated material as free pool. | Selected structure composition/target extent; compatible material identities and quantities; interfaces/orientation/spatial constraints; incomplete-assembly representation; matching free-pool debits and structure occupancy updates. |

#### Cross-route constraints

- L-Ala/L-Lys may overlap between R3 and peptidoglycan demands; allocate physical amounts once. L-forms do not satisfy γ-D-Glu, D-Ala, D-Ala-D-Ala or D-Asp bridge obligations.
- D-Ala-D-Ala formation and D-Asp bridge ligation require explicit realizers; generic N/P/S processing does not provide racemization or peptide ligation.
- Orthophosphate demand is shared across the selected phospholipid, R9 and ATP-related requirements; do not duplicate the source debit or treat phosphorus as a universal ordinary-protein constituent.
- Cysteine's role in the selected R3 amino-acid composition and reduced-sulfur demand must be allocated once across those consumers.
- T0 stock and environmental source material must feed one authoritative acquired-material inventory; acquired sources retain their co-constituents and provenance.
- Every instantiated edge must use exact transformation definition versions and exact required material ports. Explicit split/merge operations are needed where material allocation is genuinely one-to-many or many-to-one; BCC105 prevents implicit endpoint reuse.
- A complete D4→D7 route must close material/constituent and energy accounting at the shared transaction boundary. A valid typed edge alone is not route sufficiency.

#### Execution order for closing the gate

1. Select the minimum founder target-demand values already required by the profile contract: R3, peptidoglycan support and membrane.
2. Pin the exact material-definition versions and evidence/provenance for each selected target and source.
3. Derive the internal synthesis capability set and resulting external source subset; resolve the approved staged N strategy without assuming ammonium assimilation is enabled.
4. Instantiate only the necessary D4 acquisition operations and exact receiving inventories.
5. Instantiate D5 only for sources that require conversion, with complete chemical/elemental, coproduct, residual and ATP/redox accounting.
6. Instantiate D6 per target product and D7 per structure operation, with exact port-to-port handoffs and explicit allocation/assembly effects.
7. Validate first-action/bootstrap sufficiency and one D8 maintenance cycle using the same resource accounting and atomic commit boundary.

**Current conclusion:** The matrix contains the correct high-level dependency chain and approved source policies. The immediate blocker is target/source instance selection and evidence-backed route data—not another generic transaction category. No D4–D7 executable route, recipe, founder viability or M1 completion is claimed.

**Supporting authority:** [BCC44 founder material-demand and route-interface reconciliation](BALANCED-CLOSURE-CYCLE-44-M1-FOUNDER-MATERIAL-DEMAND-AND-ROUTE-INTERFACE-RECONCILIATION.md); [BCC94 D5 source chemistry/accounting boundary](BALANCED-CLOSURE-CYCLE-94-D5-SOURCE-CHEMISTRY-ACCOUNTING-BOUNDARY.md); BCC95, BCC102 and BCC103–BCC105.


### 5.2 Dependency/workload crosswalk already established on the board

The board's Step 7.11B.3O workload matrix establishes these functional dependency relationships. They describe the initial-profile workload, not an inflexible universal execution order:

- **D1 → D2:** glucose acquisition supplies the R6 substrate used by homolactic fermentation.
- **D2 → D3:** fermentation produces lactate; D3 provides separately configured product export/clearance. Product headroom and export capacity can constrain D2.
- **D4 → D5 → D6 → D7:** constituent acquisition, source processing where required, functional-material biosynthesis, then assembly/incorporation.
- **D8:** recurring maintenance plus condition-triggered repair/turnover; may require D5–D7 for processing, replacement synthesis and assembly.
- **D9:** lifecycle-event workload; may invoke shared D4–D8 capabilities and resources, but is not continuous baseline maintenance.
- **D10:** optional/phase-dependent growth; may invoke D5–D7 and is separate from repair and reproduction.

These links are dependency candidates specified at workload level. Exact source-specific constituent mappings, per-definition capability/machinery links, permissible concurrency and numerical scheduling parameters remain governed by Steps 7.4–7.5 and the relevant unresolved calibration gates.


## 10. Approved initial-profile hierarchy classification — user approval 2026-12-03

**Decision:** The user approved the source-card classification proposed in the audit. D1–D7 are fundamental transformation definitions at the current MVS abstraction. D8–D10 are biological ProcessDefinitions coordinating underlying transformation requests. This applies the approved EVO-TRANS-HIER-001 distinction between atomic operations and higher-level biological functions.

| Source ID | Canonical source ID | Approved classification | Application boundary |
|---|---|---|---|
| D1 | `mvs.glucose.selective_passive_uptake` | Fundamental transformation | One bounded passive material-location transfer |
| D2 | `mvs.glucose.homolactic_fermentation` | Fundamental transformation | One aggregate net reaction transaction at current MVS abstraction; internal redox recycling remains abstracted |
| D3 | `mvs.lactate.release_export` | Fundamental transformation | One bounded conserved material-location transfer |
| D4 | `mvs.essential_constituent.selective_uptake` | Fundamental transformation | One configured source/constituent acquisition instance |
| D5 | `mvs.essential_constituent.processing_conversion` | Fundamental transformation | Concrete source/route instances must be independently configured |
| D6 | `mvs.functional_material.biosynthesis` | Fundamental transformation | Each target synthesis is an independently configured instance |
| D7 | `mvs.functional_structure.assembly_construction` | Fundamental transformation | Each target/operation is independently configured; coordinated build sequences may become composites |
| D8 | `mvs.functional_structure.maintenance_repair_turnover` | Biological ProcessDefinition | Coordinates baseline maintenance and condition-triggered repair, replacement and dismantling/turnover modes |
| D9 | `mvs.heritable_state.copy_inherit_offspring_establishment` | Biological ProcessDefinition | Coordinates copying, variation, allocation/transmission, offspring establishment and parent outcome |
| D10 | `mvs.functional_structure.conditional_growth` | Biological ProcessDefinition | Coordinates net structural growth, including synthesis/assembly, spatial feasibility and separate loss accounting |

### 10.1 Identity and migration boundary

- Preserve D1–D10 as stable initial-profile source identifiers and preserve the existing canonical mvs.* source IDs and version history. Do not silently rename, delete or reuse them.
- The classification is established at the conceptual/documentation level. It does **not** by itself define new canonical ProcessDefinition IDs, change serialized schema types, or authorize a code/schema migration.
- Where the existing canonical mvs.* identifier is retained for D8–D10, treat it as the source-card/legacy identity in the crosswalk, not as proof that the eventual ProcessDefinition identity contract has been settled.
- Any future canonical ProcessDefinition identity, migration mapping, versioning rule and compatibility treatment must be defined against the Step 7.5 contract before implementation. Preserve explicit source-ID → canonical runtime-ID traceability.
- D5–D7 remain generic definition families until concrete route/target instances are specified. Their configured instances are fundamental operations, not one universal executable reaction.
- D2 remains one aggregate fundamental operation unless internal reaction stages are explicitly represented and coordinated. A composite is introduced only when two or more fundamental operations are explicitly coordinated with defined intermediate-state and complete material/energy accounting.
- D8–D10 orchestrate requests; they do not own material state or replace the shared Transformation Engine. Process scheduling remains the responsibility of the Core Simulation Engine under Step 7.5.

This approval resolves the classification question only. It does not resolve the detailed D1–D10 recipes, typed dependency edges, concurrency, equations, kinetics, capacities, or canonical ProcessDefinition identity migration.

### 10.2 Process decomposition question — D8 modes

**User approval recorded 2026-12-03:** retain D8 as one biological ProcessDefinition with four configurable modes: (A) baseline maintenance, (B) condition-triggered repair, (C) component replacement, and (D) turnover/dismantling. Each activated mode requests the required underlying fundamental transformations through the shared Transformation Engine. These modes are not separate ProcessDefinitions by default. A future split would require evidence of genuinely independent lifecycle, activation or scheduling contracts and a separate identity decision. No additional process identities are created.

## 11. Capability, machinery and state-prerequisite crosswalk

This pass records prerequisites explicitly stated by the individual definition cards. It is separate from the workload-level sequence in §5.2. “Required” means the card makes it a precondition; exact implementation, identity, capacity and numerical values may remain unresolved.

| D-ID | Required source/state | Capability or machinery | Boundary / structure / environment | Important constraint |
|---|---|---|---|---|
| D1 | Accessible environmental glucose; available R6 capacity | Expressed selective passive glucose-uptake capability | Selective membrane permeability/selectivity and favorable inward glucose gradient; support layer is not automatically a barrier | Cannot drive uptake against gradient; environmental debit = R6 credit; ATP delta exactly zero for this selected passive route |
| D2 | Organism-owned R6 glucose-equivalent; lactate product headroom; ATP reserve capacity | Homolactic fermentation capability plus aggregate internal redox-recycling function | Configured operating conditions | No oxygen input; one glucose equivalent → two lactate equivalents + net two abstract ATP; no CO₂; lactate export is separate |
| D3 | Accounted organism-associated lactate product and accessible local environmental destination | Configured lactate-release capability | Selective membrane barrier and any configured interfaces; destination capacity | No conversion; ATP coupling is unresolved, so neither zero cost nor a cost may be assumed |
| D4 | Locally accessible source compound containing selected N, P or S; receiving inventory capacity | Source- and constituent-compatible acquisition/transport capability | Configured boundary properties, barriers/interfaces and local conditions | One selected constituent per configured instance; co-constituents must remain accounted; acquisition does not perform conversion |
| D5 | Acquired organism-associated source material with declared composition | Compatible inherited processing capability; additional materials/ATP only if declared by route | Route-specific conditions | Processing changes material form; all intermediates, coproducts and residuals retained/accounted; source-specific route is not yet defined |
| D6 | Target-compatible precursor pools plus any additional constituents, template or conditions | Functional synthesis machinery/capability; ATP only where configured | Target-specific operating conditions | Each R2→R3, R4→R5, R9→R10, optional R6→R7 and R6→R8 target is an independently configured synthesis instance |
| D7 | Compatible functional materials in sufficient accessible quantities; optional template/scaffold or existing structure | Target-compatible assembly capability | Valid spatial arrangement, orientation, interfaces and conditions; structure target may be membrane, support layer or machinery | Material transfers from free pools into structure composition; incomplete assemblies must remain explicitly represented |
| D8 | Identified structure and current condition; replacement/processing materials where required | Configured maintenance/repair/turnover capability; supporting deconstruction/recovery operation where deliberate dismantling is requested | Structure accessibility and damage/condition state | Umbrella function has baseline, repair, replacement and dismantling modes; underlying operations own all structural/material changes; no automatic repair or full recovery |
| D9 | Viable parent, valid heritable template, separately accounted destination R10 carrier, accessible materials and energy, sufficient space | Enabled reproductive capability; `mvs.heritable_state.template_copy`; configured R9→R10 carrier synthesis through D6; required allocation/transfer, processing and assembly capabilities | Environmental conditions and spatial opportunity | Multi-stage lifecycle; payload copying is distinct from physical carrier synthesis; candidate offspring becomes viable only after independently meeting viability requirements; parent strategy remains unspecified |
| D10 | Compatible synthesized materials and required constituents; committed structural additions and all relevant structural-loss records; available ATP where configured | Enabled growth capability, machinery and assembly capacity; structural-loss/degradation operation `mvs.functional_structure.loss_degradation` is used by the causal process that produces a loss, not by D10 as an unaccounted direct edit | Structural organization, footprint/spatial feasibility and environmental space | Growth requires net committed addition to functioning structure; synthesis, repair, replacement and reproduction are not growth; committed losses must be included in the net comparison |

### 11.1 Dependency distinctions to preserve

- **Upstream material dependency:** e.g. D1 supplies the R6 substrate used by D2; D2 produces the lactate product consumed by D3.
- **Capability dependency:** a genome-configured capability must be present and functional; a definition does not grant that capability.
- **Machinery/structure dependency:** required functional machinery, membrane or existing target structure must exist and be available.
- **Condition dependency:** gradients, accessibility, destination capacity, operating ranges and spatial opportunity are evaluated from the relevant state snapshot.
- **Process dependency:** D8–D10 are approved biological ProcessDefinitions and coordinate multiple transformation requests; they do not execute atomic material transformations themselves. Process scheduling remains owned by the Core Simulation Engine under Step 7.5, not by the Transformation Engine.

Do not collapse these into one generic “dependency” flag. Each edge needs a typed relationship, source definition/card, required state and failure consequence. No dependency is inferred merely because two definitions share a category or resource type.


### 5.3 D5 constituent-processing family structure — APPROVED 2026-12-03

**Decision:** D5 contains three independently configurable constituent-processing families: nitrogen (N), phosphorus (P) and sulfur (S). Each family may contain multiple source-specific processing routes, but only where the initial organism has a compatible inherited capability and the route is otherwise valid.

- **N family:** process compatible acquired nitrogen-bearing materials into assimilable nitrogen-bearing intermediates/precursors for downstream synthesis.
- **P family:** process compatible acquired phosphorus-bearing materials into usable phosphorus-bearing intermediates/precursors for downstream functions.
- **S family:** process compatible acquired sulfur-bearing materials into assimilable sulfur-bearing intermediates/precursors where sulfur is required by configured biomass or functional machinery.

N, P and S remain distinct conserved constituents and are not interchangeable. Their presence in an environmental material does not establish organismal accessibility or usability. No source chemical form (including nitrate, ammonium, phosphate, sulfate or sulfide), specific pathway, product identity, R1–R10 mapping, stoichiometry, recovery fraction, ATP consequence, rate or operating range is approved by this decision. Source-specific routes must declare all inputs, outputs, intermediates, coproducts and residuals with constituent accounting. D5 processes acquired material; D6 performs downstream functional-material synthesis.

The three families are functional configuration groupings, not three new universal transformation categories or three mandatory reactions. A family may have no configured route where its constituent is not required by the organism profile.


### 10.3 Abstract transaction-first design — APPROVED 2026-12-03

**User decision:** establish and reconcile the complete D1–D10 transaction model at an abstract level before assigning specific environmental materials, chemical forms or source-specific pathways to individual transactions.

The next modelling pass must define, for each applicable transaction or process request:

- abstract input and output classes, including material entering/leaving the organism and material remaining unchanged;
- ownership and inventory boundaries, with corresponding debit/credit behaviour;
- conserved material and constituent accounting across all affected inventories;
- the distinction between material-state changes, transfers, structural organization and heritable-information changes;
- ATP/energy-accounting interfaces, while leaving unsupported coupling and quantities unresolved;
- required capabilities, machinery/structures, state conditions and capacity constraints as typed prerequisites;
- transaction success, rejection, interruption and incomplete-result semantics at the level supported by the shared contract;
- dependencies and ordering between transactions, including intermediate-state handoffs and process-level coordination.

First reconcile the abstract flows across the full set so that outputs, inputs, inventory ownership and conservation agree end-to-end. Only after this pass should material compatibility, concrete source forms, route chemistry, product identities, stoichiometry, coefficients, ATP costs/yields, rates or operating ranges be assigned. Do not force a specific material into a transaction merely to fill a mapping.

This is an ordering and abstraction decision, not approval of new chemistry, equations, pathways or runtime semantics beyond the already approved shared transaction contract. Existing established facts (including D1 passive uptake and D2 homolactic fermentation) remain established; unresolved specifics remain unresolved.

### 10.4 Candidate environmental nitrogen classes — APPROVED FOR LATER COMPATIBILITY ASSESSMENT

**User approval recorded 2026-12-03:** retain the following five classes as candidate environmental nitrogen sources for a later organism-compatibility assessment:

1. Ammonium/ammonia.
2. Nitrate.
3. Nitrite.
4. Dissolved organic nitrogen.
5. Particulate or bound nitrogen.

This is a candidate-source inventory only. It does not establish that any class is accessible, acquirable by D4, processable by D5, assimilable, or usable by the initial organism. Do not infer uptake mechanisms, processing pathways, chemical species within broad classes, products, energy costs or compatibility. Evaluate candidates only after the abstract transaction flows and required capabilities have been reconciled.


### 10.5 D1–D10 abstract transaction-flow table — WORKING DRAFT 1 (2026-12-03)

**Purpose:** first abstract pass for user review. This table deliberately avoids assigning specific environmental compounds, chemical species, reaction pathways, molecular products, coefficients or rates. It separates atomic transformations (D1–D7) from process-level orchestration (D8–D10).

#### Shared transaction vocabulary

- **Read / prerequisite:** state inspected for feasibility; reading does not itself debit, reserve or mutate it.
- **Debit:** material or energy removed from its authoritative source inventory as part of a successful commit.
- **Credit:** material or energy added to its authoritative destination inventory as part of the same successful commit.
- **State delta:** a non-inventory change, such as a material-form, structural-condition, spatial-organization or heritable-state change. Any associated material must still be accounted.
- **Unchanged / retained:** material or state not transformed by this operation; it remains in its existing authoritative location or is explicitly represented as a retained intermediate/residual.
- **Process request:** a higher-level request to coordinate one or more fundamental transformation requests. A ProcessDefinition does not directly own or commit material state.

| ID / role | Abstract reads and prerequisites | Successful debit(s) | Successful credit(s) / state delta(s) | Unchanged, retained and conservation rule | Energy / information / structure effect | Abstract handoff |
|---|---|---|---|---|---|---|
| **D1 — boundary acquisition** (fundamental) | Accessible external material; receiving internal inventory capacity; compatible acquisition capability and boundary conditions | External environmental inventory | Equal corresponding internal inventory credit; location/ownership changes to organism-associated | Material identity/composition is unchanged by transport; no material creation or loss | ATP delta is exactly zero for the approved selective-passive D1 route; no structural or information change | Makes acquired internal material available to downstream transformations, including D2 where compatible |
| **D2 — substrate-to-product energy transformation** (fundamental) | Available internal substrate; required transformation capability; product headroom; sufficient energy-accounting capacity | Internal substrate inventory | Internal product/intermediate inventory; ATP credit according to the approved net transformation result | All represented constituents remain balanced across substrate, products and retained intermediates; no untracked coproduct or residual | Material form changes and ATP is credited; the approved D2 net result remains authoritative. Internal stages remain abstracted at current MVS level | Product becomes available to D3 or other compatible downstream uses; product headroom may constrain execution |
| **D3 — boundary release** (fundamental) | Accounted organism-associated releasable material; compatible release capability; accessible destination and capacity | Organism-associated source inventory | Equal environmental destination inventory credit; location/ownership changes outward | No material conversion or creation; composition is retained across the boundary | ATP coupling remains unresolved; no structural or information change is implied | Clears organism-associated product inventory and transfers material to the environment |
| **D4 — constituent acquisition** (fundamental) | Accessible external source material; selected required constituent; receiving inventory capacity; compatible acquisition capability and boundary conditions | External source-material inventory, with the source's represented composition debited consistently | Organism-owned acquired-material / constituent-bearing inventory credit | Acquisition is movement, not processing. Non-selected co-constituents cannot disappear; they remain part of the acquired material or are otherwise explicitly accounted | No conversion or information/structure change; ATP effect only if a configured acquisition rule explicitly declares it | Supplies acquired material to compatible D5 processing or another explicitly valid use |
| **D5 — constituent processing** (fundamental) | Acquired internal source material; declared composition; compatible processing capability and route conditions; any declared co-inputs | Acquired source-material inventory and any explicitly required co-input inventories | One or more usable constituent-bearing intermediate/precursor inventories; separately accounted coproducts and residual inventories | Each represented constituent is conserved across all products, intermediates and residuals; unprocessed remainder stays accounted; no constituent substitution | Material form changes; ATP consequence is route-specific and unresolved until declared. No functional macromolecule or assembled structure is implied | Supplies compatible precursor pools to D6 or another declared receiving transformation |
| **D6 — functional-material synthesis** (fundamental) | Compatible precursor pools; required constituent inputs, templates or co-inputs; synthesis capability; target conditions and capacity | All declared precursor, constituent and co-input inventories; ATP only where the configured rule declares a cost | Target functional-material inventory; any declared coproducts/residuals; associated state update | All constituents are balanced between inputs, target material and coproducts/residuals; no precursor or constituent is silently discarded | Material is synthesized into a functional-material class; ATP cost/coupling is target-specific. No assembly into a larger structure is implied | Makes synthesized functional materials available to D7, D8, D9 or D10 as their configured requests require |
| **D7 — assembly / construction** (fundamental) | Compatible free functional materials; target and assembly capability; required spatial arrangement, interfaces, conditions and capacity | Free-pool materials committed to the assembly target | Corresponding incorporated material in an organism-owned structure; structural organization/condition state updated | Incorporated material is no longer simultaneously counted in free pools; total material and constituent composition of the structure derives from inputs; no matter is created | Organization changes; assembly does not itself synthesize the incorporated materials. Any ATP effect must be explicitly declared by the target operation | Produces or modifies structures usable by maintenance, reproduction and growth processes |
| **D8 — maintenance / repair / replacement / turnover** (ProcessDefinition) | Existing structure and condition; applicable mode/trigger; capabilities and resources needed by requested underlying transformations | **No direct process-level debit.** Underlying D1–D7 transformation requests debit their own inputs when committed | **No direct process-level credit.** Underlying requests produce repairs, replacements, recovered pools, residuals and structure-state changes | Process coordination cannot duplicate, retain or erase material. Each underlying transformation owns its own ledger effects; removed/replaced material must leave the structure inventory through an explicit operation | Coordinates condition/state changes and requests underlying processing, synthesis, assembly or release as configured; no universal ATP effect | Recurring baseline maintenance and condition-triggered repair, replacement or dismantling/turnover; modes remain one D8 process |
| **D9 — copying / inheritance / offspring establishment** (ProcessDefinition) | Viable parent; existing heritable state/template; reproductive capability; required resources, capacities, conditions and space | **No direct process-level debit.** Copying, synthesis, assembly, allocation and release requests debit their own inputs | **No direct process-level credit.** Coordinated operations establish copied heritable state, allocate material and may establish a candidate offspring; parent state/outcome is updated only through explicit operations | Parent, offspring, environment and residual inventories must reconcile; copied information is physically accounted and cannot be duplicated without the required material transaction; no free biomass or automatic parent outcome | Coordinates information-state copying/variation and material/structural establishment; ATP and material effects belong to underlying configured transformations | Lifecycle process; candidate offspring must independently satisfy viability conditions; reproduction is not guaranteed |
| **D10 — conditional net growth** (ProcessDefinition) | Enabled growth capability; compatible available materials and required constituents; target/condition trigger; assembly capacity and spatial opportunity | **No direct process-level debit.** Acquisition, processing, synthesis and assembly requests debit their own inputs | **No direct process-level credit.** Coordinated operations add material to functioning organism structure and update size/footprint/state | Net addition is distinguished from repair, replacement, turnover and reproduction; losses or displaced material require separate explicit accounting | Coordinates net structural addition; ATP/material effects belong to underlying transformations; no automatic growth or unbounded space | Optional/phase-dependent growth workload, principally coordinating D5–D7 and other explicitly required operations |

#### Cross-definition consistency checks

1. **One source of truth for inventories:** environmental material, acquired internal material, usable precursor pools, free functional-material pools, incorporated structures, ATP and environmental outputs are distinct accounting locations/states. A material item cannot be counted in more than one location at once.
2. **Movement is not conversion:** D1, D3 and D4 transfer material between accounting locations. They do not silently change material identity or composition.
3. **Conversion is not synthesis or assembly:** D2 and D5 change material form under their defined contracts; D6 synthesizes functional materials; D7 organizes already available materials into structures.
4. **Energy is not matter:** ATP is accounted separately from R1–R10 and from substrate-derived material products. A declared ATP change cannot stand in for missing material accounting.
5. **Processes do not bypass transactions:** D8–D10 coordinate requests. Only the underlying committed transformations create material/ATP ledger entries and authoritative state changes.
6. **Conservation is end-to-end:** every debit must have a corresponding accounted destination, product, retained intermediate, residual or explicit boundary transfer. No unexplained creation, disappearance or double counting.
7. **Atomicity:** each fundamental transformation follows the established request → evaluation → proposed result → validation/arbitration → atomic commit contract. Rejected, deferred or evaluation-error outcomes do not partially mutate authoritative state. Process-level multi-request sequencing, retry/resumption and interruption semantics remain to be checked against the Core Simulation Engine contract; do not invent new outcome types here.
8. **No implied material compatibility:** the table defines transaction roles only. It does not establish which environmental materials can satisfy any input, nor which organism capabilities or routes are present beyond already approved facts.

#### Open questions deliberately left for reconciliation

- Whether D4's acquired inventory is best represented as an acquired source-material pool, a constituent-accounting view over that pool, or both without double counting.
- Whether D2's internal product inventory is a distinct intermediate location or a named organism-associated output pool, and exactly how product headroom is represented.
- How D5 handles source co-constituents that are neither used in the selected processing route nor immediately returned to a general pool.
- How D6 represents co-products and precursor excess while preserving target-specific constituent balance.
- How D7 represents an attempted but incomplete assembly without violating the shared atomic-commit rule.
- How D8–D10 coordinate multiple requests, handle dependencies and respond to rejection/deferment without owning state or inventing process-level transaction semantics.
- How D9 represents parent/offspring allocation and heritable-state variation while ensuring all material and information-state changes have explicit underlying operations.
- Which state changes are part of each atomic transformation result versus process-level bookkeeping/orchestration.

**Status:** WORKING DRAFT ONLY. This table is a proposed abstraction for review, not a new approval of chemistry, equations, material compatibility, process scheduling, partial-commit behavior or implementation semantics. Existing approved D1/D2 facts and the shared Step 7.4 transaction contract remain controlling.


#### 10.5.1 D4 authoritative acquired-material inventory — APPROVED 2026-12-03

**Decision:** D4 uses one authoritative acquired-material inventory. Constituent identities and quantities are recorded as accounting attributes/metadata of the acquired material, not as duplicate independently spendable physical inventories.

Consequences:
- Acquired source material exists in one authoritative inventory location after a successful D4 transfer.
- Constituent-level accounting may query or aggregate the constituent content represented by that material, but those views do not create additional material or independently spendable stocks.
- D5 processing debits the relevant acquired material from this authoritative inventory and credits its accounted outputs, intermediates, coproducts and residuals.
- Where processing selectively uses a constituent, all non-used source constituents remain represented in retained material or explicitly accounted outputs/residuals. No constituent may disappear through selection.
- Any future derived constituent pool must represent a genuine, explicitly accounted transformation result, not a second copy of the D4-acquired source material.

This resolves the D4 inventory representation question in §10.5. The remaining abstract transaction-flow questions stay open for review.


#### 10.5.2 D2 explicit organism-associated product inventory — APPROVED 2026-12-03

**Decision:** D2 credits its product to an explicit organism-associated product inventory, separate from R1–R10. D3 debits that same product inventory when the product is released to the environmental destination inventory.

Consequences:
- D2 substrate debit and product credit are recorded in the same atomic transformation result.
- The D2 product remains organism-associated until a separately accepted D3 release transaction.
- D3 debits the organism-associated product inventory and credits the environmental destination inventory; release is a transfer, not a second production or conversion of the product.
- Accumulated product is represented as state and may constrain subsequent D2 activity through applicable capacity, compatibility or other validated prerequisites. No specific threshold or quantitative limit is established by this decision.
- Product accounting remains separate from R1–R10 unless a later explicit classification decision establishes otherwise.

This resolves the D2 product-location/accounting question without deciding D3 energy coupling, product capacity values, or other unresolved transaction details.


#### 10.5.3 D5 complete source-constituent accounting — APPROVED 2026-12-03

**Decision:** Every constituent represented in a D5-debited acquired source material must remain accounted for across the complete transaction result. Constituents not used by the selected processing route cannot be silently discarded or disappear.

Consequences:
- D5 debits the authoritative acquired source material once, consistent with §10.5.1.
- Constituents used by the selected route are represented in the appropriate products, usable intermediates or precursors.
- Constituents not used by that route remain represented as retained material or are credited to explicitly accounted coproduct/residual inventories.
- Constituent accounting is conserved across the complete source-to-output result; accounting views do not create duplicate physical stocks.
- This rule does not select source compounds, chemical pathways, output identities, stoichiometry, recovery fractions or ATP effects.

This resolves the abstract fate of unused source constituents while leaving source-specific D5 chemistry and route compatibility open.



#### 10.5.4 D6 consumed-input and complete-product accounting — APPROVED 2026-12-03

**Decision:** A successful D6 functional-material synthesis transaction debits only the quantities of inputs actually consumed by that synthesis and credits the complete declared synthesized product. Any coproducts and residuals must be explicitly accounted for. Unconsumed input quantities remain in their original authoritative inventories. An incomplete or unsuccessful synthesis does not create or credit the completed target product.

Consequences:
- The transaction result must distinguish consumed input quantities from available-but-unconsumed quantities.
- Each consumed input is debited once; no unconsumed quantity is removed or relocated implicitly.
- The complete synthesized product is credited only when the synthesis satisfies its declared completion/validation conditions and commits atomically.
- Coproducts and residuals are explicit accounted outputs; they cannot be silently discarded or double-counted.
- Failed, rejected, deferred or incomplete synthesis does not leave partial authoritative debits or a falsely completed product. Any intermediate/progress representation, if later needed, requires an explicit state and transaction contract.
- This is an abstract accounting rule. It does not select target recipes, input identities, stoichiometry, coefficients, recovery fractions, ATP costs/yields, kinetics or runtime partial-progress semantics.



#### 10.5.5 D7 incomplete assembly and construction accounting — APPROVED 2026-12-03

**Decision:** D7 evaluates whether the declared assembly can complete before committing any authoritative material or structural changes. A successful assembly debits the required free-material inputs and credits the completed structure in one atomic transaction. A failed, rejected or deferred assembly makes no partial authoritative changes. Unused materials remain in their original inventories.

A partially assembled structure may be represented only when it is explicitly defined as a valid, independently accounted intermediate state. It must not arise as an accidental residue of a failed atomic transaction. Any later assembly attempt must evaluate the actual current state and account for previously committed intermediate structure and its incorporated materials without double-counting.

This is an abstract accounting decision only. It does not establish specific assembly recipes, material identities, structure types, assembly sequences, quantities, ATP effects, kinetics or a universal requirement to model partial structures.



#### 10.5.6 D8 multi-operation maintenance process accounting — APPROVED 2026-12-03

**Decision:** D8 coordinates a collection of underlying fundamental transformation requests. Each underlying transformation retains the shared atomic transaction contract; D8 does not impose process-wide atomicity across an entire maintenance episode. Successfully committed operations remain valid if a later operation fails and are not automatically reversed. After a failure or deferral, D8 must evaluate the actual current state before requesting subsequent operations. D8 must represent which operations succeeded, failed, were deferred or remain outstanding. Reversal of a committed operation requires a separately valid transformation; implicit rollback is not assumed.

These rules apply across D8's configured baseline-maintenance, condition-triggered repair, component-replacement and turnover/dismantling modes. This decision does not specify operation sequences, retry policies, scheduling details, or genome-control architecture.



#### 10.5.7 Genome configuration and regulation of D8–D10 — APPROVED 2026-12-03

**Decision:** The genome encodes the organism's biological capabilities, ProcessDefinition configurations, regulatory logic and relevant configurable parameters for D8, D9 and D10. These genome-configured biological processes respond to organism state and environmental conditions, then request and coordinate applicable D1–D7 fundamental transformations through the shared transformation mechanism.

D8–D10 coordinate biological objectives and operation requests; they do not directly mutate authoritative material state or replace the shared transaction mechanism. D1–D7 evaluate and perform valid fundamental transformations when requested; they do not independently determine the organism's biological objectives. The Core Simulation Engine remains responsible for general execution scheduling, validation, arbitration and atomic state commitment.

The genome does not encode or replace universal simulation-engine mechanics. Evolutionary changes to genomic information may alter an organism's capabilities, process configurations and regulatory responses without changing the universal transaction system.

This decision establishes the conceptual control hierarchy, not a complete genome schema, gene-to-process mapping, regulatory-network representation, execution schedule, or specific D8–D10 algorithms.



#### 10.5.8 D9 replication and offspring-establishment accounting — APPROVED 2026-12-03

**Decision:** Each underlying D9 operation uses the shared atomic transaction contract, but the complete replication and offspring-establishment process is not automatically one indivisible transaction. Successfully committed operations remain valid and accounted for if a later operation fails; no implicit rollback or silent discard occurs.

D9 must represent the relevant replication and establishment progress explicitly, distinguishing copying, material allocation, assembly and establishment as separate states where applicable. An offspring is not credited as successfully established until its declared establishment requirements are satisfied. Incomplete attempts retain accurate accounting of all committed materials and structures. Any continuation must evaluate the actual current state before requesting further operations.

This is an abstract process-accounting decision. It does not define replication mechanisms, genome-copying chemistry, allocation ratios, operation order, offspring viability criteria, retry policies, or the specific state representation.



#### 10.5.9 D10 net-growth accounting — APPROVED 2026-12-03

**Decision:** D10 credits growth only when the organism has a net increase in valid, functioning biological structure. Each underlying D10 operation uses the shared atomic transaction contract, but a multi-operation growth episode is not automatically process-wide atomic. Successfully committed operations remain valid if later operations fail.

Material incorporated into new structures leaves its free-material inventory exactly once. Maintenance, repair or replacement of damaged structures does not automatically count as net growth. Incomplete construction is not credited as completed growth; it may exist only as an explicitly defined, independently accounted intermediate state. After each committed operation, D10 evaluates the actual organism state before requesting further operations.

This is an abstract accounting decision. It does not define a quantitative growth metric, structure-specific validity criteria, biomass convention, growth rate, operation sequence, or detailed partial-construction representation.



## 10.6 D1–D10 cross-transaction consistency audit — 2026-12-03

**Audit scope:** Reconcile the approved abstract transaction definitions and decisions in §§10.1–10.5.9 against the shared transaction vocabulary, the D1–D10 workload/dependency crosswalk, the approved genome/process hierarchy and the current initial-profile definition register. This audit does not assign new chemistry, materials, equations, numerical parameters or runtime behavior.

### 10.6.1 Confirmed consistency

| Audit domain | Finding | Status |
|---|---|---|
| One authoritative material location | Environmental, acquired, precursor, free functional-material, incorporated-structure, organism-associated product and environmental-output locations are distinct. A material quantity cannot be spendable in more than one location. D4 constituent metadata is not a duplicate stock; D2 product is separately organism-associated. | **CONSISTENT** |
| Transfer versus conversion | D1, D3 and D4 are boundary/location transfers. D2 and D5 change material form. D6 synthesizes functional materials. D7 organizes/incorporates already available materials. | **CONSISTENT** |
| Constituent conservation | D4-acquired source composition remains represented; D5 accounts for used and unused constituents; D6 accounts for consumed inputs, complete target product, coproducts and residuals; D7 transfers incorporated matter from free pools into structure accounting. | **CONSISTENT AT ABSTRACT LEVEL** |
| Process versus transaction ownership | D8–D10 coordinate requests and own no direct material debit/credit. Underlying committed transformations own their ledger effects. | **CONSISTENT** |
| Atomicity and process failure | Each underlying fundamental operation commits atomically. D6/D7 do not leave partial authoritative debits or incomplete completed outputs. D8–D10 may retain earlier successful commits when a later operation fails; continuation evaluates current state. | **CONSISTENT**, subject to the Core Simulation Engine's detailed process-state contract |
| Intermediate states | Partial D7 construction is valid only when explicitly defined and independently accounted. D9 tracks applicable lifecycle progress; D10 does not count incomplete construction as completed growth. | **CONSISTENT**, provided no accidental partial commit is introduced |
| Genome and engine responsibilities | Genome configures biological capabilities and D8–D10 regulation; processes coordinate fundamental requests; the Core Simulation Engine retains universal scheduling, validation, arbitration and atomic commitment. | **CONSISTENT AT CONCEPTUAL LEVEL** |
| Material/energy separation | ATP/E is distinct from R1–R10 and cannot replace material constituent accounting. D1's selected passive uptake has exactly zero ATP delta; D2's approved net result is +2 abstract ATP per glucose-equivalent. | **PARTIALLY SPECIFIED**; other energy effects remain open |

### 10.6.2 Unresolved operation-coverage gaps

These are not proven contradictions in the approved accounting rules. They are missing or unassigned lower-level operation definitions needed to demonstrate that the current process definitions can be completed using the current fundamental-operation set.

1. **D9 heritable-information copying/variation:** D9 is a ProcessDefinition and cannot directly mutate authoritative heritable state. The currently enumerated D1–D7 definitions do not explicitly identify an atomic heritable-state copying/variation operation. D6 synthesis may account for physical material synthesis, but it must not be presumed to implement sequence/information copying. A valid lower-level information-state operation or an explicit approved extension to the operation architecture is needed.
2. **D8 dismantling/deconstruction:** D8 includes turnover/dismantling, but D1–D7 do not currently identify a distinct atomic operation that disassembles an incorporated structure and accounts for recovered materials, unrecovered residuals and structural-state changes. D7 is assembly/construction and must not silently be treated as its inverse.
3. **D10 net-loss accounting:** D10's net-growth criterion requires gains and losses to be compared. D8 includes turnover/dismantling, but no explicit general structural loss/degradation operation or complete mapping of all loss events is currently established. Growth must not be credited from gross addition alone where relevant losses are unaccounted.

These gaps require explicit design decisions before the abstract operation set can be declared complete. Do not invent D11+ identities, fold these functions into D1–D7 by assumption, or infer that a process may directly mutate state.

### 10.6.3 Additional unresolved contracts

- **D9 parent/candidate-offspring accounting:** Define the authoritative state and inventory ownership for parent, candidate offspring and successfully established offspring, including material/information allocation and the exact establishment boundary. No parent strategy or allocation ratio is implied.
- **Process execution state:** The Core Simulation Engine must eventually define how multi-request processes represent accepted, committed, failed, deferred and outstanding work; interruption/resumption and retry semantics remain open. D8–D10 do not independently own scheduler behavior.
- **Energy completeness:** D3, D4–D7 and D8–D10 have no universal ATP cost/yield. Each configured operation must explicitly declare energy effects or explicitly declare none before quantitative energy balance can close.
- **Genome mapping:** The conceptual genome → D8–D10 → fundamental-operation control hierarchy is approved, but the schema, gene-to-capability/process mapping and regulatory representation remain open.
- **Quantitative and material specificity:** Exact material identities, route compatibility, stoichiometry, coefficients, recovery fractions, capacities, kinetics and operating ranges remain outside this abstract audit.

### 10.6.4 Audit conclusion and next sequence

**Conclusion:** The approved D1–D10 accounting rules are mutually consistent at the abstract level where they define transaction ownership, material conservation, transformation boundaries, atomicity and process orchestration. The full operation architecture is **NOT YET CLOSED** because D9 information copying, D8 deconstruction/recovery and D10 structural-loss accounting are not yet mapped to explicit atomic operations. Energy completeness, D9 parent/offspring ownership and process execution-state details also remain open.

Recommended next sequence:
1. Decide how heritable-information copying/variation is represented as an atomic operation.
2. Decide how structural dismantling/deconstruction and recovery are represented.
3. Decide how structural loss/degradation is represented and how D10 evaluates net growth.
4. Re-run the cross-transaction audit after those decisions.
5. Only then proceed to source-specific materials, equations and quantitative parameters.

No new operation identity, material pathway, chemistry or numerical behavior is approved by this audit.



## 10.7 D9 heritable-information copying — APPROVED 2026-12-03

**Decision:** D9 must request an explicit, independently defined atomic information-copying transformation. D9 remains a biological ProcessDefinition and does not directly mutate authoritative heritable state.

The information-copying transformation:
- reads an existing valid heritable template;
- produces a separately accounted copied heritable state;
- preserves the distinction between copying heritable information and synthesizing the physical material that carries or supports it;
- permits variation only through explicitly configured rules; and
- commits the information-state change atomically through the shared transformation/transaction mechanism.

D9 coordinates and requests this operation; it does not bypass the Transformation Engine or own the underlying information-state mutation. The copied information state is independently accounted and must not be conflated with R9 precursor material, R10-associated physical information-bearing material, or D6 physical-material synthesis.

This decision establishes the abstract operation contract only. It does not assign a new operation identifier, decide whether variation occurs during copying or through a separate operation, define copying chemistry, fidelity/error rates, mutation distributions, physical carrier synthesis, parent/offspring allocation, sequence, ATP effects or runtime schema. Those remain open for explicit definition.





## 10.8 D8 structural dismantling and material recovery — APPROVED 2026-12-03

**Decision:** D8 must request a distinct, independently defined atomic structural-deconstruction transformation. It removes a declared incorporated structure or structural component from the organism's valid structural state and accounts for the resulting material disposition.

The deconstruction operation must:
- identify the structure/component being deconstructed and validate that it is eligible for removal;
- remove its incorporated material from the authoritative structural inventory exactly once;
- account explicitly for recovered material, including its destination in an appropriate authoritative inventory;
- account explicitly for unrecovered material as residuals or other declared outputs, without treating it as recovered usable stock; and
- commit the structural-state change and all associated material accounting atomically.

D8 coordinates and requests this operation; it does not directly dismantle structures or mutate material/structural inventories. Deconstruction is not assumed to be D7 run in reverse: assembly and deconstruction may have different eligibility, outputs, recovery and residual behavior.

This decision establishes an abstract operation contract only. It does not assign a new operation identifier, select material identities, recovery fractions, degradation chemistry, triggers, sequencing, ATP effects or kinetics. Whether this operation also covers spontaneous structural degradation/loss for D10 is not decided here and remains a separate coverage question.


## 10.9 D10 structural-loss accounting — APPROVED 2026-12-03

**Decision:** Every reduction in valid, functioning biological structure must be represented by an explicit, independently accounted atomic structural-loss operation. D10 must evaluate actual net structural change, not gross additions alone.

The structural-loss operation must:
- identify the structure or component that loses valid, functioning status;
- update authoritative structural state atomically;
- account explicitly for the material disposition resulting from the loss, including any recovered material, degraded material and retained or other residuals, as applicable; and
- provide the resulting structural-loss information required for D10 to evaluate net growth.

The D8 structural-deconstruction operation defined in §10.8 may serve this purpose where its semantics fit. Deliberate deconstruction and spontaneous degradation or other structural loss must not be presumed to be the same operation; each loss pathway must have an explicit compatible contract. No structural loss may be left unrepresented or allow invalid structure to remain counted as functioning biomass.

This decision establishes the abstract accounting and operation requirement only. It does not assign a new operation identifier, define degradation chemistry, loss triggers, eligibility rules, recovery fractions, material identities, operation sequencing, ATP effects, kinetics or quantitative growth metrics. See audit AUD-080.


## 10.10 D1–D10 operation-coverage closure re-audit — 2026-12-03

Following the approvals recorded in §§10.7–10.9, the three operation-coverage gaps identified by the earlier §10.6 audit are resolved at the abstract contract level:
- **D9 heritable-information copying:** an explicit atomic information-copying transformation is required; physical carrier synthesis remains distinct (§10.7).
- **D8 structural deconstruction/recovery:** a distinct atomic deconstruction transformation is required, with recovered material and unrecovered residuals accounted for (§10.8).
- **D10 structural loss:** every reduction in valid, functioning structure requires an explicit atomic structural-loss operation and material disposition accounting; D8 deconstruction may serve only where semantics fit (§10.9).

**Re-audit finding:** These decisions preserve the shared request → evaluation → proposal → validation/arbitration → atomic-commit contract. D8–D10 remain genome-configured ProcessDefinitions that request operations; they do not directly mutate authoritative state. Underlying operations own their atomic structural, information and material-state changes. Structural additions and losses must both be represented for D10's net-growth evaluation. No process-wide atomicity, implicit rollback, duplicate material inventory, or unaccounted residual is introduced.

**Status:** The three previously identified operation-coverage gaps are closed at the abstract architecture level. This does not mean Step 0.1 or the full transformation matrix is complete. Remaining open contracts include D9 parent/offspring information and inventory ownership; Core Simulation Engine process execution-state, interruption/resumption and retry semantics; ATP effects beyond established D1/D2 facts; detailed genome mapping; operation identities; material-specific pathways, stoichiometry, recovery fractions, capacities, kinetics and quantitative growth metrics.

**Next:** Continue the abstract cross-transaction audit against these remaining contracts before committing to material-specific equations or implementation details. See audit AUD-081.
## 10.11 D9 parent/offspring information and inventory ownership — APPROVED 2026-12-03

**Decision:** Parent and candidate-offspring state must remain separately and explicitly accounted for throughout replication and establishment. Copying or initiating offspring establishment does not silently modify, replace or transfer ownership of the parent's existing heritable information or material inventories.

The ownership contract is:

- **Parent state remains authoritative.** The parent's heritable information, structures and material inventories remain its own authoritative state unless changed by an explicitly valid, committed transformation.
- **Candidate state is separate.** Once an atomic information-copying operation produces a valid copied heritable state, that copy is separately accounted for as candidate-offspring information. Candidate structures, materials and other state are likewise accounted for separately from the parent's state.
- **No duplicated physical inventory.** Information copying does not itself duplicate physical material. Material allocated to a candidate must be transferred from an authoritative source inventory through a valid transaction or acquired through a valid transformation. A transfer debits its source and credits its destination exactly once.
- **Candidate status precedes establishment.** An incomplete candidate remains separately accounted for but is not credited as an established organism.
- **Establishment is explicit.** Only after the declared establishment requirements are satisfied does the candidate become an independently recognized organism with its own authoritative state and inventories.
- **Failure preserves committed history.** If establishment fails, previously committed transactions remain accounted for. There is no implicit rollback, material disappearance or automatic restoration to the parent.

This decision establishes ownership and accounting boundaries only. It does not define copying or allocation mechanisms, material quantities or ratios, operation sequence, establishment/viability criteria, candidate-state schema, retry policy, physical carrier synthesis, ATP effects or quantitative parameters. It does not change the shared per-operation atomic transaction contract or make the complete D9 process automatically atomic.

This decision clarifies and extends the D9 replication/establishment accounting in §10.5.8 and is consistent with D4's single authoritative acquired-material inventory, D2's organism-associated product inventory and the atomic information-copying requirement in §10.7. See audit AUD-082.
## 10.12 Core Simulation Engine — biological ProcessDefinition execution lifecycle — APPROVED 2026-12-03

**Decision:** The Core Simulation Engine must track the execution state of each D8, D9 and D10 ProcessDefinition independently of the atomic transaction states of the underlying operations. The approved abstract lifecycle comprises:

1. **Pending** — the process has been requested but has not yet been evaluated.
2. **Evaluating** — current organism/environment conditions and the operations required to advance the process are being assessed.
3. **In progress** — one or more underlying operations have committed, but the declared process objective is not yet complete.
4. **Deferred** — continuation is currently unavailable; the process may be reconsidered when conditions permit.
5. **Interrupted** — execution has stopped before completion. Its committed transaction history and process progress must be preserved.
6. **Completed** — the declared process objective has been satisfied.
7. **Failed** — the current execution attempt cannot continue under its present conditions or configuration.

**Controlling invariants:**
- Process execution state is orchestration metadata; it does not itself mutate or supersede authoritative organism, material, structural or heritable-information state.
- Each underlying transformation remains subject to the shared request → evaluation → proposal → validation/arbitration → atomic-commit contract. A process state transition does not make multiple underlying operations atomic.
- The process record must preserve the identity and outcome of underlying operations that have already committed. Committed effects remain authoritative even if the process is later deferred, interrupted or failed.
- Resumption and retry must inspect actual current authoritative state before requesting further operations. They must not repeat already committed effects or assume that uncommitted proposed effects occurred.
- Deferred or interrupted work may be reconsidered, but continuation is always conditional on re-evaluation of current state and requirements.
- Completion is credited only when the declared process objective is satisfied. A failed execution attempt does not imply rollback, material disappearance or automatic restoration of prior state.

This approves the abstract lifecycle and its consistency invariants only. It does not define a concrete state-transition graph, event triggers, scheduling policy, persistence schema, timeout behavior, retry limits/backoff, failure taxonomy, cancellation semantics, concurrency/locking, process identifiers or implementation algorithms. Those remain open for the Core Simulation Engine contract. See audit AUD-083.


## 10.13 Approved abstract process-state transition structure — 2026-12-03

**Decision:** The user approved the following allowed transitions for the Core Simulation Engine's abstract process-execution lifecycle. This is a state-transition contract, not an implementation or scheduling algorithm.

| Current state | Permitted next state(s) | Boundary |
|---|---|---|
| Pending | Evaluating | A requested execution awaits assessment. |
| Evaluating | In progress; Deferred; Completed; Failed | Assessment may authorize work, defer it, recognize an already-satisfied objective, or determine that the attempt cannot proceed. |
| In progress | Evaluating; Deferred; Interrupted; Completed; Failed | Work may continue through re-evaluation, be deferred or interrupted, satisfy its objective, or become unable to continue. |
| Deferred | Evaluating | Deferred work must be re-evaluated before continuation. |
| Interrupted | Evaluating | Interrupted work must be re-evaluated before continuation. |
| Failed | A new execution attempt, subject to re-evaluation | A new attempt preserves the failed attempt and its committed history; it does not reset or erase that record. |
| Completed | No further transition for that execution record | Completion is terminal for that execution record only; a later independent execution may occur where the biological process is invoked again. |

**Transition invariants:**

- Every transition changes orchestration metadata only; it does not itself mutate authoritative material, energy, structural or heritable-information state.
- Every underlying operation continues to use the shared request → evaluation → proposal → validation/arbitration → atomic-commit contract.
- No transition makes a multi-operation process atomic. D8, D9 and D10 retain per-operation atomicity and process-level non-atomicity.
- Effects of committed operations remain authoritative after later deferral, interruption or failure.
- Deferred and interrupted work must pass through Evaluating before further execution.
- A new attempt after failure preserves the prior attempt record and committed history; it must inspect current authoritative state and cannot repeat committed effects.
- Completed means the declared objective is satisfied. It closes that execution record, not all future invocations of the same ProcessDefinition.

**Scope boundary:** Transition triggers, scheduling, persistence schema, timeout behavior, cancellation, retry limits/backoff, failure taxonomy, concurrency/locking and process-attempt identifiers remain undecided. This approval does not define an execution algorithm or claim implementation/CI verification.


## 10.14 ProcessDefinition, ProcessExecution and ExecutionAttempt identity — APPROVED 2026-12-03

**Decision:** The user approved a three-level identity model separating a configured biological process, one invocation of that process, and each attempt to advance that invocation.

1. **ProcessDefinition** — the configured biological process, including its genome-derived configuration, stable definition identity and version, declared objective and requirements.
2. **ProcessExecution** — one invocation of a ProcessDefinition. It has its own unique identity, identifies its owning organism, pins the exact ProcessDefinition version/configuration used at invocation, and groups the ordered attempts made toward that invocation's objective.
3. **ExecutionAttempt** — one effort to advance a ProcessExecution. It has its own unique identity, parent ProcessExecution reference, attempt ordering, lifecycle state, and links to requested operations and their authoritative transaction outcomes.
4. **Operation/transaction history** — every underlying operation retains its own identity and authoritative request/evaluation/proposal/validation/commit outcome. A committed operation links to its originating ExecutionAttempt and transaction record.

**Identity and continuity rules:**
- Each record has a unique, stable identity; identities are never reused.
- A ProcessExecution pins the exact ProcessDefinition version/configuration at its start. Later genome or definition changes do not rewrite that invocation's configuration.
- Deferred or interrupted work continues under the same ExecutionAttempt after re-evaluation; these states do not by themselves create a new attempt.
- A failed ExecutionAttempt remains permanently represented in the ProcessExecution history. A retry creates a new ExecutionAttempt under the same ProcessExecution; it does not erase or reset the failed attempt.
- A new attempt must inspect current authoritative state and transaction history. It must not assume an earlier proposal committed or repeat effects that already committed.
- Every committed underlying operation is traceable to its originating attempt and transaction record.
- When the declared objective is satisfied, the ProcessExecution closes. A later independent invocation receives a new ProcessExecution identity.

**Lifecycle clarification:** The seven approved lifecycle states in §§10.12–10.13 apply to each ExecutionAttempt. ProcessExecution is the parent invocation that groups the attempt history; it is not a competing second lifecycle or a substitute for underlying operation/transaction states. A failed attempt may be followed by a new attempt without erasing history. Completion is terminal for the relevant execution record/attempt; it does not prohibit a later independent invocation.

**Consistency and scope:** This identity contract preserves per-operation atomicity and the non-atomic nature of D8–D10 multi-operation processes. Process records remain orchestration/accounting metadata and do not own or duplicate biological material, structural or heritable state. This is an abstract identity and traceability contract, not a database schema or implementation decision. Persistence representation, identity encoding, scheduling, triggers, cancellation/timeouts, retry limits/backoff, failure taxonomy, concurrency/locking and concrete schema remain open. See audit AUD-085.


## 10.15 Operation-request identity, transaction identity and idempotency — APPROVED 2026-12-03

**Decision:** Every requested underlying operation has a stable, unique OperationRequest identity. The request is distinct from the operation definition, the process/attempt that originated it, and any authoritative transaction/commit produced by it.

**Identity and linkage:**
1. **OperationRequest** — identifies one specific requested operation, including its declared operation type/definition reference, relevant input and target references, originating ExecutionAttempt (when process-originated), and the request's immutable semantic content. Each genuinely new request receives a new unique identity.
2. **Request origin** — a request links to its originating ProcessExecution and ExecutionAttempt when generated by D8–D10 orchestration. Requests made outside a process retain their own explicit origin/context; they are not assigned fictitious process ownership.
3. **Transaction/commit** — each successful authoritative state change receives its own unique transaction identity and links back to exactly the OperationRequest that authorized it. A request that does not commit has no successful commit identity. Its rejection, deferral, validation failure or other disposition remains recorded as the request's authoritative outcome/history.
4. **Outcome/history** — request evaluation, proposal, validation/arbitration and final disposition remain traceable to the same request identity. The operation request is not itself proof that any state change occurred.

**Idempotency rules:**
- Re-delivery or repeated submission of the same OperationRequest identity must not create a second committed effect or a second successful transaction for that same request.
- If that request has already committed, later duplicate delivery returns/references the existing authoritative outcome and transaction; it does not execute the effect again.
- Concurrent duplicate deliveries must be prevented from both committing. Duplicate detection and authoritative commit must be coordinated as one atomic correctness boundary; the specific locking, uniqueness or storage mechanism is not selected here.
- The semantic content associated with an OperationRequest identity is immutable. Reuse of an existing identity with materially different operation type, inputs, targets or other semantic content is an identity conflict and must be rejected/flagged, not interpreted as a new operation or silently overwrite the original request.
- A genuinely new operation request receives a new identity, even if its operation type or payload resembles an earlier request. A retry/re-delivery of the same unchanged request retains the original identity.
- Re-evaluation or continuation of a deferred/interrupted request uses the same request identity while its semantic request remains unchanged. If re-evaluation requires materially changed inputs, targets or intended effect, it is a new request with a new identity and explicit linkage to the prior request where relevant.
- A new ExecutionAttempt does not automatically replay old requests. It inspects authoritative request and transaction history; already committed effects are not repeated. Any newly required operation is issued as a new request with its own identity.

**Consistency:** OperationRequest identity is separate from ProcessDefinition, ProcessExecution, ExecutionAttempt, operation-definition identity and transaction identity. The traceability chain is ProcessDefinition version → ProcessExecution → ExecutionAttempt → OperationRequest → authoritative outcome/transaction. Every successful commit is attributable to one request and its origin. This preserves the shared request → evaluation → proposal → validation/arbitration → atomic commit model, per-operation atomicity, and D8–D10 process-level non-atomicity. Request metadata does not reserve/debit materials, mutate biological state or establish a commit by itself.

**Scope and open work:** This is an abstract identity, traceability and duplicate-effect contract, not an implementation or persistence-schema decision. ID encoding/generation, payload canonicalization/fingerprinting, retention/deduplication horizon, concurrency control/locking, transaction-log schema, recovery after crashes, handling of indeterminate commit acknowledgements, external side effects and concrete retry policies remain open. The correctness invariant applies regardless of the eventual implementation mechanism. See audit AUD-086.



## 10.16 Authoritative operation-request outcomes — APPROVED 2026-12-03 (AUD-087)

**Decision:** The authoritative outcome model for an OperationRequest has five outcomes: **Committed, Rejected, Deferred, Failed and Indeterminate**. Keep the request's authoritative disposition distinct from the history/status of each OperationExecution and from the existence of a Transaction/Commit.

| Request outcome | Meaning | Authoritative state effect | Reevaluation/retry rule |
|---|---|---|---|
| **Committed** | The requested operation passed validation and its authoritative changes committed successfully | Exactly one successful transaction/commit exists for the request; all linked changes commit atomically | Terminal for that request. Duplicate delivery references the existing outcome and transaction; it must not execute the effect again |
| **Rejected** | The request is invalid, ineligible or conflicts with an authoritative rule | No partial or successful state change from the rejected operation | Do not retry the unchanged request. A materially corrected operation is a new request with a new identity and may link to the rejected request |
| **Deferred** | The request is valid in principle but cannot currently proceed because a required condition is unavailable | No authoritative state change or resource reservation | May be reevaluated under the same request identity while its semantic content remains unchanged |
| **Failed** | Execution could not complete, and it is established that no authoritative commit occurred | No partial authoritative state change | May be retried under the same request identity after reevaluation, provided authoritative history confirms no commit and request semantics remain unchanged |
| **Indeterminate** | The engine cannot establish whether the authoritative commit occurred | Commit existence/effect is unresolved; do not assume either success or failure | Stop further execution of that request and reconcile against authoritative transaction history. Do not blindly retry. Once reconciled, record the established outcome and proceed under the corresponding rule |

**Three distinct records/concepts:**
1. **OperationRequest** identifies the requested action and its immutable semantic content. It is not proof of execution or state change.
2. **OperationExecution** records an engine handling/attempt for that request, including evaluation, proposal, validation, arbitration and execution diagnostics/results. Multiple execution records may be associated with one request where reevaluation or permitted retry occurs. Execution history is preserved; it does not itself establish a commit.
3. **Transaction/Commit** identifies an authoritative state change. It exists only when the change successfully commits and links to exactly one OperationRequest. All state changes belonging to one underlying operation remain within its atomic commit boundary.

**Outcome and diagnostic distinction:** The five outcomes above are the request's authoritative dispositions, not a list of low-level execution diagnostics. An evaluation error is an OperationExecution diagnostic, not a sixth request outcome. If the engine can establish that no commit occurred and execution cannot complete, the request may be Failed. If it cannot establish whether commit occurred, the request is Indeterminate. A proposal or feasible evaluation is not a commit and is not an additional authoritative outcome. Preserve prior execution records when a request is reevaluated; the request's history must not be overwritten.

**Shared invariants and cross-decision consistency:**
- Rejected, Deferred and Failed operations have no partial authoritative material, constituent, ATP/energy, structural or heritable-state effects. A successful operation applies all declared linked changes atomically or none.
- Indeterminate is not equivalent to Failed. It blocks blind replay until commit status is reconciled. This reinforces AUD-086's idempotency boundary and its unresolved crash/acknowledgement recovery work.
- Committed is final for that request. Repeated delivery references the existing transaction; any genuinely new operation receives a new OperationRequest identity.
- Deferred reevaluation retains request identity when semantic content is unchanged, consistent with AUD-086. A materially changed request receives a new identity.
- Failed retry retains request identity only after authoritative history establishes that no commit occurred and the semantic request remains unchanged. A new ExecutionAttempt under AUD-085 does not automatically replay prior requests; it inspects request and transaction history first.
- Rejection is not temporary unavailability. Correcting a rejected operation materially creates a new request rather than mutating the original immutable request.
- Request disposition, OperationExecution history and transaction existence remain separately traceable through ProcessDefinition version → ProcessExecution → ExecutionAttempt → OperationRequest → OperationExecution history / authoritative outcome → Transaction/Commit, where applicable.
- Process orchestration remains non-atomic across multiple underlying operations. Previously committed operations remain committed if a later operation is rejected, deferred or fails. This preserves AUD-084/AUD-085 and D8–D10 process-level non-atomicity.
- Request metadata and execution records do not reserve/debit inventories or directly mutate authoritative biological state. The Core Simulation Engine continues to coordinate validation, arbitration and atomic commit; the Transformation Engine proposes changes but does not directly mutate authoritative state.

**Scope and open work:** This establishes abstract outcomes, traceability and retry eligibility only. It does not define failure codes/diagnostic taxonomy, retry limits/backoff/scheduling, cancellation/timeouts, transaction-log schema, commit-reconciliation protocol, crash recovery, acknowledgement delivery, concurrency/locking or persistence. These remain open for the relevant later contracts. No implementation or CI verification is implied. See audit AUD-087.


## 10.17 Cross-artifact lifecycle and evaluation-scope reconciliation — 2026-12-03

**Purpose:** Reconcile the later approved process/request contracts (AUD-083–AUD-087) with the earlier Step 7.4/7.5 execution, evaluation and event contracts. This is a documentation-scope clarification, not a new biological mechanism, lifecycle state or implementation decision.

**ExecutionAttempt lifecycle is authoritative:** The seven states Pending, Evaluating, In progress, Deferred, Interrupted, Completed and Failed, with the transitions in §10.13, apply to each ExecutionAttempt. The identity hierarchy is ProcessDefinition → ProcessExecution → ExecutionAttempt (§10.14). ProcessExecution groups attempts; it does not introduce a competing lifecycle. Earlier Step 7.5.7 wording listing eligible, running, blocked, paused, cancelled or terminated must not be read as adding states/transitions to the approved ExecutionAttempt lifecycle. Such terms may describe scheduler/eligibility conditions or event vocabulary only where compatible with the approved contract. Adding them as lifecycle states or transitions requires a separate decision. Cancellation and timeout semantics remain open.

**Evaluation results are not request outcomes:** Step 7.4.6's validationStatus and evaluationOutcome remain evaluation-level results. The five authoritative OperationRequest outcomes in §10.16 are a separate layer. A feasible/proposed evaluation is pre-commit, not a committed outcome. An evaluation_error is an OperationExecution diagnostic, not a sixth OperationRequest outcome. It maps to Failed only when authoritative history establishes that no commit occurred; if commit existence is uncertain, the request is Indeterminate and must be reconciled before further execution. Request disposition, OperationExecution history and Transaction/Commit existence remain distinct.

**Failure/recovery schema crosswalk:** The older Step 7.7.4 rejection/failure card must be read with the AUD-087 distinction: permanent invalidity/ineligibility is Rejected; a valid request temporarily unable to proceed is Deferred; Failed requires authoritative evidence that no commit occurred; uncertain commit existence is Indeterminate. Step 7.6.6 and 7.7.8 recovery rules are compatible only when recovery/replay reconciles OperationRequest, OperationExecution and Transaction/Commit identities against authoritative history. A missing acknowledgement or incomplete event view alone is not proof of non-commit. An Indeterminate request cannot be re-executed until reconciliation; if evidence remains insufficient, it stays Indeterminate and affected execution halts. The concrete reconciliation protocol remains open.


**Legacy entity/schema crosswalk (AUD-085–AUD-087):** In older Step 7.3.6/7.5.2 schemas, ProcessInstance is the canonical ProcessExecution invocation record, not an extra identity layer; each ProcessExecution contains separately identified ExecutionAttempts. The generic request is OperationRequest. TransformationEvaluation is evaluation/proposal detail within OperationExecution history, not a competing request or commit identity. A Transaction/Commit exists only for a successful atomic state change and links to exactly one OperationRequest; a proposal, rejected/deferred request or known non-commit failure is not a committed transaction. In Step 7.4.7, OperationRequest identity is the stable idempotency identity; Transaction/Commit identity is distinct and must not be treated as a second independent request idempotency identity. Step 7.3.7 event history may record diagnostics and dispositions, but only a committed-outcome event links to a successful Transaction/Commit and describes authoritative state change.


**Runtime process/request schema crosswalk:** The older MVS Step 6.5 Active Execution State Schema's scheduled process instance is the runtime representation of one ProcessExecution invocation; each invocation contains separately identified ExecutionAttempts. The seven approved lifecycle states apply to ExecutionAttempt, not the parent scheduled invocation. Step 6.5's request status labels are queue/orchestration vocabulary, not a competing authoritative OperationRequest outcome enumeration. “Accepted for execution” is pre-commit and is not Committed. “Cancelled” is not an approved request outcome; cancellation semantics remain open. Reconcile final request disposition against the five outcomes in §10.16 and keep OperationRequest, OperationExecution and Transaction/Commit distinct.


**Event vocabulary is not lifecycle authority:** Step 7.5.8 may record scheduling, blocking, pausing, resumption, cancellation or termination events where the applicable event contract supports them. An event label does not by itself authorize a new ExecutionAttempt state or transition. All committed biological effects remain attributable to atomic operation transactions; process/event records remain orchestration and history, not alternate state owners.

**Additional open traceability edge identified in reconciliation:** AUD-085 requires a retry after a Failed ExecutionAttempt to create a new ExecutionAttempt under the same ProcessExecution. AUD-087 permits a Failed OperationRequest to be retried with the same request identity once authoritative history establishes no commit. AUD-086 links process-originated requests to their originating attempt, but the current abstract contract does not specify how a same-identity request's later OperationExecution is associated with the subsequent ExecutionAttempt while preserving original provenance. Do not silently reassign or duplicate the request identity; the cross-attempt linkage rule remains undecided. Similarly, when reconciliation proves that an Indeterminate request did not commit, the exact resulting disposition/re-entry rule remains open. These are unresolved traceability/recovery details, not permission to retry blindly.


**Historical open-work reconciliation:** Earlier audit snapshots remain historically accurate as of their dates, but later decisions close portions of their listed open work. AUD-078–080 close the three operation-coverage gaps; AUD-081 records abstract coverage closure; AUD-082 establishes parent/candidate ownership; AUD-083 establishes the seven-state lifecycle; AUD-084 approves transitions; AUD-085 establishes process/attempt identity; AUD-086 establishes request identity/idempotency; AUD-087 establishes authoritative request outcomes. Transaction reconciliation/recovery protocol, crash recovery, acknowledgement handling, cancellation/timeouts, retry policy, scheduling, concurrency, persistence, implementation and numerical/material-specific definitions remain open. Step 0.1 and the full transformation matrix remain incomplete.


## 10.18 AUD-088 — Authoritative transaction reconciliation and recovery contract (approved 2026-12-03)

AUD-088 closes the abstract contract questions for commit-status reconciliation, same-identity retry across ExecutionAttempts, and the disposition of an Indeterminate request when authoritative recovery proves that no commit occurred.

### A. Authoritative commit determination

1. A successfully recorded authoritative Transaction/Commit is the evidence that an OperationRequest committed. A matching committed transaction resolves the request to **Committed** and the request must reference that existing transaction.
2. Reconciliation must not infer non-commit merely because a commit record or acknowledgement is absent from an incomplete, unavailable, or unrecovered view of history.
3. A request whose commit status cannot yet be established remains **Indeterminate**. It is frozen from re-execution while unresolved.
4. Only after authoritative transaction history and recovery are sufficiently complete may the engine conclude that no commit occurred.
5. Reconciliation must be safe under duplicate delivery and concurrent handling: one OperationRequest identity cannot produce more than one committed effect.

### B. Retry across ExecutionAttempts

1. A retry of the same semantically unchanged OperationRequest retains its stable OperationRequest ID and immutable semantic content.
2. A retry following a failed ExecutionAttempt creates a new ExecutionAttempt under the same ProcessExecution, in accordance with AUD-085.
3. The new OperationExecution/history entry links to the retained OperationRequest and the new ExecutionAttempt. The original request origin, originating attempt, prior OperationExecution records, and failure history remain preserved; provenance is additive, not reassigned or overwritten.
4. A prior committed Transaction/Commit, if found, is referenced and never repeated.
5. A materially changed request requires a new OperationRequest identity.

### C. Indeterminate reconciled to no commit

1. If authoritative recovery proves that no Transaction/Commit occurred, the request may leave Indeterminate and be reevaluated under the same OperationRequest identity, provided its semantic content is unchanged.
2. If the established condition is an execution failure with no commit, resolve the request as **Failed**. A safe retry may then create a new ExecutionAttempt while retaining the same OperationRequest identity.
3. If the request remains valid but is temporarily unable to proceed, resolve it as **Deferred** and reevaluate the same request identity when conditions permit.
4. Do not introduce a new request outcome for recovery. The five AUD-087 outcomes remain exhaustive and authoritative.
5. If evidence remains insufficient, the request remains **Indeterminate** and no re-execution is permitted.

### D. Scope boundary

AUD-088 defines the abstract correctness contract only. It does not select transaction-log format, storage technology, durability implementation, locking/concurrency mechanism, recovery algorithm, acknowledgement protocol, ID encoding, retry schedule, or external-side-effect strategy. Those require later design decisions. It does not claim implementation, tests, or CI completion.



## 10.19 — AUD-089 Transaction record contract (approved 2026-12-03)

**Status: Approved — abstract record contract.** This contract applies to every underlying atomic operation, whether requested independently or coordinated by D8–D10 ProcessDefinitions. It extends AUD-086–088 and preserves their identity, idempotency, outcome, retry and reconciliation rules.

### A. OperationRequest — immutable requested semantics

One OperationRequest represents one underlying atomic operation request. It contains:

- `operation_request_id`: required, unique, stable idempotency identity.
- `operation_definition_ref`: required exact definition identity and version.
- `semantic_payload`: required immutable declared inputs, targets, intended effect and operation parameters.
- `origin_type`: required; process-originated or independently initiated.
- `process_execution_ref`: required when process-originated.
- `originating_attempt_ref`: the attempt that first issued the request, when applicable; immutable provenance.
- `prior_request_ref`: optional explicit lineage link where a materially changed successor request is created.
- `created_at`: required creation time.
- `request_context_refs`: conditional references to relevant organism, candidate, environment and state context.

A request is not a material reservation, feasibility result or state change.

### B. OperationExecution — handling/evaluation/execution history

Each distinct handling/execution has its own record and may reference the same unchanged OperationRequest:

- `operation_execution_id`: required unique identity.
- `operation_request_ref`: required request link.
- `execution_attempt_ref`: conditional responsible ExecutionAttempt link.
- `evaluation_context_ref`: required authoritative state/context evaluated.
- `evaluation_result`: required eligibility, validation and feasibility findings.
- `proposal`: conditional proposed state changes.
- `arbitration_result`: required authorization result for proceeding.
- `execution_diagnostics`: required collection, which may be empty.
- `request_outcome`: when determined, exactly one of the five AUD-087 outcomes: Committed, Rejected, Deferred, Failed or Indeterminate.
- `transaction_ref`: present only when committed and linked to the authoritative Transaction/Commit.
- `started_at` and `ended_at`: required execution timing/history.

Evaluation, proposal and arbitration do not themselves mutate authoritative state or establish commit.

### C. Transaction/Commit — complete authoritative atomic change

A Transaction/Commit exists only for a successful commit and records the complete atomic effect of exactly one OperationRequest. Its abstract fields are:

- `transaction_id`: required unique transaction identity.
- `operation_request_ref`: required; exactly one authorizing OperationRequest, with at most one successful transaction per request.
- `operation_execution_ref`: required execution that produced the committed result.
- `operation_definition_ref`: required exact definition/version.
- `commit_scope`: required authoritative organism, candidate and/or inventory scope affected.
- `state_basis_ref`: required authoritative starting-state revision/context against which the transaction was evaluated and committed.
- `state_changes`: required complete collection of all atomic authoritative changes.
- `conservation_accounting`: required wherever applicable, covering material, constituent, energy and ownership accounting.
- `resulting_state_ref`: required authoritative resulting-state revision/context.
- `commit_evidence`: required evidence establishing that the atomic commit was accepted as authoritative.
- `committed_at`: required commit time/order information.

**Transaction granularity (approved):** Exactly one successful Transaction/Commit per OperationRequest, containing all state changes belonging to that atomic operation. Multiple underlying requests coordinated by D8–D10 produce separate transactions; process-level atomicity is not introduced.

**State references (approved):** Every transaction records both the authoritative state basis and resulting authoritative state reference. A complete organism snapshot need not be duplicated in each record.

The `state_changes` collection captures every affected authoritative domain as applicable: material inventory debits/credits and source/destination; constituent quantities and residuals; ATP/energy; structural additions/removals/status; heritable-information changes; ownership/organism/candidate allocation; and any other explicitly defined authoritative state. A debit cannot be committed while omitting the required destination, residual or disposition.

### D. Append-only history

Execution and transaction history is additive and preserves record identity, event/disposition, responsible execution/attempt where applicable, prior/resulting references, ordering/timestamp, and supporting evidence/reason. Retry, reconciliation and later outcome resolution never erase prior evaluations, failures, uncertainty or provenance. In particular, an Indeterminate history remains visible after authoritative reconciliation.

### E. Cross-record invariants

1. One request produces at most one successful transaction; duplicate/concurrent handling cannot duplicate effects.
2. One transaction has exactly one authorizing request; unrelated requests are not collapsed into an indistinguishable commit.
3. Atomic completeness: all authoritative changes belonging to the operation commit together or none do.
4. No implicit inventory: records reference authoritative inventories/state and do not create duplicate spendable pools.
5. Immutable provenance: original origin and originating attempt remain identifiable; later executions add links.
6. Commit evidence is authoritative; proposal/evaluation/arbitration alone cannot prove state change.
7. D8–D10 remain process-level non-atomic; earlier committed transactions survive later process deferral, interruption or failure.
8. Rejected, Deferred and Failed have no successful transaction; Indeterminate remains unresolved and frozen from re-execution until AUD-088 reconciliation.

### F. Scope boundary

AUD-089 defines abstract records and correctness relationships only. ID encoding/generation, serialization/schema types, state-revision and evidence mechanisms, transaction-log durability/recovery implementation, concurrency/locking/atomic persistence, retention/storage, numerical precision and material-specific tolerances remain open. No implementation, test or CI completion is implied. Step 0.1 remains in progress.


## 10.20 — AUD-090 Evolutionary mutability and realized-capacity principle (approved 2026-12-03)

**Status: Approved — governing biological-model design principle.** Across EvoSim2.0, biological variables should be mutable wherever a scientifically plausible mechanism can change them. Avoid hardcoding biological capabilities, capacities, rates, thresholds, efficiencies, preferences or other traits when biological variation can be represented. Maximize meaningful routes to variation and adaptation without violating biology, physics, conservation or authoritative accounting.

### A. Required variable assessment

For every biological variable introduced or audited, assess and distinguish the applicable mechanisms:

1. **Genetic variation:** inherited sequence/genotype changes that alter the trait.
2. **Regulatory variation:** changes in gene expression or regulation that alter trait expression.
3. **Developmental variation:** changes arising through life-stage, growth, differentiation or developmental history.
4. **Physiological variation:** reversible or state-dependent adjustment during an organism's lifetime.
5. **Environmental influence:** external conditions that affect expression, realized value, availability or performance.
6. **Evolutionary consequence:** whether variation can affect survival, reproduction, competition or lineage persistence.

Do not assume every variable supports every mechanism. Include only mechanisms biologically justified at the model's chosen abstraction and resolution. Where a mechanism is not represented, record that as a scope limitation rather than silently treating the trait as universally fixed.

### B. Separate invariants, inherited traits and realized state

Keep distinct:
- **Universal invariants:** physical laws, units, conservation/accounting rules, transaction atomicity and other correctness constraints. These are not organism-evolvable parameters.
- **Heritable/genome-configured traits:** inherited capacities, ranges, thresholds, structures, regulatory programs and other genetically influenced characteristics.
- **Expression/developmental state:** phenotype produced from genotype, regulation and developmental history.
- **Current physiological state:** the organism's present condition and dynamically adjustable capabilities.
- **Environmental conditions:** external constraints and opportunities.
- **Realized outcome:** what actually occurs after evaluating the above against current authoritative state.

A genome may configure a biological capability or inherited limit; it does not override universal constraints or directly authorize state mutation. The simulation evaluates expression and feasibility; the shared engine enforces validity and accounting.

### C. Capacity and execution rule

For an operation with a biologically meaningful capacity, distinguish the inherited/genome-configured capacity limit from current expressed/physiological capacity, environmental feasibility and the amount actually requested or committed. Realized activity must not exceed any applicable limit. A request may specify an intended extent or upper bound; evaluation may reduce the feasible amount based on current conditions, but must not invent an amount or exceed the request's declared scope or biological limits.

### D. D1 application — selective passive glucose uptake

D1's maximum uptake capacity is genome-configurable and may evolve through biologically supported genetic variation. Separate:
- inherited/genome-configured transport-capacity limit;
- expressed/current transport capacity, including membrane and transport-system condition where applicable;
- environmental glucose availability and inward-gradient constraints;
- requested transfer extent;
- feasible and finally committed transfer extent.

The evaluator determines feasible uptake from the authoritative state and applicable limits. Environmental debit must equal organism R6 credit; no chemical conversion occurs and ATP delta remains exactly zero. D1's exact uptake kinetics, permeability, saturation, selectivity mapping, operating range, per-evaluation extent, capacity costs and numerical calibration remain open.

### E. Application across the model

Apply this assessment systematically to D1–D10 and to biological variables in materials, reactions, structures, reproduction, maintenance, repair, growth, regulation and environmental interaction. Do not assume D1's specific capacity model transfers unchanged to every operation; identify the relevant biological mechanisms per variable. Prefer multiple independently meaningful mechanisms over one opaque catch-all parameter when the biology supports them.

This principle does not itself choose genetic encoding, mutation operators, inheritance rules, regulatory-network representation, developmental model, plasticity model, quantitative trait architecture or numerical ranges. Those require explicit subsequent design decisions. It does not imply implementation, tests or CI completion; Step 0.1 remains in progress.


## 10.21 — AUD-091 D1 variable and evolutionary-mechanism audit (2026-12-03)

**Status: Audit findings recorded; biological mechanisms and numerical parameters remain selectively open.** This section applies the approved AUD-090 mutability principle to mvs.glucose.selective_passive_uptake v1. It does not change D1's approved transaction boundary or silently select a kinetic model.

### A. Fixed D1 contract boundaries

- D1 v1 is the selected selective passive glucose-uptake route.
- It transfers compatible environmental glucose into organism-owned R6 without changing material identity/composition.
- Environmental source debit equals R6 credit in one atomic transaction.
- No chemical conversion, byproduct, residual or ATP change occurs in D1.
- Uptake is inward only when the passive transport driving force is favorable. D1 cannot drive glucose against its gradient.
- D1 evaluates against an authoritative consistent state snapshot; requests do not reserve or debit inventory.
- The requested transfer extent is explicit and cannot exceed the genome-configured/inherited capability limit. Evaluation may reduce it to feasible extent; committed extent cannot exceed request, biological capacity, available source or destination headroom.

A transport strategy that uses ATP, ion gradients or group translocation, or chemically modifies glucose during uptake, is not merely a different D1 kinetic parameter. It has different energy/material consequences and requires a separately specified compatible transformation definition/version and accounting contract.

### B. Candidate variable inventory

| Variable / trait | Plausible routes | Audit treatment |
|---|---|---|
| Transporter presence/type and functional architecture | Genetic variation; lineage inheritance | Genome-configured capability. D1 v1 requires a facilitator-compatible passive mechanism. |
| Transporter sequence and substrate-binding properties | Genetic mutation/recombination | Can alter glucose affinity, selectivity and transport kinetics within the same passive mechanism. |
| Transporter abundance / copy number | Genetic dosage; regulatory expression; physiological turnover/degradation | Dynamic expressed state, not a fixed genome constant. |
| Transporter affinity / apparent Km | Genetic variation; potentially modulation by cellular context | Candidate heritable kinetic trait; exact mechanism/model open. |
| Turnover / transport cycle rate | Genetic variation; physiological condition; temperature and other environmental effects | Candidate kinetic trait and realized-rate influence. |
| Substrate selectivity / specificity | Genetic variation; expression of alternative compatible facilitator variants | Evolvable, but D1 v1's accepted substrate compatibility must remain explicit. |
| Membrane lipid composition and physical properties | Genetic biosynthesis pathways; regulation; growth state; environmental conditions | Can alter membrane condition/permeability; no arbitrary direct permeability multiplier unless justified. |
| Membrane integrity and condition | Physiological state; developmental/growth history; environmental stress or damage | Dynamic state; impairment constrains or prevents uptake. |
| Transporter localization and membrane distribution | Genetic/regulatory mechanisms; physiological trafficking/assembly where represented | Candidate dynamic trait; avoid assuming uniform distribution. |
| Membrane surface area / organism size and geometry | Genetic effects through growth/shape; developmental/growth state | Constrains total transporter occupancy and available transport surface. |
| Transporter density / membrane occupancy | Emerges from abundance, localization and available membrane area | Prefer derived constraint rather than an independent unconstrained maximum. |
| Operating range / environmental sensitivity | Genetic variation; regulatory and physiological acclimation | Trait response curves may evolve; current environmental state determines realized performance. |
| Transport-system impairment / inhibition | Physiological feedback; environmental chemistry/stress; competing ligands where supported | Dynamic modifiers, not necessarily heritable parameters. |
| Uptake activity / realized flux | Emergent from transporter abundance, kinetics, surface area, membrane state and gradient | State-dependent result; do not treat as an independent inherited constant. |
| Requested transfer extent | Process/genome-configured intent and execution context | Explicit OperationRequest scope; must not exceed inherited capability or physical limits. |
| Available source glucose and local gradient | Environmental state and internal free-glucose state | External/internal state, not a genetic trait; evaluated from the same authoritative snapshot. |
| Destination headroom | Organism R6 inventory/capacity state | State constraint, not a genetic uptake-rate parameter unless an independently justified storage-capacity trait is modeled. |

The listed genetic/regulatory/developmental/physiological/environmental routes are candidates, not a requirement that every route apply to every trait. D1 should represent only mechanisms justified for its organism profile and model resolution.

### C. Prefer mechanistic traits over one opaque capacity parameter

The aggregate maximum uptake capacity should, where feasible, be derived from underlying traits such as functional transporter abundance, per-transporter turnover, substrate affinity/selectivity, effective membrane area, transporter distribution and membrane condition. A genome-configured aggregate maximum may remain as a validation ceiling, but should not become an independent duplicate control if the same limit is already implied by the mechanistic traits.

This provides distinct evolutionary routes: altered transporter sequence/kinetics, altered transporter expression or copy number, regulatory response changes, membrane composition/condition changes, and changes in organism size/surface-area allocation. These routes have different costs and environmental advantages.

Plausible trade-offs to represent when supported include protein synthesis/maintenance cost, competition for membrane area and proteome allocation, altered selectivity, affinity-versus-throughput differences, and the consequences of changing membrane permeability. D1 itself remains ATP-neutral; costs of producing/maintaining transport machinery belong to the relevant underlying synthesis/maintenance operations and must not be hidden as a per-transport ATP debit.

### D. Critical gradient and inventory distinction

Passive facilitated transport is driven by the glucose chemical-potential/concentration gradient and approaches equilibrium; it cannot concentrate glucose against that gradient. The internal driving-force calculation must therefore use the internal free-glucose activity/concentration (or a defensible derived representation), not blindly equate total R6 quantity with free intracellular glucose concentration.

R6 is an accounting resource pool. If it aggregates multiple usable-carbohydrate species or functional equivalents, the model must retain enough composition/chemical-identity information to derive the glucose-specific internal pool relevant to D1. The exact concentration/activity basis, cell-volume relationship and representation remain open. D2 consumption of internal glucose can alter the internal gradient over time and thereby affect later D1 feasibility, without making D1 itself energy-coupled or ATP-consuming.

### E. Concurrency and reservation reconciliation

The legacy D1 wording that source glucose must be "not already reserved/committed" must not imply that an OperationRequest reserves inventory. Under AUD-086/AUD-089, request metadata does not reserve or mutate material. D1 availability is evaluated from authoritative inventory; competing requests are arbitrated against authoritative state, and the atomic transaction prevents double debit. Only a committed transaction changes the source and R6.

### F. Biological profile qualification

Passive glucose facilitated diffusion is biologically documented (for example, the Glf facilitator in Zymomonas mobilis), but it is not the predominant bacterial glucose uptake strategy across eubacteria. Many bacteria use PTS, ion-gradient-driven or ATP-dependent systems. D1 v1 is therefore a valid selected profile strategy, not a universal prokaryotic rule. The initial organism profile should be biologically compatible with a facilitator-based passive route; if a different uptake strategy is selected for a lineage, model it with a distinct definition/version and correct energy/material accounting.

### G. Open D1 work — not silently decided

1. Select/justify the reference organism or lineage context for passive facilitated glucose uptake.
2. Define the internal free-glucose activity/concentration basis and its relationship to R6 composition and organism volume.
3. Choose a biologically defensible rate law and parameterization (including affinity, turnover, transporter abundance and bidirectional/net flux behavior).
4. Define genetic versus regulatory encoding of transporter structure, abundance and response.
5. Define expression, turnover, assembly and membrane-localization mechanisms at the chosen abstraction.
6. Define membrane area/occupancy and proteome/resource costs without double-counting.
7. Define relevant environmental modifiers and operating range.
8. Define destination capacity and whether it is a distinct inherited storage trait or derived from the R6 representation.
9. Define evaluation interval/time unit and maximum extent per evaluation.
10. Calibrate numerical values from a declared reference profile; no values are inferred here.

Scientific grounding consulted: Jahreis et al., “Ins and outs of glucose transport systems in eubacteria” (FEMS Microbiology Reviews, 2008; https://doi.org/10.1111/j.1574-6976.2008.00125.x); Weisser et al. (Journal of Bacteriology, 1995; https://doi.org/10.1128/jb.177.11.3351-3354.1995); “Glucose Transport in Escherichia coli: From Basics to Transport Engineering” (2023; https://pmc.ncbi.nlm.nih.gov/articles/PMC10305011/); “Directed evolution of Zymomonas mobilis sugar facilitator Glf…” (2022; https://pmc.ncbi.nlm.nih.gov/articles/PMC9118996/); “Fundamental limits on the rate of bacterial growth…” (2021; https://pmc.ncbi.nlm.nih.gov/articles/PMC8460600/).

This is an abstract definition-level audit, not a final kinetic model or implementation. Step 0.1 remains in progress; no implementation, tests or CI are implied.


### 10.22 AUD-092 — D1 mechanism is not an evolutionary ceiling (approved 2026-12-03)

**Decision:** D1 v1's selective passive glucose-facilitated uptake is a definition for the current initial profile, not a restriction on the evolutionary search space. The evolutionary model must permit other biologically plausible uptake systems to arise, change, coexist or replace one another when supported by the modeled biology. Examples include secondary-active transport driven by ion gradients, ATP-coupled uptake and phosphotransferase/group-translocation systems. These are examples, not an approved exhaustive catalogue.

Alternative mechanisms must be represented by appropriately defined/versioned transformation mechanisms or configurations with their own inputs, outputs, coupling, energy/material costs, stoichiometry, capacities, dependencies and conservation rules. They must not be forced through D1's passive-gradient rule or its exact ATP-neutral accounting. Conversely, D1 v1 remains passive, gradient-constrained and exactly ATP-neutral. Mechanistic transitions and their heritable/regulatory/developmental routes must be biologically plausible; the principle does not authorize arbitrary instantaneous mechanism switching or violations of universal physical/accounting invariants.

This decision applies the AUD-090 evolutionary-mutability principle: the initial profile is a starting phenotype, not a hard ceiling on future biological innovation. The specific alternative pathways, mutation/innovation mechanisms, genetic encoding, transition intermediates and parameterization remain open for later evidence-based definition. D1's profile-specific scope and its open kinetic/internal-glucose questions remain valid, but must not be interpreted as excluding alternative uptake evolution.


### 10.23 AUD-093 — D2 variable and evolutionary-mechanism audit (2026-12-03)

**Scope:** Definition-level audit of `mvs.glucose.homolactic_fermentation` v1 under AUD-090 and the already-approved universal evolvable-transformation rules. This records candidate biological variation and unresolved modeling work; it does not finalize a kinetic law, lineage, genetic encoding or numerical parameter.

#### A. D2 v1 boundaries that remain specific to this definition

- One glucose-equivalent is consumed from organism-owned R6 per reaction-equivalent.
- Two lactate-equivalents are produced into the explicitly accounted organism-associated product/intermediate inventory.
- Net ATP reserve change is +2 abstract E units per glucose-equivalent actually reacted and committed.
- No CO₂ is produced by this strict homolactic definition; no oxygen input is required.
- Redox-cofactor recycling is included in the aggregate configured pathway capability at this abstraction; it is not a separate spendable material/energy pool.
- Lactate release remains a separate D3 operation. Product accumulation/tolerance and ATP receiving capacity constrain feasible extent.
- Material and ATP changes commit together atomically. A rejected or uncommitted proposal changes none of them. ATP yield scales only with committed reaction extent.

These are the rules of D2 v1, not universal metabolic laws. They must not be imposed on all descendants or all energy metabolism.

#### B. Candidate evolvable and dynamically variable traits

1. **Pathway presence, identity and topology:** presence/absence, alternative pathway families, branch configuration, reaction sequence and use of alternative intermediates. A descendant may retain, modify, replace or combine pathways where biologically plausible.
2. **Substrate range and entry route:** glucose affinity/use, compatible alternative carbohydrate substrates, substrate-processing/entry routes and transport dependencies. A changed substrate mapping is a changed validated biological rule, not a relabeling of R6.
3. **Catalytic machinery:** enzyme-system presence/type, sequence/structure, substrate and cofactor specificity, catalytic effectiveness, affinity, turnover, stability, temperature/pH operating range and inhibition sensitivity.
4. **Enzyme abundance and allocation:** gene dosage/copy variation where relevant, expression level, transcriptional/translational regulation, induction/repression, protein turnover, localization and allocation among competing functions. Actual active abundance is distinct from inherited potential abundance.
5. **Pathway regulation and flux control:** allosteric feedback, substrate/product inhibition, regulatory thresholds/responses, branch-point control and context-dependent expression. Regulatory response may evolve independently from catalytic properties.
6. **Redox management:** cofactor specificity, availability, recycling/regeneration capacity, redox balance and alternative electron-accepting/donating routes. At the current D2 abstraction these remain part of configured pathway capability unless separately represented state is necessary to explain behavior; do not invent a second spendable energy currency.
7. **ATP generation and coupling:** valid substrate-level phosphorylation steps, coupling architecture, net yield and ATP-generation capacity may differ in evolved pathways. D2 v1 retains exactly +2 E per glucose-equivalent. Alternative yields must follow from the actual chemically/energetically valid pathway and accounting; they are not free tunable bonuses.
8. **Realized rate/capacity:** derive from active machinery abundance, catalytic properties, substrate availability, pathway bottlenecks, regulation, redox/cofactor state, product inhibition and environmental conditions. Avoid an opaque independent maximum that duplicates mechanistic traits; a derived ceiling may be retained for validation.
9. **Physiological/environmental state:** intracellular substrate/intermediate levels, cofactor/redox state if represented, ATP reserve/headroom, product accumulation, pH, temperature, ionic conditions and other supported environmental modifiers affect realized flux. These are not automatically inherited traits.
10. **Product spectrum and handling:** lactate tolerance, product inhibition, export dependence, product-associated pH effects and capacity for other products can vary with pathway configuration. Any changed product spectrum requires explicit product identities, destinations, residuals and complete material/redox/energy accounting.
11. **Trade-offs and allocation:** enzyme synthesis/maintenance burden, proteome allocation, substrate competition, ATP yield versus flux, redox balance, product toxicity and environmental tolerance can create context-dependent trade-offs. Do not assign a predetermined fitness advantage.

For each candidate trait, genetic, regulatory, developmental, physiological and environmental routes must be considered separately; include only those supported by the organism/profile and chosen abstraction. Not every route applies to every variable.

#### C. Evolutionary scope and invariant constraints

The universal transformation specification already establishes that an organism's expressed transformation rule is heritable/versioned and mutable: descendants may change valid inputs, outputs, intermediates, coefficients, stoichiometry, route, conditions, rate/capacity and ATP cost/yield/coupling. Therefore strict homolactic fermentation is not an evolutionary ceiling. Alternative homolactic variants, mixed-acid/heterolactic routes, acetate/ethanol/formate/succinate-producing routes, respiratory modules or other scientifically supported energy strategies may be candidates, not a prescribed or exhaustive list.

Each alternative must be represented by a valid versioned rule/configuration and pass the same universal checks: constituent/material balance at the selected resolution; chemical/physical possibility; redox/electron balance where relevant; valid energy/ATP accounting; explicit products, coproducts, intermediates and residuals; valid inputs/conditions/capabilities; and atomic all-or-none commit. A different yield or product profile is allowed only when justified by the actual route, not by arbitrary mutation of a coefficient. D2 v1 itself remains unchanged unless an actual descendant rule/version is created.

Universal conservation, physical/chemical validity, energy accounting, ownership, transaction and numerical validity are not evolvable. A valid variant is not automatically advantageous; consequences and selection emerge in context.

#### D. Consistency checks and risks

- Preserve the distinction between pathway stoichiometry/yield per reaction extent and realized reaction rate/flux. Evolving rate does not silently change the approved D2 v1 yield.
- Preserve explicit lactate inventory and D3 as a separate release operation; no automatic export or hidden waste pool.
- Product accumulation can constrain further D2 execution; D3's unresolved export mechanism/coupling/capacity remains a dependency, not an implicit D2 effect.
- ATP reserve headroom can constrain commit; no ATP is credited for uncommitted extent.
- Do not charge enzyme synthesis/maintenance as an unexplained hidden D2 debit. Those costs belong in the relevant material synthesis and maintenance transformations; D2's +2 is the approved net yield for the selected pathway definition.
- Do not silently make D2 oxygen-dependent or respiratory. Oxygen-free strict homolactic v1 remains scoped as written; respiratory or mixed pathways require distinct valid definitions/configurations.
- The abstract redox-recycling function is not a free source of energy. If future model resolution exposes cofactors/intermediates, account for their cycling and conservation without duplicating the current abstract pool.

#### E. Open work — not decided by this audit

1. Select and justify the reference lineage/profile for D2 v1.
2. Choose the kinetic/rate-law family, catalytic parameters, substrate dependence/saturation, inhibition and flux-control representation.
3. Define genetic versus regulatory encoding of pathway architecture, enzyme properties and abundance.
4. Define expression, turnover, localization and resource/ATP costs at the chosen abstraction.
5. Decide whether redox/cofactor state must be explicit or remains aggregate, and specify its constraints if exposed.
6. Define product accumulation/tolerance and the coupling to D3 export without merging their transactions.
7. Define ATP reserve capacity/headroom and the relation to other ATP-consuming processes.
8. Define supported environmental modifiers, including temperature and pH, and any relevant environmental acid/base coupling.
9. Define canonical time unit, evaluation interval, trigger/frequency and maximum extent per evaluation.
10. Define how alternative pathway rule variants and transitions are generated, inherited, versioned and validated.
11. Calibrate parameters against a declared reference organism/profile and evidence; no values are inferred here.

Scientific grounding consulted: “Systems biology of lactic acid bacteria: For food and thought” (2020; https://pmc.ncbi.nlm.nih.gov/articles/PMC7489361/); “The vast landscape of carbohydrate fermentation in prokaryotes” (2024; https://pmc.ncbi.nlm.nih.gov/articles/PMC11187502/); “Glycolysis for Microbiome Generation” (2015; https://journals.asm.org/doi/10.1128/microbiolspec.mbp-0014-2014); “Lactic metabolism revisited” (2015; https://doi.org/10.1016/j.cofs.2015.03.001); “Metabolic energy conservation for fermentative product formation” (2021; https://pmc.ncbi.nlm.nih.gov/articles/PMC8085960/); Zhang et al., “A New Pathway for Forming Acetate and Synthesizing ATP during Fermentation in Bacteria” (2021; https://pmc.ncbi.nlm.nih.gov/articles/PMC8231725/).

This is a definition-level audit, not a final kinetic model, pathway catalogue or implementation. Step 0.1 remains in progress; no implementation, tests or CI are implied.


## 10.24 — AUD-094: D3 lactate release/export variable and evolutionary-mechanism audit (2026-12-03)

**Scope.** Definition-level audit of `mvs.lactate.release_export` v1 under AUD-090's mutability principle, AUD-092's initial-profile-not-evolutionary-ceiling rule, and the shared transformation/transaction contracts. This audit does not select a reference lineage, transport mechanism, kinetic law, coupling coefficient, or numerical parameter.

### Existing D3 definition retained

D3 v1 is a material-location transfer: debit an explicitly accounted organism-associated lactate-equivalent product/intermediate quantity and credit an equal quantity of the same accounted material to the accessible local environmental inventory. It does not chemically convert lactate, create an R1–R10 resource, silently neutralize/speciate product, or create/destroy material. It preserves provenance and commits source debit and destination credit atomically. Rejected, deferred, conflicting or aborted proposals have no committed material or ATP effect.

The definition deliberately leaves transporter identity, route, directionality, gradient dependence, selectivity/permeability, ATP coupling, rate law, capacity, operating range, product-retention tolerance, trigger, interval and canonical units unresolved. No ATP-neutral assumption and no ATP debit/yield may be inserted without a declared route rule. Environmental acid/base speciation and pH response remain the responsibility of environmental chemistry at its declared resolution.

### Candidate variable traits and causal routes

Assess each trait independently across genetic variation, regulation/expression, development, physiological adjustment, environment and evolutionary consequences. A route is included only where biologically justified; these are candidate dimensions, not a claim that every lineage has every mechanism.

1. **Export-system presence, identity and architecture.** Presence/absence, transporter family, channel/carrier/permease architecture, number of transport components, stoichiometry and coupling mode. Heritable changes can alter, duplicate, lose, replace or combine compatible systems. A lineage may also use non-protein-mediated weak-acid permeation where chemically plausible.
2. **Transport substrate and chemical-form specificity.** L- versus D-lactate recognition, stereoselectivity, lactate versus lactic-acid transport, and compatibility with other monocarboxylates. The accounted lactate-equivalent pool must retain enough identity/speciation information for the configured mechanism; an aggregate total alone may be insufficient.
3. **Transporter molecular properties.** Sequence/structure, binding-site architecture, affinity, selectivity, turnover, conformational cycle, coupling stoichiometry, stability, inhibition and operating range. Mutations/recombination can alter these traits; physiological condition and environment can alter realized activity.
4. **Transporter abundance and allocation.** Gene copy/dosage where relevant, transcription, translation, induction/repression, regulatory thresholds, protein turnover/degradation, assembly, membrane insertion, localization and surface distribution. Expression is not identical to inherited maximum capacity.
5. **Transport route and coupling.** Candidate mechanisms include neutral lactic-acid permeation, facilitated transport, proton-coupled export, ion-coupled transport, exchange/antiport, and other lineage-supported routes. Primary ATP-coupled export is a possible hypothesis to test for a specified lineage, not a default bacterial lactate-export rule. Alternative mechanisms require distinct explicit route definitions and correct coupling/accounting.
6. **Thermodynamic driving force and directionality.** Net flux may depend on internal/external chemical activities of the transported species and, for coupled routes, electrochemical gradients and coupling-ion availability. A carrier may be reversible; “exporter” is a functional role in a given physiological context, not proof of intrinsically one-way transport. External lactate accumulation can reduce, halt or reverse net flux where the mechanism permits.
7. **Acid/base speciation and pH.** Lactate anion and undissociated lactic acid have different membrane behavior. Intracellular and extracellular pH influence species fractions and chemical driving force. The transport rule must use a defensible species/activity basis; it must not equate total lactate with free lactic-acid activity or count proton movement twice.
8. **Membrane and boundary properties.** Lipid composition, membrane fluidity/permeability, area, integrity, thickness/condition, transporter density and localization can vary through inherited biosynthesis, regulation, development/growth, physiological damage/repair and environmental stress. The external support layer is a barrier only if the configured organism profile defines it as one.
9. **Cell geometry and scaling.** Organism size, surface-area-to-volume relationship, membrane area and transporter density affect potential total flux. These are constrained by geometry and development; avoid independently assigning a maximum flux that duplicates area, abundance and per-transporter kinetics.
10. **Physiological state and tolerance.** Intracellular lactate burden, pH, proton/ion gradients, membrane potential, ATP reserve (if the route uses ATP), acid-stress response, viability, transporter impairment and adaptation can change realized export. These are current state or acclimation unless an explicit heritable mechanism is modeled.
11. **Environmental conditions.** External lactate activity, pH, ionic composition, temperature, osmotic conditions, local buffering, environmental flow/mixing and destination inventory/capacity affect feasibility. These are environmental state, not genetic traits, although heritable response/tolerance traits may evolve.
12. **Regulatory response and feedback.** Lactate sensing, acid-stress regulation, transporter induction/repression, feedback from product accumulation and coordination with fermentation can evolve or be physiologically adjusted. Do not assume a specific sensor or regulatory circuit without lineage evidence.
13. **Realized export rate and capacity.** Emergent from compatible route presence, active transporter abundance, kinetic properties, membrane area/condition, substrate species/activity, gradients, coupling resources, regulation, environmental conditions and destination feasibility. A derived ceiling may be used for validation, but should not be a second independent inherited knob duplicating these determinants.
14. **Product retention and upstream D2 coupling.** D3 flux influences intracellular lactate accumulation, acid stress and D2's product-inhibition/tolerance constraints. D2 and D3 remain separate atomic operations; D2 does not automatically perform D3. D3 availability can alter later D2 feasibility through the shared state, without merging their transactions.
15. **Trade-offs and evolutionary consequences.** Exporter synthesis/maintenance, membrane area and proteome allocation, proton/ion-gradient dissipation or generation, ATP expenditure where explicitly coupled, substrate/product specificity, acid tolerance and environmental pH can impose costs or benefits. No route is inherently fitter; outcomes depend on environment and whole-organism accounting.

### Energetic and accounting consistency requirements

- A proton-coupled or ion-coupled export route may change an electrochemical gradient. If that gradient is represented as an authoritative energy-related state, its debit/credit and later use must be explicit. If it is not represented, the abstraction must still avoid treating gradient-mediated energy transduction as free or silently converting it to ATP.
- A proton motive force contribution is not itself an ATP credit. Any ATP synthesis requires a separately valid, explicitly coupled transformation and accounting rule. Likewise, do not assume every lactate-export route consumes ATP.
- If a particular route directly hydrolyzes ATP or consumes another accounted coupling resource, declare the input and exact coupling in that route's versioned definition. ATP debit occurs only with the same atomic commit as the material transfer.
- D3 v1 preserves lactate-equivalent identity at the approved accounting resolution. If the chosen route moves protons or changes transported chemical species, its route-specific accounting must reconcile those effects without silently changing the conserved D3 material identity. Subsequent environmental speciation/pH chemistry remains explicit and separate.
- Environmental destination accounting must be spatially local and conserved. If destination capacity, mixing or transport away from the local compartment is modeled, it needs an explicit environmental state/operation rather than a hidden sink.
- OperationRequest metadata does not reserve lactate or destination capacity. Competing requests are evaluated/arbitrated against authoritative state; only the atomic transaction debits source and credits destination, consistent with AUD-086–AUD-089.
- D3's realized extent cannot exceed the requested extent, available committed lactate, route-specific feasible capacity or destination feasibility. No unrequested conversion/byproduct is allowed.

### Evolutionary scope

D3 v1 is an initial-profile release function, not a universal lactate-export mechanism or an evolutionary ceiling. Descendants may evolve, lose, replace or combine scientifically plausible release routes, including changes in transport architecture, molecular specificity, coupling, regulation and operating range. A changed mechanism must be represented by an appropriate new/versioned transformation rule or compatible configured variant, with its own inputs, outputs, gradients/coupling, stoichiometry, material and energy costs, capacity, dependencies and validation. Do not force active/coupled routes through an assumed passive-gradient rule, or force passive routes to pay an invented ATP cost. Universal physical, conservation, provenance and atomic-commit invariants remain binding.

### Scientific grounding

- Harold & Levin (1974), “Lactic Acid Translocation: Terminal Step in Glycolysis by Streptococcus faecalis,” demonstrated pH-dependent lactic-acid translocation and evidence consistent with electroneutral movement of lactic acid; this is organism/context-specific, not a universal D3 mechanism: https://doi.org/10.1128/jb.117.3.1141-1148.1974
- “The Physiology and Metabolism of Enterococci” describes lactate efflux in enterococci as proton symport and discusses its relation to the proton electrochemical gradient; it cautions against treating efflux as an ATP-generating process by itself: https://www.ncbi.nlm.nih.gov/books/NBK190432/
- Konings et al. (1997), “The role of transport processes in survival of lactic acid bacteria. Energy transduction and multidrug resistance,” reviews proton/substrate symport in lactic-acid excretion and other transport-linked energy transduction: https://doi.org/10.1023/a:1000143525601
- “From meadows to milk to mucosa – adaptation of Streptococcus and Lactococcus species to their nutritional environments” reports that lactate export mechanism is not resolved for all LAB and discusses evidence for proton/lactate symport in L. lactis: https://academic.oup.com/femsre/article/36/5/949/660401
- “Lactate cross-talk in host–pathogen interactions” reviews bacterial lactic-acid/sodium-lactate diffusion and transporter diversity, including aquaglyceroporins and lactate permeases: https://pmc.ncbi.nlm.nih.gov/articles/PMC8454702/
- “Membrane transporters in the bioproduction of organic acids” reviews characterized organic-acid transport families and emphasizes transporter diversity; not all examples are lactate exporters: https://pmc.ncbi.nlm.nih.gov/articles/PMC7419537/
- “Elucidating the Role and Regulation of a Lactate Permease as Lactate Transporter in Bacillus coagulans DSM1” notes that proposed ABC-mediated lactate export in producers had not been experimentally demonstrated in the reviewed context: https://doi.org/10.1128/AEM.00672-19

### Open work (not decided by AUD-094)

1. Select and justify the D3 v1 reference organism/lineage and its demonstrated lactate-release mechanism.
2. Decide the chemical species and activity/concentration basis used for internal and external driving force; preserve stereochemical identity where required.
3. Decide whether proton/ion gradients are explicit authoritative state, a constrained aggregate, or outside the current model resolution—and define how route energetics remain honest under that choice.
4. Select a supported transport mechanism and establish its directionality/reversibility and coupling stoichiometry for the declared lineage.
5. Choose a defensible kinetic/rate-law family and parameterization, including transporter abundance, affinity, turnover, saturation and environmental modifiers.
6. Define genetic versus regulatory encoding, expression, assembly, localization, turnover and developmental/physiological effects.
7. Define membrane-area/geometry scaling and resource/proteome costs without duplicate capacity controls.
8. Define internal product accumulation/tolerance and its coupling to D2 feasibility while preserving separate operations and commits.
9. Define local environmental destination capacity, mixing/compartment boundaries and any subsequent environmental transport.
10. Define pH/speciation coupling and avoid duplicate proton, lactate and acid/base inventories.
11. Define ATP or other coupling-resource reserve/headroom where the selected route requires it.
12. Define canonical units, time unit, evaluation interval, trigger/frequency and maximum extent per evaluation.
13. Define how alternative D3 routes are generated, inherited, versioned and validated.
14. Calibrate all executable parameters against the declared lineage and scientific evidence; no values are inferred here.

**Audit conclusion.** D3's conserved transfer and atomic commit contract are coherent with D2, AUD-086–AUD-089 and the material/environment inventory architecture. The principal unresolved design risk is energetic/speciation representation: proton-coupled transport may affect electrochemical state, and total lactate is not always a sufficient driving-force variable. These must be resolved at the chosen model abstraction before executable kinetics are approved. No reference lineage, mechanism, kinetic law, coupling coefficient, numerical parameter, genetic encoding or implementation is approved by this audit. Step 0.1 remains in progress.


## 10.25 — AUD-095: D4 constituent acquisition variable and evolutionary-mechanism audit (2026-12-03)

**Scope.** Definition-level audit of `mvs.essential_constituent.selective_uptake` v1 under AUD-090's evolutionary mutability principle, the approved D4 single-authoritative-inventory rule, the environmental provenance rule and the shared transformation/transaction contracts. No source catalogue, reference lineage, transporter, kinetic law, coefficient or numerical parameter is selected here.

### Existing D4 definition retained

D4 is acquisition/transfer only. Each configured execution identifies one required constituent selector (N, P or S) and a compatible environmental source material. It transfers material into the organism's one authoritative acquired-material inventory, preserving source identity and full represented composition, with N/P/S identities and quantities retained as constituent-accounting metadata. D4 does not convert source compounds, synthesize usable precursors, create a new R1–R10 type, or create separate spendable N, P and S inventories.

Environmental source debit and organism inventory credit commit atomically. A source material's represented co-constituents cannot disappear, be silently separated, or be double-counted. If an environmental source is a compound, the transferred entity is that compound/material at the model's declared resolution. Selective uptake means selection of a compatible source form/constituent-bearing material, not unmodeled chemical extraction of one element from a compound. Chemical liberation, cleavage, reduction, oxidation, fixation or other conversion belongs to a separate explicitly defined transformation (potentially D5 or another appropriate definition).

### Candidate variable traits and causal routes

Assess each trait independently across genetic variation, gene regulation/expression, development, physiological adjustment, environmental influence and evolutionary consequences. Not every route applies to every source or lineage.

1. **Acquisition capability repertoire.** Presence/absence, number and identity of source-specific systems; ability to acquire particular chemical forms; broad versus narrow substrate range; coexisting systems; and lineage-specific loss, duplication, replacement or gain. N, P and S capabilities are independently configurable; no common universal transporter is presumed.
2. **Transport architecture and mode.** Passive diffusion where the chemical species and membrane permit it; channels or facilitated carriers; secondary active symport/antiport using ion gradients; primary active ATP-coupled ABC or other transporters; binding-protein-dependent systems; and other experimentally supported routes. A route that chemically modifies the incoming material during passage (for example, group translocation) is not a pure D4 location transfer unless its conversion is explicitly represented in a separate or revised versioned transformation with full accounting.
3. **Molecular recognition and specificity.** Transporter sequence/structure, binding-site geometry, substrate affinity, selectivity, stereospecificity, charge/speciation dependence, competition and inhibition. Closely related oxyanions or nutrient analogues may be misrecognized or compete; substrate breadth is a trait with potential costs, not an assumed benefit.
4. **Transport kinetics.** Turnover, affinity, saturation, substrate inhibition, cooperativity where supported, reversibility, coupling stoichiometry, and dependence on substrate activity/concentration and electrochemical gradients. High- and low-affinity systems may coexist and dominate in different environmental regimes.
5. **Transporter abundance and allocation.** Gene copy/dosage where relevant; transcriptional and translational regulation; inducible/repressible expression; protein turnover; assembly; membrane insertion/localization; and allocation of finite cellular resources to transport machinery. Expression and active abundance are not identical to inherited capacity.
6. **N-source repertoire and response.** Candidate forms include ammonium/ammonia, nitrate, nitrite, molecular nitrogen, amino acids and other compatible dissolved organic nitrogen compounds. Each requires source-specific recognition and transport or permeability. N2 uptake alone does not fix nitrogen: conversion of N2 into assimilable nitrogen is a separate energy-intensive chemical process, not an effect of D4. Amino acids/organic N may be acquired only where environmental provenance and source rules permit; external biological biomass and detritus remain excluded by the evolutionary-tree provenance decision.
7. **P-source repertoire and response.** Candidate forms include inorganic orthophosphate and compatible dissolved organic phosphorus compounds (for example, glycerol-phosphate or phosphonate classes where supported). Transport of an organic P compound is not its hydrolysis or liberation of phosphate; those conversions require separate rules. Environmental phosphate availability, pH/speciation, competing oxyanions and source accessibility can alter feasibility and regulation.
8. **S-source repertoire and response.** Candidate forms include sulfate and compatible organosulfur compounds such as sulfonates, sulfate esters or sulfur-containing small molecules where biologically supported. Sulfate transport is not sulfate reduction or incorporation into cysteine/methionine; organosulfur acquisition is not dealkylation or catabolism. Those are separate transformations. Sulfate analogues and competing oxyanions can affect selectivity.
9. **Regulation and sensing.** Nitrogen status, intracellular glutamine or other nutrient-status signals; phosphate-starvation/Pho-like regulation; sulfur-status/Cys-like regulation; substrate sensing; global nutrient regulation; feedback inhibition; and cross-regulation with carbon/energy status may control transporter expression/activity. These are lineage-specific examples, not universal required regulatory circuits.
10. **Boundary and envelope traits.** Membrane lipid composition, permeability, surface area, integrity, thickness, porins or outer-membrane channels where present, cell-wall/envelope architecture, transporter density and spatial localization. A Gram-negative periplasmic capture step, for example, cannot be presumed for all prokaryotes.
11. **Physiological state and environmental response.** Current membrane potential, proton/sodium gradients, ATP availability for ATP-coupled routes, transporter damage/inhibition, nutrient status, osmotic/ionic state, pH, temperature and stress responses affect realized uptake. These are not automatically inherited parameters; heritable reaction norms and acclimation mechanisms may evolve.
12. **Geometry and scaling.** Cell size, surface-area-to-volume ratio, effective membrane area and transporter density constrain total flux. Avoid an independent capacity maximum that duplicates transporter abundance, per-transporter kinetics, geometry and source availability.
13. **Source accessibility and chemistry.** Total environmental elemental abundance is not equivalent to bioavailable source. Chemical form, oxidation state, protonation/speciation, solubility, complexation, adsorption, spatial accessibility and local concentration/activity determine whether a compatible source exists. Presence in the environment does not grant capability or usability.
14. **Receiving inventory and capacity.** D4 writes to the single authoritative acquired-material inventory. Constituent identity and quantities are composition/provenance attributes, not separate spendable stocks. Any finite headroom must be derived from the declared inventory/storage model or a separately justified capacity trait; do not create N-, P- and S-specific duplicate material pools merely to express selectivity.
15. **Realized acquisition rate.** Emerges from compatible source abundance/activity, transporter presence and abundance, kinetic properties, membrane/envelope condition, driving force/coupling resources, regulation, cell geometry and receiving constraints. A derived feasibility ceiling is acceptable; a duplicate opaque maximum is not.
16. **Trade-offs and evolutionary consequences.** Transporter synthesis/maintenance, ATP or ion-gradient expenditure, broad-versus-specific recognition, competition with other substrates, toxic analogue uptake, excess nutrient toxicity, osmotic load, and allocation away from growth/repair may impose costs. No uptake strategy is universally superior.

### Mechanism examples and scientific grounding

- **Nitrogen:** Bacterial ammonium uptake includes Amt/Mep/Rh-family systems, with regulation and mechanistic details varying among family members and lineages. Ammonia and ammonium are distinct chemical species with different membrane permeability; nitrate/nitrite uptake includes ATP-driven ABC systems and secondary transporters using proton motive force. N2 fixation is not simple uptake and must be accounted as a separate conversion process. Sources: Bizior et al. (2023), https://pmc.ncbi.nlm.nih.gov/articles/PMC10433425/; “Nitrate and nitrite transport in bacteria,” https://pmc.ncbi.nlm.nih.gov/articles/PMC11146482/; “The Signal Transduction Protein PII Controls Ammonium, Nitrate and Urea Uptake in Cyanobacteria,” https://pmc.ncbi.nlm.nih.gov/articles/PMC6603209/; “Small RNAs Involved in Regulation of Nitrogen Metabolism,” https://journals.asm.org/doi/10.1128/microbiolspec.rwr-0018-2018.
- **Phosphorus:** bacterial inorganic phosphate acquisition includes low-affinity Pit and high-affinity Pst systems; Pit can use proton motive force, while Pst is an ATP-binding cassette system induced in phosphate limitation in characterized organisms. Organic phosphorus compounds can require separate extracellular or intracellular processing. Sources: https://pmc.ncbi.nlm.nih.gov/articles/PMC12421899/; https://pmc.ncbi.nlm.nih.gov/articles/PMC9306846/; https://www.nature.com/articles/s41467-020-16428-w.
- **Sulfur:** bacterial sulfate uptake occurs through multiple transporter families, including ABC-type SulT/CysTWA, SulP, CysP/Pit-like and CysZ systems; organosulfur acquisition includes distinct regulated transport systems. Sources: Aguilar-Barajas et al. (2011), https://pubmed.ncbi.nlm.nih.gov/21301930/; Kertesz (2001), https://pubmed.ncbi.nlm.nih.gov/11421275/; “Structure-based analysis of CysZ-mediated cellular uptake of sulfate,” https://pmc.ncbi.nlm.nih.gov/articles/PMC5967866/.

These examples establish mechanistic diversity; they do not select the initial organism's source forms or imply that all candidate pathways belong in its genome.

### Cross-contract consistency requirements

- **Single inventory:** There is one authoritative acquired-material inventory. N/P/S selectors, source identities, constituent quantities and provenance are metadata/composition attributes; they do not instantiate separate spendable pools. No second source of truth is introduced.
- **No chemical processing in D4:** D4 transfers the selected compatible source material while preserving its full represented composition. It does not isolate an element from a compound, reduce nitrate/sulfate, fix N2, hydrolyze organic P/S, synthesize amino acids or create R1–R10 precursors. Such effects require separate versioned transformation definitions and their own energy/material accounting.
- **Co-constituent closure:** If a source material contains multiple represented elements, all transfer with that material at the declared resolution. No co-constituent may be discarded, duplicated, or left in the environment while also credited internally. If the model later permits constituent-selective cleavage at acquisition, it must explicitly model the chemical products and reaction accounting rather than calling it pure transfer.
- **Environmental provenance:** Acquisition of organic nutrient compounds is permitted only where source provenance is allowed. It does not reopen external biological biomass, dead organisms, detritus or waste as environmental initial resources. Abiotic organic compounds remain conditionally admissible under the existing provenance rule.
- **Bioavailability:** Environmental elemental presence does not imply accessible, soluble, chemically compatible or transportable material. Source-form availability, chemical speciation, spatial accessibility and organism capability remain separate checks.
- **Energy coupling:** Passive, ion-gradient-driven and ATP-coupled strategies are possible only when supported by the selected route. An ion gradient is not an ATP credit. If a route consumes ATP or another represented coupling resource, declare and debit it in the same atomic transaction. Do not impose one universal cost or assume ATP neutrality.
- **D4–D5 separation:** D4 moves material into the single acquired-material inventory; D5 performs configured constituent processing. D5's N/P/S families remain independently configurable. A source's acquisition does not imply its downstream conversion or usable-precursor status.
- **R1–R10 mapping:** No new canonical resource type is created by D4. Mapping into an existing functional pool is allowed only where explicitly established and compositionally compatible; the acquired-material inventory remains authoritative.
- **Concurrency/idempotency:** OperationRequests do not reserve material. Competing requests are evaluated against authoritative inventory and arbitrated; only a successful atomic commit debits the environmental source and credits the organism inventory. Repeated requests cannot double-acquire, consistent with AUD-086–AUD-089.
- **Capacity:** Realized extent cannot exceed the requested extent, accessible compatible source quantity, route-specific feasible capacity or valid receiving headroom. Avoid double-counting capacity across transporter abundance, cell geometry and inventory capacity.

### Evolutionary scope

D4 v1 is a generic acquisition contract, not a fixed N/P/S source catalogue or a universal uptake mechanism. Organisms may evolve, lose, replace or combine source-specific acquisition systems and alter chemical-form range, selectivity, kinetics, expression, regulation, envelope properties and energy coupling. The N/P/S selector does not mandate a single transporter or pathway. Alternative mechanisms require compatible versioned rules with explicit inputs, outputs, source chemistry, coupling, capacities, dependencies and complete material/energy accounting. Mechanisms that convert the source during uptake require a distinct explicit conversion definition. Universal physical, chemical, provenance, conservation, single-inventory and atomic-commit invariants remain binding.

### Open work (not decided by AUD-095)

1. Select and justify the initial profile's reference lineage and source-form repertoire separately for N, P and S.
2. Define the environmental source catalogue and chemical identities/speciation at the chosen model resolution, including accessible versus merely present material.
3. Decide whether each source form is represented as a complete compound/material or a constituent-bearing environmental pool, and formalize the exact transfer unit and composition metadata.
4. Define treatment of source compounds containing multiple represented constituents and validate co-constituent closure.
5. Define which source forms are acquired directly and which require prior extracellular liberation or downstream conversion by distinct transformations.
6. Select lineage-supported transport mechanisms and determine directionality, reversibility, coupling and route-specific energy requirements.
7. Define genetic versus regulatory encoding, transporter evolution, expression, turnover, assembly and localization.
8. Define nutrient sensing/feedback and physiological acclimation only to the degree justified by the initial profile.
9. Define membrane/envelope, periplasm (if applicable), geometry and surface-area scaling without duplicate capacity parameters.
10. Formalize the single authoritative acquired-material inventory schema, composition metadata, ownership and any legitimate receiving-capacity constraint; do not add N/P/S sub-inventories.
11. Define source activity/concentration basis, kinetic law, saturation/inhibition, environmental modifiers and parameter calibration.
12. Define canonical units, time unit, evaluation interval, trigger/frequency and maximum extent per evaluation.
13. Define alternative-rule inheritance, versioning and validation, including any acquisition route that also chemically transforms material.
14. Validate organic-source eligibility against the evolutionary-tree provenance restriction.
15. Calibrate executable parameters against the declared reference profile; no values are inferred here.

**Audit conclusion.** D4's generic acquisition-only contract can be reconciled with the single-authoritative-inventory architecture, provided source compounds transfer with all represented co-constituents and N/P/S remain accounting metadata rather than separate spendable pools. The principal risks are accidentally converting material during acquisition, introducing duplicate nutrient inventories, and treating environmental elemental abundance as bioavailability. D4 and D5 must remain separate. No reference lineage, source catalogue, transporter, kinetic law, numerical parameter, genetic encoding or implementation is approved. Step 0.1 remains in progress.

## 10.26 — AUD-096: D1–D7 transaction-contract reconciliation (approved 2026-12-03)

**STATUS: APPROVED — D4 inventory reconciliation and D7 incomplete-assembly commit boundary**

AUD-089 is the common transaction-record contract for D1–D7 and the underlying operations coordinated by D8–D10. Individual transformation definitions supply operation-specific semantics; they do not redefine the shared record model.

### Approved D4 reconciliation — one authoritative acquired-material inventory

D4 transfers compatible environmental source material, including all represented co-constituents, into **one authoritative organism-owned acquired-material inventory**. N, P and S identities and quantities remain composition/accounting metadata within that inventory; they are not separate spendable inventories or duplicate pools. Acquisition does not silently process, separate, fix, reduce, hydrolyze or synthesize the source material. D5 performs subsequent constituent processing. Any older wording that implies independent N/P/S receiving inventories or separate spendable precursor pools is superseded by this clarification.

The D4 transaction records the environmental source debit and the corresponding acquired-material inventory credit as one atomic location/ownership transfer, with full represented source composition, provenance, owner, quantities and exact definition version. No represented co-constituent may disappear unaccounted. D4 does not create ATP or impose an ATP cost unless a configured route explicitly declares and accounts for coupling.

### Approved D7 reconciliation — incomplete assembly

D7 may commit an incomplete assembly only when the resulting intermediate is explicitly defined as a valid, independently accounted authoritative state. Such a committed intermediate must have an identity, accounted incorporated materials, composition, ownership/location, condition/completion status, and explicit criteria governing its functionality and eligibility for later continuation.

If an incomplete assembly does not meet the valid-intermediate contract, it commits no partial authoritative change: all source pools and other authoritative state remain unchanged. A later operation may continue from a valid committed intermediate through a new OperationRequest and its own atomic Transaction/Commit. No material may be counted simultaneously in a free pool and an assembled structure; no material may disappear during attempted assembly.

### D1–D7 common AUD-089 reconciliation

Each operation must be representable as an immutable OperationRequest, one or more OperationExecution records as permitted by AUD-086–088, and at most one successful Transaction/Commit per request. The transaction contains the complete atomic effect, records the authoritative state basis and resulting state reference, and includes applicable material, constituent, energy, structural, information and ownership changes plus commit evidence. Proposals and evaluations are not commits. Rejected, Deferred and Failed operations have no committed state effects; Indeterminate follows AUD-088 reconciliation rules. D8–D10 remain process-level non-atomic coordinators.

### Definition-level audit disposition

- **D1:** Environmental glucose debit equals organism-owned R6 credit for the committed extent; no conversion or ATP delta in the approved passive v1 route.
- **D2:** R6 debit, lactate product credit and net +2 abstract ATP per glucose-equivalent are one complete committed reaction effect; no CO2 in the approved strict homolactic v1 route.
- **D3:** Organism-associated lactate debit equals local environmental credit; any configured ATP coupling must be explicit.
- **D4:** Apply the single authoritative acquired-material inventory rule above.
- **D5:** Preserve N/P/S identity and balance across usable intermediates, coproducts, retained material and residuals; no constituent may appear or disappear unaccounted.
- **D6:** Account all precursor/co-input debits, target functional-material credits, coproducts/residuals and any declared ATP effects in one complete synthesis transaction.
- **D7:** Account source-pool debits and structural incorporation atomically; apply the valid-intermediate boundary above.

This is a contract reconciliation, not a claim that all D1–D7 chemical recipes, source mappings, kinetic parameters, or implementation schemas are complete. Those remain open wherever their definitions mark them unresolved. Step 0.1 remains in progress; no implementation, test, CI or full-board parity completion is implied.

## 10.27 — AUD-097: D8–D10 process-level transaction reconciliation (2026-12-03)

**STATUS: AUDIT COMPLETE; DECISIONS A AND B APPROVED BY USER 2026-12-03**

### Confirmed consistent

1. **No process-owned material ledger.** D8, D9 and D10 do not directly debit/credit material, ATP, structure or heritable-information inventories. Their underlying atomic operations own all authoritative effects.
2. **Per-operation atomicity; process-level non-atomicity.** Each OperationRequest has at most one successful Transaction/Commit under AUD-086–089. A process may coordinate multiple committed transactions. Later failure, deferral or interruption does not roll back earlier commits.
3. **Execution provenance.** ProcessDefinition → ProcessExecution → ExecutionAttempt remains the process identity hierarchy. Process-originated OperationRequests link to their ProcessExecution and originating attempt. Retries preserve request identity and original provenance while adding new attempt/execution history under AUD-088.
4. **Outcome separation.** Process lifecycle states, OperationRequest's five authoritative outcomes, OperationExecution diagnostics, and Transaction/Commit existence are distinct layers. No one-to-one status mapping is implied.
5. **Re-evaluation after progress or interruption.** After every committed operation, and after deferral/interruption/failure, the process must evaluate current authoritative state before requesting further operations. Already committed requests cannot be repeated.
6. **D8 accounting.** Baseline maintenance, condition-triggered repair, component replacement and turnover/dismantling are modes of one D8 ProcessDefinition. D8 records each underlying operation's disposition; structural deconstruction/recovery is an explicit atomic operation, not a process-level inventory edit.
7. **D9 accounting.** Information copying/variation, physical carrier synthesis, material allocation, assembly and offspring establishment remain distinct where their semantics differ. Parent and candidate-offspring state and inventories remain separately owned/accounted. A candidate is not an established organism until its declared establishment requirements are met.
8. **D10 accounting.** Growth is not gross construction. It requires a net increase in valid, functioning structure; structural losses and material disposition are explicit. Repair/replacement is not automatically growth. A valid partial intermediate is accounted but is not credited as completed growth.
9. **AUD-089 fit.** Each underlying atomic operation fits OperationRequest → OperationExecution → Transaction/Commit plus append-only history. The process record aggregates references and progress; it does not replace or duplicate operation transactions.

### Approved decision A — canonical identity/classification of supporting atomic operations

The approved process definitions require atomic operations beyond the seven currently named D1–D7 definitions: at minimum heritable-information copying, structural deconstruction/recovery, and structural-loss handling. Existing decisions explicitly require these operations but do not assign canonical definition IDs or settle how the definitions are represented in the hierarchy and transformation register. They must not be hidden as process-level state edits or incorrectly forced into an unrelated D1–D7 definition.

**APPROVED:** Each required supporting atomic operation must be represented by a first-class, versioned Fundamental Transformation definition, unless an existing canonical definition is demonstrated to be semantically compatible. Each definition must have its own canonical identity and specify inputs, outputs, complete conservation/accounting, and AUD-089 transaction behavior. D8–D10 remain ProcessDefinitions that request these operations; they do not perform the state changes themselves. D8 deconstruction/recovery may also serve a D10 structural-loss case only where the semantics genuinely match; otherwise a distinct structural-loss definition is required. D1–D7 remain the current initial-profile fundamental definitions, not a closed or universal catalogue; adding further fundamental definitions does not alter their approved classification.

### Approved decision B — bounded ProcessExecution objectives and completion

AUD-083–085 establish process lifecycle and identity, while D8–D10 definitions establish broad objectives. However, the boundary between one ProcessExecution and recurring biological activity, and the exact process-specific completion predicates, are not yet uniformly stated. This matters especially for D8's recurring baseline-maintenance mode and D10's net-growth comparison.

**APPROVED:** Each ProcessExecution pins its exact ProcessDefinition version and selected configuration/mode, declares its objective and evaluation baseline/context, and completes only when its objective predicate is satisfied. Recurring D8 baseline maintenance runs as bounded executions (one maintenance evaluation/work episode per invocation); later invocations create new ProcessExecutions rather than keeping one execution permanently open. D9 completes only when its declared offspring-establishment criteria are met. D10 evaluates net change in valid, functioning structure against its declared baseline, accounting for relevant structural additions and losses during that execution. These are process-level completion rules, not new material transformations or process-wide atomicity.

### Cross-definition guardrails

- ProcessExecution and ExecutionAttempt records contain references to underlying requests/executions/transactions, not copied or duplicated material effects.
- A committed underlying transaction remains authoritative if the process later fails.
- A process retry cannot blindly replay a committed request; an unchanged uncommitted request follows AUD-087/088 identity and reconciliation rules.
- No request or process metadata reserves inventory or changes biological state.
- No candidate offspring, repaired structure, recovered material or net growth is credited merely because a process was requested or an operation was proposed.
- No specific canonical IDs, detailed molecular recipes, numerical completion thresholds, kinetic laws, operation sequencing policy, retry schedule or implementation mechanism is selected by these approvals.

**Disposition:** D8–D10's abstract transaction accounting is internally consistent with AUD-083–089. Decisions A and B are approved architecture. Definition-level specification of the supporting operations, exact process objectives/criteria where not already defined, and implementation mechanisms remain follow-on work. Step 0.1 remains in progress; no implementation, tests, CI or full-board parity completion is implied.



## 10.28 Supporting atomic-transformation inventory — AUD-098 (APPROVED 2026-12-03)

**Scope:** Inventory the additional atomic transformations required by D8–D10 under approved AUD-097. This is an abstract definition-boundary decision, not approval of detailed mechanisms, parameters or implementation.

### Approved inventory and boundaries

1. **Heritable-information copying — required.** A distinct, canonical, versioned Fundamental Transformation reads a valid heritable template and atomically produces a separately accounted copied heritable state. Physical information-bearing carrier/material synthesis remains a separate material transformation. Copy fidelity and explicitly configured variation may be part of a copying route only where the template-to-copy semantics and complete information-state result are clear and atomically committed.
2. **Structural deconstruction/recovery — required.** A distinct, canonical, versioned Fundamental Transformation validates an eligible incorporated structure/component, deliberately removes it from valid structural state, and atomically accounts for recovered material and unrecovered residuals.
3. **Structural loss/degradation — required.** A distinct, canonical, versioned Fundamental Transformation represents reductions in valid, functioning structure and atomically accounts for structural status and all resulting material dispositions. Material may remain physically present but nonfunctional, become fragmented, be recovered, degraded or become residual, as applicable.
4. **Independent heritable-state modification/recombination — separately defined when modeled.** Any heritable-state alteration that occurs independently of a copying event must have its own compatible atomic definition; it must not be hidden inside D9, physical carrier synthesis or the copying definition. The precise catalogue of mutation/recombination mechanisms remains open.
5. **Candidate-offspring establishment — derived by default.** Establishment is a D9 completion predicate derived from the candidate's committed state satisfying declared criteria. If a distinct authoritative identity, ownership or registry transition is necessary and cannot be derived, that state change must be an explicit atomic operation; D9 must not silently perform it.

### Shared accounting and application rules

- Deconstruction/recovery and structural loss/degradation remain distinct operations because deliberate removal and loss of function/damage do not necessarily have the same semantics. They share the applicable structural/material accounting invariants and AUD-089 transaction contract. A specific pathway may use one definition for both only when its semantics genuinely match.
- Every operation is a first-class, canonical, versioned Fundamental Transformation unless an existing canonical definition is demonstrated to fit the complete semantics. Each definition must specify its inputs, outputs, conservation/accounting, authoritative state effects and AUD-089 transaction behavior before implementation.
- D8–D10 request and coordinate these operations; they do not directly perform their authoritative state changes. D1–D7 remain the current initial-profile definitions, not a closed universal catalogue.
- No D11+ numbering is introduced. D1–D10 remain stable initial-profile source identifiers; additional definitions receive canonical domain-based mvs.* identities under the established identity governance.

### Explicitly unresolved

No canonical IDs have yet been assigned. Detailed molecular mechanisms, mutation spectra, recovery fractions, thresholds, kinetics, sequence, ATP effects, numerical parameters and implementation schemas remain open. Step 0.1 remains in progress; this approval does not imply implementation, tests, CI or full-board parity completion.


## 10.29 AUD-099 — canonical identities and abstract contracts for supporting atomic transformations (APPROVED 2026-12-03)

**Decision:** The three proposed canonical IDs and their abstract contracts are approved. Each is a separately versioned **Fundamental Transformation** definition and uses the shared OperationRequest → OperationExecution → Transaction/Commit contract in §10.19. These supporting definitions extend the current initial-profile catalogue; they do not introduce D11+ numbering or make D1–D7 a closed catalogue.

| Required supporting operation | Approved canonical definition ID | Contract boundary |
|---|---|---|
| Heritable-information copying | `mvs.heritable_state.template_copy` | Reads a valid accessible template and atomically creates a separately accounted copied heritable-information state, linked by lineage/provenance. The source remains intact. Copying creates a new information-state instance; it does not synthesize or account for a physical information-bearing carrier. |
| Structural deconstruction and recovery | `mvs.functional_structure.deconstruction_recovery` | Deliberately removes an identified eligible incorporated structure/component; atomically credits recovered material to its declared authoritative destination and accounts for every unrecovered constituent as an explicit residual or other defined disposition. The removed material cannot remain counted as incorporated while also being credited as recovered. |
| Structural loss and degradation | `mvs.functional_structure.loss_degradation` | Establishes the loss of valid/functioning status for an identified structure/component and atomically records the resulting structural-state change and actual material dispositions. Material may remain present but nonfunctional, detach, fragment, be recovered, degrade or become residual; no disposition or recovery is presumed. |

### 10.29.1 Heritable-information copying contract

- **Inputs:** a valid, accessible heritable-information template; a separately identified destination information state; and an explicit copying policy.
- **Eligibility:** the source template must be valid. The destination is a distinct information-state instance and must not overwrite or silently take ownership of the parent's existing information.
- **Atomic output:** a separately accounted copied heritable-information state with source/lineage provenance. The source remains intact.
- **Variation boundary:** fidelity and configured variation are permitted only where template-to-copy semantics and the applicable rules are explicitly defined. Independent heritable-state modification or recombination is not hidden inside copying and requires its own atomic definition if modeled.
- **Carrier boundary:** copying changes heritable information content/state; it does not synthesize the physical carrier. A distinct destination information-bearing carrier must be available or produced and allocated through separately accounted material transformations (for example, the configured R9-to-R10 synthesis route and any required transfer/allocation). The copied information state must be associated with the correct destination carrier without duplicating the carrier inventory.
- **Material/energy boundary:** the copying process must account for the material and energy required by the configured biological rule, consistent with the Information Foundation. Any direct material inputs, coproducts, residuals and energy source/conversion must be declared and balanced. If physical carrier material is supplied by another operation, the copy operation must reference that committed carrier state rather than charge or create it again. No exact chemistry, quantity, energetic cost/yield, ATP coupling or energy-conversion mechanism is selected here.

### 10.29.2 Structural deconstruction and recovery contract

- **Inputs:** an identified incorporated structure/component, an eligibility basis, and a declared disposition policy.
- **Eligibility:** the target exists in authoritative structural inventory and is eligible for deliberate removal.
- **Atomic output:** the target is removed from valid structural organization; recovered material is credited to its declared authoritative destination; unrecovered material is recorded as residual or another explicitly defined output.
- **Accounting:** all constituent/material dispositions are accounted for. Recovered material cannot simultaneously remain counted as incorporated. Recovery is not presumed complete and no recovery fraction is selected.
- **Boundary:** this is not D7 run backward. It remains distinct from structural loss/degradation except where a particular pathway is demonstrated to have genuinely matching semantics.

### 10.29.3 Structural loss and degradation contract

- **Inputs:** an identified structure/component, the basis for loss of valid/functioning status, and a declared loss pathway.
- **Eligibility:** the target is currently represented as valid/functioning and the loss condition is established.
- **Atomic output:** authoritative structural status is updated and all actual resulting material dispositions are accounted for.
- **Accounting:** material may remain physically present but nonfunctional, become detached or fragmented, be recovered, degraded, or remain as an explicitly represented residual. The transaction records the actual result; it does not invent recovery.
- **Boundary:** D10 uses the committed result when evaluating net change in valid functioning structure. Structural loss is an actual state transition, not merely a negative growth estimate.

### 10.29.4 Shared invariants and conditional future definitions

All three definitions use the AUD-086–AUD-089 identity, idempotency, outcome, provenance and transaction contracts: one immutable OperationRequest identity, at most one successful complete Transaction/Commit, exact definition version, authoritative state basis and resulting-state reference, explicit owner/scope, complete material/constituent/residual accounting, append-only history, and no implicit ATP or material effects. No partial authoritative effect is permitted.

Two possible additional definitions remain conditional and are **not** assigned IDs by AUD-099:

1. Heritable-state modification/recombination independent of copying, if modeled as a distinct state transition.
2. Candidate-to-organism identity/ownership/registry transition, only if establishment requires a non-derivable authoritative state change. Candidate establishment remains derived from committed candidate state by default; D9 must not silently perform a separate authoritative transition.

No detailed chemistry, mutation spectrum, copying fidelity/error rate, recovery fraction, threshold, kinetic law, sequence, ATP effect or implementation schema is selected. These are abstract definition contracts only. Step 0.1 remains in progress; approval does not imply implementation, tests, CI or complete board parity.


---

## Register maintenance — historical audit supersession and current closure status (2026-12-03)

This note clarifies the status of earlier audit snapshots; it does not introduce a new scientific decision.

- The operation-coverage gaps identified in §10.6 were closed at the abstract contract level by §§10.7–10.10 and further reconciled by AUD-096–098.
- The supporting-operation canonical-identity gap recorded in §§10.7–10.10, §10.27 and §10.28 was closed by AUD-099 in §10.29. The canonical IDs in §10.29 are authoritative; earlier statements that IDs were not yet assigned describe the status at the time of those earlier entries.
- The three supporting definitions are additional Fundamental Transformations, not new D-numbered initial-profile entries. D1–D7 remain the seven initial-profile Fundamental Transformations; D8–D10 remain the three initial-profile biological ProcessDefinitions.
- Candidate establishment is derived from committed candidate state and declared criteria by default. A separate atomic operation is required only if a genuinely independent authoritative identity/ownership/registry state transition cannot be derived.
- The earlier §10.6 recommended sequence is historical. The current next gate is no longer to decide whether the three supporting operations exist or what their identities are. It is to complete the end-to-end relationship audit across the now-defined operation/process inventory.

### Remaining matrix-completion work

The abstract operation coverage and transaction boundaries are established for the current inventory, but the register remains **IN PROGRESS** because the following cross-definition work is not yet complete:

1. Populate each fundamental and supporting transformation's direct R1–R10/material/constituent effects, preserving "no effect", "conditional", and "undecided" as distinct states.
2. Complete source-to-destination and intermediate-state paths, including coproducts, residuals, recovered material, structural incorporation/loss, information-state lineage and candidate allocation.
3. Trace each operation's required capabilities, machinery, structures, templates, upstream transformations and environmental conditions; identify missing links, circular dependencies and unsupported prerequisites.
4. Reconcile ATP/energy inputs, outputs, coupling and explicit zero-effect declarations without inventing unresolved values.
5. Trace D8–D10 process objectives and modes to the underlying requests and commits, including interruption, retry, candidate failure and net-functioning-structure evaluation.
6. Run a complete constituent/material and energy conservation audit across representative end-to-end pathways and failure/interruption branches.
7. Keep detailed chemistry, stoichiometry, kinetics, capacity, numerical calibration and implementation status separate from abstract architectural closure.

**Current disposition:** AUD-098 and AUD-099 are closed. The abstract transaction architecture is substantially established. The complete dependency/resource/energy relationship matrix and end-to-end conservation proof remain open; therefore the overall Transformation Matrix is not yet complete or implementation-ready.


### Information payload, physical carrier and energy-accounting reconciliation

The approved Information Foundation on board page **04 — Structures & Information** distinguishes heritable instruction content from the physical material that carries it: R10 represents the carrier, while the information-copying operation creates the copied information state. It also establishes that copying requires material and energy, with physical inputs and outputs accounted.

Accordingly, AUD-099's carrier separation must not be interpreted as permission for cost-free copying or carrier-free biological information. D9 must coordinate:
- a separately accounted physical destination carrier, synthesized/assembled and allocated through the appropriate material operations (including the configured R9-to-R10 route where applicable);
- the atomic information-copying operation that creates the copied information state and associates it with that destination carrier; and
- explicit material and energy accounting for the configured copying mechanism.

The exact copying chemistry, material quantities, energy source/conversion, ATP coupling and costs remain unresolved. This clarification reconciles the canonical copy contract with the board's Information Foundation without prescribing those details.


### 11.2 Supporting atomic-operation dependency crosswalk

These supporting definitions are not additional D-numbered entries. They extend the fundamental-operation catalogue and are invoked by the existing process definitions or by other causal processes as appropriate.

| Canonical supporting definition | Required state/input | Capability / machinery dependency | Destination / related operation | Process relationship and boundary |
|---|---|---|---|---|
| `mvs.heritable_state.template_copy` | Valid accessible parent/template information state; distinct destination information-bearing carrier; configured copying policy | Heritable-information copying capability and its required machinery/energy pathway | Creates the copied information state associated with the destination carrier; physical carrier synthesis is separately provided through the configured R9→R10 D6 target and allocation/transfer operations | D9 requests copying and coordinates carrier provision, information copying, variation where configured, allocation and establishment. Copying does not synthesize or duplicate the physical carrier. |
| `mvs.functional_structure.deconstruction_recovery` | Identified incorporated structure/component eligible for deliberate removal; declared material disposition policy | Configured deconstruction/dismantling capability and any required processing machinery | Removes material from valid structural organization; credits only actually recovered material to its declared authoritative destination; records all unrecovered constituents as residuals/other explicit dispositions | D8 may request it for controlled dismantling/turnover. It is not D7 run backward and is not automatically the mechanism for natural degradation. |
| `mvs.functional_structure.loss_degradation` | Identified currently valid/functioning structure/component and an established causal loss/degradation condition | The biological or environmental causal process and any configured degradation/loss mechanism | Commits loss of valid/functioning structural status and records actual material dispositions, including material that remains present but nonfunctional | The causal process requests the operation. D10 consumes the committed structural result for net-growth evaluation; D10 does not directly mutate structure or invent losses. |
| Conditional: independent information modification/recombination | Existing heritable information state(s) and explicit modification/recombination event | A configured heritable variation/modification capability | New versioned information state with source/lineage provenance | Required only when modeled as a state change independent of template copying; no canonical ID assigned. |
| Conditional: candidate-to-organism registry/ownership transition | Candidate meeting establishment criteria plus a genuinely independent authoritative identity/ownership/registry transition | Explicit lifecycle/registry capability if the model requires one | Authoritative population/organism identity and ownership state | Not required when establishment is fully derivable from committed candidate state and criteria. If needed, it must be an explicit atomic operation, never an implicit D9 side effect. |

**Dependency rules:** The physical destination carrier, copied information payload and allocated biomass/material are separate but linked state. D9 must not infer that creating the payload also creates R10 carrier material. The carrier must be synthesized/transferred and accounted; the copy operation must account for its configured material and energy requirements; all operations retain separate atomic commits and provenance. Similarly, deliberate deconstruction and structural loss/degradation remain separate unless a particular pathway demonstrably has the same semantics.

No specific machinery identity, source compound, pathway, material quantity, ATP value, energy-conversion mechanism, loss trigger or numerical criterion is inferred by this crosswalk.


## 12. Abstract end-to-end dependency-path audit — working reconciliation (2026-12-03)

**Status:** ABSTRACT PATHS RECONCILED; typed edge population and complete material/energy proof remain in progress. This section extracts dependencies already established by the board and approved audits. It does not create new biological requirements or infer unresolved chemistry.

### 12.1 Path A — fermentable substrate, energy capture and product release

`Environment glucose → D1 → organism R6 → D2 → organism-associated lactate product + ATP (E) → D3 → local environmental output`

- D1 is a location/ownership transfer only. For the selected passive route, environmental glucose debit equals R6 credit and ATP delta is exactly zero.
- D2 consumes glucose-equivalent R6, produces the approved lactate-equivalent product and net +2 abstract ATP per glucose-equivalent at the current MVS abstraction. Redox recycling remains inside the aggregate configured pathway capability; it is not a second spendable inventory.
- D3 is a separate release transaction. It debits the same organism-associated lactate product credited by D2 and credits the local environmental output. D2 production does not imply D3 release.
- Product headroom, D3 capacity and D2/D3 timing may constrain realized D2 flux. No rate, capacity or ATP coupling beyond the approved D1/D2 v1 facts is inferred.

**Path finding:** No abstract inventory or transaction contradiction is identified. Exact chemical-energy value, ATP energy basis, D3 transport/coupling and quantitative capacity remain open.

### 12.2 Path B — essential constituents to functional structures

`Environment source material → D4 acquired-material inventory → D5 usable constituent-bearing intermediates → D6 functional-material pools → D7 incorporated structures`

- D4 transfers source material into one authoritative acquired-material inventory. N/P/S are constituent metadata, not separate spendable stocks. All represented source co-constituents remain accounted.
- D5 is required only where the selected source material needs processing. It debits acquired source material once and accounts for usable intermediates, coproducts, unprocessed material and residuals. N, P and S remain distinct and non-interchangeable.
- D6 consumes only declared inputs actually used and credits the complete declared functional product, with coproducts/residuals and ATP effects explicitly accounted. Its target families are separately configured.
- D7 transfers compatible free functional material into an incorporated structure. It cannot leave the same material simultaneously available in a free pool. An incomplete structure is valid only as an explicitly defined, independently accounted intermediate.
- D4→D5→D6→D7 is a workload-level dependency, not a universal mandatory sequence for every material or organism. A source may be directly usable only where an approved compatibility mapping establishes that fact.

**Path finding:** The abstract material handoffs are coherent. Exact source forms, compound-to-constituent mappings, receiving-pool mappings, D5 routes, D6 target recipes, constituent stoichiometry, ATP effects and kinetics remain unresolved.

### 12.3 Path C — heritable information copying and candidate formation

`Parent R10 carrier + heritable information state → D9 ProcessDefinition → template-copy operation + separate carrier/material operations + allocation/assembly → candidate state → establishment predicate`

- The parent's heritable information and physical carrier remain authoritative and unchanged unless a separate valid transaction changes them.
- `mvs.heritable_state.template_copy` creates a distinct copied information state with source/lineage provenance. It does not synthesize or duplicate the physical carrier.
- The candidate destination requires a separately accounted information-bearing carrier. Where the configured route uses R9→R10 synthesis, D6 creates the physical carrier material; allocation/transfer places it with the candidate. The payload and carrier must be associated without double-counting either.
- The copying process must account for its configured material and energy requirements. No free copying, assumed zero cost, specific chemistry, ATP value or energy-conversion mechanism is authorized.
- Candidate materials and structures are separately accounted through the required transfer/acquisition and D7 assembly operations. Candidate establishment is derived from committed candidate state satisfying declared viability criteria by default.
- A failed candidate does not erase prior commits. Every allocated material and residual follows an explicit recovery/disposition rule. Parent outcome is changed only by its own explicit committed operation.

**Path finding:** The ownership and hierarchy are coherent after the carrier/payload distinction is made explicit. Exact copying mechanism, destination carrier requirements, energy/material costs, variation policy, allocation, establishment criteria and parent reproductive strategy remain unresolved.

### 12.4 Path D — maintenance, repair, replacement and turnover

`D8 ProcessExecution → condition/mode evaluation → underlying requests → atomic commits`

- D8 is one ProcessDefinition with baseline maintenance, condition-triggered repair, component replacement and turnover/dismantling modes.
- D8 owns process progress and objective state, not material or structural inventories. It requests the underlying atomic transformations.
- Repair/replacement may require D5 processing, D6 synthesis and D7 assembly, but the exact sequence depends on the target and current state.
- Deliberate removal uses `mvs.functional_structure.deconstruction_recovery`. It removes the target from valid structural organization and credits only actually recovered material; all other constituents receive explicit dispositions.
- Natural damage/loss/degradation is not automatically the same as deliberate deconstruction. The causal biological/environmental process requests `mvs.functional_structure.loss_degradation` where that definition fits the event.
- A successful earlier commit remains authoritative if a later step fails. D8 reevaluates current state before requesting further work.

**Path finding:** Process/transaction ownership and failure semantics are coherent. Damage triggers, structural condition model, repair feasibility, replacement criteria, recovery fractions, residual mapping and operation sequencing remain unresolved.

### 12.5 Path E — net functioning structural growth

`Growth capability + compatible materials → D5/D6 as required → D7 additions; all relevant committed structural losses → net functioning-structure evaluation`

- D10 is a ProcessDefinition, not a construction transaction. It coordinates underlying operations and does not directly mutate structures or material inventories.
- Gross addition is not sufficient. Only committed additions that become valid, functioning structure can contribute positively.
- Relevant committed losses are recorded through the causal loss/degradation or deliberate deconstruction operation. D10 uses those authoritative results when evaluating net change against its ProcessExecution baseline.
- Repair and replacement are not automatically growth. Incomplete or nonfunctional additions do not count as completed functional growth.
- Structural composition, organization, condition, function and spatial footprint/occupancy must remain consistent. Occupancy changes commit with the corresponding structural change.

**Path finding:** The abstract distinction between gross construction and net functioning growth is coherent. The quantitative comparison metric across potentially different structure types, validity criteria, spatial tolerances, target scope and evaluation interval remain unresolved.

### 12.6 Dependency-cycle and self-maintenance review

No unconditional cycle is established by the abstract D1–D10 workload edges alone. However, the detailed capability graph must explicitly test for conditional self-dependency, especially where:
- a maintenance/repair capability depends on machinery or structures that themselves require the same maintenance process;
- synthesis or information-copying machinery requires materials whose acquisition/processing depends on that same machinery;
- a process requires a structure that its own requested operations are meant to restore.

These are not automatically contradictions: redundancy, alternative capabilities, stored materials, passive mechanisms or other evolved configurations may resolve them. None may be assumed. The typed dependency graph must identify the exact required capability/structure, whether it is currently functional, and whether an independent or redundant route exists. A configuration with no viable route must remain unable to perform the operation rather than receive an artificial rescue.

### 12.7 Audit disposition

The five abstract pathways have coherent ownership, handoff and transaction boundaries under the current approved contracts. No new conservation exception or process-wide atomicity is introduced. This is not yet a complete dependency or conservation proof: all source-specific material compositions, energy balances, capability/machinery edges, quantitative constraints and failure-branch balances still need explicit population and validation.


## 13. Typed R1–R10, material-domain and energy crosswalk — reconciliation pass (2026-12-03)

**Status:** TYPED RELATIONSHIPS PARTIALLY POPULATED; all unspecified definition-level relationships remain open. This section reconciles the named initial-profile definitions with the category-level R1–R10 framework. It does not turn category examples into universal routes or supply missing chemistry.

#### 13.1 Relationship status vocabulary

- **Explicit:** directly stated by the named definition or an approved source-specific rule.
- **Conditional:** valid only for a configured target, source, capability, or route; not a universal requirement.
- **No direct effect:** the operation's declared state change does not directly alter that R-pool. This does not exclude indirect effects through separately committed operations.
- **Unresolved:** the available definition does not establish the mapping. Do not interpret this as zero.
- **Separate material domain:** material is accounted outside R1–R10 (for example, environmental material, lactate-equivalent product inventory, incorporated structure, residual, or output).

#### 13.2 Definition-level R-pool and state-domain crosswalk

| Definition | R1 water | R2 amino-acid building blocks | R3 functional proteins | R4 lipid precursors | R5 functional lipids | R6 usable carbohydrates | R7 stored carbohydrates | R8 structural carbohydrates | R9 information precursors | R10 information-bearing material/state | Other authoritative domains |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D1 selective passive glucose uptake | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | **Explicit destination** for glucose-equivalent material | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | Environmental source debit paired with organism R6 credit; passive route ATP delta exactly 0 |
| D2 homolactic fermentation | Unresolved co-input status | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | **Explicit consumed substrate** | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | Lactate-equivalent product is a separately accounted material/product domain, not an R1–R10 pool; net +2 abstract ATP per glucose-equivalent |
| D3 lactate release/export | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | No direct effect specified | Separate lactate-equivalent product inventory debit paired with local environmental output credit; transport ATP coupling unresolved |
| D4 essential-constituent selective uptake | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | No direct R1–R10 pool credit established | Environmental source material transfers with all represented co-constituents into ONE authoritative acquired-material inventory; N/P/S remain constituent metadata, not spendable pools |
| D5 essential-constituent processing | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Unresolved output mapping | Acquired-material inventory is processed into constituent-bearing intermediates/precursors; exact R-pool mappings are explicitly unresolved; all coproducts, unprocessed material and residuals remain accounted |
| D6 functional-material biosynthesis | Conditional co-input | **Conditional input** for R2→R3 target | **Conditional product** for R2→R3 target | **Conditional input** for R4→R5 target | **Conditional product** for R4→R5 target | **Conditional input** for R6→R7/R8 targets | **Conditional product** for R6→R7 target | **Conditional product** for R6→R8 target | **Conditional input** for R9→R10 target | **Conditional physical-material product** for R9→R10 target | Other constituents, coproducts, residuals and energy effects are target-rule-specific; no single recipe applies to every D6 instance |
| D7 assembly/construction | Unresolved | Conditional input for internal machinery target | Conditional input for internal machinery target | Conditional input for membrane target | Conditional input for membrane target | No direct effect specified | No direct effect specified | Conditional input for external support-layer target | No direct effect specified | No direct effect specified | Explicit initial targets: membrane from compatible R4/R5; external support from R8; internal machinery from compatible R2/R3. Each target needs its own composition/assembly rule; pool debits pair with structural incorporation |
| D8 maintenance/repair/turnover ProcessDefinition | Unresolved | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | Conditional recovery/use | D8 itself owns process state, not inventories; underlying operations determine actual recovery, replacement, residual and structural state changes |
| D9 copying/inheritance/offspring ProcessDefinition | Conditional co-input | Conditional allocation/use | Conditional allocation/use | Conditional allocation/use | Conditional allocation/use | Conditional allocation/use | Conditional allocation/use | Conditional allocation/use | Conditional precursor use | **Existing template plus separately provided destination carrier** | D9 coordinates template_copy, carrier synthesis/allocation and candidate construction; copied information payload is distinct from physical R10 carrier; no assumed free copy |
| D10 conditional-growth ProcessDefinition | Unresolved | Conditional input through configured construction | Conditional input through configured construction | Conditional input through configured construction | Conditional input through configured construction | Conditional input through configured construction | Conditional input through configured construction | Conditional input through configured construction | Unresolved | Unresolved | D10 evaluates net change in valid functioning structure from committed additions and losses; does not itself construct or mutate material |

**Interpretation:** A ProcessDefinition row describes the resources its coordinated workload may request, not direct resource mutations by the process coordinator. A “conditional input” or “conditional recovery/use” must resolve to a specific underlying atomic definition and target rule before execution. The crosswalk intentionally does not treat every plausible resource as a confirmed dependency.

#### 13.3 Supporting atomic operations

| Canonical definition | R1–R10 relationship | Other state domains | Energy status |
|---|---|---|---|
| `mvs.heritable_state.template_copy` | Uses an existing R10-associated template; copied information is associated with a separately supplied destination R10 carrier. R9→R10 carrier synthesis, where configured, belongs to a separate D6 instance. Other R-pool requirements remain rule-specific and unresolved. | Creates a distinct information state with lineage/provenance; does not create carrier material or allocate biomass. | Material and energy requirements are mandatory in principle under the Information Foundation; exact ATP coupling/value and energy conversion remain unresolved. |
| `mvs.functional_structure.deconstruction_recovery` | May return explicitly recovered constituents to compatible R-pools; no universal recovery mapping or fraction is established. | Removes material from incorporated structural organization; recovered material is credited once; unrecovered material receives explicit residual/disposition accounting. | Rule-specific and unresolved; no generic ATP value assigned. |
| `mvs.functional_structure.loss_degradation` | Any recovered material must be credited only where a configured causal loss route explicitly recovers it; otherwise disposition remains outside free R-pools. | Commits loss of valid/functioning structural status and records actual material disposition, including material that remains physically present but nonfunctional. | Rule-specific and unresolved; no generic ATP value assigned. |

#### 13.4 Energy/ATP crosswalk (E is not an R-type)

| Definition | Current supported ATP/E statement | What must not be inferred |
|---|---|---|
| D1 | Exactly zero for the selected passive uptake definition | Do not generalize zero cost to energy-coupled transport variants |
| D2 | Net +2 abstract ATP per glucose-equivalent reacted | Do not add a second redox inventory or charge a duplicate generic energy overhead |
| D3 | Transport coupling unresolved; only an explicitly configured route may change ATP | Do not assume either zero cost or a fixed ATP cost |
| D4 | Unresolved by source/transport strategy | Do not convert an unspecified cost into a universal zero |
| D5 | Route-specific; unresolved | No universal breakdown ATP sign |
| D6 | Synthesis is generally energy-consuming at category level; target-specific amount/coupling unresolved | Do not assign a universal coefficient or ATP cost to all targets |
| D7 | Only where the target assembly rule explicitly requires it | Do not infer a universal assembly cost |
| D8 | Underlying maintenance/repair/turnover operations determine it | Do not charge D8 process coordination itself as an extra ATP-consuming reaction |
| D9 | Copying requires material and energy; ATP mapping unresolved | Do not treat copying as free or assume all energy must be ATP |
| D10 | Underlying construction/loss operations determine it | Do not charge process evaluation as material synthesis or ATP consumption |
| template_copy | Material and energy required; exact ATP mapping unresolved | Do not assume zero energy cost or double-charge carrier synthesis |
| deconstruction_recovery | Unresolved per configured operation | Do not assume recovery is energetically free |
| loss_degradation | Unresolved per causal mechanism | Do not infer an ATP yield from material loss |

#### 13.5 Conservation and transaction findings

1. **D1:** environmental glucose-equivalent debit must equal organism R6 credit; no material conversion and no ATP change for the selected passive route.
2. **D2:** R6 substrate debit, lactate-equivalent product credit and +2 abstract ATP per glucose-equivalent must be one atomic, fully accounted reaction result. The lactate product is not relabelled as an R-type.
3. **D3:** release is a separate paired transfer from organism-associated lactate product inventory to local environmental output. It cannot release more than the committed available product.
4. **D4:** environmental source debit and acquired-inventory credit are paired. The acquired inventory is a single authoritative location; N/P/S and other constituents are composition metadata, not duplicate spendable inventories.
5. **D5:** acquired-source debit and every usable intermediate, coproduct, unprocessed remainder and residual must reconcile by declared constituent composition. No exact balance can be proven until source and product compositions are specified.
6. **D6:** each target rule must balance all declared R-pool inputs, non-R co-inputs, functional products, coproducts, residuals and ATP effects. R9→R10 carrier synthesis creates physical material; it does not itself create the copied information payload.
7. **D7:** every material debit from a free pool must be matched by incorporated structural material or an explicit incomplete-assembly/residual state. The same quantity cannot remain spendable in the free pool.
8. **D8 and D10:** process-level net outcomes are derived from committed underlying operations. They cannot independently add or remove material from authoritative inventories.
9. **D9 and template_copy:** the parent template remains unchanged absent a separate commit; the destination carrier, copied information state and allocated biomass/material are separately accounted and linked. Candidate failure does not erase earlier commits; each resulting material disposition remains explicit.
10. **Deconstruction versus degradation:** deliberate deconstruction/recovery and causal structural loss/degradation are distinct operations. Neither may credit material that was not actually recovered, and neither may leave material simultaneously counted as incorporated and free.

**Conservation proof boundary:** The abstract location/ownership handoffs are internally consistent. A complete constituent-level or energy-balance proof is not yet possible for D4–D10 or the supporting operations because material compositions, exact source/product identities, coefficients, coproducts, residual mappings and ATP/energy conversion rules are not fully specified. This is an explicit unresolved dependency, not a failed proof and not permission to assume balance.

#### 13.6 Dependency and cycle audit disposition

The current workload edges D1→D2→D3, D4→D5→D6→D7, D8→underlying maintenance operations, D9→copy/carrier/allocation/candidate operations, and D10→construction plus committed-loss evaluation remain coherent as process-level relationships. They do not establish a universal execution order or guarantee all branches are active in every organism.

The remaining cycle test is definition/capability-specific: each required capability or structure must be checked for availability independently of the operation it enables. A self-maintenance or self-synthesis cycle is a real blocker only when no alternative, redundant, stored-material, passive or other valid route exists in the configured organism. No rescue route is assumed. Where no route exists, the request remains infeasible/deferred/failed under the shared transaction contract.

**Next gate:** populate source-specific constituent compositions and target recipes for D4–D7, then map actual machinery/capability edges for D1–D10 and the three supporting operations. Only after those records exist can representative pathway and failure-branch conservation checks be closed. Detailed chemistry, numerical stoichiometry, kinetics, capacity and calibration remain separate gates.


#### 13.7 Capability and prerequisite crosswalk

This table records only the functional capability and prerequisite classes stated by the current definition cards. It does not invent molecular machinery identities, genes, protein inventories or universal mechanisms. Genome-configurable capability properties may evolve; physical validity, accounting and transaction invariants remain fixed.

| Definition | Source-stated capability / function | Explicit prerequisite state and conditions | Machinery / dependency resolution |
|---|---|---|---|
| D1 selective passive glucose uptake | Selective passive glucose transport capability | Accessible environmental glucose; intact/selective membrane boundary; favorable inward glucose-specific gradient; compatible operating conditions and finite destination capacity | Transporter abundance, affinity, turnover, permeability and expression are evolvable/mechanistic traits; exact rate law and machinery implementation unresolved |
| D2 homolactic fermentation | Strict homolactic fermentation capability, including aggregate internal redox-recycling function | Accessible glucose-equivalent R6; functional pathway capability; operating conditions; ATP reserve headroom; bounded lactate-product capacity | Redox recycling is internal to the configured pathway abstraction, not a separate spendable pool; exact machinery, kinetics and capacity unresolved |
| D3 lactate release/export | Configured lactate-release capability | Accounted organism-associated lactate product; compatible boundary route; accessible destination with capacity; route-specific gradient/conditions and ATP only if configured | Transporter/channel/gradient mechanism and any energy coupling unresolved; export is separate from D2 |
| D4 essential-constituent uptake | Constituent-specific acquisition/transport capability for the selected N, P or S instance | Accessible constituent-bearing environmental source; selected constituent identity; organism boundary/transport compatibility; one authoritative acquired-material inventory | Source-form repertoire and passive/facilitated/ion-coupled/ATP-coupled transport traits are evolvable; exact initial source mappings and mechanism unresolved; no fixation or processing is implicit |
| D5 constituent processing/conversion | Configured processing capability for the selected constituent/source route | Acquired organism-associated material with declared composition; any explicitly declared co-inputs/ATP; compatible operating conditions | N/P/S processing families and source-specific routes remain unpopulated; products/intermediates/coproducts/residuals and machinery remain unresolved |
| D6 functional-material biosynthesis | Target-specific biosynthesis capability | Target-compatible precursor pool(s); all additional declared material constituents, water, cofactors/templates where required; valid target conditions and energy accounting | Each target (R2→R3, R4→R5, R9→R10, R6→R7/R8) is separately configured; exact recipes, machinery and ATP coupling unresolved |
| D7 structure assembly/construction | Target-specific assembly capability | Compatible free functional materials; any required template/scaffold/existing structure; valid spatial arrangement, orientation, interfaces and operating conditions; ATP only if target rule declares it | Membrane, external support and internal machinery targets are established; target-specific assembly machinery, organization constraints, quantities and kinetics unresolved |
| D8 maintenance/repair/turnover ProcessDefinition | Process-level maintenance/repair/turnover capability, with baseline maintenance, repair, replacement and controlled dismantling modes | Identified structure and condition; selected mode/trigger; compatible materials and capabilities for the underlying operation; required machinery/conditions | D8 owns process state, not inventories. Exact atomic requests depend on mode; D5/D6/D7 may be needed for processing, replacement synthesis and assembly; deliberate deconstruction is distinct from causal loss/degradation |
| D9 copying/inheritance/offspring ProcessDefinition | Configured heritable reproductive capability coordinating copy, variation where configured, allocation, establishment and parent outcome | Viable participating parent; valid template; destination carrier and compatible material/ATP resources; copying/assembly capacity; space and environmental conditions; configured reproductive strategy | D9 coordinates template_copy, separate R10 carrier provision, allocation and candidate construction. Exact copy machinery, fidelity, energy pathway, variation and strategy remain unresolved |
| D10 conditional-growth ProcessDefinition | Optional organism-configured growth capability | Compatible synthesized materials and constituents; required ATP where configured; available machinery/assembly capacity; valid structural organization, spatial footprint and environmental space | D10 coordinates underlying synthesis/assembly and evaluates committed net functioning additions against losses; it does not directly build structures or own material ledgers |
| template_copy | Heritable-information copying capability and required machinery | Valid accessible parent/template information state; distinct destination carrier; configured copy policy; material and energy availability | Exact machinery, material inputs, energy conversion and ATP coupling unresolved; payload copy and physical carrier provision are separate |
| deconstruction_recovery | Deliberate structure/component deconstruction and recovery capability | Identified eligible incorporated structure/component; declared disposition policy; any required processing capacity | Recovery is limited to actually recovered material; exact mechanism, yields and residual mapping unresolved |
| loss_degradation | Causal biological/environmental structural-loss or degradation mechanism | Identified functioning structure/component and an established causal loss condition | The causal process requests the atomic loss operation; D10 reads committed results. Exact triggers, mechanisms and material dispositions unresolved |

**Dependency interpretation:** The table establishes functional prerequisite classes, not a fully typed capability graph. A named capability is not proof that its machinery exists, is currently functional, or can operate independently of the structure it maintains. The next dependency pass must identify, for each configured rule, its required machinery/structure, whether that machinery is itself functional, the upstream transformations that create/maintain it, and any alternative/redundant route. Conditional self-dependency remains unresolved until those edges are populated.



#### 13.8 Category-level conversion examples not yet assigned to an initial-profile definition

The category-level foundation lists possible Category 2 routes including R7→R6, R3→R2 plus other constituents, R5→R4 plus other constituents, and R10→R9 plus other constituents. These are not currently assigned to a specific D1–D10 definition in the initial-profile register.

Important boundary:
- D5 is the initial profile's N/P/S constituent-bearing source-processing definition. It must not be treated as a general-purpose R7, R3, R5 or R10 breakdown rule.
- D8's deliberate deconstruction/recovery operation may return only material actually recovered to an explicitly mapped destination. That does not automatically establish chemical conversion of functional proteins to amino-acid building blocks, functional lipids to lipid precursors, stored carbohydrates to usable carbohydrates, or R10 material to R9 precursors.
- D6's R6→R7 storage synthesis mapping does not imply the reverse R7→R6 mobilization route.
- The category-level examples remain scientifically possible model routes, not mandatory initial-profile functions. No new transformation identity or dependency is assigned here.

**Open profile-coverage question:** Determine from the initial organism's required lifecycle whether any of these conversion/recycling routes are needed for viability, maintenance, growth or reproduction. If needed, define them as separate versioned atomic operations with complete input/output, constituent, ATP, capability and residual accounting. If not needed in the initial profile, leave them unconfigured without removing the category's evolutionary extensibility.


#### 13.9 Direct-board read-back corrections and refined mapping (2026-12-03)

A direct read-back of the authoritative initial-profile definition cards on **14.4–14.5 — Transformations & Processes** refines three rows in §13.2. These corrections take precedence over the earlier broad/conditional shorthand in that table.

1. **D4 is not an R-pool acquisition.** The definition transfers environmental source material, including all represented co-constituents, into one authoritative organism-owned acquired-material inventory. N/P/S are constituent metadata within that inventory, not separate spendable pools. Therefore D4 has no established direct R1–R10 pool credit. Mapping an acquired compound to a functional R-pool requires a later explicitly defined processing/conversion operation.
2. **D5 output mappings remain unresolved.** D5 converts acquired material into compatible constituent-bearing intermediates/precursor pools, but its card explicitly leaves source chemistry, product identities and mappings to R1–R10 unresolved. It must account every coproduct, intermediate, unprocessed remainder and residual. Do not treat possible R2/R4/R6/R9 outputs as established D5 products until a target-specific rule says so.
3. **D7 has three explicit initial target classes.** The selective membrane is assembled from compatible R4/R5 materials; the distinct external support layer from compatible R8; internal machinery/assemblies from compatible R2/R3. These are independent target-specific assembly instances, not one universal mixture or exact recipe. Each must move material from free pools into the structure's incorporated composition without duplication.

The authoritative D5 card also establishes three independently configurable processing families—N, P and S—while leaving their source forms, pathways, product identities, R1–R10 mappings, coefficients, recovery fractions, ATP and kinetics unresolved. The five candidate environmental nitrogen classes recorded on the card are for later assessment only; none is thereby approved as accessible, acquired by D4 or processed by D5.

#### 13.10 Initial-profile structural target and process ownership crosswalk

| Initial target/process | Underlying material operation | Confirmed functional material relationship | State owner / accounting boundary | Remaining definition work |
|---|---|---|---|---|
| Selective membrane construction/extension | D7 target-specific assembly; D6 synthesis as needed | Compatible R4/R5 materials | D7 transaction debits free pools and credits membrane structural composition | Which R4/R5 combinations, other constituents, organization, ratios, spatial tolerances, ATP and kinetics |
| External support-layer construction/extension | D7 target-specific assembly; D6 synthesis as needed | R8 structural carbohydrate | D7 transaction debits free R8 and credits support-layer structural composition | R8 composition, additional inputs, organization, geometry, ATP and kinetics |
| Internal machinery/assemblies | D7 target-specific assembly; D6 synthesis as needed | Compatible R2/R3 material | D7 transaction debits free pools and credits incorporated machinery structure | Machinery classes, composition, catalysts versus structural proteins, additional constituents, ATP and kinetics |
| D8 baseline maintenance / repair / replacement / controlled dismantling | ProcessDefinition requests underlying operations | Depends on selected target and mode; may involve D5/D6/D7 and supporting deconstruction/recovery | D8 owns process state only; underlying atomic transactions own material and structural commits | Trigger/condition criteria, target operation, recovery fractions, residuals, costs and dependency graph |
| D10 conditional structural growth | ProcessDefinition coordinates committed synthesis/assembly additions and reads committed losses | Depends on enabled growth target; compatible synthesized materials | D10 owns process evaluation; D6/D7 and causal loss operations own actual state changes | Whether initial profile enables growth; targets, spatial limits, material needs and net-growth criteria |
| D9 reproduction/offspring establishment | ProcessDefinition coordinates copy, variation, allocation, construction and establishment | R10-associated template/copy plus separately allocated physical carrier; structural/material allocation is separately accounted | D9 owns lifecycle coordination; template_copy and material/structure transactions own their respective commits | Copy fidelity, carrier composition, allocation, offspring thresholds, energy conversion and parent outcome |

**Key distinction:** The D7 target classes above are the only directly established initial-profile material-to-structure mappings. They do not supply detailed recipes. D8–D10 remain process coordinators, not direct material ledger owners. D10 growth is optional and not required for baseline viability.

**Next concrete gate:** for each D4 N/P/S source-family instance, define the transferred source-material composition basis and accessible-source conditions; for each D5 family, define candidate output/intermediate identity and constituent partitioning; for each D6 target, list all required co-input constituents and products; and for each D7 target, specify composition/organization constraints. Keep exact chemistry, quantities, ATP, kinetics and capacity open until supported by the relevant source and scientific evidence.


#### 13.11 Typed dependency edges — initial-profile workload graph (2026-12-03)

This graph distinguishes required data/material handoffs from conditional process coordination. An edge is not a guarantee of execution in every timestep or organism state.

| Upstream → downstream | Edge type | Status | Basis / guard |
|---|---|---|---|
| D1 → D2 | R6 material availability | **Required for the configured glucose fermentation route** | D1 transfers compatible environmental glucose into R6; D2 consumes glucose-equivalent R6. D2 may run only to committed available substrate. |
| D2 → D3 | Product-handling / environmental release | **Conditional, not a hard prerequisite** | D2 creates organism-associated lactate product; D3 releases available product. D2 can commit while product is retained, subject to product capacity/tolerance. |
| D4 → D5 | Acquired-source material availability | **Required for D5 processing of environmental acquisitions** | D4 transfers complete source material into the acquired-material inventory; D5 processes a compatible acquired source. |
| D5 → D6 | Constituent-bearing precursor availability | **Conditional by target recipe** | D6 can use D5 outputs only where the selected synthesis target declares them. D5 output identities and R-pool mappings remain unresolved. |
| D6 → D7 | Functional-material availability | **Required for the corresponding synthesis-dependent assembly target** | D7 consumes compatible synthesized R4/R5, R8, or R2/R3 material as applicable. Existing material may satisfy some targets without a new D6 commit. |
| D8 → D5/D6/D7 | Process request / repair or replacement workload | **Mode- and target-conditional** | D8 coordinates maintenance, repair, replacement and turnover. It owns no material ledger; each underlying operation has its own request and commit. |
| D8 → deconstruction_recovery | Deliberate structural-removal request | **Conditional: controlled dismantling/turnover mode** | Only eligible material deliberately removed for recovery is credited; unrecovered material remains residual/output. |
| causal loss process → loss_degradation | Structural state-change request | **Conditional on an explicit loss cause** | The causal biological/environmental process invokes loss handling. D10 observes committed structural losses; it does not invent them. |
| D9 → template_copy | Information-state copy request | **Required for the configured copy/inheritance stage** | Parent template is the source; copied information state is distinct. The operation does not create the physical carrier. |
| D9 → D6 (R9→R10 target) | Physical carrier provision | **Conditional when a new R10 carrier must be synthesized** | Carrier synthesis is separate from payload copying; an already available compatible carrier may be allocated instead if the profile allows it. |
| D9 → D5/D6/D7 | Candidate material preparation and construction | **Conditional by candidate requirements** | D9 coordinates acquisition/processing/synthesis/assembly needed for a candidate; the candidate must independently satisfy its configured viability predicate. |
| D10 → D6/D7 | Growth material preparation and incorporation | **Conditional when growth is enabled and feasible** | D10 coordinates net structural additions; D6/D7 own actual synthesis/assembly commits. Growth is optional in the initial profile. |
| D10 reads committed loss_degradation / turnover results | Structural accounting input | **Required for a complete net-growth evaluation over the declared interval** | Net functioning growth compares committed valid additions against relevant committed losses; process evaluation does not mutate the source ledgers. |

#### 13.12 Dependency graph and cycle disposition

The supported initial-profile graph has a coherent material-preparation spine:

`D1 → D2` (glucose supply to fermentation) and `D4 → D5 → D6 → D7` (acquisition, processing, synthesis, assembly), with D3 as conditional release of D2 product. D8, D9 and D10 coordinate selected operations over time and retain their process state separately from atomic state changes.

No unconditional cycle is established by these explicit edges. However, the graph is not yet a complete machinery/capability graph. A real bootstrap cycle can only be confirmed or excluded after each target's machinery and enabling structures are mapped to the operations that synthesize, assemble and maintain them. In particular:
- membrane-dependent transport must be checked against membrane assembly and maintenance capability;
- processing/synthesis machinery must be checked against the materials and structures needed to create and maintain that machinery;
- copying and candidate construction must be checked against the availability of a viable parent, template, destination carrier and required assembly functions.

Do not assume redundancy, passive fallback, stored material or alternative machinery. If a required operation depends exclusively on a structure that cannot exist before that operation can run, the configured route is infeasible until a physically valid alternative or bootstrap path is defined.

**Cycle-audit result:** no contradiction in the currently explicit material handoffs; bootstrap/capability cycles remain unresolved pending target-specific machinery edges. This is a dependency-coverage result, not a proof that the initial organism can self-maintain, grow or reproduce.


#### 13.13 Representative ledger equations for the fully specified D1–D3 glucose/lactate leg

Let:
- \(g\) = glucose-equivalent quantity transferred by D1;
- \(\xi\) = glucose-equivalent reaction extent committed by D2;
- \(\lambda\) = lactate-equivalent quantity exported by D3;
- \(R_6\) = organism-owned usable glucose-equivalent pool;
- \(L\) = organism-associated accounted lactate-equivalent product inventory;
- \(E_G\) and \(E_L\) = environmental glucose and lactate-equivalent inventories;
- \(A\) = the single intracellular ATP reserve.

**D1 — selective passive uptake**

\(\Delta E_G = -g;\quad \Delta R_6 = +g;\quad \Delta A = 0\)

The environmental source and R6 destination must use the same configured material/composition basis. This is a transfer, not a conversion.

**D2 — strict homolactic fermentation**

\(\Delta R_6 = -\xi;\quad \Delta L = +2\xi;\quad \Delta A = +2\xi\)

No CO₂ is produced and no oxygen input is required by this configured route. Redox recycling remains part of the aggregate pathway capability, not a separate spendable pool.

**D3 — lactate release/export**

\(\Delta L = -\lambda;\quad \Delta E_L = +\lambda;\quad \Delta A = \varepsilon_3(\lambda)\)

\(\varepsilon_3\) remains unresolved for the configured export route. The source debit and environmental destination credit are equal; no conversion or hidden sink occurs.

**Shared feasibility constraints**

\(0 \leq \xi \leq R_6(\mathrm{available});\quad 0 \leq \lambda \leq L(\mathrm{available})\)

D2's product inventory must also remain within its configured finite capacity/tolerance. D3 may be deferred or absent while lactate is retained; it is not a mandatory same-transaction continuation of D2. D1/D2/D3 remain separate atomic commits with their own request identities and provenance. If a later transaction fails, an earlier committed transaction is not silently rolled back.

These equations close the abstract material/ATP ledger for this pathway at its approved glucose-equivalent/lactate-equivalent resolution. They do **not** establish molecular-level proton balance, pH/speciation, kinetic rates, capacities, time basis or calibrated quantities; those remain separate environmental-chemistry and parameterization tasks.


#### 13.14 Transaction and conservation acceptance cases — specified, not yet executed

| Case | Setup / attempted operation | Required result | Audit status |
|---|---|---|---|
| T1 — D1 source overdraw | Two uptake requests compete for the same finite environmental glucose | Arbitration uses authoritative availability; committed source debit cannot exceed source inventory; no double credit to R6 | Contract specified; implementation test not run |
| T2 — D1 gradient/boundary failure | Missing source, inaccessible source, impaired membrane, absent capability or unfavorable inward gradient | No transfer commit; source and R6 remain unchanged | Definition validation case specified; implementation test not run |
| T3 — D2 ATP/product headroom | Fermentation requested with insufficient R6, ATP/accounting constraints, or lactate-product capacity | Extent is bounded or request does not commit; no partial R6 debit or ATP/product credit | Contract specified; quantitative limits unresolved |
| T4 — D2 product balance | Commit extent ξ | R6 decreases by ξ, lactate product increases by 2ξ, ATP increases by 2ξ, no CO₂ or oxygen input | Abstract equation specified; implementation test not run |
| T5 — D3 export capacity | Export requested with insufficient lactate product, incompatible route, or insufficient destination capacity | Export is bounded/deferred/rejected; source debit equals destination credit; route ATP effect only if configured | Definition validation case specified; route parameters unresolved |
| T6 — D4 co-constituent retention | Acquire a source compound containing selected N/P/S plus other represented constituents | Complete represented source material transfers to one acquired-material inventory; no constituent is stripped or duplicated | Contract specified; source composition catalogue unresolved |
| T7 — D5 incomplete processing | Processing yields intermediates, coproducts, unprocessed source and residuals | Every represented constituent is assigned to an output/retained/residual destination; no output is assumed to map to R1–R10 without a declared rule | Contract specified; target chemistry unresolved |
| T8 — D6 synthesis imbalance | Target synthesis lacks a required constituent/cofactor or fails its declared composition balance | No commit; no functional product or ATP credit appears; all target-specific co-inputs must be available | Contract specified; target recipes unresolved |
| T9 — D7 incomplete assembly | Assembly stops before functional completion | Commit only if the partial structure is a declared independently valid authoritative intermediate under AUD-096; otherwise no partial state effect | Decision approved; implementation test not run |
| T10 — D7 duplicate incorporation | Same material is proposed as both free pool and incorporated structure | Atomic commit debits free pool exactly once and credits structural composition exactly once; reject inconsistent duplicate accounting | Invariant specified; implementation test not run |
| T11 — D8 interrupted process | One maintenance ProcessExecution commits a repair operation, then a later request fails/deferred | Earlier transaction remains committed; process records partial progress and resumes/re-evaluates with new requests | Contract specified; implementation test not run |
| T12 — D9 candidate failure | Copy and some material allocations commit, but candidate fails establishment | Candidate does not become viable; parent/candidate history is preserved; remaining allocated material follows explicit recovery/residual rules; prior commits are not erased | Contract specified; establishment/material-fate criteria unresolved |
| T13 — D9 carrier/payload separation | Copy request has information payload but no destination carrier | No completed copy commit unless a distinct valid carrier is supplied; template_copy cannot create R10 carrier material | Boundary approved; implementation test not run |
| T14 — D10 net growth | Structural additions occur alongside relevant committed losses | Growth result derives from net change in valid functioning structure, not gross material synthesis alone; D10 does not mutate material ledgers | Contract specified; growth targets/metric unresolved |
| T15 — Indeterminate commit | Commit acknowledgement is lost after a request may have committed | Do not blindly retry; reconcile transaction/request identity and authoritative state before another attempt | AUD-086–089 contract approved; implementation test not run |

**Result:** The acceptance suite now covers the major transaction-boundary failure modes at the abstract level. It is a specification checklist only; no executable test suite, implementation, CI result or empirical conservation proof is claimed. D4–D7 test fixtures cannot be numerically instantiated until source/product compositions and target recipes are specified.


## 13.15 — D4/D5 source-material and constituent-accounting interface (AUD-101; audit specification, 2026-12-03)

**Status: Abstract interfaces reconciled; no new source chemistry, route, product identity, coefficient, ATP value, or numerical parameter approved.** This section resolves the D4/D5 boundary against the live definition cards, the approved single-inventory decision in AUD-096, the common material/energy accounting contract in Step 7.4.5, and the AUD-089 transaction contract.

### 13.15.1 Controlling interpretation and inventory domains

AUD-096 controls over any earlier D4 wording that could be read as crediting a selected N, P, or S constituent directly into a separate usable-precursor inventory.

- **D4 acquires complete represented source material.** For the selected accessible source material and committed transfer extent, every represented constituent and co-constituent moves together from the environmental source location into the one authoritative organism-owned acquired-material inventory.
- **N/P/S are typed composition metadata.** They identify conserved constituent quantities within material records. They are not three separate spendable pools, and a selected constituent is not detached from its source compound by D4.
- **D5 processes acquired material.** It may change material form and partition constituents only through an explicitly configured, chemically valid, fully accounted processing rule.
- **Usable R1–R10 functional pools are credited only when an output has an approved, compatible functional mapping.** A constituent's presence alone does not establish that an output is usable as R2, R4, R6, R9, or any other R-pool.
- **Unmapped outputs remain explicitly identified and accounted.** They may be represented as defined intermediates, retained/unprocessed acquired material, coproducts or residuals within the existing material-accounting architecture. This does not authorize a new canonical R-type or an untracked hidden pool.
- Material location, material identity/form, ownership, and constituent composition are distinct dimensions. A location transfer does not itself change chemical form; processing does not itself imply that a product is biologically usable.

### 13.15.2 Shared composition basis

Each environmental source record, acquired-material record, D5 input, and D5 output must declare a compatible material/composition basis. Comparisons and balances are valid only after conversion to the same declared basis and units.

For each represented constituent (k), define a composition vector component (a_k(m)) for material quantity (m). The vector must include every constituent represented at the model's selected resolution, not only the N, P, or S constituent that motivated acquisition. Source-material identity and quantity must accompany the vector; a vector without its material identity/basis is insufficient to authorize a transfer or conversion.

The representation may be compound-based, aggregate-material-based, or another explicitly versioned abstraction. This audit does not select atom-level chemistry or require a universal molecular inventory. It does require that the chosen representation be internally consistent across source debit, acquired credit, processing inputs, outputs, retained material, and residual destinations.

### 13.15.3 D4 — acquisition/transfer contract

**Request identity and selection**
1. Identify the exact environmental source location and source-material record(s), selected constituent (N, P, or S), organism, destination acquired-material inventory, and exact D4 definition version.
2. Identify the source material form and declared composition vector. The selected constituent must be present in a locally accessible form accepted by the organism's expressed, inherited acquisition rule.
3. Declare the requested transfer extent and the rule/capability basis that permits boundary passage. The selected constituent is a selection/compatibility criterion, not permission to extract that element from the source compound.

**Feasibility**
- Source quantity and accessibility, boundary/barrier passage, transport direction/gradient or coupling, current expressed capability, environmental/internal conditions, and destination capacity must all be evaluated from the authoritative state basis.
- Realized extent is bounded by the request, compatible accessible source quantity, transport capability and destination capacity. A pending request does not reserve material; competing requests are reconciled against authoritative source state and atomic commit prevents double debit.
- N, P, and S availability/configurations are evaluated independently. A material containing multiple selected constituents may be eligible for multiple routes only if each committed acquisition refers to distinct available source quantities; the same physical material cannot be acquired twice by counting different constituent labels.
- Passive, facilitated, ion-coupled, and ATP-coupled acquisition remain possible evolved strategies where biologically valid. D4 v1 does not assume one universal mechanism or ATP effect. Any coupling must declare and account for its energy/ATP effects.

**Atomic state effect**
For a committed transfer extent (q), with declared source composition vector (mathbf{a}(q)):

[
Delta mathbf{E}_{source}=-mathbf{a}(q),qquad
Delta mathbf{A}_{acquired}=+mathbf{a}(q)
]

where (mathbf{E}_{source}) is the environmental source-material record and (mathbf{A}_{acquired}) is the single authoritative acquired-material inventory. The vector and material identity are unchanged by D4. The selected N/P/S quantity is recorded as metadata within that transferred material record. Any declared ATP/energy effect is a separate balanced ledger effect; otherwise it remains unspecified, not implicitly zero.

The source debit, acquired-material credit, ownership/provenance update, and declared energy effects commit atomically under AUD-089. A failed, rejected, deferred, or uncommitted request changes none of these authoritative states.

**Explicit exclusions:** D4 does not isolate a constituent, strip co-constituents, hydrolyze, reduce, oxidize, fix, liberate bound nutrients, synthesize a precursor, credit an R-pool, or create a second acquired-material pool. Each such state change requires a separately defined compatible transformation.

### 13.15.4 D5 — processing/conversion contract

**Request identity and inputs**
1. Identify the acquired-material record(s), exact material identities, declared composition vectors, selected N/P/S family (or explicitly compatible constituent set), requested extent, and exact D5 route/version.
2. Identify the inherited, expressed processing capability and all required conditions, machinery, co-inputs, cofactors, and energy inputs. These remain route-specific and unresolved until supported by evidence.
3. Confirm the input material is organism-associated and available in authoritative state. Environmental presence alone is not a D5 input; D4 or another valid acquisition/transfer operation must first make it organism-associated unless a separately approved route says otherwise.

**Outputs and disposition**
A D5 rule must declare every output class before evaluation:
- mapped usable intermediates/precursors, credited only to an established compatible R1–R10 functional pool;
- explicitly identified intermediate products that are not yet mapped to an R-pool;
- coproducts and byproducts;
- unprocessed or retained source material;
- recoverable material;
- residuals/waste and any declared environmental release;
- any material retained in an authoritative structure, only if that is explicitly within the selected operation's semantics (D5 does not thereby become D7).

No output may be omitted because it is considered unusable or biologically unimportant. A product's destination and functional usability are separate declarations. D5 does not synthesize proteins, functional lipids, structural polymers, or information-bearing polymers; those remain D6 synthesis functions.

**Constituent balance**
For each represented constituent (k), a configured D5 rule must satisfy:

[
sum_{iin inputs} a_k(i)+sum_{jin coinputs}a_k(j)
=
sum_{pin products}a_k(p)
+sum_{cin coproducts}a_k(c)
+sum_{rin retained/unprocessed}a_k(r)
+sum_{win residuals}a_k(w)
]

The equality applies to the complete declared input/output boundary and common composition basis. If the rule includes environmental releases or other destinations, those are explicit output terms in the same balance. No constituent may be created, lost, silently reclassified, or counted in two destinations. Constituents remain typed; N cannot balance as P or S, and vice versa.

**Energy and ATP**
Material conservation and energy accounting are separate but both mandatory. A D5 route must declare any chemical-energy conversion, external energy input, ATP debit/credit, coupling, and modeled dissipation required by the shared energy contract. No ATP cost/yield is inferred from the fact that processing occurs. A route whose energy interface is required but unspecified is not quantitatively executable; it remains an abstract candidate pending that definition. No material or ATP effect commits if the complete transaction cannot be balanced.

**Atomicity and intermediates**
All D5 outputs, retained input, coproducts, residuals, and energy effects belong to one complete atomic transaction for the selected processing extent. Partial progress is not an implicit commit. A partial product may persist only if it is explicitly defined as a valid authoritative intermediate with its own complete composition, ownership, destination, and state reference; continuation then requires a new request and transaction under AUD-096/AUD-089. Otherwise, an incomplete or failed processing proposal has no state effect.

### 13.15.5 N/P/S family separation and cross-family competition

D5 retains three independently configurable families:
- **N-processing:** compatible acquired nitrogen-bearing material → explicitly mapped nitrogen-bearing intermediates/products and all other constituent dispositions.
- **P-processing:** compatible acquired phosphorus-bearing material → explicitly mapped phosphorus-bearing intermediates/products and all other constituent dispositions.
- **S-processing:** compatible acquired sulfur-bearing material → explicitly mapped sulfur-bearing intermediates/products and all other constituent dispositions, where sulfur is required by configured biomass or functional machinery.

These are family boundaries, not chemical pathways or product approvals. A single compound may contain more than one of N/P/S and additional represented constituents. If a D5 route transforms such a compound, its full composition vector must balance. Separate N/P/S route labels do not authorize each route to spend the same acquired source material independently. Shared-input arbitration, compatible route selection, and atomic commit must prevent double consumption or contradictory product claims.

### 13.15.6 Typed D4→D5→D6 handoff

The valid abstract handoff is:

1. **Environment → D4:** identify an accessible, compatible source-material record and its complete composition; transfer the whole represented source quantity and all co-constituents into the one acquired-material inventory.
2. **D4 → acquired inventory:** preserve material identity/form, composition basis, ownership, source location/provenance, selected constituent metadata, and committed quantity.
3. **Acquired inventory → D5:** select a compatible acquired record and route; debit only the committed input extent and any declared co-inputs.
4. **D5 → outputs:** distribute every input constituent across mapped usable products, explicitly identified intermediates, coproducts, retained/unprocessed material, residuals and other declared destinations.
5. **D5 → D6:** D6 may consume only output material whose identity and functional mapping satisfy the selected synthesis target's input contract. A constituent-bearing D5 product is not automatically an amino-acid building block, lipid precursor, carbohydrate, information precursor, or other R-pool.
6. **D6 → D7:** remains governed by target-specific synthesis and assembly contracts already recorded in §§13.2–13.10; D5 does not bypass either stage.

D4→D5 is a material-availability handoff. D5→D6 is conditional on an actual compatible mapped product and target recipe; it is not a universal mandatory edge for every acquired constituent.

### 13.15.7 Acceptance cases and current closure

The following cases are now specification requirements, not executed tests:

- **A1 — Whole-source transfer:** a source compound containing selected N plus represented C/O/H/P/S transfers with all represented co-constituents; no constituent is stripped or lost.
- **A2 — Single-inventory ownership:** D4 credits exactly one acquired-material inventory; no parallel N/P/S spendable pools or duplicate R-pool credits appear.
- **A3 — Source competition:** concurrent D4 requests cannot debit the same source quantity twice, even when they select different constituent labels from the same compound.
- **A4 — Compatibility failure:** source presence without an expressed compatible transport capability, accessible form, or valid boundary condition produces no transfer.
- **A5 — Capacity limit:** transfer is bounded by both accessible source material and receiving inventory capacity; excess remains environmental.
- **A6 — Coupled acquisition:** a configured energy-coupled D4 route records its declared energy/ATP effects atomically; a passive route does not inherit those effects.
- **A7 — D5 complete output vector:** every input constituent appears across mapped products, coproducts, retained/unprocessed inputs, residuals, and explicit releases.
- **A8 — No invented usability:** D5 output receives an R-pool credit only where a declared compatible functional mapping exists.
- **A9 — Shared-source D5 competition:** N/P/S family instances cannot consume the same acquired material twice or claim incompatible outputs from one input.
- **A10 — Processing failure:** incompatible capability, missing co-input, unbalanced constituent vector, or unavailable required energy prevents all authoritative D5 effects.
- **A11 — Valid intermediate:** partial D5 output persists only under an explicit valid-intermediate definition and a separate atomic commit; otherwise no partial effect.
- **A12 — D5/D6 boundary:** D6 cannot consume an unmapped D5 intermediate merely because it contains a required element.
- **A13 — Provenance:** acquired and processed material retains source/provenance links, exact rule versions, and owner/destination history.
- **A14 — Energy closure:** no D5 route may create ATP or omit required energy input/dissipation; unresolved energy interfaces block quantitative execution.
- **A15 — Retry/idempotency:** an indeterminate D4/D5 commit is reconciled against the original request and transaction identity; retries cannot duplicate source debit or product credit.

**Audit disposition:** The abstract D4 and D5 interfaces now agree with the approved inventory ownership, transformation hierarchy, common transaction contract, and material/energy accounting requirements. The interface specification is closed at this abstraction only. It does not prove any particular N/P/S source is bioavailable, D4-acquirable, or D5-processable. It does not select source compounds, pathways, products, stoichiometric coefficients, ATP effects, kinetics, capacity, or calibration. Those remain the next evidence-based decision gate. Step 0.1 remains in progress; the acceptance cases have not been executed and no implementation/test/CI completion is claimed.


## 13.16 — D6 target-specific functional-material synthesis interfaces (AUD-102; abstract specification, 2026-12-03)

**Status: Five target interfaces specified at the abstract transaction boundary.** This does not approve chemical pathways, exact precursor identities, molecular compositions, stoichiometric coefficients, ATP yields/costs, kinetics, or numerical parameters. Each target is an independently configured instance of `mvs.functional_material.biosynthesis`; D6 remains a fundamental transformation, not a process coordinator or structure-assembly operation.

### 13.16.1 Shared D6 contract

**Purpose and boundary.** D6 converts compatible precursor/material inputs into an organism-owned functional-material product class. It is downstream of D5 where the configured recipe requires D5-derived inputs, but D5 is not a universal mandatory prerequisite: already available compatible precursors or other explicitly valid sources may satisfy a target input. D6 does not acquire environmental material, process arbitrary acquired compounds, or assemble the product into a larger structure. D7 or another explicitly defined consumer performs subsequent incorporation/use.

**Target identity.** Every request identifies:
- target class and target-specific synthesis rule/version;
- exact input material identities, authoritative inventory locations, declared composition bases and available quantities;
- required co-inputs and their source/destination ledgers;
- required capabilities/machinery, operating conditions, capacity and target-specific constraints;
- requested synthesis extent and output destination;
- declared product identity/composition and complete coproduct/residual disposition;
- energy/ATP interface and provenance links.

A target label such as R3, R5, R7, R8 or R10 is not a complete recipe. A target may require multiple precursor pools, constituent inputs, water or other co-inputs, cofactors, templates, catalysts or energy. The configured rule must distinguish consumed material from catalytic machinery, reusable cofactors, templates, and other participants that are not consumed in the reaction extent. Nothing is assumed catalytic, reusable, or freely available without an explicit rule.

**Inputs and compatibility.**
1. Each consumed material input must exist in an authoritative organism-owned inventory and be available to the request.
2. Every input must satisfy the target rule's declared material identity, composition, functional compatibility and quantity constraints.
3. Required additional constituents and co-inputs must be explicitly represented, not inferred from the headline precursor.
4. Required machinery/capability and conditions must be available and compatible.
5. Required energy/ATP resources and capacity must be sufficient under the declared energy rule.
6. Competing requests must be arbitrated against the same authoritative material and energy state; one input quantity cannot be committed to multiple synthesis transactions.

**Complete outputs.** A D6 rule must account for:
- the target functional-material product credited to its established organism-owned functional-material pool;
- every coproduct and byproduct;
- every unconverted or retained input, if the rule permits partial conversion;
- every intermediate or residual and its explicit authoritative destination;
- any declared material release across an organism boundary;
- all energy/ATP effects and any modeled dissipation required by the energy contract.

No constituent may disappear because it is not part of the target's headline R-pool. No output is counted simultaneously as a free precursor and as incorporated target product. D6 product credit is separate from D7 structural incorporation.

**Composition and conservation.** Every configured recipe declares a common composition basis and a full represented composition vector for all consumed inputs and outputs. For every represented constituent (k):

[
sum_{iin consumed inputs}a_k(i)+sum_{jin coinputs}a_k(j)
=
a_k(target)+sum_{pin coproducts}a_k(p)
+sum_{rin retained/unconverted}a_k(r)
+sum_{win residuals/releases}a_k(w)
]

The terms include every material output at the selected abstraction. Catalysts/cofactors are represented according to their actual role: consumed quantities appear in the material balance; reusable participants must have an explicit unchanged/recovered state rule and cannot be silently consumed or created. If the selected model abstraction cannot represent a required constituent or energy transformation, the recipe is not quantitatively executable until the representation is extended through an approved schema decision.

**Energy/ATP.** Material conservation does not prove energy feasibility. Each target recipe declares required energy inputs, ATP debit/credit, coupling and any modeled dissipation or energy-bearing coproduct. The shared energy ledger is updated atomically with material ledgers. The statement that biosynthesis is generally energy-coupled does not authorize a fixed ATP cost, universal stoichiometry, or assumed yield. An unresolved required energy interface blocks quantitative execution; it is not interpreted as zero cost.

**Atomicity, provenance and retry.** All input debits, target product credit, coproduct/residual destinations, ownership/provenance changes and energy effects for one synthesis extent commit as one atomic transaction under AUD-089. A failed or incomplete proposal has no authoritative state effect. A partial product persists only if a separate, explicit valid-intermediate/product state is defined and committed under its own request. The exact target-rule version and source transaction identities are retained. Idempotent retry cannot duplicate any debit or credit.

### 13.16.2 Target A — R2 → R3 functional protein material

**Established functional mapping:** R2 is the precursor/resource input class and R3 is the synthesized functional-protein material class. This arrow is a target relationship, not a one-substrate reaction equation.

The R3 target rule must specify:
- which compatible R2 material forms are accepted and the required composition/functional properties;
- the full set of additional consumed inputs and constituent sources needed to construct the target protein material;
- whether a template, sequence/information state, catalytic machinery, cofactors or other participants are required, and which are consumed versus reusable;
- the target protein/material composition and the level of identity represented (generic functional-protein material versus distinct protein species/functional classes);
- coproducts, residuals, retained inputs and any release;
- ATP/energy coupling, capacity, operating conditions and product headroom.

The target product is credited to the R3 functional-material inventory only after the full recipe and mapping validate. D6 synthesis does not fold, localize, insert or assemble the protein into a membrane, machine or other structure unless a separately approved target rule explicitly includes that operation; default boundary leaves organization/assembly to the relevant downstream operation (normally D7).

### 13.16.3 Target B — R4 → R5 functional lipid material

**Established functional mapping:** R4 is the precursor/resource input class and R5 is the synthesized functional-lipid material class. It is not assumed that R4 alone contains every constituent required by every lipid product.

The R5 target rule must specify:
- compatible R4 input forms and target lipid class/composition;
- all additional consumed constituents/co-inputs required by that target;
- any required activated intermediates, cofactors, reusable catalysts or machinery and their accounting roles;
- complete target-product composition, coproducts, residuals and unconverted inputs;
- energy/ATP effects, operating conditions, synthesis capacity and product headroom.

A generic R5 pool may be used only if its declared abstraction preserves enough compositional/functional distinctions for every configured downstream use. If distinct lipid classes have materially different compatibility or structural roles, the model must preserve those distinctions in the product identity or typed metadata rather than treating all R5 as interchangeable. D6 does not by itself assemble a membrane; membrane organization and incorporation remain D7.

### 13.16.4 Target C — R9 → R10 physical information-bearing carrier material

**Established functional mapping:** R9 is the precursor/resource input class and R10 is the synthesized physical information-bearing carrier class. The carrier is a material product; it is not the heritable information payload itself.

The R10 target rule must specify:
- compatible R9 precursor forms and every additional consumed material/constituent needed to produce the carrier;
- target carrier composition, physical form and capacity/compatibility properties required by the information system;
- any template, catalyst, cofactor, machinery or reusable participant, with consumed/reusable status explicit;
- coproducts, residuals and retained inputs;
- energy/ATP coupling and synthesis capacity.

**Payload/carrier separation is invariant:** D6 R10 synthesis creates or supplies physical carrier material only. It does not copy, invent, mutate, or populate the heritable information payload. D9 coordinates information copying and carrier allocation through separately accounted operations. A newly synthesized carrier must be made available to the appropriate allocation/copying operation; a pre-existing compatible carrier may satisfy the request where the rule permits. Carrier synthesis and payload copying cannot be collapsed into one unaccounted effect.

### 13.16.5 Target D — R6 → R7 storage carbohydrate material (conditional)

**Established functional mapping:** R6 may be used to synthesize R7 storage carbohydrate when storage is configured. This target is optional/conditional, not a universal viability requirement.

The R7 target rule must specify:
- the compatible R6 input form and all additional consumed constituents/co-inputs required for the selected storage product;
- target polymer/product identity, represented composition, branching/organization properties where relevant to modeled function, and storage-pool capacity;
- all coproducts, residuals and unconverted inputs;
- energy/ATP effects and any required activation/assembly machinery.

R7 is an organism-owned storage product, not automatically a structural carbohydrate or a directly usable energy currency. Its later mobilization/degradation back toward R6 is not implied by this synthesis rule and remains a separately identified profile-coverage question. D6 synthesis must not be treated as D7 incorporation into the organism's external support structure.

### 13.16.6 Target E — R6 → R8 structural carbohydrate material

**Established functional mapping:** R6 may be used to synthesize R8 structural carbohydrate material. This is a functional-material synthesis target; it is distinct from D7's later assembly/incorporation into an external support layer.

The R8 target rule must specify:
- compatible R6 input form and all additional consumed constituents/co-inputs;
- target structural-carbohydrate material identity, full composition and any modeled chain/branching or physical properties needed for downstream assembly;
- coproducts, residuals and unconverted inputs;
- energy/ATP effects, synthesis machinery/capability, operating conditions and capacity.

R8 product remains a free functional-material inventory until D7 commits its incorporation into an external support structure. Synthesis alone does not create an external layer, alter organism geometry, or establish structural function. R8 may also have other explicitly configured uses only where compatibility is declared; storage R7 and structural R8 must not be merged merely because both are carbohydrate materials.

### 13.16.7 Cross-target competition, routing and dependency rules

- The five target classes are separately configured synthesis instances. A genome may express some, all, or evolved alternatives subject to biological validity and resource availability; the initial-profile mappings do not imply all are always active.
- R6 competition between R7 storage and R8 structural synthesis is resolved through shared authoritative input availability and transaction arbitration. The same R6 quantity cannot be committed twice. Storage allocation is not allowed to silently starve an essential configured structural requirement, and vice versa; the organism's evolved regulatory/allocation rule determines priorities subject to viability constraints.
- R2/R4/R9 are not assumed to be the only consumed inputs for their respective targets. Every required co-input is part of the target recipe and transaction.
- D5 is a conditional upstream source of compatible precursors, not an unconditional prerequisite for all D6 executions. D6 may use an already available compatible pool or another explicitly authorized source.
- D6→D7 is conditional on the target's downstream use. R3, R5 and R8 may be used by D7 target rules; R10 supports the separate information/copying and allocation workflow; R7 is a storage product and does not automatically enter D7.
- D8–D10 may request D6 target instances as part of their process workloads. They do not directly debit precursor pools or credit D6 products.
- Synthesis product quantities, recipe choice, regulation, capacity, pathway and resource allocation are potential heritable/evolvable properties. The transaction engine's identity, provenance, atomicity and conservation requirements are invariant.

### 13.16.8 D6 acceptance cases (specified, not executed)

- **S1 — Multi-input recipe:** target synthesis fails validation if any declared precursor, constituent, co-input, machinery or condition is absent.
- **S2 — Complete composition:** every represented constituent in all consumed inputs appears in the target product, coproducts, retained/unconverted inputs, residuals or explicit releases.
- **S3 — No single-substrate assumption:** R2, R4, R9 or R6 headline input cannot stand in for unspecified required co-inputs.
- **S4 — No invented R-pool:** a product is credited to R3/R5/R7/R8/R10 only where its target identity and compatible functional mapping are explicit.
- **S5 — Energy feasibility:** a target with an unresolved required energy interface cannot quantitatively execute; declared ATP/energy effects commit atomically.
- **S6 — Catalyst/cofactor role:** consumed versus reusable participants are distinguished; reusable material is neither silently consumed nor duplicated.
- **S7 — R7/R8 separation:** storage R7 and structural R8 remain distinct product identities and ledgers, even when both use R6.
- **S8 — R6 competition:** concurrent R7 and R8 synthesis requests cannot debit the same R6 material twice.
- **S9 — R10/payload separation:** R10 carrier synthesis cannot create or copy heritable information payload; D9 must coordinate payload copying and carrier allocation separately.
- **S10 — R3/R5 downstream boundary:** protein/lipid synthesis cannot silently perform folding, membrane insertion, or D7 structural assembly.
- **S11 — Product capacity:** target-pool headroom bounds product credit; excess input remains accounted or the proposal fails under the configured rule.
- **S12 — Coproduct/residual completeness:** no byproduct, waste, unconverted input or boundary release is omitted or double-counted.
- **S13 — Competing requests:** shared input quantities and ATP reserves are arbitrated once against authoritative state.
- **S14 — Atomic failure/retry:** failed or indeterminate commits cannot leave partial material/energy effects or duplicate outputs on retry.
- **S15 — Provenance/versioning:** each product retains exact input transaction references, target definition version, source lots/material identity and owner/destination history.

**Audit disposition:** The five D6 target interfaces are now specified at the abstract contract level and agree with the D4/D5 inventory boundary, D7 structure-assembly boundary, D9 carrier/payload distinction, and shared transaction/energy requirements. The target recipes remain chemically and quantitatively unresolved. No specific protein, lipid, nucleic-acid/carrier chemistry, carbohydrate pathway, co-input identity, coefficient, ATP value, coproduct, kinetic law, capacity or calibration is approved. The 15 D6 acceptance cases are specification requirements only and have not been executed. Step 0.1 remains in progress; no implementation, test, CI or empirical conservation proof is claimed.


## 13.17 — AUD-103: D7 target-specific structural assembly interfaces

**Status:** Abstract target interfaces specified and cross-reconciled; acceptance cases specified, not executed. **Date:** 2026-12-03.

### 13.17.1 Scope and controlling boundary

D7 is a Fundamental Transformation at the current MVS abstraction. It organizes compatible, already available material into a new structure or incorporates material into an existing structure. D7 creates organization and structure-owned state, not matter. It is not D6 synthesis, D8 maintenance/repair coordination, D9 reproduction coordination, or D10 net-growth coordination. A coordinated build sequence may contain multiple D7 requests, but every underlying atomic operation follows AUD-089.

The existing D7 definition identity remains `mvs.functional_structure.assembly_construction` v1. AUD-103 refines its abstract interfaces; it does not create a replacement definition, alter the canonical identity, or authorize schema/code migration.

### 13.17.2 Shared D7 operation contract

Every target-specific assembly request declares:

- Target structure identity/type, definition/rule version, organism owner, destination/location, and whether this creates a structure or modifies an existing one.
- Every consumed material identity, authoritative free-inventory location, quantity basis, full represented composition/constituent vector, compatibility class and provenance. Inputs may include R-pool materials and other explicitly typed co-inputs; R2/R3/R4/R5/R8 labels alone do not establish a complete recipe.
- Required component set, permitted alternatives, composition/stoichiometric constraints where established, interfaces, spatial/topological organization, orientation, continuity, localization, scaffold/template requirements and assembly sequence/constraints.
- Required inherited capabilities, machinery, catalysts/templates/cofactors (distinguishing consumed from reusable participants), current condition, environmental constraints, capacity/headroom and ATP/energy effects. Unspecified energy coupling is not silently zero.
- Expected structure-owned incorporated composition, coproducts, released/residual material, retained/unincorporated inputs and any explicitly valid intermediate state; all outputs use compatible accounting bases.
- Completion and functionality predicates. Presence of material is not itself proof of correct organization or function.

**Material ownership transition:** each incorporated quantity is debited exactly once from its authoritative free-material inventory and credited exactly once to the target structure's owned composition in the same atomic commit. It cannot remain spendable in the free pool. Every represented constituent across all consumed inputs must be accounted in incorporated structure, coproducts, retained/unincorporated material, residuals or explicit releases on a common basis. Structure-owned material is not also credited as a second free R-pool.

**Atomicity and intermediates:** a failed or incomplete proposal has no partial authoritative effect unless its result is explicitly defined as a valid, independently accounted intermediate. Such an intermediate requires its own identity/version, owner/location, composition and incorporated-material ledger, organization/condition/status, supported capabilities (if any), and continuation/termination criteria. Otherwise no partial commit occurs; continuation is a new OperationRequest and atomic Transaction. This implements, and does not weaken, AUD-096. Requests do not reserve inventory; competing requests arbitrate against authoritative state and commit once under AUD-089.

**Structure semantics:** structural properties and capabilities derive only from validated composition plus achieved organization, interfaces, condition and location. Missing components, invalid topology or failed interfaces cannot be treated as a functioning completed structure. D7 does not create matter, infer unconfigured capabilities, or silently perform synthesis, degradation, repair, deconstruction or loss.

### 13.17.3 Three independent target interfaces

**A. Selective membrane — compatible R4/R5 materials**

- Target is the initial profile's single selective membrane layer, or a declared extension/replacement region of that same structure; no extra membrane layers or organelles are implied.
- R4/R5 materials must pass target-specific compatibility rules. The target rule declares required lipid/material classes and any compatible R3 protein components, other co-inputs, scaffolds or assembly machinery actually required. Neither all R4 nor all R5 is presumed interchangeable or sufficient.
- Validate membrane organization, orientation, continuity/closure as required by the target, topology, interfaces with existing structures and spatial placement. Any permeability/selectivity or transport capability is assigned only where supported by the validated composition and organization rule.
- Debit free R4/R5 and other consumed inputs into membrane-owned composition atomically. A membrane-associated protein is not automatically synthesized, folded, localized or inserted by D7 unless the relevant material and assembly rule explicitly supports that operation; D6 synthesis remains separate.

**B. External support layer — R8 material**

- Target is the distinct external support layer of the initial simple architecture, or a declared extension/replacement region of that structure. It remains distinct from the selective membrane.
- R8 is an available structural-carbohydrate material class, not a guarantee that any R8 instance is compatible. The target rule declares compatibility, any required crosslinking/co-materials/anchoring machinery, spatial relation to the membrane, coverage, continuity, thickness/geometry constraints and attachment interfaces.
- Mechanical support or barrier properties are assigned only from a validated composition/organization rule. D7 does not infer exact cell-wall chemistry or add extra envelope layers.
- Debit consumed free R8 and any other inputs into support-layer-owned composition; unincorporated material remains in its correct inventory or is explicitly accounted as output.

**C. Internal machinery/assemblies — compatible R2/R3 materials**

- Target is an explicitly identified internal machinery or assembly, not an undifferentiated pool of “machinery.”
- Declare each required component/subunit, material identity, compatibility, composition, stoichiometric/alternative-component constraints where known, assembly interfaces, localization, orientation, folding/activation state if relevant, scaffold/template and assembly machinery.
- R2 may be an explicitly permitted direct assembly input where the target rule says so; R3 is synthesized functional protein material. Neither R2 nor R3 alone is presumed sufficient for all machinery. Additional material, cofactors, energy or other constituents are declared rather than assumed.
- Functional capability is credited only when required components and organization satisfy the target's completion predicate. Partial subassemblies may commit only under the explicit valid-intermediate rule above.

### 13.17.4 D7 handoffs and process boundaries

- D6→D7 is conditional on compatible target material being available; synthesis does not guarantee assembly.
- D7's free-pool-to-structure transition is the authoritative source of structural additions. D10 reads committed additions and relevant losses to evaluate net functioning structural growth; D10 does not invent additions, directly debit pools or mutate structure ledgers.
- D8 may coordinate repair, replacement, turnover and maintenance, but those remain semantically distinct operations. D7 assembly does not silently remove damaged material, recover constituents, repair an existing structure, or model causal loss/degradation. A D8 process may request separately defined atomic operations and then D7 incorporation.
- D9 may coordinate allocation of structures/materials to candidate offspring, but does not make parent material simultaneously available to offspring or change ownership without an explicit committed transfer/allocation operation. Heritable payload and R10 physical carrier remain distinct.
- Structural ownership/composition is separate from free functional-material pools, acquired-material inventory, environmental material, abstract information payload and ATP/energy ledgers.

### 13.17.5 Evolvability without breaking invariants

Heritable configuration may vary target repertoire, accepted material identities/classes, component alternatives, ratios, interfaces, topology, orientation, geometry, assembly sequence, localization, scaffolds, machinery, regulatory thresholds, capacities, operating conditions and energy coupling. These are candidate mutable dimensions, not claims that every parameter is independently mutable or biologically useful. Derived capacity should be preferred where it can be computed from explicit components/kinetics rather than duplicated as an opaque maximum. Mutations remain subject to physical/chemical validity, compatibility, conservation, atomicity and achieved-function predicates. Evolution may alter the rules; it cannot waive accounting invariants.

### 13.17.6 Abstract accounting equation

For each represented constituent basis, the complete consumed-input vector equals the sum of structure-incorporated vector, coproduct vector, retained/unincorporated vector, residual vector and explicitly released vector. In parallel, each consumed free-material inventory is debited by the incorporated and otherwise consumed quantities; structure-owned composition is credited only by the amount actually incorporated. ATP/energy is accounted in its separate ledger under the same atomic commit. No coefficients, units, recipes or energy values are supplied by this abstract equation.

### 13.17.7 Acceptance cases (specified, not executed)

- **A1 — Target identity:** an operation cannot commit without a versioned target structure/rule and explicit owner/location.
- **A2 — Material compatibility:** incompatible R4/R5, R8, or R2/R3 inputs are rejected or handled only by an explicit compatible alternative rule.
- **A3 — Complete component set:** a missing required component prevents completion/functionality; it cannot be inferred from a resource label.
- **A4 — Membrane organization:** invalid orientation, continuity, topology or interfaces prevent the corresponding membrane capability from being credited.
- **A5 — Support-layer organization:** absent coverage/anchoring/continuity constraints prevent unsupported mechanical/barrier functionality from being credited.
- **A6 — Machinery assembly:** missing subunits, incompatible interfaces or invalid localization prevent completed machinery function.
- **A7 — Constituent conservation:** every represented constituent in every consumed input is accounted across incorporated material and all explicit outputs.
- **A8 — No double count:** incorporated material is removed from free pools in the same commit that credits structure-owned composition.
- **A9 — Intermediate validity:** incomplete assembly commits only with a valid independently accounted intermediate identity/state and continuation rules; otherwise no partial state change.
- **A10 — Capacity and competition:** concurrent assembly requests cannot spend the same free material twice or exceed structure/inventory capacity.
- **A11 — Energy accounting:** declared ATP/energy effects commit atomically; unresolved required coupling blocks quantitative execution.
- **A12 — Synthesis boundary:** D7 cannot synthesize missing R3/R5/R8 or any other material as a side effect.
- **A13 — Repair/deconstruction boundary:** D7 cannot silently perform repair, replacement removal, deconstruction/recovery or loss/degradation.
- **A14 — D10 net growth:** D10 counts only committed valid additions and relevant separately committed losses; no duplicate growth credit.
- **A15 — Ownership/allocation:** structure material cannot be duplicated across parent/candidate ownership through D9 coordination.
- **A16 — Provenance/idempotency:** each incorporated quantity links to source transactions, rule version and one AUD-089 commit; retries cannot duplicate incorporation.

**Audit disposition:** The D7 shared contract and three target interfaces are specified and reconciled against AUD-089, AUD-096, AUD-100–102, D8–D10 boundaries and the single authoritative material-accounting model. The 16 acceptance cases are specification requirements only and have not been executed. Exact molecular composition, component identities/ratios, structural geometry, topology tolerances, assembly sequence, machinery, kinetics, capacities, ATP/energy coupling and calibration remain unresolved. No implementation, test, CI or empirical conservation proof is claimed. Step 0.1 remains in progress.


## 13.18 — AUD-104: Whole-system conservation, dependency and bootstrap audit

**Status:** Abstract contract reconciliation completed; no contradiction found in the explicitly defined D1–D3 material/ATP equations or in the D1–D10 ownership boundaries. Whole-system conservation proof and initial-organism bootstrap feasibility remain OPEN. Acceptance cases below are specified, not executed. **Date:** 2026-12-03.

### 13.18.1 Audit scope and method

This pass reconciles the current D1–D10 definitions, the three supporting atomic operations, AUD-089 transaction records, AUD-096 D1–D7 boundaries, AUD-100 typed crosswalk, AUD-101 D4/D5 interfaces, AUD-102 D6 interfaces and AUD-103 D7 interfaces. It tests four distinct questions: (1) whether material/energy ownership and handoffs contradict one another; (2) whether represented constituents have an explicit accounting destination; (3) whether required capabilities can exist independently of the operations they enable; and (4) whether lifecycle/process coordination can produce duplicate or unowned state changes.

This is a contract-level audit, not a quantitative mass/energy balance, molecular pathway validation, executable dependency analysis or simulation test. Unresolved is not equivalent to zero, absent, unnecessary or biologically impossible.

### 13.18.2 Whole-system material-flow findings

**Finding M1 — D1–D3 glucose/lactate leg: abstractly coherent.** D1 transfers glucose-equivalent material from the environment to R6 with ATP delta exactly zero for the selected passive route. D2 consumes R6, produces the separately accounted lactate-equivalent product and credits +2 abstract ATP per glucose-equivalent at the approved v1 abstraction. D3 separately transfers available lactate product to the environment; its energy coupling remains unresolved. D2 product retention is permitted and D3 is not a same-transaction prerequisite. Product capacity/tolerance bounds D2. No material is created by D1/D3, and the approved D2 net equation is internally consistent at its stated abstraction. This does not prove full chemical elemental balance because the glucose/lactate composition basis and pathway chemistry are not represented at molecular resolution.

**Finding M2 — D4/D5 acquired-source path: ownership coherent, product path incomplete.** D4 moves complete represented environmental source material and all represented co-constituents into one acquired-material inventory. N/P/S are composition metadata, not spendable sub-inventories. D5 must debit that source once and account for every represented constituent among usable mapped products, intermediates, coproducts, retained/unprocessed material and residuals. However, source-specific input compositions, product identities, constituent partitioning and R-pool mappings are unresolved. Therefore the audit cannot establish which D5 routes supply the precursors required by D6, or quantitatively prove conservation for this branch.

**Finding M3 — D6 synthesis: target boundary coherent, precursor sufficiency unproven.** The five target classes (R2→R3, R4→R5, R9→R10, R6→R7 and R6→R8) remain independent synthesis instances. The headline precursor is not assumed to be the sole input. Each target must declare all co-inputs, constituent vectors, products, coproducts, residuals and energy effects. Since the concrete recipes and source mappings are unresolved, no complete D4/D5→D6 material pathway is yet proven. R7 storage is optional and does not imply a configured R7→R6 mobilization route.

**Finding M4 — D7 structural incorporation: ownership boundary coherent, structural balance unquantified.** AUD-103 now requires free-pool debits and structure-owned composition credits in one atomic commit for membrane (compatible R4/R5), external support (compatible R8) and identified internal machinery (compatible R2/R3). The same quantity cannot remain spendable in a free pool. Exact structure composition, geometry, component requirements and material vectors remain unresolved; no whole-cell structural mass balance is possible yet.

**Finding M5 — supporting recovery and loss operations: disposition model established, route closure incomplete.** Deconstruction/recovery may credit only material actually recovered and must account for unrecovered residuals. Loss/degradation records the loss of functioning structural status and actual material disposition; physical material may remain present but nonfunctional. Neither operation supplies a universal recovery fraction, R-pool mapping or ATP yield. A causal loss trigger and its relationship to the supporting loss operation must be specified for each configured loss route. D8 deliberate dismantling and causal loss/degradation are not interchangeable.

### 13.18.3 Energy and ATP findings

- ATP/E is a separate energy ledger, not an R-type material pool. D1's selected passive uptake is exactly ATP-neutral; D2's approved net +2 ATP per glucose-equivalent is specific to the strict homolactic v1 route.
- D3, D4, D5, target-specific D6/D7, D8 underlying operations, D9 copying and supporting recovery/loss operations have route-specific or unresolved energy coupling. None may be silently assigned zero cost or a generic ATP yield.
- D9/template_copy requires material and energy in principle. Its exact energy source/conversion and ATP coupling are unresolved. Separately synthesizing an R10 physical carrier must not be double-charged as payload copying, nor can the copy operation create the carrier for free.
- A complete energy conservation proof is not possible until the model defines energy inputs, transformations, dissipation/heat or other disposition at its chosen abstraction, and ATP reserve constraints for each enabled route. ATP accounting alone must not be misrepresented as total energy conservation.
- Initial ATP reserve and the minimum energetic prerequisites for bootstrap operations are not yet defined. D2's net yield does not by itself prove the organism can initiate the first transaction.

### 13.18.4 Capability and bootstrap dependency findings

The explicit workload graph remains coherent: D1→D2; D2→D3 is conditional; D4→D5; D5→D6 is target-conditional; D6→D7 where synthesis-dependent; D8 coordinates selected maintenance/repair/turnover requests; D9 coordinates copying, carrier provision, allocation and candidate establishment; D10 coordinates optional growth and reads committed additions/losses. No unconditional cycle is established by these material handoffs alone.

The capability graph is still incomplete. The following are **bootstrap questions**, not proven cycles:

1. **Boundary/transport bootstrap:** D1 and D4 require a functioning boundary and compatible transport capability. The membrane is itself a D7 structure requiring compatible material and assembly capability. The initial profile must state whether a viable membrane and transport capability are seeded in the initial state, assembled by a separately available bootstrap route, or supported by a biologically valid alternative. Do not assume the organism can acquire the materials needed to build the boundary through a boundary that does not yet exist.
2. **Processing/synthesis bootstrap:** D5 and D6 require functional processing/biosynthesis capabilities and machinery. The profile must identify how the initial machinery exists and how its replacement/maintenance is supported. D7 internal machinery assembly cannot be treated as self-starting if the assembly capability is exclusively contained in the machinery being assembled.
3. **Assembly/maintenance bootstrap:** D7 requires assembly capability; D8 maintenance/repair may itself depend on machinery, compatible materials and D7 replacement. Identify initial seed capabilities and any independently available assembly/repair routes. Do not infer automatic self-maintenance.
4. **Energy bootstrap:** identify initial ATP/energy state, energy access and prerequisites for the first energy-producing transaction. D2's positive net ATP equation is not evidence of a feasible start when the required machinery or initial ATP/energy state is absent.
5. **Information-copy bootstrap:** D9 requires a viable parent/template, copy machinery, material and energy, destination R10 carrier and candidate assembly capabilities. R10 carrier synthesis and payload copying remain separate. The initial lineage seed and first viable reproductive route must be explicit; a candidate cannot become viable by receiving uncommitted or duplicated parent material.
6. **Loss/turnover causality:** every modeled structural loss must have an identified causal process and an explicit loss/degradation transaction. D10 reads only committed results. D8 controlled dismantling is a deliberate process mode, not a substitute for spontaneous/environmental damage or causal degradation.

A bootstrap dependency is a true deadlock only if the required capability depends exclusively on a structure/operation that cannot be established before that capability exists, and no independently valid initial seed, alternative, redundant route or external environmental support is configured. No such rescue route is presumed. Until these edges and initial conditions are populated, the initial organism's ability to self-maintain, grow or reproduce is not established.

### 13.18.5 Process ownership and lifecycle reconciliation

- D8–D10 remain ProcessDefinitions. They own process state and coordination, not material inventories or direct material commits. Each underlying operation creates its own request and, if successful, its own AUD-089 transaction.
- D8 baseline maintenance, repair, replacement and controlled dismantling are distinct modes. Replacement requires removal/supersession and new material incorporation to be explicitly represented; no automatic recycling or repair is implied.
- D9 distinguishes copied information payload from physical R10 carrier, allocation from copying, candidate construction from establishment, and candidate failure from viable-organism registration. Parent outcome depends on an explicitly configured reproductive strategy; no universal division/budding/persistence behavior is inferred.
- Candidate failure must route allocated material through explicit recovery/residual/disposition rules. Ownership cannot remain simultaneously with parent and candidate. Copying/transfer and candidate establishment are not process-wide atomic; prior valid commits are not rolled back if a later stage fails.
- D10 growth is optional and not required for baseline viability. It records net functioning structural growth only from committed valid additions and relevant committed losses. It must not count resource accumulation, D6 synthesis alone, D7 incomplete/nonfunctional assembly, repair/replacement, or offspring construction as growth by default.

### 13.18.6 Audit disposition and required closure gates

**No cross-contract contradiction found** in the currently explicit abstract ownership, transaction and material handoff rules. This is a limited consistency result, not a proof of complete conservation or biological feasibility.

The following gates remain open, in dependency order:

- **G1 — Initial-state/seed manifest:** declare the initial organism's structures, free/acquired inventories, information state and carrier, ATP/energy reserve, machinery/capabilities, condition, environmental dependencies and provenance. Mark each as pre-existing seed state versus generated through modeled transactions.
- **G2 — Capability-to-machinery graph:** for every enabled D1–D10 and supporting operation, enumerate required capabilities, their physical realizers/structures, assembly/maintenance requirements, and initial availability. Identify actual strongly connected bootstrap dependencies and valid independent seed/alternative routes.
- **G3 — Source-to-product material closure:** populate compatible D4 source compositions and D5 N/P/S route products/constituent partitions; connect only evidenced outputs to D6 target inputs.
- **G4 — Target recipe and structure closure:** for each enabled D6 and D7 target, specify complete input/output constituent vectors, coproducts/residuals, structure-owned composition and required capabilities. Keep exact values provisional until scientifically sourced.
- **G5 — Energy closure:** specify energy inputs, ATP coupling, dissipation/disposition and reserve/headroom constraints for every enabled route, including copying and maintenance. Do not equate ATP-only bookkeeping with total energy balance.
- **G6 — Lifecycle/failure closure:** specify causal loss routes, recovery/residual dispositions, candidate-failure handling, parent outcome, allocation ownership and interruption/restart behavior across D8/D9/D10 sequences.
- **G7 — Executable validation:** translate the acceptance cases into conservation, competition, duplicate-request, failure/interruption, dependency/bootstrap and lifecycle tests. Run them only after G1–G6 provide sufficiently typed inputs and expected results.

### 13.18.7 Acceptance cases (specified, not executed)

- **W1:** D1 source debit equals R6 credit; selected passive-route ATP delta is zero.
- **W2:** D2 substrate, lactate product and ATP deltas match the approved v1 equation; no unapproved CO2/oxygen terms appear.
- **W3:** D3 cannot export more product than committed available inventory; source and destination transfer reconcile.
- **W4:** D4 transfers all represented co-constituents into one acquired inventory; no N/P/S shadow inventory is spendable.
- **W5:** D5 accounts every constituent in products, intermediates, coproducts, retained material and residuals; no untyped output is discarded.
- **W6:** D6 cannot commit a target product when required precursor/co-inputs or machinery are missing; complete inputs and outputs balance.
- **W7:** D7 free-material debit equals structure-owned incorporated material plus explicit other dispositions; no double counting.
- **W8:** deconstruction recovery credits only actual recovered material; loss/degradation records all disposition and does not silently restore free pools.
- **W9:** ATP/energy changes are atomically coupled to their owning transaction; unresolved required coupling blocks quantitative execution rather than becoming zero.
- **W10:** concurrent requests cannot overdraw or duplicate environmental, acquired, free, structure-owned, ATP or carrier resources.
- **W11:** each required capability has an identified physical realizer and initial availability or a valid prior construction path.
- **W12:** no operation depends exclusively on a structure that cannot be built without that same operation, absent a declared independent bootstrap route.
- **W13:** D8 process coordination produces separate underlying commits and never mutates inventories directly.
- **W14:** D9 copy payload and physical carrier are distinct; copying requires material/energy; allocation cannot duplicate ownership.
- **W15:** failed candidate establishment accounts all allocated material and preserves already committed history without process-wide rollback.
- **W16:** D10 counts only committed net functioning structural additions/losses and does not count synthesis alone, incomplete assembly, repair or reproduction as growth.
- **W17:** every loss event is traceable to a causal process and a separately committed loss/degradation operation.
- **W18:** initial ATP/energy and seed machinery suffice for the first enabled operation, or the model explicitly marks the initial state as not yet viable.

**Final status:** AUD-104 identifies no abstract ownership/hand-off contradiction in the currently specified contracts, but complete material/constituent conservation, total energy accounting, capability/bootstrap feasibility and lifecycle closure are not demonstrated. W1–W18 are specification cases only; they have not been executed. No implementation, test, CI, simulation or empirical proof is claimed. Step 0.1 remains in progress.


## 13.19 AUD-105 — G1 initial-state and seed manifest contract

**Status:** Manifest schema specified; no concrete founder state, seed contents, quantities or bootstrap route approved. **Date:** 2026-12-03. **Scope:** Define the auditable time-zero biological and energetic state needed by G1, while preserving EVO-CONFIG-001 and EVO-MAT-002. This is a configuration/initialization contract, not a claim that a particular initial organism is viable or executable.

### 13.19.1 Governing rules and separation of concerns

1. The manifest is a versioned, profile-specific declaration of the state from which a run begins. It must reproduce initialization and identify every assumed starting resource, structure, capability, environmental dependency and provenance.
2. The immutable, versioned run configuration owns initial placement (location, position, heading and explicit footprint) and initial-world specification. Organism initialization materializes declared biological and spatial state; the organism owns live state thereafter; Environment maintains occupancy/collision indexing. G1 does not move live-state ownership into configuration.
3. Preserve EVO-MAT-002: biological organic matter originates within the modeled evolutionary tree. No external/pre-existing biological biomass, detritus or biological waste is introduced as environmental initial material. Abiotic organic compounds may be configured only when scientifically justified and explicitly distinguished from biological material. A founder organism's declared internal biological state is the modeled lineage's initialization seed, not an environmental biomass import or untracked source of new matter. Its origin and initialization boundary must be explicit; do not silently populate environmental biological inventories.
4. Environmental abiotic material, organism-associated acquired material, free functional R1–R10 inventories, structure-owned material, information payload, physical R10 carrier and ATP/energy state are distinct state domains. No domain may be a shadow inventory for another.
5. Seeded/pre-existing state is an explicit time-zero condition, not a transaction that happened invisibly during runtime. Any state generated after initialization must arise from separately requested, evaluated and committed operations under AUD-089. Never backdate a transaction or imply that a seed quantity was synthesized by the simulation.
6. Missing, unknown, not modeled and explicitly absent are distinct. An unresolved value is not zero; an unknown capability is not proof of absence. A required but unresolved prerequisite blocks a claim of demonstrated viability/bootstrap feasibility.
7. No single universal founder configuration is imposed. Multiple profile-specific, biologically defensible seed configurations and bootstrap strategies may be represented, compared and evolved. Every selected configuration must satisfy conservation, ownership and provenance invariants.

### 13.19.2 Manifest identity and initialization envelope

Each manifest must declare:
- Stable manifest ID, schema version, profile ID/version, initial organism/lineage identity, run-configuration identity/version, and initialization event identity.
- Authoring/approval provenance, source references and rationale for each nontrivial biological assumption.
- Exact time-zero boundary and initialization ordering, including which environmental and organism states are materialized before the first operation can be requested.
- Initial-state status: viable at initialization; bootstrap-capable but not yet viable; nonviable test fixture; or unresolved. The status must be supported by explicit criteria and may not be inferred from the presence of an organism record.
- Initialization provenance class for every declared state item: founder seed state; environmental abiotic state; explicitly constructed before time zero (only if the initialization model formally supports and accounts for it); not present; unknown; or not modeled. These are not interchangeable. Any pre-time-zero construction must have an auditable origin and constituent/energy accounting; otherwise represent it as founder seed state with declared provenance rather than fabricate historical transactions.

### 13.19.3 Required state domains

**A. Spatial and environmental context**
- Initial patch/location, Cartesian position, heading, explicit footprint and relevant occupancy constraints, consistent with EVO-CONFIG-001 and the approved spatial model.
- Environmental patch state and boundary conditions required by the profile: abiotic material identities and full composition, physical water availability, energy-source availability, temperature or other modeled conditions, and any spatial/temporal availability profiles actually enabled.
- Use existing uniform-versus-patch-specific initial-condition support. Do not invent values, schedules, gradients, interpolation or dynamics. Environmental abiotic organic compounds must be explicitly typed and justified; no external biological biomass, detritus or biological waste.

**B. Structures and structural condition**
- Each initial structure has identity/type/version, owner, location, status, full declared structure-owned composition (or explicit unresolved composition), geometry/topology/orientation/interfaces to the resolution modeled, functional status, capacity/headroom where defined, damage/defect state and provenance.
- Explicitly enumerate membrane, external support layer and each internal machinery/assembly structure required by enabled operations. Do not infer a structure merely because a capability is listed.
- For each structure, declare whether it is present as founder seed state, absent, unknown or not modeled. A structure to be built after time zero must have an explicit construction pathway and cannot be counted as initially available.

**C. Material inventories**
- Environmental abiotic material inventories, one organism-associated acquired-material inventory, free functional R1–R10 inventories, and structure-owned material inventories are separately declared with units, composition basis, constituent vectors, location/owner, capacity and provenance.
- N/P/S remain constituent metadata within material composition, never independent spendable inventories. Whole source compounds and represented co-constituents remain accounted under D4/D5 rules.
- Every starting quantity must have a defined source/provenance and common accounting basis. Quantities may be unresolved at this schema stage; do not fill them with guessed zeros or values. No free material may also be counted as structure-owned or acquired material.

**D. Information and physical carrier**
- Heritable information payload/template identity and state are declared separately from physical R10 carrier material, carrier count/capacity and allocation/ownership.
- Declare whether a viable parent/template exists at time zero, whether the information state is functional under the profile, and what copy machinery/material/energy prerequisites are present.
- Do not infer that a payload is a physical carrier, that a carrier contains a valid payload, or that copying creates a carrier. Any initial lineage/founder information seed must have explicit provenance within the modeled lineage initialization.

**E. Energy and energetic state**
- Declare ATP reserve and any other explicitly modeled energy stores/carriers separately from material R-pools; identify energy-source availability, accessibility prerequisites, reserve constraints and initialization provenance.
- Identify minimum energy prerequisites for each operation intended to be available as the first runtime action. Route-specific energy coupling that remains unresolved must remain marked unresolved; it is not zero.
- ATP ledger completeness does not establish total energy conservation. The manifest records initial conditions and declared interfaces; G5 remains responsible for full energy input, conversion, dissipation/disposition and reserve closure.

**F. Machinery, capabilities and enabled operations**
- For each enabled operation/process definition, list required capabilities, each capability's physical realizer(s), the structure/material/energy dependencies of each realizer, and whether it is present and functional at time zero or must be constructed.
- Identify machinery, catalysts, templates, cofactors, transport systems, assembly machinery, repair/maintenance machinery and other modeled prerequisites. Distinguish consumed resources from reusable catalysts/cofactors/templates.
- A capability is not a free-standing boolean if it requires a physical biological realizer. A declared realizer must be traceable to an initial structure or a valid committed construction route. Detailed dependency edges and cycle analysis belong to G2; G1 supplies initial availability/provenance facts.
- D8–D10 remain process coordinators. Listing a process as enabled does not imply all its underlying operations are currently executable.

**G. Condition, damage, loss and capacity**
- Declare functional condition, known damage/defects, active loss/degradation states, resource/structure capacity and headroom where modeled, plus environmental stressors relevant to initial viability.
- Do not infer automatic repair, recovery, replacement or maintenance. Every loss state and subsequent material disposition must follow separate causal-loss and loss/degradation contracts.

### 13.19.4 Cross-domain validation invariants

- Every initial material/energy quantity has exactly one authoritative owner/location and explicit provenance; no double counting across environment, acquired inventory, free R-pools, structures, candidate state or energy stores.
- Every structure and capability dependency resolves to an explicit initial realizer, an independently valid pre-time-zero initialization condition, or a future construction path. Unresolved dependencies remain visible.
- A future construction path cannot satisfy a time-zero prerequisite unless an independent earlier route or valid seed exists.
- The initial state may be explicitly nonviable or bootstrap-incomplete. A simulation may represent such a state as a test fixture, but must not label it viable or claim it can progress until required conditions are demonstrated.
- All environmental and organism initial conditions are reproducible from the versioned run configuration and manifest. Uniform and patch-specific initialization remain supported; temporal profiles remain opt-in.
- Manifest validation checks structural completeness and referential integrity separately from biological plausibility and quantitative conservation. Passing schema validation alone is not evidence of viability, feasible bootstrap, complete stoichiometry or executable behavior.

### 13.19.5 G1 outputs and explicit non-goals

G1 produces: (1) a versioned manifest schema; (2) a profile-specific initial-state declaration when its contents are scientifically and architecturally approved; (3) a provenance/ownership ledger for all seeded state; (4) a list of unresolved initial conditions and required capabilities; and (5) a handoff set for G2 dependency analysis.

G1 does **not** choose actual founder quantities, exact chemical compositions, seed machinery, energy values, organism morphology, a universal founder type, reproductive strategy, or a viable bootstrap pathway. It does not prove that a membrane/transport system, processing/synthesis machinery, assembly/maintenance capability, energy reserve or information-copy system can bootstrap. Those are populated and reconciled in G2–G6 using evidence and approved profile decisions.

### 13.19.6 G1 acceptance cases (specified, not executed)

- **I1:** Every manifest is versioned and tied to an immutable run-configuration identity and initialization event.
- **I2:** Initial placement is owned by run configuration; initialization materializes it; live organism state is thereafter organism-owned.
- **I3:** Environmental initial inventories contain no external/pre-existing biological biomass, detritus or biological waste; abiotic organic compounds are explicitly typed and justified.
- **I4:** Founder biological seed state is declared as the modeled lineage initialization condition, not an environmental biomass import or untracked runtime synthesis.
- **I5:** Environment, acquired inventory, free R1–R10, structure-owned material, information payload, physical carrier and ATP/energy are distinct and never double-counted.
- **I6:** N/P/S are composition metadata only; no constituent shadow inventories can be spent independently.
- **I7:** Each structure has explicit presence/status, ownership, composition/provenance and functional condition; absent/unknown/not-modeled remain distinct.
- **I8:** Each enabled capability has an identified physical realizer or an explicit unresolved/disabled status; no capability is silently assumed.
- **I9:** Every initial quantity has units, composition basis, location/owner and provenance, or is explicitly unresolved rather than defaulted to zero.
- **I10:** Information payload and physical R10 carrier are separate; initial lineage/template provenance and copying prerequisites are explicit.
- **I11:** ATP/energy reserve and first-operation prerequisites are explicit or unresolved; unknown energetic coupling is not treated as zero.
- **I12:** A future construction route cannot satisfy a time-zero prerequisite without an independent seed/route.
- **I13:** Manifest can represent viable, bootstrap-capable-but-not-yet-viable, nonviable test-fixture and unresolved states without conflation.
- **I14:** Uniform and patch-specific environmental initialization are supported; temporal availability is opt-in and no unspecified dynamics are inferred.
- **I15:** Schema validation does not claim biological viability, conservation proof or executable bootstrap feasibility.

**Final status:** G1's abstract manifest contract is specified. Concrete founder/seed contents, quantities, chemistry, machinery, ATP/energy reserve and initial viability remain unapproved/unresolved. I1–I15 are specification cases only; they have not been executed. G2 capability-to-machinery dependency analysis remains the next closure gate. No implementation, test, CI, simulation or empirical proof is claimed; Step 0.1 remains in progress.


## 13.20 AUD-106 — G2 capability-to-machinery dependency and founder-boundary audit

**Status:** Abstract dependency graph contract and initial capability classes specified; profile-specific realizers, dependency edges, quantitative requirements and biological bootstrap feasibility remain open. **Date:** 2026-12-03. **Scope:** Reconcile G2 with AUD-089–105 and establish how capabilities are grounded in physical structures, materials, energy and environmental prerequisites without imposing a fixed organism design.

### 13.20.1 Founder initial-condition boundary (clarification to AUD-105)

The user-approved initialization rule is: **the initial founder organism may enter the simulation fully formed, without modeling or explaining its pre-simulation origin.** This is a boundary condition, not a runtime transformation, hidden transaction, biological pathway or special-case operation.

- The initial manifest declares the founder's time-zero structures, machinery, information state, material inventories, energy state, functional condition, capabilities and provenance as initial conditions.
- The manifest need not provide a causal history for how the founder originally assembled or acquired its internal biological matter. It must identify the founder initialization event and the exact state admitted at the simulation boundary.
- The founder's internal biological matter is not introduced as environmental biomass, detritus or biological waste. This preserves EVO-MAT-002: the environment still cannot contain external/pre-existing biological biomass or waste. The founder is the initial organism/lineage seed at the boundary.
- The simulation does not create a fictitious pre-time-zero transaction log, nor does it claim that D1–D10 generated the founder. No runtime material/energy conservation rule is waived.
- From the first simulated instant onward, every change to material, energy, structures, information, ownership or organism state must use the established authoritative mechanisms and AUD-089 transaction contract. No founder exemption applies to later growth, repair, turnover, reproduction or descendants.
- Founder initial conditions may contain a complete functional architecture. The initial profile is not an evolutionary ceiling: descendants may inherit, vary, lose, gain, replace or reorganize capabilities and their physical realizers, subject to viable biology and ordinary transaction/accounting rules.
- A test fixture may also be initialized in a deliberately incomplete or nonviable state; the manifest must label it honestly. The fully formed founder allowance does not imply every test organism must be viable.

This resolves the apparent tension in AUD-105 between provenance and an unexplained fully formed founder: **time-zero state and initialization-event provenance are required; pre-time-zero causal origin is not.** No new transformation, hidden inventory or engine exception is introduced.

### 13.20.2 Capability model

A capability is a biological ability to perform a defined class of work under specified conditions. It is not itself material, an inventory, a transformation, a structure or a free-standing boolean. For each capability record:

1. Stable capability identity, version, functional scope and operating conditions.
2. One or more physical realizers (structures, molecular machinery, organized assemblies or other explicitly modeled biological entities).
3. Required material inputs, cofactors/catalysts/templates and whether each is consumed, transformed, retained or reusable.
4. Energy/ATP requirements and coupling status; unresolved coupling is unknown, never assumed to be zero.
5. Environmental/boundary prerequisites, access, localization and capacity constraints.
6. Required supporting capabilities and the direction of each dependency.
7. Functional condition, capacity, redundancy, alternatives and failure modes.
8. Whether present and functional at initialization, constructed later by committed operations, temporarily unavailable, damaged, lost, or unresolved.
9. The process/operation definitions that invoke it, without transferring ledger ownership from underlying operations to D8–D10.

A capability can have multiple realizers, and a realizer can support multiple capabilities. The relationship is many-to-many, versioned and profile-configurable. A capability may be implemented by alternative machinery or routes; no single architecture is hard-coded as universal.

### 13.20.3 Initial capability classes to map

The following are dependency-analysis classes, not assertions that every organism must possess one specific molecular machine or pathway:

- **Boundary integrity and exchange:** maintain a viable boundary; selectively access environmental resources; manage transport and release.
- **Material acquisition and processing:** access abiotic environmental sources; transfer complete source material to acquired inventory; process compatible constituents into usable precursors.
- **Functional-material synthesis:** produce functional materials required by the profile, including protein, lipid, physical information-carrier and carbohydrate classes where enabled.
- **Structural assembly and organization:** incorporate compatible materials into membrane, external support and internal machinery/assemblies with valid organization.
- **Energy acquisition, conversion and allocation:** access energy sources, couple energy transformations to operations, maintain reserves and respect energetic constraints.
- **Information maintenance and copying:** preserve/read heritable information, copy payloads, allocate physical carriers and construct candidate states.
- **Regulation and coordination:** select, sequence, gate and allocate operations; regulation is itself physically realized and can be altered by heritable configuration.
- **Maintenance, repair, replacement and turnover:** detect/handle damage, repair or replace structures, deliberately dismantle when specified, and account for causal loss/degradation.
- **Growth and reproduction:** coordinate net functioning structural growth and candidate construction/establishment; neither is inferred from mere resource accumulation or synthesis.
- **Environmental response and homeostasis:** sense/respond to relevant conditions and maintain operating ranges where such functions are included in the profile.

For every class, the profile must be able to declare it present, absent, not modeled or unresolved. Do not force all classes to exist in every life strategy; instead, establish which functions are required by the chosen viability and reproduction criteria.

### 13.20.4 Dependency graph contract

Represent the graph as typed, directed relationships, not a single undifferentiated list:

- requires_capability: capability A requires capability B under a declared operating condition.
- realized_by: capability is physically realized by one or more structures/machinery entities.
- requires_material: a realizer/operation requires a material or cofactor.
- requires_energy: a realizer/operation requires an energy state/source or coupling.
- requires_environment: a realizer/operation requires a boundary/environmental condition.
- constructed_by: a structure/realizer can be produced by a specified operation or process route.
- maintained_by: a structure/realizer has a declared repair/maintenance route.
- replaced_by: a structure/realizer can be superseded through explicit removal and incorporation.
- alternatively_realized_by: another independent physical route can supply the same capability.
- invoked_by: a ProcessDefinition or operation requests the capability.

Each edge carries a profile/version, scope/condition, required-vs-optional status, evidence/rationale, and resolution status. An edge may be unresolved; unresolved edges must not be silently treated as satisfied or absent.

### 13.20.5 Bootstrap and circular-dependency analysis

A cycle in the dependency graph is a warning to analyze, not automatic proof of impossibility. For each strongly connected dependency set, determine whether at least one valid entry route exists through:

- a founder structure/capability explicitly present and functional at time zero;
- an independently realized alternative capability;
- a separately established route whose prerequisites are already met; or
- a valid environmental/external condition explicitly part of the modeled boundary and not in violation of EVO-MAT-002.

A bootstrap deadlock exists only when every route into the dependency set requires a capability/structure that can be obtained only from within that same unavailable set, with no valid founder seed, alternative realizer or permitted independent route. A cycle with a valid seed or alternative is not a deadlock.

For each dependency set, record cycle/member identities and required conditions; all candidate entry routes; initial availability and provenance of each route; material and energy prerequisites; whether route construction itself requires the capability being bootstrapped; status (resolved by founder seed, resolved by independent route, conditional, unresolved, or deadlocked under the declared profile); and evidence/assumptions.

The fully formed founder rule makes founder-seeded capabilities legitimate initial entry conditions. It does not permit capabilities to appear later without construction/maintenance rules, nor does it prove a descendant can reproduce the same architecture.

### 13.20.6 Cross-audit ownership constraints

- D1–D7 remain Fundamental Transformation definitions with their established material/structure boundaries.
- D8–D10 remain genome-configurable ProcessDefinitions coordinating requests; they do not directly mutate material/energy ledgers.
- A capability invocation generates the appropriate OperationRequest(s). Each underlying operation has its own OperationExecution and, if successful, atomic Transaction/Commit under AUD-089. No process-wide transaction is added.
- D9 copying still requires separate payload/template, material and energy accounting; physical R10 carrier is separately available or synthesized/allocated. Founder seed state may declare an initial payload and carrier without modeling their prehistory.
- D7 assembly requires compatible free material and assembly capability when executed after time zero. A founder may begin with already assembled structures because those structures are part of the declared initial state.
- D8 maintenance/recovery/loss and D10 net growth continue only through explicit underlying operations and committed changes. No automatic repair, replacement, recovery or growth is implied by a capability label.
- Any structure/capability change in descendants remains subject to heritable configuration, biological compatibility, material/energy accounting and transaction provenance. Mutability is encouraged wherever biologically meaningful; invariants are not mutable.

### 13.20.7 G2 outputs and non-goals

G2 produces a versioned capability catalogue, physical-realizer map, typed dependency graph, profile-specific initial-availability map, alternative-route map, bootstrap-cycle analysis and explicit unresolved-edge register. It hands unresolved material, synthesis, assembly, energy and lifecycle requirements to G3–G6.

G2 does not select exact molecular machinery, invent chemical pathways, set ATP costs/yields, prescribe one universal cell architecture, decide actual founder contents, or claim every theoretical capability class is mandatory. It does not establish empirical viability or executable bootstrap feasibility without profile-specific evidence and subsequent validation.

### 13.20.8 G2 acceptance cases (specified, not executed)

- **C1:** Every capability has a stable identity, scope, conditions and explicit resolution status.
- **C2:** Every required capability maps to one or more physical realizers, or remains visibly unresolved/disabled.
- **C3:** Realizers identify material, energy, environmental and supporting-capability prerequisites.
- **C4:** Many-to-many capability/realizer relationships and alternative realizers are representable.
- **C5:** Dependency edges are typed, directed, versioned and evidence-bearing.
- **C6:** A dependency cycle is not automatically labeled impossible; all independent entry routes are evaluated.
- **C7:** A bootstrap deadlock is declared only when no valid seed, independent route or permitted boundary condition can satisfy the cycle.
- **C8:** A fully formed founder can declare initial structures, machinery, information and inventories without a pre-time-zero causal transaction history.
- **C9:** Founder internal biological matter is not misclassified as environmental biomass; EVO-MAT-002 remains intact.
- **C10:** No runtime state change bypasses AUD-089 or applicable transformation/process definitions.
- **C11:** D8–D10 remain coordinators; underlying operations retain request/execution/transaction ownership.
- **C12:** Descendant construction, repair, replacement, reproduction and growth receive no founder exemption.
- **C13:** Optional or profile-absent capabilities are not falsely imposed as universal viability requirements.
- **C14:** Unresolved material/energy/biological edges remain unresolved and block unsupported claims.
- **C15:** Capability catalogue and graph can represent heritable changes to capability repertoire, machinery, alternatives, capacities and dependencies without allowing mutation of accounting invariants.

**Final status:** G2 abstract graph contract specified; profile-specific capability realizers and dependency edges remain to be populated. Founder initial-condition boundary clarified and reconciled with EVO-MAT-002/AUD-105. C1–C15 are specification cases only, not executed. G3–G6 remain open. No implementation, test, CI, simulation or empirical proof is claimed; Step 0.1 remains in progress.


## 13.21 G3 — D4/D5 source-to-product closure audit

**Status:** Abstract source/acquisition/processing interfaces reconciled; concrete source catalogue, processing routes and product mappings remain open. **Date:** 2026-12-03. **Authority:** AUD-107. **Scope:** Close the abstract handoff from abiotic environmental material through D4 acquisition and D5 processing, without inventing chemistry or asserting unverified biological availability.

### 13.21.1 Governing source and provenance boundary

G3 is subordinate to EVO-MAT-002 and AUD-101. Environmental source material must be explicitly classified by origin. The environment may contain non-biological material and scientifically justified abiotic organic compounds. It may not contain external/pre-existing biological biomass, dead organisms, biological waste, biological detritus or biogenic organic deposits. Material produced by organisms in the modeled lineage must retain its organism/transaction provenance and cannot be relabeled as abiotic environmental stock.

A source record must distinguish at least:
- material identity/class and provenance (abiotic inorganic, water, gas, mineral/solid, or scientifically justified abiotic organic material; these are classification dimensions, not a claim that every class is available or usable);
- represented composition vector and its basis, including all represented co-constituents;
- chemical/speciation/form identity where known, physical phase and relevant condition;
- environmental location, amount, accessibility, spatial distribution and availability/capacity constraints;
- profile-specific evidence and status: supported, conditional, unavailable, unknown or not modeled.

Unknown composition, speciation, accessibility or bioavailability is not zero and does not establish usability. Source identity and total constituent content alone do not prove biological accessibility. The source catalogue is profile-configurable; no universal environmental recipe or source list is imposed.

Energy availability is a separate accounting concern. A material may also participate in an energy-yielding redox route, but its material debit/credit and its energy transfer/conversion must be declared separately. An energy source, gradient or environmental condition is not silently credited to the acquired-material inventory as ATP or usable energy.

### 13.21.2 D4 whole-source acquisition contract

D4 retains the canonical definition `mvs.essential_constituent.selective_uptake` v1, interpreted consistently with AUD-096/AUD-101: selection identifies the requested source material/constituent-bearing source and acquisition condition; it does not authorize stripping a selected atom or element out of a source compound.

For each D4 request:
1. Identify the environmental source record, location, source material identity, provenance and version.
2. Declare the complete represented composition vector and common accounting basis for the source material being transferred.
3. Identify the target acquired-material inventory and any organism/boundary owner.
4. Declare access/transport capability, selectivity at the whole-source level, environmental and boundary conditions, capacity, competition and any required machinery.
5. Debit the whole transferred source-material quantity from the environmental source and credit the same whole material, with all represented co-constituents and composition metadata preserved, to the single authoritative acquired-material inventory.
6. Declare all energy/ATP effects and coupling. Unknown coupling remains unresolved, not implicitly zero.
7. Record provenance, request identity, rule version, execution result and atomic commit under AUD-089.

D4 does not chemically process, fractionate, convert, synthesize or directly credit R1–R10 pools. No constituent may be independently debited from the source while the remainder is left behind unless a separately defined and accounted operation explicitly models that physical process. N/P/S remain composition metadata, not separate spendable inventories. D4 acquisition is bounded by source availability, transport/access capability and destination capacity.

### 13.21.3 D5 whole-input processing and product-disposition contract

D5 retains the canonical definition `mvs.essential_constituent.processing_conversion` v1. It consumes declared acquired source material and converts it only through a configured, biologically supported processing route. N-, P- and S-associated processing families may be independently configured; their separation is a route/configuration distinction, not permission to maintain separate hidden N/P/S material ledgers or to ignore the rest of a source compound.

Each D5 request must declare:
- all source material quantities and identities debited from the acquired inventory, including co-inputs;
- full represented composition vectors on a common basis;
- required machinery/capabilities, location, conditions, accessibility and capacity;
- consumed inputs versus reusable catalysts, cofactors, templates and other retained participants, including any explicit cofactor conversion and regeneration;
- every product and its identity/composition, including whether it meets a defined functional-form requirement for an R1–R10 mapping;
- every coproduct, intermediate, retained/unprocessed input, recoverable fraction, residual, release or waste disposition;
- material and constituent balances across all outputs and retained material;
- all energy inputs, transformations, ATP effects, coupling, dissipation/heat disposition and any unresolved energy interface;
- provenance, rule version, idempotency and atomic transaction/commit.

No material is discarded from the accounting merely because it is not a target product. Unmapped products and intermediates remain explicitly represented in an appropriate acquired/processed-material domain or receive a declared release/residual disposition; they are not silently credited to an R-pool. A reusable catalyst/cofactor is not debited as consumed unless the route says it is consumed or transformed; any changed state and regeneration must be accounted.

### 13.21.4 Functional mapping into R1–R10

An elemental constituent is not itself an R-pool. D5 may credit an R1–R10 functional material pool only where the configured product has an explicit identity, composition, functional form and compatibility mapping to that pool. The mapping must specify the represented quantity/basis and preserve constituent accounting. A product that merely contains nitrogen, phosphorus, sulfur, carbon or another element does not thereby become a functional protein, lipid, carbohydrate, information-carrier or other R-pool material.

D5 outputs may remain unmapped. A D5 product becomes a D6 precursor only when the D6 target contract explicitly accepts that product form and all additional required co-inputs are available. D5 is a conditional upstream source for D6, not a universal prerequisite: compatible precursors may already exist in the initial state or be supplied by another explicitly modeled route. No D5→D6 handoff is presumed solely from shared elemental content.

### 13.21.5 D4→D5→D6 dependency and ownership

The abstract handoff is:
- Environmental abiotic source → D4 whole-source transfer → one acquired-material inventory.
- Acquired source material → configured D5 processing route → fully accounted products/intermediates/coproducts/residuals.
- Explicitly mapped, compatible D5 product → conditional D6 target input, alongside every other required co-input.

D4 owns the environmental-to-acquired inventory transfer. D5 owns the acquired-material conversion and all resulting material dispositions. D6 owns functional-material synthesis from its declared inputs. D8–D10 may coordinate/request these operations but do not debit or credit material or energy ledgers themselves. Every underlying operation remains its own request/execution/transaction under AUD-089; no process-wide ledger or rollback is introduced.

### 13.21.6 Cross-audit invariants and unresolved questions

G3 preserves:
- one authoritative acquired-material inventory; N/P/S are composition metadata only;
- whole-source D4 acquisition and complete D5 input/output constituent accounting;
- separation of material accounting from ATP/energy accounting;
- no external/pre-existing biological biomass or waste in the environment under EVO-MAT-002;
- no inferred bioavailability, source accessibility, chemical route, R-pool mapping or D6 precursor compatibility;
- no silent zero for unresolved energy effects;
- no partial authoritative debit/credit on failed or incomplete requests except a separately valid, fully accounted committed intermediate;
- immutable accounting/provenance/transaction invariants alongside profile-configurable and heritable source preferences, transport machinery, processing routes, selectivity, capacities, regulation and alternative realizers.

Open questions handed forward:
1. Which abiotic environmental source identities/forms are scientifically justified and available in each profile?
2. Which source forms are accessible to the organism's boundary/transport machinery, and under what conditions and capacities?
3. Which complete D5 routes exist for each configured N/P/S family, including all co-inputs, products, coproducts, intermediates and residuals?
4. Which outputs have explicit functional mappings to R1–R10, and which D6 target rules accept them?
5. What energy sources, redox/electron-transfer interfaces, coupling, ATP effects and dissipation routes apply?
6. Which machinery realizes each acquisition/processing capability, how is it initialized, maintained and replaced, and what alternative routes avoid bootstrap deadlocks?

These questions require profile-specific scientific evidence and later recipe/energy closure; G3 does not guess their answers.


### 13.21.7 Initial-profile source-to-product coverage matrix

This crosswalk makes explicit which material paths are currently established and which remain open. “Open” means no approved source-specific route has been identified; it does not mean the route is impossible or has zero effect.

| Material need or route | Established boundary | Current closure status |
|---|---|---|
| Environmental glucose → D1 → R6 | D1 transfers the configured glucose-equivalent source to R6; selected passive uptake has ATP delta 0 | Abstract transfer path exists. Exact environmental source identity, provenance, abundance/speciation, accessibility and executable kinetics remain open. |
| R6 → D2 → lactate product → D3 | D2 strict homolactic v1 consumes R6, produces lactate-equivalent material and credits +2 ATP per glucose-equivalent; D3 release is a separate operation | Abstract path exists; source-specific composition proof, kinetics and D3 energetic/transport details remain open. |
| N-bearing source → D4 → acquired inventory → D5-N | D4 whole-source transfer and D5-N family boundary are specified | No selected source form, validated D4 realizer, D5 route, complete products or functional-pool mapping approved. Open. |
| P-bearing source → D4 → acquired inventory → D5-P | D4 whole-source transfer and D5-P family boundary are specified | No selected source form, validated D4 realizer, D5 route, complete products or functional-pool mapping approved. Open. |
| S-bearing source → D4 → acquired inventory → D5-S | D4 whole-source transfer and D5-S family boundary are specified | No selected source form, validated D4 realizer, D5 route, complete products or functional-pool mapping approved. Open. |
| D5 product → R2 amino-acid building blocks | R2 functional identity is established; D6 protein synthesis requires compatible inputs | D5-to-R2 product identity, chemistry, co-inputs and mapping are unresolved. Open. |
| D5 product → R4 lipid precursors | R4 functional identity is established; D6 lipid synthesis requires compatible inputs | D5-to-R4 product identity, chemistry, co-inputs and mapping are unresolved. Open. |
| D5 product → R6 usable carbohydrates | D1 provides one glucose-equivalent route to R6 | No D5-derived R6 route is approved; do not infer one from elemental carbon. Open and not required if the existing D1 route suffices for a given profile. |
| D5 product → R9 information-material precursors | R9 functional identity is established; D6 carrier-material synthesis is a separate target | D5-to-R9 product identity and mapping are unresolved. Open. |
| Environmental water → R1 | R1 is the organism-owned functional water pool; environmental water remains a distinct environmental material, and D4 v1 does not establish this exchange | No approved initial-profile exchange contract yet. AUD-122 proposes a supporting bidirectional passive membrane-exchange operation and the environment/R1 ownership boundary; user approval is pending. Do not treat environmental water as already intracellular. |
| D5 unmapped outputs | AUD-101 requires explicit identity and accounting for unmapped outputs | Abstract disposition contract exists; actual output identities and destinations remain route-specific and unresolved. |

This matrix does not imply that every D5 family must produce every R-pool. It identifies source/product interfaces requiring resolution for the selected profile. D6 may use compatible material declared in the founder state or supplied by another explicitly valid route; that does not close an unpopulated D5 mapping.

### 13.21.8 G3 acceptance cases (specified, not executed)

- **G3-01:** Environmental source records distinguish abiotic origin from prohibited external/pre-existing biological biomass and waste.
- **G3-02:** Source identity, full composition, basis, phase/form, location, availability and uncertainty are representable.
- **G3-03:** Unknown source composition/accessibility is not treated as zero or usable.
- **G3-04:** D4 transfers whole source material and all represented co-constituents into one acquired-material inventory.
- **G3-05:** D4 does not fractionate/convert material or directly credit R1–R10.
- **G3-06:** D4 source debit and acquired-inventory credit are atomic, provenance-bearing and idempotent.
- **G3-07:** D5 declares every input/co-input and full represented composition on a common basis.
- **G3-08:** N/P/S processing families do not create shadow spendable inventories or ignore non-target constituents.
- **G3-09:** Consumed versus reusable catalysts/cofactors/templates and any regeneration are explicitly represented.
- **G3-10:** Every D5 product, coproduct, intermediate, retained/unprocessed input, recoverable, residual and release has a disposition.
- **G3-11:** D5 constituent balances reconcile across all inputs and outputs/retained material.
- **G3-12:** R1–R10 credits require explicit compatible functional identity/form mapping, not elemental presence alone.
- **G3-13:** D5→D6 handoff is conditional on target compatibility and all required co-inputs.
- **G3-14:** Material and energy/ATP effects are separately accounted; unresolved coupling is not silently zero.
- **G3-15:** Failed/incomplete D5 operations produce no partial authoritative effect unless a valid intermediate is independently declared and committed.
- **G3-16:** D8–D10 remain coordinators; underlying D4/D5/D6 operations own their respective ledger effects.
- **G3-17:** Profile and heritable variation can alter source preferences, acquisition/processing machinery, routes, selectivity, capacities and regulation without mutating accounting invariants.
- **G3-18:** Bootstrap, maintenance and replacement dependencies for acquisition/processing machinery are explicit or visibly unresolved.

**Final status:** G3 abstract contract, source-to-product accounting boundaries and initial-profile coverage gaps specified and reconciled. No actual source catalogue, bioavailability, chemistry, D5 recipes, R-pool product mapping, D6 precursor list, energy yield/cost, kinetics, capacity or machinery graph has been approved. The current D4/D5 contracts also do not establish how environmental water enters or is represented in R1; this is an explicit profile-coverage question, not an assumed zero or an invented water-uptake route. G3-01–G3-18 are specification cases only, not executed. G2 profile-specific graph population, G4 recipe/structure closure, G5 energy closure, G6 lifecycle closure and G7 executable validation remain open. No implementation, tests, CI, simulation or empirical conservation proof is claimed; Step 0.1 remains in progress.


## 13.22 AUD-108 — G4 D6/D7 recipe-to-structure closure audit

**Status:** Cross-definition interfaces reconciled; target recipes, physical realizers and quantitative closure remain open. **Date:** 2026-12-03. **Authority:** AUD-108. **Scope:** Trace each D6 functional-material target to its valid downstream consumer or structure, identify missing precursor/co-input and machinery edges, and verify that D6 synthesis, D7 incorporation, structure ownership and D8–D10 coordination remain distinct.

### 13.22.1 Controlling interpretation

G4 applies the existing D6 contract in §13.16, D7 contract in §13.17, G2 capability/realizer model in §13.20, G3 source/acquisition/processing boundary in §13.21 and AUD-089 atomic transaction contract. It does not define new chemistry, recipes, structures, transformations or universal viability requirements.

D6 produces an organism-owned functional-material product. D7 consumes compatible available material and changes its ownership from a free inventory to a structure-owned composition while establishing organization. A D6 product is not a completed structure; a D7 structure cannot contain material that has not been made available through an authorized source. Each synthesis and assembly request remains a distinct atomic transaction. D8–D10 may coordinate these requests but never own the material/energy ledgers.

### 13.22.2 D6 target-to-downstream-use crosswalk

| D6 target | D6 output boundary | Downstream relationship | G4 closure |
|---|---|---|---|
| R2 → R3 functional protein material | R3 free functional-material inventory, after complete recipe and constituent/energy accounting | Compatible R3 components may enter explicitly identified D7 internal machinery/assemblies; any membrane-associated protein component must be an explicitly compatible R3 material and separately assembled/incorporated | Conditional interface exists; exact R2 forms, additional inputs, protein identities/classes, machinery, assembly component sets and energy remain open |
| R4 → R5 functional lipid material | R5 free functional-material inventory, with required lipid-class distinctions preserved | Compatible R4/R5 inputs may enter D7 selective membrane construction under its target-specific rule | Conditional interface exists; lipid classes, co-inputs, membrane-compatible composition, assembly machinery/topology and energy remain open |
| R9 → R10 physical information-bearing carrier | R10 physical carrier inventory, not information payload | D9 copying/allocation workflow; not a D7 membrane, support-layer or internal-machinery target by default | D6 carrier and D9 payload/carrier separation coherent; carrier recipe, copy compatibility, allocation and copying machinery/energy remain open |
| R6 → R7 storage carbohydrate | R7 free storage-material inventory | Storage/retention use; no automatic D7 structure incorporation and no implied R7→R6 mobilization | Optional target; storage identity, recipe, capacity and any later mobilization route remain open |
| R6 → R8 structural carbohydrate | R8 free functional-material inventory | Compatible R8 may be incorporated by D7 into the distinct external support layer | Conditional interface exists; R6 source availability, recipe/co-inputs, R8 compatibility, anchoring/crosslinking/co-materials, assembly machinery and energy remain open |

The table is a typed handoff map, not proof that the upstream material is available in a given profile. G3's unresolved D4/D5 routes and R1 water acquisition remain open where a selected recipe needs those inputs. D6 may use a compatible founder-declared time-zero inventory under G1 or another explicitly authorized route; this does not close an unpopulated environmental or D5 supply path for descendants.

### 13.22.3 D7 target recipe closure

**Selective membrane.** The target may consume only explicitly compatible R4/R5 material classes plus declared co-inputs and assembly participants. If a protein component is required, it is a compatible R3 protein material—not an R5 lipid material—and its synthesis is a separate D6 transaction. The D7 rule must declare the required component set, material compatibility, orientation/topology/continuity, interfaces, location, machinery and functional completion predicate. The correction from “R5 protein components” to “R3 protein components” resolves a terminology/type mismatch in the prior D7 wording; it does not assert that every membrane requires an R3 component.

**External support layer.** The target may consume compatible R8 plus any explicitly required co-materials, crosslinking/anchoring participants and assembly machinery. The support layer remains distinct from the selective membrane. Its coverage, continuity, geometry, attachment and mechanical/barrier functions require target-specific validated predicates. R8 synthesis by D6 does not itself create this layer.

**Internal machinery/assemblies.** Each target is a named assembly with a declared component/subunit set and interfaces. R2 may be a direct assembly input only when that target rule explicitly permits it; R3 may be used where the target requires synthesized functional protein material. Neither resource class alone proves a complete machine. Folding, activation, localization, cofactors, scaffolds and additional components are included only where the target rule establishes them.

### 13.22.4 Cross-system dependency and ownership findings

1. **Precursor closure:** D6 headline mappings (R2/R4/R9/R6) do not establish complete recipes. Every consumed constituent, co-input, catalyst/cofactor role, coproduct and retained/residual output must be specified. G3 source-to-product gaps remain unresolved; no D5-to-R2/R4/R9 mapping is inferred.
2. **R1 water:** D6's shared contract explicitly permits water or other co-inputs where a target recipe requires them, but no target-specific water requirement or R1 acquisition/availability route is established. A recipe must declare R1 only when supported; if required, its source, ownership, quantity and supply path must be resolved. No universal water debit is assumed.
3. **Machinery closure:** Every D6 synthesis and D7 assembly capability must map through G2 to one or more physical realizers, with their material, energy, environment, construction, maintenance and replacement dependencies. A capability label alone cannot make a process executable. Founder-initialized machinery may satisfy time-zero prerequisites under G1; post-initialization construction and replacement require ordinary operations and transactions.
4. **D6/D7 ownership:** D6 credits a free functional-material inventory. D7 debits the free inventory and credits structure-owned composition in the same atomic commit. The same quantity cannot remain spendable or be credited twice. D7 cannot synthesize missing material as a side effect.
5. **Energy:** Both stages declare target-specific energy/ATP requirements and any dissipation/energy-bearing outputs. Shared energy ledger effects commit atomically with the material effects. Unresolved required coupling blocks quantitative execution; no blanket zero cost or assumed universal ATP cost is introduced.
6. **Structure function:** Material presence is insufficient. D7 capability/function is derived only from compatible composition, complete required components, achieved organization, condition and target-specific completion predicates.
7. **Process boundaries:** D8 may coordinate maintenance/repair/replacement/turnover; D9 coordinates copying, carrier allocation and candidate establishment; D10 evaluates committed net functioning structural growth. None directly performs D6/D7 ledger effects or bypasses the atomic operations.
8. **Evolution:** Target repertoire, precursor alternatives, component sets, compatibility, ratios, topology, geometry, interfaces, assembly machinery, regulatory control, capacity and energy coupling may vary heritably where biologically valid. Conservation, provenance, ownership, idempotency and atomicity remain invariant.

### 13.22.5 G4 closure register

| Closure item | Status | Required evidence to close |
|---|---|---|
| D6-to-D7 target identity and ownership boundary | **Specified** | Existing D6/D7 contracts; no further category/definition change required |
| R3-to-internal-machinery interface | **Conditional** | Named target component sets, compatible R3 identities and any permitted R2 alternatives |
| R5-to-membrane interface | **Conditional** | Compatible lipid classes, complete membrane recipe and validated organization/function predicates |
| R8-to-support-layer interface | **Conditional** | Compatible R8 identity, co-materials/anchoring and validated support-layer predicates |
| R10-to-D9 carrier interface | **Conditional** | Carrier compatibility, allocation/copy workflow and separate payload/material accounting |
| R7 storage use | **Optional** | Configured storage recipe, capacity and lifecycle treatment if required by profile |
| D6 precursor/source recipes | **Open** | Source-specific precursor identities/forms, all co-inputs, complete constituent balances and product mappings |
| R1 water supply | **Open where required** | Explicit target recipe need plus source/ownership/availability/acquisition contract |
| D6/D7 machinery and bootstrap edges | **Open** | G2 physical realizers, prerequisites, founder availability or valid construction/maintenance routes |
| D6/D7 energy closure | **Open** | Target-specific energy sources, coupling, ATP effects, dissipation and reserve feasibility |
| Quantitative material/structure conservation | **Open** | Complete compositions, common bases, coefficients and all output dispositions |

### 13.22.6 G4 acceptance cases (specified, not executed)

- **G4-01:** Every D6 target has a distinct product identity and destination; target labels are not treated as complete recipes.
- **G4-02:** Every D6 recipe identifies all consumed inputs, co-inputs, reusable participants, machinery, conditions and energy requirements.
- **G4-03:** Every represented constituent is accounted across target product, coproducts, retained inputs, residuals and releases.
- **G4-04:** D6 product credit enters the correct free functional-material inventory and does not create structure-owned composition.
- **G4-05:** D7 consumes only available, compatible materials and declares every required component and co-input.
- **G4-06:** A membrane protein requirement, if present, is typed as compatible R3 protein material; R5 remains lipid material.
- **G4-07:** Membrane, external support and internal machinery remain distinct target structures with target-specific completion predicates.
- **G4-08:** D7 cannot infer missing components, synthesis, folding, localization, energy or function.
- **G4-09:** D7 incorporation atomically debits free material and credits structure-owned composition without duplicate ownership.
- **G4-10:** R10 physical carrier remains distinct from D9 information payload and is not misrouted into D7 structural targets by default.
- **G4-11:** R7 storage remains distinct from R8 structural material; no unconfigured R7 mobilization or structural use is assumed.
- **G4-12:** R1 water is included only where a configured recipe requires it; if required, its source and ownership route are explicit.
- **G4-13:** Every required synthesis/assembly capability maps to physical realizers and typed dependencies under G2.
- **G4-14:** Founder time-zero machinery may satisfy initial prerequisites, but descendants and all runtime construction/replacement follow normal transactions.
- **G4-15:** Material and energy effects for each D6/D7 operation commit atomically under AUD-089; unresolved required energy coupling blocks quantitative execution.
- **G4-16:** D8–D10 remain process coordinators and cannot directly mutate D6/D7 material or energy ledgers.
- **G4-17:** Heritable target/recipe/assembly variation remains possible without mutating accounting and transaction invariants.
- **G4-18:** No recipe, structure, capability, conservation proof or executable route is declared closed without profile-specific supporting evidence.

**Final status:** G4's D6/D7 interfaces and material-ownership transitions are abstractly coherent after correcting the membrane protein material type from R5 to R3. No internal contradiction remains in the declared target handoffs. The connected recipe, machinery, water/co-input, energy and quantitative conservation proofs are not closed. G4-01–G4-18 are specification cases only, not executed. No chemistry, coefficients, ATP values, kinetics, capacities, molecular structures, implementation or empirical viability is claimed. G5 energy closure and the remaining profile-specific G2/G3/G6 edges remain open; Step 0.1 remains in progress.


## 13.23 AUD-109 — G5 whole-system energy-source, ATP-coupling and reserve-closure audit

**Status:** Energy-accounting boundaries and route-coverage contract specified; profile-specific sources, coupling, reserve values and quantitative total-energy closure remain open. **Date:** 2026-12-03. **Scope:** Reconcile energy across all enabled initial-profile operations and process workloads without creating a second spendable currency, double-counting substrate energy, inventing ATP costs/yields or treating unresolved coupling as zero.

### 13.23.1 Governing energy-state boundaries

G5 applies approved EVO-ENER-001 and the ATP/energy rules in the Transformation-Category and R1–R10 Relationship and Equation Audit §5, together with AUD-089, AUD-104 and G1–G4.

1. **ATP (E) is the single intracellular spendable energy currency** at the current MVS abstraction. It is separate from R1–R10 and has one authoritative organism-owned reserve/ledger. ATP is not an R-pool, material precursor pool, environmental resource pool or process-owned balance.
2. **Substrate chemical energy is not a second ATP-like inventory.** A material can participate in an energy-yielding transformation, but its material identity, quantity, composition and ownership are accounted once in the material ledger. Any energy conversion associated with its transformation is declared as part of that same operation; the same substrate quantity is not separately debited again from a shadow energy-source inventory.
3. **Other energetic state is profile-optional and typed.** A profile may explicitly model a physical energy store, electrochemical/mechanical potential, gradient or external energy flux when scientifically justified and needed for the selected abstraction. Such a state is not automatically a fungible spendable currency. Its identity, units, location, capacity, direction, conversion mechanism and relationship to ATP/work must be explicit. It cannot duplicate ATP or the chemical energy already represented by material state.
4. **Joule-valued energy, if modeled, is distinct from ATP units.** A process-specific joule interface must define its conversion/coupling to ATP or other state and avoid counting the same transfer twice. ATP bookkeeping alone is not a claim of total thermodynamic conservation; conversely, an optional joule annotation cannot be used to debit ATP a second time.
5. **Energy source, energy carrier and energy-consuming operation are distinct roles.** A source/flux (for example, a profile-justified light or chemical energy source) is not ATP until a configured conversion route produces ATP. A material's presence, a favorable gradient or a declared capability does not by itself credit ATP.
6. **Unknown is not zero.** An unresolved energy effect remains unresolved. A route with a required but unresolved coupling is not quantitatively executable. A route may be declared ATP-neutral only where its approved definition explicitly establishes that fact; D1's selected passive uptake is the current explicit example.

### 13.23.2 Minimum energy contract for every enabled atomic operation

Every enabled operation that consumes, produces, transfers, stores, dissipates or depends on energy must declare, at the abstraction appropriate to its evidence: energy role; authoritative source/destination state and ownership/location; energy input/output identities, quantities and units where quantitative; ATP debit/credit and coupling basis; external energy flux, material-associated energy conversion, gradient/store change, useful work or dissipation/heat disposition where represented; required machinery/physical realizers, capabilities, conditions, rate/capacity and coupling bounds where established; reserve floor/headroom and competition constraints; provenance, rule/version, source transaction references and uncertainty status.

For each operation, all material debits/credits, ATP changes, explicitly modeled energetic-state changes and associated ownership/provenance effects commit atomically under AUD-089. The same energy transfer is recorded once. A failed, rejected or deferred request has no authoritative energy effect. No generic engine ATP surcharge or free energy credit is permitted unless a separately approved, explicit mechanism defines it.

### 13.23.3 Energy balance and abstraction levels

**ATP ledger balance.** For organism ATP reserve A:

`A_after = A_before + Σ(ATP credits) − Σ(ATP debits)`

The sum covers only committed operation-level effects. Each configured operation's ATP effect is charged once. For the current approved D2 strict-homolactic v1 abstraction, the net credit is **+2 abstract ATP per glucose-equivalent reacted**. For the selected D1 passive uptake route, ATP delta is **exactly zero**. These are definition-specific results, not universal category-level rates or costs.

**Total-energy balance when quantitatively represented.** A profile that claims quantitative energy conservation must define a common energy unit/basis and account for all modeled energy crossing its boundary and all represented energy states, including ATP, other explicit stores/potentials, material-associated chemical energy where characterized, exported energy and dissipation/heat. Each transfer/conversion appears once. A material that is both substrate and energy donor remains one material debit with its energy conversion coupled to that transaction; it is not duplicated as a second source debit. Any ATP energy content included in a total-energy sum must not also be counted as an independent external output.

**Current abstraction limit.** The current R1–R10 functional labels and abstract D2 net result do not supply molecular thermodynamic properties, redox potentials, enthalpies/free energies, proton/electrochemical gradients, light absorption efficiencies or heat quantities. Therefore the model can enforce explicit ATP ledger effects and unresolved-coupling blocks now, but it cannot yet claim a complete quantitative first-law/thermodynamic proof. No numerical joule conversion, efficiency, heat value or universal ATP cost is introduced by G5.

### 13.23.4 ATP reserve, feasibility and bootstrap

- ATP is nonnegative and bounded by configured reserve capacity where defined. An operation may not spend below the required minimum reserve or exceed capacity. The profile must distinguish absolute zero, a protected reserve floor, an operating threshold and maximum storage capacity; none is assigned a numerical value here.
- A configured operation may use ATP generated within the same atomic transaction only where its definition explicitly establishes the coupled sequence and net result. The engine must not assume speculative future ATP generation, another transaction's uncommitted credit or a process-wide credit.
- Competing requests arbitrate against the same authoritative ATP state. Accepted commits cannot overdraw the reserve through concurrency, retries or duplicated process requests.
- A process may be energetically feasible in isolation but unavailable at a particular time because ATP is reserved/committed elsewhere, its source is inaccessible, its conversion machinery is absent, or a required gradient/condition is outside its valid range.
- G1 declares the founder's time-zero ATP reserve and any other explicitly modeled energy state as initial conditions with provenance. This is permitted founder seed state, not a runtime energy-generation event or conservation exemption. Descendants receive no founder exemption.
- G2 maps energy-acquisition, conversion and allocation capabilities to physical realizers and their material/energy/environment/construction/maintenance dependencies. A capability label alone does not generate ATP or provide an energy source.
- Bootstrap requires at least one configured first action that can execute from the declared initial state. D2's positive net ATP yield does not prove that D2 can start: its substrate, functional machinery, conditions and any required initial ATP/energy prerequisites must already be available. A profile with no feasible first action must be marked not yet viable/nonviable as appropriate, not allowed to execute using negative ATP or a hidden bootstrap credit.

### 13.23.5 Initial-profile operation and process energy crosswalk

| Definition/workload | Established energy effect | G5 closure status and required evidence |
|---|---|---|
| D1 — selective passive glucose uptake | ATP delta exactly 0 for the selected passive route | **Specified at abstract level.** Passive route source gradient/accessibility and transport capability remain G2/profile conditions; zero ATP does not mean zero physical prerequisites or universal zero energy for all uptake variants |
| D2 — strict homolactic fermentation v1 | Net +2 abstract ATP per glucose-equivalent reacted | **Approved abstract ATP result; total-energy closure open.** Material/product composition, chemical energy change, thermodynamic basis, executable rate/capacity and initial ability to execute remain unresolved; no extra ATP generation or generic overhead |
| D3 — lactate release/export | ATP coupling unresolved | **Open.** Transport strategy, gradient/conditions and any ATP coupling must be specified; neither zero nor a cost may be assumed |
| D4 — whole-source acquisition | Route-specific; unresolved | **Open.** Passive and energy-coupled acquisition variants remain possible; each selected route declares coupling and any gradient/transport prerequisites |
| D5 — constituent processing | Route-specific; unresolved | **Open.** Every configured route declares energy source/coupling, ATP effects, machinery, outputs and any represented dissipation |
| D6 — functional-material synthesis | Target/recipe-specific; unresolved | **Open.** Each R3/R5/R10/R7/R8 target declares energy and ATP coupling, co-inputs, machinery and dissipation; no universal cost |
| D7 — structural assembly | Target-specific; unresolved | **Open.** Membrane, external support and internal machinery assembly each declare energy requirements and any ATP coupling; no universal cost |
| D8 — maintenance/repair/turnover coordination | No process-level ATP debit/credit | **Underlying operations open.** Every maintenance, repair, replacement, dismantling, deconstruction/recovery and loss/degradation operation declares its own energy effects; D8 does not own an energy ledger |
| D9 — information copying/inheritance/offspring establishment coordination | No process-level ATP debit/credit | **Underlying operations open.** Template copying, carrier synthesis, allocation/transfer, candidate construction and establishment each declare material and energy needs; R10 carrier synthesis is not payload copying and cannot be charged twice |
| D10 — conditional growth coordination | No process-level ATP debit/credit | **Underlying operations open.** D5–D7 or other configured operations carry their own ATP effects; D10 reads committed results and does not directly debit ATP |
| Supporting atomic operations (template copy, deconstruction/recovery, loss/degradation) | Route-specific; unresolved | **Open.** Each canonical operation needs its own energy interface and coupling; no generic cost is inferred from its process owner |

This crosswalk does not prescribe an energy source for the initial profile. Environmental source types, source availability, conversion chemistry and energy machinery must be selected with scientific support and reconciled with EVO-MAT-002 and G2/G3. No external biological biomass, detritus or waste may be smuggled in as an energy source.

### 13.23.6 Evolvability and invariant accounting

Heritable configuration may vary energy-source access, transport/capture mechanisms, conversion pathways, coupling architecture, ATP yield/cost, reserve capacity, protected reserve threshold, allocation priorities, regulation, operating range and energetic efficiency where biologically supported. These are candidate mutable dimensions, not universal independent genes or permission to create energy. The system must distinguish heritable rule changes from current ATP reserve state and from physical realization. Mutations may alter routes and parameters but cannot waive material/energy conservation, source provenance, single ownership, unit consistency, atomic commit, idempotency or reserve feasibility. Derived capacity should be preferred where it can be computed from explicit machinery/kinetics rather than duplicated as an opaque maximum.

### 13.23.7 G5 closure register

| Closure item | Status | Evidence required |
|---|---|---|
| ATP as the single intracellular spendable currency E | **Established boundary** | EVO-ENER-001 and §5 of the R1–R10 relationship/equation audit |
| No duplicate substrate-energy inventory | **Established boundary** | Material debit remains authoritative; energy conversion is coupled to same operation |
| D1 selected passive-route ATP neutrality | **Specified** | D1 definition |
| D2 strict homolactic v1 net +2 abstract ATP/glucose-equivalent | **Specified** | D2 approved abstract equation |
| ATP effects for D3–D7 and supporting operations | **Open** | Definition/route-specific coupling evidence |
| D8–D10 process-level energy ownership | **Specified** | No direct process ledger; underlying operations own effects |
| Initial ATP reserve, floor, capacity and first-action feasibility | **Open** | Profile-specific G1 manifest and G2 bootstrap graph |
| Energy-source identity/accessibility/conversion machinery | **Open** | Profile-specific source and physical-realizer evidence |
| Joule/thermodynamic balance and dissipation | **Open** | Defined energy units, source/output states, material-associated energy and dissipation data |
| Cross-request ATP competition and atomicity | **Contract specified** | AUD-089 integration and G7 executable tests |
| Evolution of energy traits without accounting violations | **Contract specified** | Heritable configuration and invariant validation |

### 13.23.8 G5 acceptance cases (specified, not executed)

- **G5-01 — Single currency:** ATP/E is the only intracellular spendable energy currency unless a separately approved profile extension explicitly changes the architecture.
- **G5-02 — No shadow substrate-energy pool:** an energy-bearing material is debited once from its material inventory; associated energy conversion is coupled to the same operation.
- **G5-03 — D1 neutrality:** the approved selected passive D1 route changes ATP by exactly zero, without implying absence of physical gradient or capability prerequisites.
- **G5-04 — D2 result:** strict homolactic v1 credits exactly +2 abstract ATP per glucose-equivalent reacted; no generic surcharge or duplicate credit.
- **G5-05 — Unknown is not zero:** D3–D7 and supporting-operation energy effects remain unresolved until route-specific evidence is configured; unresolved required coupling blocks quantitative execution.
- **G5-06 — Process ownership:** D8–D10 never directly debit or credit ATP; each underlying atomic operation owns its own effect.
- **G5-07 — Atomic coupling:** material and ATP effects, plus any explicitly modeled energetic-state change, commit together under AUD-089 or have no authoritative effect.
- **G5-08 — Reserve floor:** no accepted transaction spends ATP below the profile's configured protected minimum.
- **G5-09 — Capacity:** no transaction or concurrent set of transactions credits ATP above the configured reserve capacity.
- **G5-10 — No speculative credit:** an operation cannot spend ATP expected from an uncommitted future operation or another request.
- **G5-11 — Concurrent arbitration:** simultaneous requests cannot overdraw or duplicate the authoritative ATP reserve.
- **G5-12 — Retry/idempotency:** retries and duplicate process requests cannot duplicate ATP credits/debits.
- **G5-13 — Source-to-ATP conversion:** external energy or a physical gradient cannot be credited as ATP without a configured conversion operation and available physical realizer.
- **G5-14 — Material/energy role separation:** a dual-role substrate has one material ownership path and one coupled energy-conversion record, not two independent source debits.
- **G5-15 — Dissipation:** when total-energy accounting is enabled, every represented conversion declares the modeled dissipation/heat or other energy disposition; omitted heat is not assumed zero.
- **G5-16 — Unit consistency:** ATP quantities and joule-valued energy cannot be added, compared or converted without an explicit compatible conversion rule and no-double-counting boundary.
- **G5-17 — Initial reserve:** G1 declares initial ATP/energy state and provenance; unknown is not zero and founder initialization is not a runtime generation transaction.
- **G5-18 — Bootstrap feasibility:** the first enabled operation can execute from declared initial material, ATP, machinery and conditions, or the profile is explicitly marked not yet viable/nonviable.
- **G5-19 — Energy machinery:** every configured energy capability maps to physical realizer(s) and typed G2 dependencies, including construction, maintenance and replacement.
- **G5-20 — Evolvability:** energy acquisition, conversion, coupling, reserve and regulation may vary heritably without bypassing conservation, provenance, atomicity, capacity or ownership invariants.

**Final audit disposition:** G5 resolves the abstract accounting boundaries and initial-profile energy-effect crosswalk without introducing a second spendable currency or new biological source assumptions. Only D1's selected passive-route ATP neutrality and D2's strict homolactic v1 net +2 abstract ATP/glucose-equivalent are currently specified. All other operation-specific energetic effects, source pathways, reserve values, machinery and total-energy/dissipation closure remain open. G5-01–G5-20 are specification cases only, not executed. No ATP costs/yields beyond the two approved cases, joule values, efficiencies, heat quantities, thermodynamic proof, implementation, tests or empirical viability are claimed. G2/G3/G4/G6 profile-specific closures and G7 executable validation remain open; Step 0.1 remains in progress.


## 13.24 AUD-110 — G6 lifecycle, structural loss, recovery and reproductive-failure closure audit

**Status:** Lifecycle state distinctions, operation ownership and failure-disposition contracts specified; profile-specific causal triggers, recovery routes, reproductive strategy and quantitative material/energy closure remain open. **Date:** 2026-12-03. **Scope:** Reconcile normal lifecycle, damage, repair, replacement, turnover, controlled dismantling, degradation, information copying, candidate construction/establishment, reproductive failure and parent/offspring ownership without hidden material creation, double ownership or rollback of valid prior commits.

### 13.24.1 Lifecycle state model: material, function, structure and ownership

The audit distinguishes four related but non-equivalent state dimensions:

1. **Physical material state:** material quantity, composition, location and current authoritative inventory/owner. Material may remain physically present after it ceases to perform a biological function.
2. **Functional status:** whether a material assembly or structure currently satisfies its configured functional predicates. A nonfunctional structure is not automatically absent, destroyed or converted back into free material.
3. **Structural organization:** structure-owned composition, component relationships, topology, location, condition and functional state. Loss of function, damage, disassembly and complete material disappearance are distinct events.
4. **Ownership/accounting state:** which authoritative inventory or structure owns each represented quantity. The same material cannot simultaneously be spendable in free inventory and incorporated into a structure, candidate or another organism.

A lifecycle event may change one or more dimensions, but every change must be explicit and transactionally accounted. Loss of function is not material recovery; damage is not necessarily total structural loss; deconstruction is not synonymous with degradation.

### 13.24.2 Damage, repair, replacement, dismantling and degradation

- **Damage/impairment** changes condition or functional predicates of an existing structure. It does not itself create free material or automatically debit/credit material inventories. A causal damage event and its effect must be represented; if damage physically removes or transforms material, that disposition requires its own accounted operation.
- **Repair** restores or improves an existing structure using explicitly available compatible material and required machinery/energy. Repair debits the free material actually incorporated and credits structure-owned composition/condition in the same atomic commit. It may reorganize existing structure-owned material if the operation explicitly models that reorganization. No material is created merely by changing a condition flag.
- **Replacement** is not a silent overwrite. The superseded component/structure must have an explicit disposition (remain present but inactive, be dismantled/recovered, be degraded/lost, or another configured outcome) and the new component must be separately assembled/incorporated from available material. If both transitions are one atomic operation, all material, ownership, structure and energy effects commit together; otherwise they are separately committed operations with intermediate state represented.
- **Controlled dismantling** is an intentional operation that removes structural organization and explicitly transfers actually recovered material to the appropriate authoritative inventory, while accounting for unrecovered fractions, coproducts, residuals, releases and energy. It is distinct from causal loss/degradation.
- **Deconstruction/recovery** (mvs.functional_structure.deconstruction_recovery) credits only quantities actually recovered and compatible with the destination inventory. It cannot restore original material by assumption, and cannot credit more than the structure-owned composition available for deconstruction.
- **Loss/degradation** (mvs.functional_structure.loss_degradation) records a causal loss of functioning structural status and declares the physical material disposition. Material may become nonfunctional, fragmented, transformed, released, inaccessible, or remain as residual; only explicit recovered quantities are credited to an inventory. No universal recovery fraction or assumption that all degraded material disappears is allowed.
- **Causal trigger and disposition are required.** Each configured loss/degradation route identifies the cause/trigger, affected structure/material, transition in functional status, resulting physical material state and destination/disposition. A process coordinator cannot infer degradation merely because a structure is no longer useful.
- The three canonical operation identities remain distinct: assembly construction, deconstruction recovery and loss degradation. D8 coordinates their invocation but owns no material ledger and does not collapse them into one generic turnover operation.

### 13.24.3 Atomic material and energy disposition across lifecycle operations

Every lifecycle operation declares the target/owner, source structure or inventory, component identities and composition basis, actual quantities, condition/function transition, physical material outputs, destination ownership, energy/ATP coupling, machinery/capabilities, provenance and rule version.

For every represented constituent, all material must be accounted across:
- material retained in a still-existing structure;
- material incorporated in a repaired/replacement structure;
- material recovered to an authoritative free/acquired inventory;
- material transferred to another explicitly identified owner;
- transformed coproducts/intermediates/residuals;
- material released/exported;
- material rendered inaccessible or no longer tracked under a declared profile boundary/disposition.

The final category is not permission to erase mass. If the selected model tracks the material or constituent, its destination/state must be represented; if it is outside the modeled boundary or resolution, the profile must state that abstraction explicitly and avoid claiming quantitative conservation beyond it.

All material, structure/functional-state, ownership, ATP and explicitly modeled energy effects for one atomic operation commit together under AUD-089. An incomplete or invalid proposal has no partial authoritative effect unless a separately defined valid intermediate operation is independently committed. A process composed of multiple atomic operations may have earlier committed steps even when a later step fails.

### 13.24.4 Process interruption, retries and recovery

D8–D10 are process coordinators, not process-wide atomic transactions or ledger owners. A process execution records its own request identity, state, invoked operation executions, dependencies, outcomes and committed transaction references.

- A process may be pending, executing, completed, failed, interrupted, deferred or otherwise terminal only according to explicit lifecycle status definitions; process status never substitutes for the state of its underlying operations.
- Every underlying operation has its own request/execution identity and AUD-089 transaction/commit outcome.
- A later failure does not roll back earlier valid commits. Already committed material, energy, structural or ownership changes remain authoritative.
- Uncommitted/rejected/failed atomic proposals produce no authoritative debit, credit or state transition. Any reservation/temporary claim, if supported, must be separately typed, bounded, non-spendable and safely released/expired without being mistaken for a committed debit or ownership transfer.
- Recovery after interruption resumes from actual committed state and idempotency identities. It must not replay already committed effects, double-spend resources, duplicate offspring, duplicate copied payloads or silently reconstruct a process's intended end state.
- If a process stops after partial progress, the resulting intermediate biological state must be represented honestly. Subsequent repair, cleanup, recovery or continuation uses new valid operations; no hidden process-wide rollback or free cleanup is assumed.
- Failure handling itself may require energy/material. Such costs are route-specific and unresolved unless explicitly defined; no generic free failure-recovery mechanism is assumed.

### 13.24.5 Information copying, carrier allocation and candidate lifecycle

D9's reproductive/information workflow preserves the established separation among information payload, physical R10 carrier, material/energy resources, candidate construction and establishment.

1. **Template/payload copying** (mvs.heritable_state.template_copy) creates a candidate information payload according to the configured copying/variation rule. It does not synthesize a physical carrier, allocate material, or automatically establish an organism.
2. **Carrier synthesis** is a separate D6 R9→R10 operation with its own precursor, energy, machinery and material accounting. The carrier is physical material and cannot be created by payload copying.
3. **Carrier allocation/transfer** is separately accounted. A carrier and payload cannot be simultaneously owned by parent and candidate unless the model explicitly defines a shared/read-only information relationship distinct from exclusive physical material ownership.
4. **Candidate construction** combines explicitly allocated information, carrier, structures, materials, energy and required capabilities according to the configured reproductive strategy. No candidate component is conjured from the fact that copying occurred.
5. **Candidate viability/establishment** is evaluated from committed candidate state against explicit profile criteria. Evaluation alone does not create missing material, repair structures, generate ATP or register a viable organism.
6. **Establishment/registration** changes candidate lifecycle and ownership/identity state only under an explicit transition contract. Candidate construction, candidate evaluation and established-organism registration are not interchangeable.
7. **Candidate failure** does not automatically erase or return allocated resources. Each material, carrier, structure, information payload and energy state receives an explicit disposition: retained in candidate, transferred/recovered, degraded/released, retained by parent under a defined sharing rule, or otherwise represented. Only actually recovered material is credited. Information-copy failure does not automatically imply physical carrier loss, and carrier loss does not automatically erase payload if separately represented.
8. **Parent outcome** is reproductive-strategy-specific. Parent persistence, division, budding, fission, senescence or death must not be universally inferred from candidate establishment. The configured strategy explicitly declares whether parent material/structures remain, are partitioned, are transferred, or undergo a separate loss/degradation route.
9. **No duplicate ownership:** material and physical carriers are assigned to one authoritative owner/location at a time. Information payload may be shared/copied only under explicit semantics; copying creates a distinct payload instance rather than an unexplained second owner of the same mutable instance.
10. **Descendant accounting:** after the founder's G1 time-zero initialization, every descendant's construction, material acquisition, energy provision, structure assembly, information copying, transfer and establishment follows ordinary operations and AUD-089. The founder seed allowance is not inherited as a runtime exception.

### 13.24.6 Lifecycle and failure crosswalk for D8–D10

| Process | Coordinated lifecycle work | Ownership and closure requirement |
|---|---|---|
| D8 — maintenance/repair/turnover | condition monitoring; damage response; repair; component/structure replacement; controlled dismantling; deconstruction/recovery; causal loss/degradation | Every material/structure/energy transition belongs to its underlying atomic operation. Distinguish intentional dismantling from loss/degradation and repair from replacement. |
| D9 — information copying and candidate establishment | payload copying/variation; R10 carrier synthesis and allocation; candidate construction; candidate evaluation; establishment; failure disposition | Keep payload/carrier/material/energy distinct; explicit candidate ownership and parent outcome; failed candidate resources are not automatically recovered or erased. |
| D10 — net functioning growth | read committed structural additions and losses; evaluate net structural growth under configured criteria | No direct ledger mutation. Count only committed, valid net functioning structural changes; do not count free material accumulation, D6 synthesis alone, incomplete D7 assembly, repair/replacement as net growth, or offspring construction by default. |

D10 growth accounting must not count a damaged but still-present structure as physically absent unless configured structural predicates say so. It must also not count a nonfunctional structure as recovered free material. The selected growth metric must distinguish physical structure amount, functioning capacity and ownership scope (individual versus lineage) rather than conflating them.

### 13.24.7 Evolvability and lifecycle invariants

Heritable configuration may vary repair strategy, component redundancy, turnover triggers, recovery pathways, degradation susceptibility, material recycling, reproductive strategy, candidate acceptance criteria, parent/offspring partition, persistence and lifecycle timing where biologically justified. These are mutable traits/strategies, not permissions to bypass state accounting. The system must preserve constituent balance at selected model resolution; ATP/energy accounting; source provenance; one authoritative material owner; distinct payload and carrier semantics; explicit causal loss; operation idempotency; atomic commits; and no rollback of prior commits. Alternative routes and redundancy are allowed and should not be collapsed into one hard-coded universal life cycle.

### 13.24.8 G6 closure register

| Closure item | Status | Evidence required |
|---|---|---|
| Material vs function vs structure vs ownership distinctions | **Specified** | Typed lifecycle state and ownership model |
| Damage vs loss vs dismantling vs deconstruction | **Specified** | Distinct causal and intentional operation contracts |
| Repair and replacement disposition | **Specified abstractly** | Target-specific material/structure/energy transitions |
| Recovery only of actually recovered compatible material | **Specified** | Deconstruction/recovery accounting and constituent balance |
| Causal loss trigger and physical disposition | **Open** | Profile-specific damage/degradation causes and route evidence |
| Complete lifecycle material/energy balances | **Open** | Route-specific constituents, residuals, releases and energy coupling |
| D8 underlying maintenance/turnover machinery | **Open** | G2 capability/realizer and construction/maintenance dependencies |
| D9 candidate/parent/offspring strategy | **Open** | Profile-specific reproductive strategy and ownership/partition rules |
| Candidate failure disposition | **Contract specified** | Strategy-specific material, carrier, information and energy outcomes |
| D10 growth metric and scope | **Open** | Profile-specific physical/function metric and individual/lineage scope |
| Process interruption/retry/idempotency | **Contract specified** | AUD-089 integration and G7 executable tests |
| Lifecycle trait evolvability | **Contract specified** | Heritable strategy/configuration constrained by accounting invariants |

### 13.24.9 G6 acceptance cases (specified, not executed)

- **G6-01 — State separation:** physical material, functional status, structural organization and ownership are independently represented; changing one does not silently mutate the others.
- **G6-02 — Damage without free material:** damage/impairment alone does not credit material to an inventory.
- **G6-03 — Repair debit/credit:** repair consumes only available compatible material actually incorporated and updates structure-owned composition/condition atomically.
- **G6-04 — Replacement disposition:** superseded components receive an explicit disposition; new components require separately accounted material and assembly.
- **G6-05 — Dismantling distinction:** controlled dismantling is intentional and distinct from causal loss/degradation.
- **G6-06 — Recovery bound:** deconstruction/recovery cannot credit more material or constituents than the source structure owns and the operation actually recovers.
- **G6-07 — Degradation disposition:** loss/degradation declares causal trigger, functional transition and physical material disposition; no universal recovery fraction or disappearance.
- **G6-08 — No implicit recovery:** loss of function does not automatically return material to free inventory.
- **G6-09 — Constituent closure:** every represented constituent is assigned to retained structure, incorporated output, recovered inventory, coproduct/intermediate/residual, release/export or explicit model-boundary disposition.
- **G6-10 — Atomic lifecycle commit:** material, structure, ownership, ATP and explicitly modeled energy changes commit together or have no authoritative effect.
- **G6-11 — Prior commit persistence:** failure/interruption of a later process step does not roll back earlier valid atomic commits.
- **G6-12 — Idempotent resume:** retry/resume cannot duplicate a committed repair, recovery, degradation, copy, allocation or establishment effect.
- **G6-13 — No process ledger:** D8–D10 coordinate; underlying atomic operations own all material and energy effects.
- **G6-14 — Payload/carrier separation:** copying payload does not create R10; R10 synthesis and allocation remain separate operations.
- **G6-15 — Candidate stages:** copied payload, carrier allocation, candidate construction, evaluation and establishment remain distinguishable states/transitions.
- **G6-16 — Candidate failure:** failure assigns explicit dispositions to all candidate-owned material, structures, carrier, payload and energy; no automatic cleanup or recovery.
- **G6-17 — Parent strategy:** parent persistence, division/partition or death is defined by configured reproductive strategy, not universally inferred.
- **G6-18 — Exclusive physical ownership:** material and physical carriers cannot be simultaneously spendable/owned by multiple organisms or inventories.
- **G6-19 — Information instance semantics:** copying creates a distinct payload instance; shared/read-only references are explicitly typed and do not duplicate mutable ownership.
- **G6-20 — Descendant rules:** all post-founder construction, reproduction and lifecycle transitions use ordinary operations; no inherited founder exception.
- **G6-21 — D10 growth validity:** only committed valid net functioning structural changes count; free material, incomplete assemblies, repair/replacement and offspring are not automatically growth.
- **G6-22 — Growth scope:** the profile explicitly distinguishes individual structural growth from lineage/population growth.
- **G6-23 — Evolutionary alternatives:** alternate repair, recovery, redundancy and reproductive strategies can be configured without bypassing invariant accounting.

**Final audit disposition:** G6 defines a coherent abstract lifecycle/failure contract and closes semantic ambiguities among damage, functional loss, dismantling, recovery, repair, replacement, candidate construction, establishment and parent/offspring ownership. It does not establish profile-specific causal loss triggers, actual recovery fractions, material/energy recipes, reproductive strategy, machinery, growth metrics or empirical viability. G6-01–G6-23 are specified, not executed. No universal life cycle, division strategy, cleanup, material recovery, ATP cost or implementation is assumed. G2/G3/G4/G5 profile-specific details and G7 executable validation remain open; Step 0.1 remains in progress.



## 13.25 AUD-111 — G1–G6 cross-gate reconciliation and minimum-profile readiness audit

**Status:** Abstract contracts reconciled; no direct contradiction found among the approved G1–G6 boundaries. The initial biological profile is not yet sufficiently populated for meaningful executable validation. **Date:** 2026-12-03. **Scope:** Reconcile the six prior closure gates, separate genuine dependencies from optional profile features, identify the minimum information needed for a coherent first executable profile, and prevent premature G7 testing.

### 13.25.1 Reconciliation method and status vocabulary

This audit treats the current Transformation Matrix Register §§13.19–13.24 and AUD-105–110 as the controlling abstract records. It distinguishes:

- **Abstract contract established:** ownership, operation boundary, invariants and required declarations are specified.
- **Profile selection missing:** the architecture permits a choice, but the initial profile has not selected it.
- **Scientific/empirical support missing:** a proposed profile-specific route or parameter still needs evidence and justification.
- **Implementation/schema mapping missing:** the biological rule may be conceptually specified, but its executable representation and validation mapping are not.
- **Conditional/optional:** required only if the profile enables the relevant pathway, lifecycle event or level of physical resolution.
- **Contradiction/deadlock:** two controlling requirements cannot both be satisfied, or every valid entry route is blocked. This status is not assigned merely because a dependency is unresolved.
- **Acceptance specified, not executed:** a test condition has been written but no executable result exists.

Unknown, absent, not modeled and zero remain distinct. A profile may intentionally omit a route; it may not silently treat an unresolved required input, output or energy effect as zero.

### 13.25.2 Cross-gate reconciliation matrix

| Gate | Abstract contract disposition | Profile-specific closure still required | Minimum-profile relevance |
|---|---|---|---|
| G1 — Initial state | Time-zero manifest, ownership domains, founder boundary and provenance rules established | Actual founder structures, condition, material inventories, payload/carrier, ATP/energy, capabilities, environment and enabled operations | Required. Founder may be fully formed; no pre-time-zero causal history is required. |
| G2 — Capabilities | Capability/realizer model, typed dependencies, alternatives and deadlock test established | Map each capability actually used by the profile to initial physical realizers or valid post-time-zero construction routes; include maintenance/replacement dependencies | Required for every enabled operation and claimed viable function. |
| G3 — Sources/products | Whole-source D4 acquisition, one acquired-material inventory, D5 constituent disposition and compatibility rules established | Select actual environmental sources/forms and D4/D5 routes only for material the profile must acquire/process; specify any product mappings used by enabled downstream routes | Conditional by material route. Founder-initialized stores can defer acquisition pathways, but cannot support indefinite replenishment without them. |
| G4 — Synthesis/assembly | D6 target boundaries and D7 structure ownership/assembly contracts established | Select target-specific D6 inputs/co-inputs and D7 assembly recipes, machinery and structural predicates for structures that must be built after time zero | Required for every runtime synthesis/assembly route. Preassembled founder structures may satisfy initial prerequisites. |
| G5 — Energy | ATP/E separation, atomic coupling, reserve and total-energy accounting boundaries established | Declare initial reserve/capacity and the energy effect/source for each enabled operation; establish feasibility of the first post-time-zero operation | Required. D1 neutrality and D2's +2 abstract yield do not establish bootstrap energy. |
| G6 — Lifecycle | Damage, repair, replacement, dismantling, degradation, recovery, candidate failure and process interruption boundaries established | Select which lifecycle events are enabled, their causal triggers and dispositions; select reproductive strategy and parent/offspring ownership if reproduction is enabled; define growth metric if D10 is enabled | Required for every lifecycle event the profile claims to simulate. D10 is optional; reproduction is required for an evolving lineage to produce descendants, but not to represent a lone founder at time zero. |

**Cross-gate finding:** No approved rule requires every possible D4/D5 source family, every D6 product, every D7 structure type, every energy store, or every lifecycle/reproductive strategy to be active in the first profile. The profile must be internally closed for the operations it enables, not universally complete.

### 13.25.3 Cross-gate invariants confirmed

1. **Founder initialization is not a runtime exception.** G1 may declare a fully formed founder and its complete time-zero state without a modeled prehistory. This does not introduce environmental biomass, a hidden inventory, backdated transactions or a conservation exemption. All post-initialization changes use ordinary operations and AUD-089.
2. **Capabilities are not free booleans.** A time-zero capability must have a declared physical realizer in the founder state. A capability acquired later must have a valid construction/activation route. A structure may be initialized as already assembled; this does not prove that the lineage can assemble another one.
3. **Material ownership remains exclusive.** Environmental source material, acquired material, free R1–R10 pools, structure-owned composition, candidate-owned material and physical R10 carriers are distinct authoritative domains. N/P/S remain composition metadata, not spendable subinventories.
4. **D4/D5 are not mandatory for every initial material.** A founder may begin with declared organism-owned materials. For runtime acquisition, D4 transfers whole source material and D5 processes it only where the selected source requires conversion. A D5-derived R6 route is not required merely because D6 consumes R6 if another valid configured source supplies R6.
5. **D6 and D7 remain separate.** Functional-material synthesis does not assemble a structure. D7 incorporation debits free material and credits structure-owned composition atomically. Founder-initialized structures do not establish runtime assembly capability.
6. **Water is a conditional dependency, not a universal inferred debit.** R1's identity as water is established, but its source/ownership route remains open. A configured recipe that requires water must declare its source, location and accounting. No water route is required solely by the label of an operation or by assumption.
7. **Energy is not inferred from material balance.** ATP/E is separate from R1–R10. Each enabled operation declares its energy effect. A profile may rely on a sufficiently declared founder reserve for its enabled initial actions, but it must not spend below its protected minimum or rely on speculative future ATP.
8. **Process coordination is not ledger ownership.** D8–D10 coordinate operation requests. Each underlying operation has its own identity, feasibility evaluation and atomic commit. A later process failure cannot roll back earlier committed work.
9. **Payload and carrier remain distinct.** D9 copying creates a new information payload; it does not synthesize or allocate a physical R10 carrier. Carrier, payload, candidate structures, materials and energy must each have explicit ownership and disposition.
10. **Optionality does not excuse an enabled feature's missing contract.** D10 growth may be disabled. R7 storage may be omitted. A particular D5 family may be absent. But if a profile enables a route, its prerequisites, outputs, energy and failure behavior must be sufficiently declared to execute it.

### 13.25.4 Genuine blockers versus deferred/optional work

**Blocks G7 for any claimed viable executable profile:**

- A concrete, versioned G1 manifest with no duplicated ownership and with unknown/not-present/not-modeled distinctions.
- G2 realizer/dependency closure for every capability used by the profile's enabled operations, including the founder's initial physical realizers.
- A declared first-action feasibility path: available inputs, machinery, environmental conditions and ATP/energy reserve for the first enabled post-time-zero transaction.
- Complete material and energy effects for every operation the profile enables. An unresolved required coupling is a blocker, not a zero.
- A declared lifecycle/failure disposition for every loss, repair, replacement, dismantling or candidate-failure event the profile enables.
- A versioned executable mapping of the selected rules and acceptance cases, followed by actual validation results. Specification-only cases are not test evidence.

**Blocks only the corresponding feature/pathway, not necessarily the entire first profile:**

- Specific N/P/S environmental source and D5 processing routes.
- D5-to-R2/R4/R6/R9 product mappings where no selected runtime path uses them.
- Particular D6 target recipes and D7 assembly recipes not used by the profile.
- R1/water acquisition, unless an enabled route requires water beyond declared founder-owned availability.
- D3 export, unless the profile enables D2 flux that requires product clearance to remain feasible; product retention/headroom may instead be explicitly bounded.
- Quantitative total-energy/thermodynamic closure, if the initial executable abstraction makes only narrower ATP/E claims. No total-energy conservation claim may then be made.
- Deconstruction/recovery yields and degradation pathways for event classes the profile does not enable. Any enabled loss event still requires an explicit causal trigger and disposition.
- D9 copying and reproduction until the profile enables descendant production. A profile that claims evolving reproduction must close the full candidate and parent/offspring pathway before that feature is validated.
- D10 growth metric and scope while D10 is disabled.

**Deferred research/calibration rather than abstract-architecture blockers:**

- Detailed kinetic laws, calibrated rates, capacities and environmental response parameters for operations not yet enabled.
- Alternative evolutionary mechanisms and pathway families beyond the selected initial phenotype.
- Additional energy stores, gradients and joule-valued total-energy modeling beyond the chosen profile resolution.
- Optional storage/mobilization routes such as R7→R6 unless a selected lifecycle strategy requires them.

### 13.25.5 Minimum coherent initial-profile boundary

The minimum profile is not a universal organism recipe. It is a *closed selection* of features from the existing architecture. It must declare:

1. **Founder state:** one fully formed, time-zero organism with explicit structures, condition, internal materials, information payload and physical carrier, ATP/energy state, machinery and capabilities. Pre-simulation origin is intentionally outside the modeled history.
2. **Environment:** spatial conditions and accessible abiotic sources actually used by enabled post-time-zero operations. No external biological biomass, detritus or waste is introduced contrary to EVO-MAT-002.
3. **Enabled operation set:** identify which fundamental and supporting operations may actually execute. A registered definition is not automatically enabled merely because it exists in the initial-profile catalogue.
4. **Capability closure:** every enabled operation's required capability maps to a founder-present realizer or a valid construction route. Founder-present machinery can support the initial phenotype without requiring its prehistory.
5. **Material closure:** every enabled operation has compatible, owned inputs and explicit outputs/dispositions. Environmental acquisition and processing routes are required only when the profile needs to replenish or convert those materials after time zero.
6. **Energy closure:** declare ATP reserve, capacity, protected minimum and route-specific effects for enabled operations. Demonstrate that the first enabled action can occur without borrowing from a future transaction.
7. **Lifecycle boundary:** identify which damage/loss/repair/turnover events are modeled, and give each enabled event a causal trigger and explicit disposition. If reproduction is enabled, close carrier/payload copying, candidate construction, viability, establishment, failure disposition and parent outcome.
8. **Validation boundary:** define the claims the profile is intended to support and test only those claims. A non-reproductive maintenance profile may validate baseline transactions but cannot claim a functioning evolving lineage. A reproductive profile must additionally close and test descendant production.

This allows a founder to start with a complete membrane, machinery, information system and reserve, while requiring every later replacement, expansion, acquisition, copying or descendant construction to be accounted through normal operations.

### 13.25.6 Recommended staged closure sequence

1. **Profile scope and life strategy:** select the intended first-profile scope and whether it must produce descendants in the first executable milestone. Keep D10 optional unless a specific growth behavior is required.
2. **Concrete founder manifest:** populate G1 from that scope, using the approved fully formed-founder boundary.
3. **Enabled capability graph:** populate G2 only for the selected phenotype and enabled operations; identify any true bootstrap deadlock rather than treating every cycle as fatal.
4. **Minimum material routes:** close G3 only for the environmental materials and processing routes the profile actually uses. Resolve water only where a selected recipe needs it.
5. **Selected synthesis/assembly routes:** close G4 for the structures and materials that must be created after time zero; founder-present structures may be initial conditions.
6. **First-action and ongoing energy:** close G5 for the enabled operations and reserve policy. Broader thermodynamic closure remains a separately stated modeling ambition.
7. **Enabled lifecycle and reproduction:** close G6 for selected loss/repair events and, if enabled, the reproductive strategy and candidate/parent outcomes.
8. **G7 validation:** translate the selected profile into executable schemas and tests; run acceptance cases and report actual pass/fail/blocked outcomes. Do not label specification cases as executed.

### 13.25.7 Decisions reserved for explicit user approval

The audit resolves the contract-level sequencing and optionality above. It does **not** silently select the biological profile. The consequential profile choices are:

- Whether the first executable milestone must already demonstrate reproduction/descendant production, or whether it may first validate a viable founder's baseline material, energy and maintenance transactions.
- The reference biological context/lineage (or explicitly synthetic but scientifically constrained phenotype) against which the initial phenotype and later kinetic/chemical choices will be justified.
- The initial reproductive strategy, if reproduction is in scope for that milestone.
- The scope of energy claims: ATP/E transaction feasibility only, or a broader quantitative total-energy/thermodynamic model.

These choices should be made before detailed recipes and numerical calibration, because they determine which routes are genuinely required. No exact source compounds, D5 recipes, D6/D7 stoichiometry, machinery identities, ATP costs/yields beyond already approved D1/D2 facts, kinetics or capacities are selected by AUD-111.

### 13.25.8 G1–G6 reconciliation acceptance cases (specified, not executed)

- **XG-01:** Founder initialization may declare complete biological structures and machinery without a pre-time-zero causal history or fabricated transactions.
- **XG-02:** Founder internal biological material is not represented as environmental biomass or detritus.
- **XG-03:** Every founder material quantity has exactly one authoritative owner/location.
- **XG-04:** Every enabled capability maps to a physical realizer or valid construction route.
- **XG-05:** An unresolved optional capability does not block an unrelated enabled route.
- **XG-06:** An unresolved required capability blocks the affected operation.
- **XG-07:** A D4 source acquisition transfers whole represented source material and co-constituents into the single acquired-material inventory.
- **XG-08:** D5-derived R6 is not required when a different explicitly valid configured source supplies the required R6.
- **XG-09:** R1/water is required only when an enabled route declares it as an input/co-input; its source and ownership are then explicit.
- **XG-10:** D6 synthesis and D7 assembly remain distinct, with no duplicate free/structure-owned material.
- **XG-11:** Founder-initialized structures satisfy time-zero state requirements but do not prove post-time-zero assembly capability.
- **XG-12:** Every enabled operation has explicit ATP/energy effects; unknown required coupling is not treated as zero.
- **XG-13:** The first enabled post-time-zero transaction is feasible from declared initial state without speculative future ATP.
- **XG-14:** D8–D10 coordinators do not mutate material/energy ledgers directly.
- **XG-15:** A later failed process step does not roll back earlier committed operations.
- **XG-16:** A disabled optional feature (including D10 growth or a selected storage route) is not treated as a missing mandatory pathway.
- **XG-17:** An enabled structural loss event has a causal trigger and complete represented material disposition.
- **XG-18:** An enabled reproductive strategy accounts for payload, carrier, candidate materials, candidate failure and parent outcome.
- **XG-19:** A profile without enabled reproduction makes no claim that it has demonstrated a reproducing/evolving lineage.
- **XG-20:** G7 reports actual execution status and does not relabel specified acceptance cases as passed tests.

**Final disposition:** AUD-111 finds the G1–G6 abstract contracts mutually coherent at their current declared boundaries. The main remaining gap is profile population and evidence, not a demonstrated architectural contradiction. The approved fully formed founder resolves the need to model prehistory but does not resolve post-time-zero capability, material, energy, lifecycle or reproduction routes. G7 is premature until a concrete enabled profile closes those dependencies. XG-01–XG-20 are specified, not executed. No implementation, tests, CI, simulation, quantitative conservation proof or empirical viability is claimed.



## 13.26 AUD-112 — Two-milestone executable organism and reproductive-lineage plan

**Status:** Development sequence approved; milestone contracts established; biological profile selection and implementation remain open. **Date:** 2026-12-03. **Authority:** User approval following AUD-111. **Scope:** Convert the G1–G6 reconciliation into staged executable deliverables with independent entry/exit criteria. This is a development and validation boundary, not a new biological mechanism.

### 13.26.1 Governing decision

Development proceeds in two milestones:

- **M1 — Baseline executable organism:** instantiate a fully formed founder at time zero and validate a coherent, explicitly enabled set of ordinary post-time-zero material, energy and baseline maintenance transactions.
- **M2 — Reproductive lineage:** extend the validated M1 organism with a selected reproductive strategy and validate the complete descendant-production lifecycle, including failure and parent/offspring outcomes.

M1 is not required to model the founder's pre-simulation origin. It is not a reproduction milestone and does not claim an evolving population. M2 is an extension of the M1 transaction and state contracts, not a parallel accounting system or an exemption from AUD-089.

### 13.26.2 Milestone 1 — Baseline executable organism

**Purpose:** Demonstrate that one fully initialized organism can enter the simulated world with an internally coherent state and execute its selected baseline operations without violating material ownership, constituent accounting, energy accounting, capability prerequisites, transaction atomicity or process coordination.

**Required scope:**

1. **G1 founder/environment manifest**
   - Versioned time-zero founder state, initialization event, provenance and environment.
   - Explicit structures and condition; internal material inventories and ownership; information payload and physical carrier; ATP/energy reserve; machinery and capabilities.
   - Explicit unknown/not-present/not-modeled/zero semantics.
   - No modeled prehistory is required. Founder internal biomass is not environmental biomass or detritus. No fabricated pre-time-zero transactions, hidden inventory or conservation exemption.
2. **G2 enabled capability closure**
   - Every capability required by an enabled M1 operation maps to a declared founder-present physical realizer or a valid post-time-zero construction route.
   - Dependency edges and alternative routes are typed and versioned. No operation is executable solely because a capability flag is true.
3. **G3/G4 selected material routes**
   - Select and close only the environmental acquisition, processing, functional-material synthesis and structural assembly routes that M1 actually enables.
   - For each enabled operation, declare compatible owned inputs, co-inputs, outputs, residuals/releases, constituent balance and ownership transitions.
   - D4 whole-source acquisition and the single acquired-material inventory remain controlling where environmental acquisition is used. D5 is required only where the selected source requires processing.
   - D6 synthesis and D7 assembly remain distinct. Founder-preassembled structures may satisfy initial conditions but do not demonstrate runtime construction capability.
   - R1/water is included only where a selected route establishes it as a required input/co-input and its source/ownership are declared.
4. **G5 energy closure**
   - Declare initial ATP reserve, capacity, protected minimum and the energy effect of every enabled operation.
   - Demonstrate feasibility of the first enabled transaction and the selected baseline operating sequence without borrowing from future transactions or treating unknown coupling as zero.
   - The M1 energy claim is limited to the declared operational accounting scope. If only ATP/E feasibility is modeled, M1 makes no quantitative total-energy or thermodynamic-conservation claim.
5. **Baseline operation and maintenance**
   - Select a small but meaningful operation set that exercises the transaction contract in the intended biological profile. It must include at least one real post-time-zero material/energy-changing operation and a baseline maintenance action coordinated through D8.
   - Each underlying operation has its own identity, feasibility evaluation, idempotency and atomic commit under AUD-089. D8 coordinates but does not own ledgers.
   - Maintenance may use only explicitly available compatible materials, machinery and energy. If repair, replacement, dismantling or degradation is enabled, its causal conditions and complete disposition must be declared. The milestone does not require every lifecycle event.
   - At least one representative successful transaction and relevant failure/retry/idempotency behavior must be exercised in executable validation; acceptance coverage must also verify that rejected operations have no unauthorized partial effect.
6. **Explicit feature exclusions**
   - M1 does not enable D9 descendant production or claim reproductive viability. Payload copying, candidate construction and offspring establishment are outside M1's acceptance claim.
   - D10 net structural growth is optional and should remain disabled unless required by the selected M1 profile.
   - Optional D5 families, D6/D7 targets, R7 storage/mobilization, unused loss/recovery pathways and broad thermodynamic accounting remain out of scope unless the selected phenotype actually requires them.

**M1 exit criteria (all required):**
- A concrete versioned G1 manifest passes schema and ownership validation.
- G2 dependencies for every enabled operation resolve to available realizers/routes.
- At least one complete enabled post-time-zero material/energy transaction is executable and passes constituent, ownership, energy and atomic-commit checks.
- The first-action feasibility and protected ATP reserve constraints are demonstrated.
- D8 coordinates at least one enabled baseline maintenance action whose underlying transaction passes its own accounting and idempotency checks.
- Enabled failure/retry paths preserve prior commits and do not create duplicate effects or unauthorized partial state.
- The profile's stated viability/baseline claims are supported by explicit criteria and executed tests. Schema validity alone is not viability proof.
- Actual test results, including failures and blocked cases, are recorded. Specification-only acceptance cases are not reported as passed.
- The M1 scope statement explicitly says reproduction and an evolving lineage have not been demonstrated.

**M1 does not exit** merely because a founder manifest loads, the abstract matrix is coherent, or unit-level transaction schemas validate. It must execute the selected biological operations against an initialized profile.

### 13.26.3 Milestone 2 — Reproductive lineage

**Purpose:** Demonstrate that an M1 organism can produce a separately owned, valid descendant under a declared reproductive strategy, with all material, energy, information, structure, capability, failure and parent/offspring state changes accounted.

**Prerequisite:** M1 exit criteria are met and the M1 profile/version is frozen as the baseline for comparison. M2 may extend the profile but must preserve M1 invariants and regression coverage.

**Required scope:**

1. Select and justify a reproductive strategy; do not assume universal division, budding, fission, persistence or parent death.
2. Close G2 capability/realizer dependencies for information copying, carrier handling, candidate construction, evaluation, establishment and the selected parent outcome.
3. Keep the information payload/template distinct from the physical R10 carrier. D9 copying creates a distinct payload instance; it does not synthesize or allocate the physical carrier.
4. Account for carrier acquisition/synthesis and allocation, all candidate material and energy, candidate structures, information ownership and every parent/offspring partition or retained component.
5. Define candidate viability/establishment criteria and distinguish candidate construction, evaluation, establishment and registry/ownership transition.
6. Define candidate failure triggers and explicit disposition of candidate-owned material, structures, carrier, payload and energy. No automatic recovery, deletion or cleanup is presumed.
7. Define parent outcome and ownership after success and failure according to the selected strategy. No universal parent survival/death or partition is inferred.
8. Exercise interruption, retry and idempotency across the multi-operation D9 process. Previously committed operations persist; resumption uses committed state and does not duplicate effects.
9. Demonstrate that descendants receive no founder exemption: every post-initialization change and every descendant construction uses ordinary operations and AUD-089.
10. Validate inherited information, permitted variation and heritable capability/realizer changes only to the extent explicitly modeled by the selected profile. No evolutionary outcome is claimed solely from copying or candidate registration.

**M2 exit criteria (all required):**
- The reproductive strategy and its profile/version are explicitly specified and scientifically justified.
- Every enabled D9 operation and required capability has closed material, energy, information and machinery dependencies.
- At least one successful reproductive execution establishes a separately owned descendant satisfying explicit viability criteria.
- Candidate failure and interrupted/retried execution paths have explicit dispositions and pass accounting/idempotency validation.
- Parent and offspring ownership/state outcomes are explicit for success and failure.
- Inheritance and variation claims match the implemented heritable state rules; no unsupported claim of adaptive evolution is made.
- M1 regression suite remains passing, and all new acceptance results are actual recorded executions.

### 13.26.4 Shared invariants and promotion controls

- AUD-089 atomic transaction, identity, idempotency, provenance and prior-commit persistence apply in both milestones.
- No process coordinator D8–D10 owns or directly mutates material/energy ledgers.
- No duplicate material ownership, shadow N/P/S inventories, payload/carrier conflation or silent energy effects.
- Founder initialization applies only at M1 time zero. It does not extend to newly constructed descendants.
- Profile optionality is explicit: disabled features are not falsely claimed or tested as present; enabled features cannot leave required dependencies unresolved.
- M2 is not started by silently changing M1's acceptance scope. M1 baseline profile and results remain identifiable and reproducible.
- Milestone promotion requires executed evidence, not document completion alone.

### 13.26.5 Work sequence from this decision

1. Freeze the two-milestone boundaries and exit criteria (this audit).
2. Resolve the profile choices that determine M1's enabled biology: reference lineage/context or constrained synthetic phenotype; exact baseline operation set; intended M1 viability and maintenance claims; and operational ATP/E scope versus broader energy accounting.
3. Populate the M1 G1 founder/environment manifest and G2 enabled capability graph.
4. Close only the selected M1 G3/G4 material routes and G5 energy effects.
5. Specify M1 lifecycle events and failure handling under G6; leave D9 reproduction and D10 growth disabled unless justified.
6. Map the selected M1 acceptance cases to executable schemas and tests, then run G7 for M1 and record real outcomes.
7. After M1 passes, select the reproductive strategy and extend the profile for M2; close and validate D9 and all parent/offspring paths.

### 13.26.6 Decisions not made by AUD-112

This decision establishes staged development but does not choose a biological lineage, synthetic phenotype, chemical recipes, exact machinery, source compounds, reproductive strategy, coefficients, kinetic laws, capacities, ATP values or thermodynamic scope. These remain explicit profile-design decisions and evidence requirements. No M1 or M2 implementation, test execution, simulation, viability result or evolutionary result is claimed by this plan.


### 13.27 AUD-113 — Reference-guided synthetic unicellular phenotype selection

**Status:** Design direction approved; reference-guided phenotype specification is the next task. **Date:** 2026-12-03. **Authority:** User approval following AUD-112.

#### 13.27.1 Decision

M1/M2 will use a scientifically constrained synthetic unicellular phenotype rather than instantiate one extant species as the organism model. Maximum evolutionary flexibility is a primary design objective. Natural single-celled organisms will be used as evidence-bearing reference systems for mechanisms, capabilities, trade-offs and evolutionary transitions. They are not templates whose complete architectures must be copied, nor are their species-specific limitations automatically inherited by EvoSim2.0.

The synthetic phenotype is a configurable biological design assembled only from mechanisms that are individually supported by biology or explicitly labeled as hypotheses requiring validation. Combining mechanisms from different taxa is permitted only after compatibility is examined at the level of cell architecture, membrane/compartment organization, material inputs, energy coupling, regulation, inheritance, machinery and lifecycle. A collection of individually real mechanisms is not automatically a biologically coherent organism.

#### 13.27.2 Reference systems and intended evidentiary use

- **Escherichia coli and other well-studied bacteria:** reference evidence for compact cellular organization, metabolic and regulatory flexibility, rapid generation turnover, population-level adaptation, mutation/selection trade-offs and long-term experimental evolution. These examples inform evolutionary dynamics and selectable regulatory/metabolic alternatives; they do not require a bacterial cell plan.
- **Saccharomyces cerevisiae and other yeasts:** reference evidence for eukaryotic cellular organization, compartmentalized processes, metabolic regulation, stress responses, cell-cycle control, mating and alternative life-cycle states. Yeast mechanisms are not presumed compatible with every bacterial or protist-derived feature.
- **Chlamydomonas reinhardtii and other unicellular algae:** reference evidence for photosynthetic energy/material acquisition, motility, sensory/environmental responses and experimentally observed transitions toward simple multicellularity. Photosynthesis is optional and must be justified by the selected environment and complete energy/material route.
- **Dictyostelium discoideum and other social amoebae:** reference evidence for motility, environmental sensing, signaling, aggregation and conditional multicellular organization while retaining a unicellular feeding phase. Aggregation is not equivalent to cell fusion or a permanently multicellular organism.
- **Broader microbial diversity, including bacteria, archaea and microbial eukaryotes:** an open evidence pool for alternative membranes, metabolism, gene exchange, symbiosis/endosymbiosis, dormancy, stress tolerance, cellular organization and life histories. Any proposed mechanism requires lineage/context-aware evidence and explicit compatibility review.

These examples are a reference set, not a ranking of evolutionary potential and not a claim that any species has universally maximal evolvability. Evolutionary outcomes depend on environment, population size, variation, selection, drift, historical contingency and trade-offs. A feature that increases adaptation in one setting may reduce performance or evolvability in another.

#### 13.27.3 Design principles

1. **Modular, not species-bound:** define capabilities, physical realizers, dependencies and heritable parameters independently of taxonomic labels. Avoid making one reference species' full architecture a hidden universal constraint.
2. **Mechanism-grounded:** each enabled mechanism has a reference, evidence class, biological context, known trade-offs and unresolved questions. Distinguish observed mechanism, generalized abstraction and speculative extension.
3. **Alternative realizers:** where biology supports multiple solutions, represent alternatives rather than hard-coding one. A capability may have multiple realizers and a realizer may support multiple capabilities, consistent with G2.
4. **Evolvable parameterization:** allow heritable variation in regulatory thresholds, expression, capacities, affinities, rates, structural geometry, interfaces, pathway selection, allocation, stress response, repair, redundancy and lifecycle strategy where biologically defensible. Do not presume every parameter is independently mutable or unconstrained.
5. **Trade-offs and context dependence:** model costs, incompatibilities, pleiotropy, resource competition, environmental dependence and failure risks. Increased mutability or pathway count is not automatically increased evolutionary success.
6. **No free novelty:** novel combinations, new capabilities and altered structures must arise through represented inheritance, variation, acquisition or construction mechanisms. No spontaneous creation of material, machinery, energy, information or function.
7. **Conservation and transaction invariants remain fixed:** all post-time-zero changes obey AUD-089 and the approved material, energy, ownership, provenance and structural-accounting rules. Evolution changes heritable rules and physical realizers, not accounting truth.
8. **Founder remains a declared initial condition:** the M1 founder may be fully formed at t0 without modeled prehistory. Its actual manifest must nevertheless identify the selected phenotype's structures, machinery, information, inventories, energy reserve, environment and enabled capabilities. No founder exception applies after t0 or to descendants.
9. **Avoid premature commitment:** M1 selects only the minimum coherent capability set needed for its declared baseline claims. Optional photosynthesis, motility, aggregation, sexual reproduction, horizontal gene transfer, dormancy, storage and other features remain disabled until their dependencies and value to the profile are justified.
10. **Evolutionary potential is demonstrated, not asserted:** M1 establishes an executable baseline. M2 establishes reproduction and inheritance. Later evolutionary claims require actual heritable variation, differential outcomes and validated lineage tracking across simulated generations.

#### 13.27.4 Evidence record required for each adopted mechanism

Each candidate mechanism must record: (a) capability/function; (b) reference organism(s) and primary/authoritative evidence; (c) demonstrated biological context and boundary conditions; (d) proposed abstraction; (e) physical realizers and machinery; (f) material and energy inputs/outputs; (g) information/heredity and regulation links; (h) compatibility with other selected mechanisms; (i) known trade-offs/failure modes; (j) heritable parameters and permitted variation; and (k) evidence status (observed, well-supported generalization, hypothesis, or unresolved). A reference organism name alone is not evidence of compatibility.

#### 13.27.5 Boundaries and next work

AUD-113 does not select exact cell architecture, prokaryotic/eukaryotic status, membrane chemistry, metabolic repertoire, photosynthesis, motility, reproduction mode, compounds, recipes, machinery, coefficients, ATP values, kinetics or capacities. It does not claim a viable synthetic organism or demonstrated evolutionary potential.

Next: prepare a comparative reference-mechanism catalogue; identify candidate capability modules and their alternatives/trade-offs; construct a compatibility/dependency matrix; then propose a minimum coherent M1 phenotype. Keep M2 reproductive and lineage features distinct until the M1 base is specified.


### 13.28 AUD-114 — Comparative reference-mechanism catalogue for synthetic unicellular phenotype design

**Status:** Initial evidence-backed catalogue established; architecture compatibility and M1 selection remain open. **Date:** 2026-12-03. **Authority:** AUD-113 and cited primary/review literature.

#### 13.28.1 Purpose and evidence rules

This catalogue compares natural mechanisms as design references. It does not copy any one species, establish a universal evolutionary ranking, or imply that mechanisms from different taxa can be combined without compatibility analysis. The catalogue distinguishes (i) observed mechanism in a named biological context, (ii) abstraction proposed for EvoSim2.0, and (iii) unresolved design questions. Evidence for a mechanism in one organism is not proof that it is portable to another cellular architecture.

The catalogue is an initial reference set, not an exhaustive survey of microbial diversity. It is organized by capability so future additions can be compared against common criteria. Exact R1–R10 mappings, chemical recipes, ATP costs, kinetics and machinery remain governed by the relevant matrix gates and must not be inferred from organism names.

#### 13.28.2 Comparative mechanism catalogue

| Capability family | Natural reference and demonstrated mechanism | Potential EvoSim2.0 abstraction | Dependencies and trade-offs | Evidence status |
|---|---|---|---|---|
| Metabolic innovation and substrate use | *E. coli* long-term evolution: aerobic citrate utilization arose after an extended history of adaptation; subsequent mutations refined the trait and altered the effects of earlier mutations. Novel metabolism also changed resource use and cross-feeding in the evolving population. | Heritable variation in transport, substrate specificity, pathway regulation, enzyme activity and network flux; environment-dependent selection among metabolic configurations. | Requires compatible transport, conversion pathways, redox balance, regulation and complete material/energy accounting. Historical contingency, pleiotropy, resource competition and ecological feedback matter. | Observed in LTEE; abstraction well-supported, quantitative EvoSim model open. |
| Metabolic mode switching | Facultative bacteria can reprogram metabolism among aerobic respiration, anaerobic respiration and fermentation in response to oxygen/redox conditions; regulatory systems coordinate pathway selection and redox homeostasis. | Conditional pathway expression/activation based on environmental and internal state; multiple energy-acquisition modes may be alternative or conditionally co-active if chemically supported. | Each route needs its own substrates, electron donors/acceptors, machinery, products, energy coupling and regulatory logic. Routes are not interchangeable and may compete for shared material. | Well-established in bacterial physiology; profile-specific routes unresolved. |
| Environmental sensing and regulatory adaptation | *E. coli* chemoreceptor arrays couple chemical sensing to signaling and flagellar behavior; receptor methylation feedback adapts sensitivity and permits response to changing gradients. | Heritable receptor repertoire, binding range, sensitivity, adaptation timescale, signaling thresholds and response mapping. | Requires sensors, signal transduction, feedback/reset, energy-aware response and a realizable effector. Sensitivity, response speed, noise and energetic cost can trade off. | Mechanism well characterized in reference organism; generalization and chosen sensory set open. |
| Motility and taxis | Bacterial flagellar rotary motors can be driven by proton motive force; *Chlamydomonas* uses eukaryotic flagella/cilia with basal bodies and intraflagellar transport. Both support movement but use materially and architecturally distinct machinery. | Environmental-response module that couples sensing to one of several motility realizers; heritable variation in appendage architecture, control, speed, directionality and activation. | Bacterial rotary flagellum and eukaryotic 9+2 cilium/flagellum are not interchangeable implementations. Motility has construction, maintenance and energy costs and may trade off against growth. | Both mechanisms observed; no single universal motility module assumed. |
| Photosynthetic energy/material acquisition | *Chlamydomonas reinhardtii* contains a chloroplast-based photosynthetic apparatus and can also grow in darkness on organic carbon while retaining photosynthetic function. | Optional light-dependent energy and carbon-acquisition module, potentially coexisting with heterotrophic metabolism under defined conditions. | Requires photochemical machinery, pigments/cofactors, membrane organization, electron transport, carbon assimilation, light/CO2/water/nutrient access, photoprotection and explicit energy/material accounting. Photosynthesis is not free ATP or carbon. | Observed in unicellular alga; exact profile implementation and chemistry open. |
| Cellular compartmentalization | *S. cerevisiae* and *Chlamydomonas* demonstrate eukaryotic nuclei and membrane-bound organelles; *Chlamydomonas* also has a chloroplast and mitochondria. | Optional compartment modules that localize reactions, regulate internal environments and create specialized interfaces. | Requires membrane biogenesis, targeting/transport, compartment-specific composition, protein localization, trafficking and division/inheritance of compartments. Adds organizational and maintenance costs; not a default feature of a prokaryotic plan. | Observed in eukaryotes; architecture-level commitment unresolved. |
| Cell envelope and boundary architecture | Bacteria exhibit monoderm and diderm envelopes and substantial envelope diversity. Archaea typically use a distinct membrane-lipid stereochemistry and ether-linked isoprenoid chains; many have membrane-spanning lipids. | Alternative envelope architectures and heritable properties for permeability, selectivity, mechanical protection, surface interaction and environmental tolerance. | Membrane lipid synthesis, transport proteins, envelope assembly, mechanical integrity and compatible protein/lipid interfaces must co-evolve. Bacterial/eukaryotic ester-linked G3P and archaeal ether-linked G1P membranes use distinct default biosynthetic systems. Mixed lipid production has been demonstrated in specific bacterial lineages and experimental systems; this is a specialized, machinery-dependent exception, not plug-and-play compatibility. | Diversity well documented; selecting and evolving one coherent envelope lineage is a major architecture decision. |
| Stress response and dormancy | *Bacillus subtilis* sporulation is a regulated developmental program involving asymmetric division, differentiated compartments and a protected, dehydrated, metabolically dormant spore. Other microbes use distinct dormancy, cyst, exospore, myxospore or akinete strategies. | Optional reversible low-activity/persistence state, or a more elaborate differentiated propagule state; do not collapse all persistence into one generic boolean. | A true spore requires dedicated construction, partition, protective layers, genome protection, energy/material expenditure, mother-cell fate and germination machinery. Dormancy changes rates/state but cannot suspend accounting or erase damage. | Specific sporulation observed; general persistence module must remain mechanism-specific. |
| Heritable variation and information exchange | Bacteria exhibit horizontal gene transfer through transformation, transduction and conjugation; transferred DNA may or may not establish or confer adaptive benefit. | Optional information acquisition from non-parent sources, with explicit compatibility, integration, expression and inheritance outcomes. | Requires an admissible donor/source, transfer mechanism, physical carrier or payload route, recipient competence, integration/maintenance, regulation and safeguards against harmful or incompatible information. Does not replace D9 vertical inheritance. | Mechanisms well established; no transfer pathway enabled in M1 by this catalogue. |
| Conditional aggregation and multicellular organization | *Dictyostelium* cells under starvation use extracellular cAMP signaling and chemotaxis to aggregate and form a differentiated multicellular fruiting structure. Volvocine algae span unicellular *Chlamydomonas* and multicellular forms with retained daughter groups and differentiated cell roles. | Optional collective behavior with explicit cell recognition, signaling, adhesion/retention, coordination, conflict management, separation and group-level accounting. | Aggregation is not cell fusion. Requires compatible extracellular signaling and adhesion, coordination, cell-state transitions and explicit individual/group fitness and ownership rules. Adds conflict and cheating vulnerabilities. | Demonstrated in multiple eukaryotic lineages; not a baseline single-cell requirement. |
| Cell cycle and reproductive strategy | *S. cerevisiae* reproduces by budding and has mating/life-cycle states; *Chlamydomonas* has a distinct cell cycle and sexual reproduction; *Dictyostelium* has conditional developmental outcomes. | Keep replication, division/partition, mating/recombination, propagule formation and descendant establishment as separately configurable lifecycle mechanisms. | Strategy-specific machinery, information replication, material allocation, energy reserve, parent fate and failure disposition. Strategies cannot be mixed as mere labels; each requires a complete D9 closure. | Natural alternatives observed; M2 strategy remains undecided. |

#### 13.28.3 Cross-reference evidence and interpretation

1. **Evolutionary innovation and historical contingency:** Blount, Borland & Lenski (2008), PNAS, DOI 10.1073/pnas.0803151105; Quandt et al. (2015), eLife, DOI 10.7554/eLife.09696; later LTEE cross-feeding analysis (2023), PMID 37650867. These establish that innovation may depend on prior mutations and can reshape ecological interactions; they do not imply all lineages can access all innovations equally.
2. **Metabolic flexibility:** bacterial reprogramming under microaerobic/anaerobic conditions, PMID 23080250. Pathway switching must preserve redox and energy accounting.
3. **Sensing and motility:** *E. coli* chemoreceptor signaling/adaptation review, PMCID PMC4417406; bacterial flagellar motility/chemotaxis physiology review, PMID 34227665; *Chlamydomonas* genome and flagellar reference, DOI 10.1126/science.1143609.
4. **Photosynthesis and eukaryotic organization:** *Chlamydomonas* genome study, PMCID PMC2875087; reference-organism review, PMCID PMC6713297. Photosynthesis, chloroplasts and flagella are distinct but interacting modules.
5. **Envelope diversity:** bacterial envelope diversity review, DOI 10.1038/s41564-024-01812-9; archaeal/bacterial membrane divergence analysis, PMCID PMC4130499. Distinct lipid stereochemistry and biosynthetic systems make membrane architecture a foundational compatibility constraint.
6. **Dormancy:** *B. subtilis* sporulation checkpoint review, DOI 10.1146/annurev-micro-041522-103140; endospore assembly review, PMCID PMC9910062. Sporulation is a costly developmental program, not an arbitrary reversible pause.
7. **Horizontal gene transfer:** Arnold, Huang & Hanage (2022), Nature Reviews Microbiology, DOI 10.1038/s41579-021-00650-4. Transfer is widespread but only some events are adaptive or stably established.
8. **Aggregation and multicellularity:** *Dictyostelium* extracellular cAMP signaling review, PMCID PMC6986813; Dictyostelia multicellularity review, PMCID PMC6978153; volvocine transition and individuality analysis, DOI 10.1073/pnas.0701489104.

#### 13.28.4 Preliminary compatibility conclusions

- **Metabolism, regulation and sensing** are potentially composable at an abstract capability level, but each physical implementation must share compatible cofactors, membrane interfaces, energy coupling and regulatory assumptions.
- **Motility systems are alternatives, not interchangeable components.** A bacterial rotary flagellum and a eukaryotic cilium/flagellum have different architecture and assembly dependencies.
- **Photosynthesis strongly favors a compatible photosynthetic membrane/compartment architecture.** It should remain optional until the cell plan and environment are selected.
- **Cell envelope is a foundational architectural fork.** Bacterial/eukaryotic-style and archaeal membrane chemistries cannot be blended by simply combining their parameter lists. Mixed or hybrid membranes require specific biological evidence and a complete biosynthetic/functional pathway.
- **Dormancy, sporulation, aggregation and multicellularity are optional higher-order capabilities**, not necessary components of a minimum baseline unicellular phenotype.
- **Horizontal gene transfer is a possible later evolutionary route**, not a shortcut around D9 copying, carrier, compatibility, provenance or integration rules.
- **A modular phenotype does not mean arbitrary plug-and-play biology.** Modules must be joined by explicit interfaces and dependency closure; incompatibility is a legitimate outcome.
- **Maximum evolutionary flexibility does not mean maximum initial complexity.** M1 should begin with a coherent, relatively small enabled capability set while retaining well-defined routes for descendants to acquire, modify, lose or replace capabilities.

#### 13.28.5 Candidate module families for subsequent selection

The next design pass should compare, but not yet select, alternatives within these families:

1. Cell envelope and boundary architecture.
2. Internal organization: minimal cytoplasm; protein-based or membrane-based compartments found in prokaryotes; and complex eukaryotic endomembrane/organellar systems. Compartmentalization is a spectrum, not a strict prokaryote/eukaryote binary.
3. Core material acquisition and metabolic modes.
4. Energy acquisition/conversion and redox management.
5. Environmental sensing and regulation.
6. Motility or non-motile environmental interaction.
7. Stress response and persistence.
8. Information maintenance, variation and later horizontal exchange.
9. Growth, division and lifecycle.
10. Optional photosynthesis, storage, aggregation and multicellular transitions.

For each family, record alternative realizers, shared prerequisites, incompatible combinations, resource/energy dependencies, heritable degrees of freedom, and whether the module is required for M1, reserved for M2, or deferred as optional evolution.

#### 13.28.6 Explicit non-decisions

AUD-114 does not choose prokaryotic versus eukaryotic architecture, bacterial versus archaeal membrane chemistry, exact envelope layers, organelles, photosynthesis, motility, dormancy, gene transfer, aggregation, reproduction strategy, nutrient sources, chemical recipes, machinery, coefficients, ATP values, kinetics or capacities. It does not assert that any proposed combination is viable. The next step is an architecture compatibility matrix and candidate M1 profile proposal, not implementation or a claim of biological viability.


#### 13.28.7 Literature refinement — membrane and compartment boundaries

The initial catalogue's compatibility wording is refined by broader evidence:
- The usual bacterial/eukaryotic G3P ester-linked and archaeal G1P ether-linked lipid systems are distinct in backbone stereochemistry, chain type and linkage chemistry. They should not be treated as interchangeable recipes.
- Mixed membrane lipid production is nevertheless experimentally supported in specific bacterial lineages. FCB-group bacteria encode a putative archaeal ether-lipid pathway alongside the bacterial fatty-acid pathway; recombinant expression in *E. coli* produced mixed archaeal/bacterial membrane lipids (Villanueva et al., 2021, DOI 10.1038/s41396-020-00772-2). A 2026 review further surveys bacterial examples and evidence across the lipid divide (Devos, 2026, DOI 10.1093/femsre/fuag056). This makes hybrid membrane evolution a valid candidate research path, but not an assumed capability: stereochemistry, enzyme specificity, lipid composition, assembly, membrane properties and cell fitness must be demonstrated for the selected system.
- Compartmentalization is also not binary. Protein-based compartments occur in bacteria and eukaryotes, and membrane-based compartments/endosymbiotic compartments occur across multiple cellular contexts. The meaningful distinction is the type, complexity, inheritance and integration of compartments, not simply presence versus absence (PMID 23240612).
- Therefore the architecture comparison must separately assess (i) cell envelope/membrane chemistry and (ii) internal compartment architecture. Neither determines the other by a simple taxonomic label.

These refinements supersede any reading of §13.28.2 or §13.28.4 as claiming absolute bacterial–archaeal membrane incompatibility or absence of prokaryotic compartmentalization. No hybrid membrane or organelle module is selected or validated for EvoSim2.0.


### 13.29 AUD-115 — Cell-envelope and internal-architecture compatibility matrix

**Status:** Architecture alternatives and dependency bundles compared; no architecture selected. **Date:** 2026-12-03. **Authority:** AUD-113/AUD-114 and comparative cell-biology literature.

#### 13.29.1 Scope and separation of decisions

Two related but distinct design choices must not be conflated:

1. **Cell boundary/envelope:** plasma membrane lipid chemistry, membrane count, wall/surface layers, transport interfaces and envelope maintenance.
2. **Internal organization:** cytosolic organization, protein-based compartments, internal membranes, endomembrane trafficking, nucleus and endosymbiotic organelles.

A taxonomic label is not a sufficient architecture specification. Prokaryotes can have protein-based and membrane-based compartments; eukaryotic cells have more elaborate integrated compartment systems. A selected envelope does not automatically determine every internal feature.

#### 13.29.2 Envelope alternatives

| Envelope family | Demonstrated reference pattern | Required coupled machinery/interfaces | Advantages and trade-offs to evaluate | Compatibility status |
|---|---|---|---|---|
| Bacterial-type monoderm | One cytoplasmic membrane with an external wall/surface layer; substantial diversity among monoderm bacteria | G3P/fatty-acid ester-lipid synthesis; membrane proteins/transport; selected wall or surface polymer synthesis and assembly; division and repair interfaces | Fewer membrane layers than diderm plans; wall can provide mechanical protection. Permeability, wall maintenance, environmental tolerance and transport remain profile-specific. | Coherent natural family; exact wall and membrane composition vary by lineage. |
| Bacterial-type diderm | Inner membrane, periplasmic region, peptidoglycan layer and outer membrane in canonical examples such as *E. coli*; envelope diversity exceeds the textbook pattern | Inner and outer membrane biogenesis; lipid/protein transport between layers; periplasmic machinery; peptidoglycan synthesis/remodeling; outer-membrane transport and stress-response networks | Additional barrier and selective transport interfaces; more layers to construct, maintain and coordinate. Envelope damage can disrupt multiple linked systems. | Coherent natural family; specific outer-membrane architecture and components must be selected together. |
| Archaeal-type | G1P/isoprenoid ether-linked lipids; diether bilayers and, in many taxa, membrane-spanning tetraether monolayers; surface layers vary | G1P and isoprenoid precursor synthesis; ether-lipid assembly; compatible membrane proteins; selected S-layer/pseudomurein or other surface architecture; archaeal transport and division machinery | Distinct lipid chemistry and membrane properties; some architectures support demanding environmental conditions. Cannot borrow bacterial lipid recipes or envelope machinery without demonstrated compatibility. | Coherent natural family; not restricted to extremophiles and not a generic robustness switch. |
| Mixed/hybrid lipid envelope | Specific bacterial lineages encode pathways for archaeal-like ether lipids alongside bacterial lipids; recombinant expression has produced mixed lipid membranes in *E. coli* | Both relevant lipid precursor and assembly pathways; enzyme specificity/stereochemistry; controlled lipid proportions; membrane protein compatibility; validated membrane assembly and function | Potential route for membrane-property variation and evolutionary transitions; added biosynthetic and regulatory complexity. The existence of mixed lipids does not prove every mixture is stable or advantageous. | Demonstrated in defined systems; profile-specific implementation remains hypothesis until fully specified and tested. |
| Eukaryotic plasma-membrane family | G3P/fatty-acid ester-linked membranes with lineage-specific sterols, sphingolipids and other lipids; coupled to endomembrane trafficking in typical eukaryotes | Lipid synthesis and distribution across compartments; membrane trafficking/fusion; protein targeting; cytoskeletal and membrane-remodeling machinery; endocytosis/exocytosis where enabled | Supports complex trafficking and cell-surface specialization; requires extensive membrane composition control, trafficking, organelle coordination and energy/material investment. | Coherent natural family; specific eukaryotic lineage composition and trafficking system must be selected. |

**Correction carried forward from AUD-114:** the common bacterial/eukaryotic and archaeal lipid systems are distinct, but the lipid divide is not absolute. Mixed-lipid production is demonstrated in particular biological contexts. Hybridization is therefore a candidate mechanism, not a universally available plug-in.

#### 13.29.3 Internal-organization alternatives

| Organization family | Natural reference pattern | Required coupled machinery/interfaces | Design implications |
|---|---|---|---|
| Predominantly cytosolic organization | Many bacteria and archaea organize most metabolism in the cytoplasm and at the plasma membrane | Cytosolic enzyme networks, nucleoid/chromosome organization, ribosomes, cytoskeletal/division systems appropriate to lineage | Lower internal membrane-trafficking burden; does not mean absence of spatial organization or protein compartments. |
| Protein-based compartments | Bacterial microcompartments and other protein-shell structures; also present in eukaryotes | Shell-protein synthesis/assembly, selective pores, cargo targeting, localized metabolic pathway and metabolite handling | Can localize reactions without a lipid-bounded organelle; adds assembly and targeting dependencies. Not equivalent to a eukaryotic organelle. |
| Internal membrane compartments | Membrane-bounded compartments occur in multiple prokaryotic and eukaryotic contexts | Compartment membrane lipid synthesis, membrane-protein insertion, transport across/within membranes, topology, targeting and inheritance | Potential for local environments and specialized membrane functions; must specify how compartments are constructed, maintained, divided and inherited. |
| Complex eukaryotic endomembrane/nuclear organization | Yeast and other eukaryotes: nucleus, endoplasmic reticulum, Golgi, vesicle traffic and cytoskeleton | Nuclear envelope/pore transport; membrane trafficking; protein/lipid targeting; cytoskeletal organization; cell-cycle coordination; organelle biogenesis and inheritance | Enables extensive spatial separation and regulation but creates many coupled maintenance, transport and division dependencies. |
| Endosymbiotic organelles | Mitochondria across eukaryotes; chloroplasts in photosynthetic eukaryotic lineages such as *Chlamydomonas* | Organelle genomes/translation or retained gene expression, protein import, membrane transport, division/inheritance, host-organelle metabolic integration | Opens distinct bioenergetic/photosynthetic capabilities but requires deep host-organelle integration. Cannot be represented as simply adding an energy-producing box. |

#### 13.29.4 Coherent architecture bundles and cross-module constraints

- **Bacterial monoderm bundle:** selected monoderm envelope + compatible bacterial information/translation machinery + cytosolic and/or protein-based compartments + compatible membrane energy conversion + a specific division system. Optional motility, HGT and metabolic modes each add their own machinery.
- **Bacterial diderm bundle:** inner/outer membrane and periplasmic architecture + complete envelope biogenesis/transport/stress response + compatible information/translation/division systems. A diderm outer membrane cannot be added without its assembly and maintenance dependencies.
- **Archaeal bundle:** archaeal lipid synthesis and membrane proteins + selected archaeal surface layer + compatible information/translation and division systems. Do not assign bacterial flagella; archaeal archaella are distinct motility machinery.
- **Eukaryotic bundle:** plasma membrane + nucleus/cytoskeleton + endomembrane trafficking + cell-cycle/mitotic machinery + organelle biogenesis and inheritance. Mitochondrial energy conversion is an integrated organelle system, not an ATP multiplier.
- **Photosynthetic eukaryotic extension:** chloroplast/thylakoid architecture + pigment/electron-transfer and carbon-assimilation systems + protein targeting/import and organelle inheritance. This is an extension of a compatible eukaryotic architecture, not an isolated photosynthesis flag.
- **Hybrid/mosaic extension:** mixed membrane lipids or endosymbiotic/compartment innovations require explicit biosynthetic pathways, interface compatibility, inheritance and selective context. They cannot be inferred from the mere presence of genes or a desired phenotype.

#### 13.29.5 Cross-cutting compatibility checks

Any proposed combination must resolve:
1. Lipid stereochemistry, chain chemistry, head groups, membrane curvature/fluidity and biosynthetic precursor supply.
2. Membrane protein insertion, orientation, transport selectivity and compatibility with the chosen lipid environment.
3. Wall/surface polymer chemistry, anchoring, mechanical function, growth and remodeling.
4. Energy-transduction location and coupling: plasma membrane, internal membrane, organelle, substrate-level phosphorylation or combinations with explicit accounting.
5. Protein synthesis, targeting, localization, folding and turnover.
6. Information storage, replication, expression, segregation and inheritance.
7. Cell growth, membrane expansion, division and partition of compartments.
8. Environmental conditions and material/energy availability.
9. Heritable variation routes, regulatory control, epistasis and trade-offs.
10. Complete D1–D10/atomic operation ownership and AUD-089 material/energy accounting.

#### 13.29.6 Evolutionary flexibility implications

- Flexibility is better represented by accessible, heritable, selectable alternatives and viable transition routes than by maximizing the number of features present at t0.
- A simpler initial architecture can still evolve extensive metabolic/regulatory diversity, but transitions to new membrane systems, compartments or organelles require explicit intermediate states and machinery.
- A more compartmentalized architecture offers additional spatial organization but increases the number of dependencies that must be maintained and inherited.
- Envelope and internal-organization choices should be versioned heritable traits only where the transition mechanism can produce viable intermediates; they are not unconstrained independent sliders.
- The model must allow loss, reduction, replacement and specialization as well as acquisition. Evolution is not a one-way complexity ladder.
- The founder may begin with the selected architecture fully formed at t0 under G1. Any later architectural transition in descendants must use explicit heritable variation and construction/maintenance operations.

#### 13.29.7 Current conclusion and next decision boundary

No envelope family or internal-organization family is selected by AUD-115. The strongest conclusion is that cell architecture is a coupled system, not a menu of independently selectable features. The next step is to compare complete candidate M1 architecture bundles against the actual M1 goals and enabled transaction set, then present a recommendation with explicit alternatives and unresolved evidence. Do not choose a membrane chemistry, organelle, wall, motility system or metabolism in isolation.

No implementation, simulation, viability or evolutionary result is claimed.


### 13.30 AUD-116 — Candidate M1 cellular architecture bundles and selection recommendation

**Status:** Candidate bundles compared; recommended direction presented for user decision. **Date:** 2026-12-03. **Authority:** AUD-112 through AUD-115 and comparative biological references.

#### 13.30.1 Selection criteria

M1 architecture should be judged against:
- Compatibility with the existing D1–D3 glucose/homolactic-fermentation/lactate-export path.
- Ability to support an explicitly accounted D8 maintenance action.
- A manageable, evidence-supported G1/G2/G3/G4/G5 closure burden.
- A coherent route to M2 inheritance and cell division.
- Room for heritable variation in metabolism, regulation, transport, stress response, envelope composition and lifecycle.
- Plausible future acquisition, loss, replacement and specialization of capabilities without assuming arbitrary cross-architecture compatibility.

The objective is not to maximize initial feature count. M1 is the first executable organism; it is not required to contain every later evolutionary capability.

#### 13.30.2 Candidate architecture bundles

| Candidate | Coherent reference bundle | Fit with current M1 matrix | Evolutionary avenues | Main costs/constraints |
|---|---|---|---|---|
| A. Monoderm lactic-acid-bacterium-like heterotroph | One bacterial-type cytoplasmic membrane; compatible Gram-positive-style wall/surface layer; cytosolic organization; glucose uptake and homolactic fermentation; optional later mixed-acid/respiratory modes where their machinery is added. *Lactococcus lactis* is a reference for homolactic fermentation and condition-dependent shifts; *Lactiplantibacillus plantarum* is a reference for strain-level metabolic diversity and variable carbohydrate-use gene cassettes. | **Strongest direct match** to D1–D3 without forcing a diderm outer-membrane system, chloroplast, nucleus or organelle machinery into M1. D8 envelope maintenance still needs a concrete membrane/wall repair route. | Heritable transporter/substrate specificity, carbohydrate-use cassettes, pathway regulation, fermentation end-product choice, stress tolerance, envelope properties, optional respiration, HGT where explicitly implemented. | A monoderm bacterial architecture does not automatically provide eukaryotic organelles, cilia, sexual life cycles or complex multicellularity. Major architecture transitions require explicit mechanisms; do not assume them. |
| B. Diderm facultative bacterial heterotroph | Inner and outer membranes, periplasm and wall; *E. coli*-like sensing/regulation and facultative metabolism; glucose fermentation plus optional respiratory/alternative substrate routes. | Compatible with glucose uptake and fermentation, but the existing strict homolactic D2 is not the canonical *E. coli* mixed-acid profile. Additional envelope biogenesis/transport/stress dependencies increase M1 closure. | Broad metabolic regulation, chemotaxis, flagellar motility, HGT and substrate-use innovation; experimentally demonstrated historical contingency. | More envelope layers and interfaces to construct/maintain; exact D2 reference needs to be treated as a selectable metabolic module, not a claim that the chassis is *E. coli*. |
| C. Compartmentalized unicellular eukaryote | Plasma membrane, nucleus, cytoskeleton, endomembrane trafficking and mitochondrion; yeast/algal/protist reference mechanisms. Chloroplast, flagella/cilia, amoeboid motility and complex life cycles remain optional modules. | D1–D3 can be abstracted as uptake, glycolytic fermentation and product export, but the current D2 reference and ATP closure would need an explicitly eukaryotic implementation. Organelle and trafficking dependencies materially expand M1. | Greater scope for internal compartment specialization, cytoskeletal motility, organelle evolution, sexual cycles and transitions to multicellularity; these are distinct capabilities with their own machinery. | Higher baseline complexity and many more G2/G4/G5 dependencies; no automatic advantage in every kind of evolvability. A mitochondrion is not a free ATP source. |
| D. Archaeal-type unicellular heterotroph | G1P/ether/isoprenoid membrane system, compatible archaeal surface layer and archaeal information/translation/division machinery; metabolism selected from a specific archaeal reference. | Could support a simple unicellular baseline, but the current D1–D3 glucose/homolactic pathway has not yet been tied to a specific archaeal reference chassis. | Broad environmental and metabolic diversity across Archaea; alternative membrane chemistry and distinctive energy-conversion systems. | Requires a complete archaeal-specific membrane, machinery and metabolic reference set. Cannot import bacterial D2, flagella or envelope assumptions without evidence. |
| E. Hybrid/mosaic architecture | A defined, evidence-supported mixed membrane or endosymbiotic/compartment transition with explicit biosynthetic and inheritance pathways. | Poor initial fit as a default M1 because the exact mixed architecture, functional properties and maintenance route are not selected. | Could expose additional membrane or compartmental evolutionary routes if a specific viable intermediate sequence is defined. | “Hybrid” is not a complete architecture. Each mixed system needs actual biosynthetic genes/enzymes, lipid composition, assembly, functional evidence and inheritance. |

#### 13.30.3 Reference evidence most directly relevant to Candidate A

- *Lactococcus lactis* performs homolactic fermentation under common anaerobic carbohydrate-rich conditions and can shift toward mixed-acid products under other substrate/flux conditions. In the presence of oxygen, heme and menaquinone, some strains can support respiratory metabolism; this is a conditional extension, not a universal property of all strains.
- *Lactiplantibacillus plantarum* occupies diverse niches and has extensive strain-level metabolic variation, including variable carbohydrate-use gene cassettes that can be acquired, rearranged, substituted or lost. This supports modeling heritable pathway repertoire and regulation as evolvable, but it does not prove any arbitrary cassette combination is compatible.
- These two references are both lactic-acid-bacterium examples, but their exact mechanisms are not to be merged indiscriminately. Each candidate module still needs its own source evidence and compatibility check.

#### 13.30.4 Recommendation

**Recommend Candidate A as the M1 starting architecture direction: a synthetic monoderm, lactic-acid-bacterium-like heterotroph with a glucose/homolactic baseline and a deliberately extensible heritable metabolic/regulatory repertoire.**

Reasons:
1. It gives the cleanest biological reference alignment with the already approved D1–D3 glucose → homolactic fermentation → lactate path.
2. It keeps the initial envelope architecture more bounded than a diderm or eukaryotic system while still requiring a real wall/membrane construction and maintenance model.
3. It provides natural examples of both homolactic fermentation and substantial metabolic/genomic flexibility.
4. It leaves optional pathways—mixed-acid fermentation, heme-dependent respiration, additional substrate-use cassettes, stress-response alternatives, motility and later information-exchange mechanisms—to be added only when their machinery and accounting close.
5. It does not prevent the model from representing major evolutionary transitions. It requires those transitions to proceed through explicit, viable intermediate architectures rather than treating eukaryotic organelles, archaeal membrane chemistry or bacterial envelope layers as independent sliders.

This recommendation is a starting architecture, not a claim that Candidate A has the greatest possible evolutionary potential. Candidate C offers different routes to internal complexity and multicellularity; Candidate B offers different metabolic, sensing and motility options. The choice depends on whether M1 should prioritize a tractable, directly evidenced baseline or include eukaryotic-level organization from its first executable version.

#### 13.30.5 User decision required

Approve or reject the recommended Candidate A direction before the founder manifest and detailed M1 phenotype are populated. If Candidate A is approved, the next pass must still select its precise envelope/wall reference, baseline environment, enabled substrate and energy routes, initial capability set and D8 repair target. No exact strain or complete species identity is being adopted.

No candidate is claimed implemented, viable, simulated or validated.


### 13.31 AUD-117 — M1 starting architecture selection (2026-12-03)

**Status:** Candidate A approved by the user as the M1 starting architecture direction. **Authority:** AUD-112 through AUD-116 and explicit user approval on 2026-12-03.

#### 13.31.1 Approved architecture direction

M1 will start from a **synthetic monoderm, lactic-acid-bacterium-like heterotroph**, with a glucose/homolactic baseline and a deliberately extensible heritable metabolic and regulatory repertoire. This selects Candidate A from AUD-116 as the M1 starting architecture direction.

This is a synthetic phenotype informed by natural reference mechanisms, not adoption or simulation of an exact natural species or strain. *Lactococcus lactis* remains a reference for homolactic fermentation and condition-dependent metabolic shifts; *Lactiplantibacillus plantarum* remains a reference for strain-level metabolic diversity and variable carbohydrate-use repertoires. Their mechanisms are not to be combined without separate compatibility and dependency review.

#### 13.31.2 Scope and non-decisions

Approval selects the broad architecture direction only. It does **not** yet select:
- An exact species, strain or genome.
- Exact membrane lipid chemistry, membrane composition or biosynthetic pathway.
- Exact wall/surface-layer chemistry, anchoring, thickness or remodeling mechanism.
- A complete founder manifest, founder quantities or initial ATP/energy reserve.
- A specific environmental medium, source chemistry or environmental parameter values.
- Exact transporter, enzyme, ribosome, division, repair or other machinery identities.
- Complete D5/D6/D7 recipes, coefficients, kinetics, capacities or ATP/energy costs.
- Motility, photosynthesis, respiration, HGT, dormancy, organelles, multicellularity or any other optional extension.
- Reproductive strategy or M2 phenotype.

The broad monoderm choice does not imply a particular wall chemistry or guarantee a specific envelope-maintenance route. Those require evidence-backed selection and explicit G2/G4/G5 closure.

#### 13.31.3 Constraints carried forward

1. The selected initial phenotype must be a coherent monoderm bundle: one bacterial-type cytoplasmic membrane, a compatible wall/surface layer, compatible information/translation machinery, cytosolic and/or explicitly justified protein-based organization, compatible energy conversion, and a defined division/maintenance architecture to the extent enabled in the milestone.
2. Existing D1–D3 abstractions remain the intended baseline: glucose acquisition, strict homolactic fermentation and lactate export. The biological implementation of each route still requires source, transporter, enzyme, redox, product-disposition and energy/capability closure; abstract equations alone do not prove a complete phenotype.
3. D8 must perform at least one explicitly defined baseline maintenance action in M1. Its target, machinery, material inputs, structural ownership changes, energy effects and failure behavior must be specified and tested before claiming M1 exit.
4. The founder may be fully formed at simulation time zero under G1, without a modeled prehistory. No founder exemption applies after time zero; every subsequent material, energy, structural, information or ownership change follows the approved operations and AUD-089.
5. Evolutionary flexibility is preserved through heritable, selectable alternatives and viable transition paths, including acquisition, modification, loss, replacement and specialization. It does not mean arbitrary independent mutation of incompatible architectural features or maximum initial complexity.
6. Optional capabilities are not silently included. Each added pathway or structure requires its own evidence, physical realizer, prerequisites, material/energy accounting, inheritance and compatibility review.
7. A major transition beyond the starting monoderm bundle must proceed through explicit viable intermediate states; no automatic access to eukaryotic organelles, archaeal membrane systems, diderm outer membranes or multicellular organization is implied.

#### 13.31.4 Next specification sequence

Proceed in dependency order:
1. Select an evidence-backed monoderm envelope/wall reference bundle without prematurely fixing unsupported molecular detail.
2. Define the minimum M1 environmental profile and the exact enabled substrate/product routes for D1–D3.
3. Map each enabled capability to physical realizers and prerequisites under G2, including information/translation, energy conversion, transport and the selected D8 maintenance action.
4. Close selected G3 source-to-product paths and G4 synthesis/assembly/repair interfaces.
5. Specify founder ATP/energy reserve and first-transaction feasibility under G5; do not assume unresolved energy effects are zero.
6. Specify only the M1 lifecycle and failure events actually enabled under G6. Reproduction remains M2.
7. Populate the G1 founder manifest only after the above selections are internally consistent; then implement and execute G7 tests.

AUD-117 authorizes this specification work. It does not establish that the phenotype is complete, executable, viable, implemented, simulated or validated. No tests are claimed executed.


### 13.32 AUD-118 — Candidate A monoderm envelope and wall reference bundle (2026-12-03)

**Status:** Evidence review complete; a conservative core reference bundle is recommended for user confirmation. **Authority:** AUD-114 through AUD-117 and cited comparative cell-envelope literature.

#### 13.32.1 Evidence-grounded architecture pattern

The strongest bounded reference pattern for Candidate A is a monoderm bacterial envelope comprising:
- One cytoplasmic membrane containing bacterial-type glycerophospholipids and integral/peripheral membrane proteins.
- An external peptidoglycan (PG) sacculus surrounding the cytoplasmic membrane, providing shape and mechanical/osmotic integrity.
- A strain-/lineage-dependent set of associated wall glycopolymers and proteins. Lactic-acid-bacterial walls commonly include teichoic-acid and/or other polysaccharide decorations and wall-associated proteins, but the composition is not universal.

This is a reference architecture class, not an exact *Lactococcus lactis* or *Lactiplantibacillus plantarum* envelope. The PG wall is dynamic: synthesis, polymerization, crosslinking, controlled hydrolysis/remodeling and coordination with growth/division are all required. It cannot be represented as a static coating or as a free repair capability.

#### 13.32.2 Membrane reference and variability

- Use a bacterial-type glycerophospholipid membrane as the initial reference class, with ester-linked fatty-acyl chains on a glycerol-phosphate backbone as the default bacterial reference pattern. This is not a claim that every bacterial lineage uses an identical lipid mixture.
- Treat headgroup composition, acyl-chain length/saturation, membrane-protein repertoire, lipid ratios and their regulation as profile/genotype parameters to be specified from compatible evidence. They are not independent unconstrained sliders: changes must preserve bilayer function, protein compatibility, transport and energy-transduction interfaces.
- *L. lactis* research supports regulated fatty-acid/phospholipid composition, including changes associated with altered FabT regulation and environmental acid adaptation. This supports heritable and regulated membrane-composition flexibility, not arbitrary composition ranges or an assumed universal response.
- Fatty-acid synthesis and membrane-lipid production have material and energy requirements. No ATP coefficient, substrate recipe, lipid ratio or energetic cost is adopted by AUD-118.

#### 13.32.3 Peptidoglycan wall reference

- Adopt a peptidoglycan sacculus as the recommended core wall reference. PG is a mesh-like polymer outside the cytoplasmic membrane, formed from glycan strands with peptide crosslinks. Exact sugar/peptide precursor identities, crosslink chemistry, composition, thickness and spatial pattern remain open.
- PG production and remodeling require a coordinated pathway spanning cytoplasmic precursor production, membrane-associated lipid-linked intermediates and transport, extracellular polymerization/crosslinking, and controlled hydrolase/remodeling activity. Polymerase families and their coordination with division machinery are biologically distinct functions; no single generic “wall synthase” boolean is sufficient.
- Wall expansion and septal construction must be coordinated with membrane growth and cell division. Remodeling must not compromise barrier continuity or permit uncontrolled autolysis.
- A D8 wall-maintenance action therefore needs explicit target damage/turnover state, compatible precursor material, physical realizers, energy coupling, spatial/structural constraints, and an atomic AUD-089 transaction. Merely relabeling a damaged wall as repaired is invalid.

#### 13.32.4 Accessory wall components: avoid premature fixation

- Lipoteichoic acid (LTA): common across studied lactic acid bacteria and a plausible accessory reference, but its exact structure, biosynthesis and role must be selected for the synthetic profile.
- Wall teichoic acid (WTA): not universal across LAB. Some lineages lack identifiable WTA biosynthesis capacity; available *L. lactis* evidence does not justify treating a canonical WTA system as mandatory for Candidate A.
- Other wall polysaccharides, capsule/exopolysaccharide, S-layer, pili, flagella and specialized surface proteins: optional modules, not M1 defaults. Each adds synthesis, anchoring, export, maintenance, energy, environmental and inheritance dependencies.
- No diderm outer membrane, LPS layer or periplasm is included in this monoderm bundle.

#### 13.32.5 Critical transaction-matrix implications

1. Do not assume R8 (structural carbohydrate) is peptidoglycan. PG includes both glycan and peptide components and has specific precursor, carrier, polymerization and crosslinking requirements. The R1–R10 functional-pool mapping for PG precursors and wall-associated polymers remains unresolved.
2. Do not assume D6 R8 synthesis or the current D7 external-support-layer target automatically constructs a PG sacculus. G4 must define whether PG wall construction is represented as a target-specific D7 assembly instance, a more detailed structural subtype, or another justified abstraction while preserving the existing ownership/accounting rules.
3. Membrane lipid synthesis/expansion, protein insertion, transport, PG synthesis/remodeling, wall-protein export/anchoring and septal division are distinct but coupled capability/operation dependencies. Their exact operation boundaries and material/energy ledgers remain to be closed.
4. Wall remodeling and controlled degradation must preserve the G6 distinction between damage, loss of function, deconstruction/recovery and causal degradation. Released fragments are not automatically recovered usable material.
5. Membrane composition adaptation is a plausible heritable/regulatory degree of freedom, but ranges and viable transitions require empirical bounds and explicit genotype-to-phenotype machinery.

#### 13.32.6 Recommended bounded M1 envelope bundle

Recommend for confirmation:
- One bacterial-type cytoplasmic membrane using a glycerophospholipid/ester-linked-fatty-acyl reference class.
- One external peptidoglycan sacculus as the core wall.
- Accessory wall polymers/proteins left profile-selectable rather than universally required; LTA is a leading candidate accessory, WTA is not mandatory.
- No capsule, S-layer, pili, flagella, outer membrane, internal membrane organelle or specialized compartment by default.
- Predominantly cytosolic internal organization for the initial profile.

This is a conservative reference bundle, not a complete recipe or viable phenotype. It preserves flexibility in membrane composition and optional wall accessories while avoiding unsupported mandatory chemistry.

#### 13.32.7 Open closure work

Before founder-manifest population or M1 viability claims, close: (a) selected lipid headgroups/acyl-chain range and biosynthetic route; (b) PG precursor composition and source mapping; (c) PG carrier, translocation, polymerase/crosslink and hydrolase realizer set; (d) membrane/wall growth and division coordination; (e) D8 maintenance target and repair/turnover transaction; (f) ATP/energy effects and first-action feasibility; (g) wall accessory selection; and (h) compatibility with D1–D3, D6/D7, D8 and the selected environment.

No exact species/strain, wall chemistry, recipes, quantities, coefficients, kinetics, ATP costs, founder contents, viability, implementation or test result is approved or claimed. AUD-118's bundle is a recommendation awaiting user confirmation.

#### 13.32.8 Evidence references

- Chapot-Chartier MP, Kulakauskas S. 2014. “Cell wall structure and function in lactic acid bacteria.” *Microbial Cell Factories* 13(Suppl 1):S9. DOI: 10.1186/1475-2859-13-S1-S9; PMID: 25186919; PMCID: PMC4155827.
- Chapot-Chartier MP, Kulakauskas S. 2020. “Cell wall homeostasis in lactic acid bacteria: threats and defences.” *FEMS Microbiology Reviews* 44(5):538–564. DOI: 10.1093/femsre/fuaa021; PMCID: PMC7476776.
- Forster BM, Marquis H. 2012. “Protein transport across the cell wall of monoderm Gram-positive bacteria.” *Molecular Microbiology* 84(3):405–413. DOI: 10.1111/j.1365-2958.2012.08040.x; PMCID: PMC3331896.
- Eckhardt TH et al. 2013. “Transcriptional Regulation of Fatty Acid Biosynthesis in Lactococcus lactis.” *Journal of Bacteriology*. DOI: 10.1128/JB.02043-12.
- Terrak M, Kerff F. 2025. “Peptidoglycan polymerase function and regulation.” *Microbiology and Molecular Biology Reviews*. DOI: 10.1128/mmbr.00070-25.
- Zhang YM, Rock CO. 2008. “Membrane lipid homeostasis in bacteria.” *Nature Reviews Microbiology* 6:222–233. DOI: 10.1038/nrmicro1839.


### 13.33 AUD-119 — Approval of Candidate A envelope/wall reference bundle (2026-12-03)

**Status:** APPROVED by explicit user decision. **Authority:** Transformation Matrix Register §13.32 and explicit user approval on 2026-12-03.

- Approved the bounded M1 reference bundle: one bacterial-type cytoplasmic membrane using a glycerophospholipid/ester-linked-fatty-acyl reference class, an external peptidoglycan sacculus, and predominantly cytosolic organization.
- Wall-associated polymers/proteins remain variable; LTA is a leading optional accessory, WTA is not mandatory. Other surface structures remain optional and require separate compatibility/dependency review.
- No diderm outer membrane, LPS, periplasm, internal membrane organelle or specialized compartment is included by default.
- Approval selects the architecture class, not exact lipid species/ratios, PG precursor chemistry, peptide crosslinks, wall thickness, accessory composition, enzymes, transporters, coefficients or recipes.
- Peptidoglycan is a distinct heteropolymer containing glycan and peptide components. It must not be equated with R8 or treated as automatically supplied by D6 R8/D7 external-support assembly. Its precursor mapping and structural-operation representation remain open under G4.
- Wall growth and repair require precursor synthesis, membrane carrier/intermediate handling, translocation, polymerization/crosslinking, controlled remodeling and coordination with membrane growth/division. D8 repair must be an accounted operation under AUD-089, not a free condition change.
- No implementation, viable phenotype, simulation or test result is claimed.


### 13.34 AUD-120 — Minimum M1 environmental profile and nutrient-dependency proposal

**Status:** APPROVED as the bounded M1 environmental direction under AUD-121. **Authority:** explicit user approval on 2026-12-03; Matrix §13.35.

#### 13.34.1 Design objective

Define the least restrictive controlled environment that supports the intended M1 baseline—glucose uptake, strict homolactic fermentation, lactate disposition and at least one material/energy-accounted D8 maintenance action—without importing unmodeled biological biomass, hiding nutrient dependencies in complex extracts, or prematurely fixing a single natural strain's auxotrophies.

M1 does not need to reproduce every natural *L. lactis* growth condition. Candidate A is a synthetic phenotype. Natural strains provide evidence about plausible dependencies and pathway options, not mandatory nutritional limitations.

#### 13.34.2 Evidence and limitations

- Defined-medium studies show that characterized *L. lactis* strains can require supplied amino acids, vitamins and other nutrients; requirements vary by strain. One reported minimal medium supported growth with glucose, acetate, vitamins and eight amino acids, while adding more amino acids improved growth. Other genomic/defined-medium studies identify differing requirements. These results demonstrate variability; they do not prescribe the synthetic organism's medium.
- Lactococci commonly use fermentable sugars for energy and amino acids for protein synthesis. Their nutritional requirements reflect lineage- and strain-specific biosynthetic capacity. A synthetic organism may encode more complete biosynthetic pathways, but every such capability requires its own machinery, precursors and energy accounting.
- Strict homolactic fermentation is the selected D2 baseline. A low-oxygen/anaerobic baseline is the simplest environmental condition consistent with the chosen fermentative route; oxygen-dependent respiration is not enabled in M1 by this proposal.
- Peptidoglycan synthesis is not a single carbohydrate input. It requires activated amino-sugar precursors, a species-specific stem peptide, a membrane lipid carrier, translocation, polymerization and crosslinking. Some precursor-building steps consume ATP. This makes wall maintenance a major nutrient and energy closure dependency, not an automatic consequence of glucose availability.

#### 13.34.3 Recommended environmental envelope

Recommend a **controlled, aqueous, chemically defined, low-oxygen/anaerobic environment** with the following classes, subject to explicit route closure:

1. **Primary fermentable substrate:** glucose as the selected D1 acquisition substrate and D2 homolactic fermentation input. Environmental glucose is abiotic-source material with explicit identity, composition, concentration/activity, location and replenishment parameters to be selected later.
2. **Water and ionic environment:** water as the solvent and a defined set of inorganic ions/salts for osmotic, pH and enzyme-function requirements. R1's environmental acquisition/ownership representation is an explicit open interface from AUD-107; do not silently treat environmental water as already intracellular or as an ordinary D4 N/P/S source.
3. **Nitrogen, phosphorus and sulfur sources:** chemically defined abiotic inorganic source candidates, each with exact speciation, accessibility, D4 whole-source transfer and D5 route/constituent closure still required. No particular N/P/S compound or R-pool mapping is selected here.
4. **Anabolic precursor availability:** the profile must support synthesis/maintenance of proteins, membrane lipids and peptidoglycan. Whether the synthetic genome makes these precursors de novo or acquires selected abiotic small molecules (e.g. amino-acid or lipid precursors) is a genotype/route decision. Do not assume direct environmental uptake credits R2/R4/R8 without a validated functional mapping.
5. **Vitamins/cofactors:** include only those required by the selected machinery and not synthesized by the organism. Exact identities, uptake or synthesis routes, and cofactor recycling remain open. No blanket natural-strain vitamin auxotrophy is adopted.
6. **Buffering and physicochemical conditions:** specify pH control/buffer capacity, temperature, osmolarity/ionic strength and water activity as profile parameters. Numerical values await selection of compatible machinery and empirical reference bounds. Lactate accumulation and pH effects must be represented; unlimited buffering or product removal is not assumed.
7. **Energy boundary:** glucose is a material substrate with chemical energy, not a second spendable ATP ledger. D1 remains ATP-neutral for the selected passive route; D2's +2 ATP/glucose-equivalent abstraction remains specific to the strict homolactic definition. Total substrate-energy conversion, heat/dissipation and reserve feasibility remain G5 work.

#### 13.34.4 Provenance and environmental exclusions

- Use a chemically defined medium rather than yeast extract, peptone, casein, cell lysate, biomass, detritus or undefined biological extracts. This keeps the environmental source registry auditable and avoids silently importing external biological biomass/waste contrary to EVO-MAT-002.
- Chemically defined organic molecules may be considered only with explicit abiotic provenance and composition; “organic” does not by itself imply biological origin.
- No external organisms, dead biomass, biological waste or assumed ecosystem-derived detritus are introduced as routine nutrient sources.
- The founder's initial internal inventory remains a G1 time-zero condition, not environmental nutrient supply.

#### 13.34.5 Enabled and disabled M1 environmental modes

- Intended enabled baseline: glucose uptake; strict homolactic fermentation; lactate retention/export as configured; defined D8 maintenance; environmental water/ion availability; selected precursor acquisition/synthesis routes once closed.
- Not enabled by this proposal: oxygen-dependent respiration, photosynthesis, alternative fermentation end-products, motility-driven nutrient search, HGT, dormancy/sporulation, external biological feeding, reproduction or D10-dependent growth.
- Oxygen is not assumed to be a material substrate for D2. Low oxygen/anaerobic conditions are a profile environmental constraint, not a universal species property.

#### 13.34.6 Critical open interfaces before the G1 founder manifest

1. R1 water: define environmental availability, organism-associated ownership, membrane exchange and material/energy accounting; AUD-122 records the evidence review and proposal pending user approval.
2. N/P/S: choose exact abiotic source species/forms and close D4/D5 routes, all co-constituents, product destinations and energy effects.
3. PG precursors: choose the specific stem-peptide and amino-sugar precursor route, including nitrogen/carbon sources, ATP requirements, carrier-lipid recycling and wall assembly machinery. Do not equate PG with R8.
4. Membrane lipids: close fatty-acid/headgroup precursor sources, synthesis/uptake, membrane expansion and protein insertion.
5. Protein machinery: establish amino-acid supply/de novo synthesis and R2/R3 mapping for the enabled proteome and D8 maintenance proteins.
6. Vitamins/cofactors and inorganic ions: identify only those required by selected machinery and their source/recycling routes.
7. Lactate/pH: define whether lactate is retained or exported, environmental buffering and feedback on uptake/fermentation; no infinite sink.
8. G5: define founder reserve, ATP coupling of every enabled non-D1/D2 operation, and feasibility of the first transaction and first D8 repair.
9. G2/G6: map transport, biosynthesis, wall remodeling, membrane maintenance, division-independent repair and causal damage/failure behavior.

#### 13.34.7 Proposed scope decision

Recommend confirming the environment class and enabled baseline modes, while leaving all exact chemical species, concentrations, temperature, pH, buffer, amino-acid/vitamin requirements and nutrient recipes open until the capability and precursor routes are selected. A nutrient-rich but chemically defined medium is acceptable only when every supplied molecule has explicit abiotic provenance, source identity and D4/accounting treatment; complex extracts are excluded.

AUD-120 is a profile proposal, not a validated growth medium. It does not establish that Candidate A can grow, repair itself, or execute M1. No recipe, quantities, ATP costs, kinetic values, viability, implementation or tests are claimed.

#### 13.34.8 Evidence references

- Jensen PR, Hammer K. 1993. “Minimal Requirements for Exponential Growth of *Lactococcus lactis*.” *Applied and Environmental Microbiology* 59(12):4363–4366. DOI: 10.1128/aem.59.12.4363-4366.1993; PMCID: PMC195913.
- van Niel EWJ, Hahn-Hägerdal B. 1999. “Nutrient requirements of lactococci in defined growth media.” *Applied Microbiology and Biotechnology* 52:617–627.
- Bolotin A et al. 2001. “The complete genome sequence of the lactic acid bacterium *Lactococcus lactis* ssp. lactis IL1403.” *Genome Research* 11:731–753; PMCID: PMC311110.
- Chapot-Chartier MP, Kulakauskas S. 2014. “Cell wall structure and function in lactic acid bacteria.” *Microbial Cell Factories* 13(Suppl 1):S9; PMCID: PMC4155827.
- Typas A et al. 2012. “The bacterial cell wall.” *Cold Spring Harbor Perspectives in Biology* 4:a000762; PMCID: PMC3282409.


### 13.35 AUD-121 — Approval of the minimum M1 environmental envelope (2026-12-03)

**Status:** APPROVED by explicit user decision. **Authority:** user approval of the AUD-120 proposal; this section records the approved scope and its limits.

#### 13.35.1 Approved environmental class

The M1 profile shall use a **controlled, aqueous, chemically defined, low-oxygen/anaerobic environment**. The approval establishes environmental classes and intended baseline modes, not a validated medium or complete source-to-product network.

- Glucose is the selected primary fermentable substrate for the existing D1 uptake and strict homolactic D2 baseline.
- Water is present as the solvent and physical environmental material. Inorganic ions/salts are available as a defined environmental class, with exact identities and required quantities still open.
- Nitrogen, phosphorus and sulfur shall be provided from chemically defined abiotic source candidates. Exact species/speciation, D4 acquisition compatibility, D5 processing routes, complete constituent disposition and functional-pool mappings remain open.
- Anabolic precursors, amino acids, membrane-lipid precursors, vitamins and cofactors may be supplied only where required by the selected genotype and machinery and where their provenance, accessibility, ownership and accounting are explicit. The synthetic genotype is not assigned the auxotrophies of any particular natural *Lactococcus* strain.
- pH, buffering, temperature, osmolarity/ionic strength and water activity remain explicit profile parameters. No numerical values or unlimited buffer/product sink are approved.
- Chemically defined organic inputs require explicit abiotic provenance. Yeast extract, peptone, casein, lysate, undefined biological extracts, external biomass, detritus and biological waste remain excluded as default environmental sources under EVO-MAT-002.

#### 13.35.2 Approved M1 baseline scope

The approved intended environmental/baseline modes are:
1. Glucose acquisition through the selected D1 baseline.
2. Strict homolactic fermentation through the selected D2 baseline.
3. Lactate retention and/or export as a profile-configured disposition; the exact boundary flux, transport realizer, product-capacity behavior and pH feedback remain to be closed.
4. Environmental water and inorganic-ion availability, without presuming that environmental availability itself credits an intracellular inventory.
5. Selected precursor acquisition and/or biosynthesis only after the relevant G2/G3/G4/G5 dependencies and accounting routes are explicitly closed.
6. At least one material- and energy-accounted D8 maintenance action remains an M1 exit requirement under AUD-112; this environmental approval does not establish that its route is feasible.

Oxygen-dependent respiration, photosynthesis, alternative fermentation end-products, motility-driven nutrient search, HGT, dormancy/sporulation, external biological feeding, reproduction and D10-dependent growth are not enabled by this M1 environmental decision. They remain possible later profile extensions only after their own compatibility and dependency closure.

#### 13.35.3 Explicit limits and unresolved dependencies

- **R1 water remains open.** Water is an environmental solvent/material, not automatically an intracellular or spendable R1 inventory. Environmental availability, membrane exchange or transport, organism-associated ownership, osmotic/volume consequences and any modeled energy effect require an explicit interface decision.
- N/P/S source species and D4/D5 routes remain unresolved. One acquired-material inventory remains authoritative; N/P/S are composition metadata, not separate spendable inventories.
- PG precursor synthesis and assembly, membrane-lipid precursor supply, amino-acid/protein synthesis, cofactors and ions remain to be closed against the selected envelope and maintenance machinery. Peptidoglycan is not R8.
- Lactate disposition and pH feedback, founder ATP reserve, first-action feasibility and first D8 maintenance feasibility remain open.
- Exact nutrient species, concentrations, ratios, pH, temperature, buffer formulation, water activity, genotype-specific auxotrophies, kinetic parameters, ATP costs/yields and a complete growth-medium recipe are not selected by this approval.
- This approval does not establish growth, repair, viability, quantitative conservation, implementation readiness, simulation success or test results.

#### 13.35.4 Next dependency

Proceed with the R1 water interface before selecting exact nutrient species or populating the G1 founder manifest. The next audit must distinguish environmental water availability from organism-associated water state and specify how exchange, ownership, capacity/volume, osmotic effects and transaction accounting are represented without inventing a hidden water inventory or assuming that all water movement is energy-free.


### 13.36 AUD-122 — R1 water ownership, membrane exchange and osmotic interface audit

**Status:** APPROVED by user on 2026-12-04. The bounded M1 ontology, ownership boundary and passive bidirectional membrane-exchange operation are accepted; quantitative physics and calibration remain open. **Authority:** EVO-MAT-001, EVO-CONFIG-001, approved environment integration addendum, AUD-089, AUD-107, AUD-119, AUD-121 and the evidence references below.

#### 13.36.1 Scope and controlling decisions

This audit resolves the interface between environmental water, organism-owned R1 and the selected Candidate-A monoderm envelope. It does not select a quantitative water-transport law, founder quantity, medium recipe or viable operating range.

- EVO-MAT-001 defines R1 as internal functional water supporting reaction-medium and transport/processing functions. R1–R10 are organism-usable internal resources, not environmental compounds.
- Environmental materials retain their own identities and local quantities. An environmental material becomes an internal R-pool resource only through an explicit compatible operation.
- EVO-CONFIG-001 and the environment integration addendum establish that environmental water availability is represented by physical water quantity only; organism capabilities govern access, with no separate environmental-accessibility measure. Environmental patch quantities remain local.
- AUD-119 selects one bacterial-type cytoplasmic membrane and an external peptidoglycan sacculus. The membrane is the selective permeability barrier; the PG sacculus is the mechanical wall, not a second membrane or aqueous compartment.
- AUD-089 requires all post-initialization material/ownership changes to occur through explicit requests and atomic commits.
- D1 v1 is glucose-specific. D4 v1 is N/P/S-source acquisition into the single acquired-material inventory. Neither silently defines water exchange or credits R1.

#### 13.36.2 Biological evidence

Bacterial cytoplasmic membranes are semipermeable. Water moves across them in response to osmotic differences; changes in external osmolality affect intracellular hydration, cell volume, turgor and envelope integrity. Hypo-osmotic change can drive influx and increased turgor; hyperosmotic change can drive efflux, reduced volume/turgor and plasmolysis.

A water-permeable aquaglyceroporin has been functionally characterized in *Lactococcus lactis*. This establishes an optional, biologically plausible channel mechanism for a Candidate-A-like reference lineage, not a universal requirement for the synthetic founder.

Bacterial osmotic adaptation can also change intracellular solute content. In *L. lactis*, OpuA-mediated glycine-betaine uptake is an ATP-dependent compatible-solute transport system responsive to osmotic stress. It is solute transport, not active pumping of water. Any compatible-solute uptake/synthesis/release or ion regulation must be represented as its own material/energy operation.

Water-driven turgor mechanically loads the PG sacculus and affects wall growth/remodeling. R1 quantity, cell volume and wall condition therefore cannot be treated as unrelated variables.

#### 13.36.3 Recommended ontology and ownership

- **Environmental water:** a locally quantified environmental material in the environmental patch/material system. It is not an environmental R1 pool.
- **R1:** the single organism-owned functional water pool representing available intracellular water for reaction-medium and transport/processing functions. Environmental quantity is not credited to R1 until an explicit transfer commits.
- Do not create a second cell-water, hydration or environmental-accessibility inventory that duplicates environmental water or R1. Cell volume and hydration consequences are coupled physical state, not duplicate water pools.
- Water chemically consumed, generated or retained in products/structures is accounted within the relevant operation's composition at the declared model resolution; it cannot simultaneously remain counted as free R1 water. No separate hydration-shell inventory is required unless a later behavior demonstrates the need.
- G1 may independently declare initial environmental water and founder R1 as time-zero conditions, without a fabricated prehistory. After time zero, exchange uses the normal operation/commit contract.

#### 13.36.4 Proposed M1 exchange operation

Recommend a dedicated supporting atomic material-transfer operation, candidate canonical ID **mvs.water.passive_membrane_exchange**, using the existing shared transformation engine and AUD-089.

- It represents **bidirectional passive water flux** across the cytoplasmic membrane. Net direction follows the transmembrane water chemical-potential/osmotic gradient; it is not one-way nutrient uptake.
- Baseline physical realization is finite water permeability of the lipid membrane. Aquaporin/aquaglyceroporin channels may later evolve as additional or replacement permeability realizers and alter effective flux capacity; they are not required as a universal founder feature.
- The PG sacculus constrains deformation, turgor and cell-volume response; it is not treated as the selective membrane.
- A request identifies the organism, local environmental source patch/material, current R1 state, membrane structure/version, effective permeability, relevant area/geometry, osmotic driving condition, current volume/wall constraints, requested interval/extent and operation version.
- Feasibility is bounded by actual environmental water quantity, current R1, membrane permeability, the driving gradient, geometry and declared structural constraints. Passive flux cannot draw from an empty source, exceed modeled destination limits or proceed against its driving gradient.
- At equilibrium, net exchange is zero. The initial abstraction needs only a signed net transfer over a declared interval; no per-molecule simulation is implied.
- **Influx:** debit local environmental water and credit R1 by the same represented quantity. **Efflux:** debit R1 and credit the local environmental water material by the same quantity. This is location/ownership movement, not chemical conversion; all quantities use one consistent declared basis.
- **Direct ATP effect of passive water passage:** zero. This is mechanism-specific and does not make osmotic adaptation cost-free or establish a zero total-energy effect. If the model represents mechanical work, stored turgor/free energy or dissipation associated with osmotic equilibration, account for it separately from ATP. ATP or ion-gradient costs for compatible-solute acquisition, solute synthesis, ion pumping, membrane remodeling or regulation belong to their own operations.
- A zero-gradient/zero-permeability no-op has no material effect. Failed, rejected, deferred or interrupted requests make no partial authoritative change.

This is proposed as a supporting atomic operation, not a new resource family, D-category, D1/D4 relabeling or second engine. Its addition and exact canonical contract require user approval. Its flux equation, time discretization and implementation schema remain undecided.

#### 13.36.5 Coupling to volume, turgor and wall mechanics

- R1 quantity is not identical to cell volume. Volume also depends on solutes, macromolecules, internal organization and structural geometry.
- Water exchange changes hydration and contributes to volume/turgor. Turgor loads the PG sacculus; excessive influx can threaten envelope integrity, while water loss can reduce turgor and alter concentration/crowding.
- The quantitative relationship among water activity, intracellular/extracellular osmotic state, membrane permeability, cell volume, wall elasticity, turgor and damage limits remains open. Avoid arbitrary independent values where a consistent physical model should derive them.
- “Aqueous” does not establish isotonicity or a viable water-activity range. Medium composition and founder intracellular state must eventually be mutually compatible.

#### 13.36.6 Environment and conservation integration

- Environmental water quantity remains a physical material quantity at patch level; no separate environmental accessibility scalar is added.
- Organism membrane structure/permeability and expressed channels determine the organism-side exchange mechanism. Local environmental material quantity and physical conditions determine the external side of feasibility.
- In a CLOSED world, water may move between environmental material and organism R1 but cannot appear from or disappear into an unmodeled reservoir. Initial total water is finite and accounted. OPEN/RESERVOIR boundaries use explicit source/sink transactions under existing boundary rules.
- Spatial exchange uses only water at actual accessible boundary patches; no automatic pooling across an organism footprint.
- Water exchange does not itself alter environmental pH, salinity or temperature. Such changes follow underlying material/energy processes; condition variables cannot create or destroy water.

#### 13.36.7 Open decisions and limits

1. User approval of the separate supporting atomic operation and ontology is pending.
2. Exact water quantity basis (mass/moles/volume), density conversion and environmental phase/speciation are not selected.
3. Water-activity/osmotic-potential relation, flux equation, permeability coefficient, membrane-area scaling, temperature dependence and time-step integration are not selected. Any water-activity/osmotic descriptor must be derived from represented water and dissolved-material state, not introduced as an independent environmental accessibility or competing water-availability field.
4. Founder R1 quantity, internal solute composition, environmental source quantities, water activity and compatible operating range are not selected.
5. Exact cell-volume relation, PG mechanical parameters, turgor bounds and osmotic damage/lysis criteria are not selected.
6. Aquaporin/aquaglyceroporin identity, abundance and regulation are optional heritable traits, not selected.
7. Active solute/ion regulation, compatible-solute uptake/synthesis/release, energy coupling and stress-response machinery remain separate optional route decisions.
8. No exact recipe, concentrations, transport capacity, coefficient, quantitative conservation proof, viable phenotype, implementation or test result is claimed.

#### 13.36.8 Approved M1 decision (2026-12-04)

Approve this bounded M1 interface:
- Keep environmental water as a physical environmental material quantity and R1 as the organism-owned internal functional water pool.
- Add a separate supporting atomic operation for bidirectional passive membrane water exchange; do not overload glucose-specific D1 or N/P/S-specific D4.
- Make baseline exchange passive and gradient-driven, with no direct ATP debit/credit for water passage itself.
- Treat finite membrane water permeability as a structure property; aquaporins/aquaglyceroporins remain optional evolutionary additions, not required founder machinery.
- Treat PG as the mechanical wall constraining turgor/volume response, not as a second selective membrane.
- Leave osmotic solute/ion regulation and quantitative flux/volume/turgor laws unresolved pending separate evidence-backed closure.

#### 13.36.9 Acceptance cases (specified, not executed)

- **R1-01:** Environmental water remains environmental material, not an R1 pool.
- **R1-02:** G1 independently initializes environmental water and organism-owned R1 without fabricated prehistory.
- **R1-03:** Influx transfers equal quantity from environment to R1 in one atomic commit.
- **R1-04:** Efflux transfers equal quantity from R1 to the appropriate local environment patch in one atomic commit.
- **R1-05:** Passive net flux follows the declared water-potential gradient and cannot proceed against it.
- **R1-06:** Zero gradient yields zero net flux under the declared equilibrium abstraction.
- **R1-07:** No environmental water means no positive influx; no available R1 means no positive efflux.
- **R1-08:** Direct ATP delta is zero for passive water passage; this does not assert zero total-energy transfer. Solute-regulation energy effects remain separate.
- **R1-09:** Membrane permeability/area and capacity constrain flux; no environmental accessibility field is created.
- **R1-10:** PG mechanical constraints and membrane selective permeability remain distinct.
- **R1-11:** Water amount, cell volume and turgor are not identical or duplicate inventories.
- **R1-12:** Bound/chemically incorporated water is not double-counted in free R1.
- **R1-13:** Optional aquaporin expression may alter permeability without becoming mandatory.
- **R1-14:** Compatible-solute or ion-based osmotic adjustment has its own material/energy transaction.
- **R1-15:** CLOSED-world exchange conserves total environmental plus organism-associated water.
- **R1-16:** Failed/retried requests obey AUD-086–089 identity, idempotency and atomicity.
- **R1-17:** Local patch quantities remain local; no footprint-wide automatic pooling occurs.
- **R1-18:** Numerical flux, volume/turgor and viability claims await chemistry/physics and calibration.

#### 13.36.10 Evidence references

- Foster AJ, van den Noort M, Poolman B. 2024. “Bacterial cell volume regulation and the importance of cyclic di-AMP.” *Microbiology and Molecular Biology Reviews* 88(2):e00181-23. DOI: 10.1128/mmbr.00181-23; PMCID: PMC11332354.
- Bremer E, Krämer R. 2019. “Responses of Microorganisms to Osmotic Stress.” *Annual Review of Microbiology* 73:313–334. DOI: 10.1146/annurev-micro-020518-115504.
- Froger A et al. 2001. “Functional characterization of a microbial aquaglyceroporin.” *Microbiology* 147:1129–1138. DOI: 10.1099/00221287-147-5-1129. Demonstrates a water- and glycerol-permeable MIP in *Lactococcus lactis*; it does not establish a universal requirement.
- van der Heide T, Poolman B. 2000. “Osmoregulated ABC-transport system of Lactococcus lactis senses water stress via changes in the physical state of the membrane.” *Proceedings of the National Academy of Sciences* 97(13):7102–7106. DOI: 10.1073/pnas.97.13.7102; PMCID: PMC16506. OpuA is an ATP-dependent compatible-solute transporter, not a water pump.
- Chapot-Chartier MP, Kulakauskas S. 2014. “Cell wall structure and function in lactic acid bacteria.” *Microbial Cell Factories* 13(Suppl 1):S9. DOI: 10.1186/1475-2859-13-S1-S9; PMCID: PMC4155827.

## 13.37 AUD-124 — Supporting atomic operation contract: passive membrane water exchange

**Status:** Contract specified at the abstract interface level. This operationalizes approved AUD-122/AUD-123; it does not select a quantitative physical law or claim implementation.

### 13.37.1 Identity and architectural placement

- Canonical operation ID: mvs.water.passive_membrane_exchange; contract version 1.
- Class: supporting atomic material-transfer operation. It is not a new D-category, R-type, process coordinator, or transformation engine.
- Uses the existing operation-request/evaluation/atomic-commit architecture and AUD-086–089 identity, idempotency, provenance, accounting and commit rules.
- Environmental source/destination is one specific local environment patch and its environmental-water material inventory. Organism-side pool is its single organism-owned R1 inventory.
- Environmental water is not an environmental R1 pool. No separate environmental-accessibility scalar and no footprint-wide pooling.

### 13.37.2 Request contract

A request must identify: operation ID/version; stable operation/request identity and idempotency key; organism identity; specific local patch; environmental-water material and organism R1 pool; cytoplasmic-membrane structure identity/version, condition and represented effective permeability; modeled membrane/environment contact boundary or extent; profile/configuration version; evaluation state version/snapshot; provenance; and requested evaluation interval/extent in the profile's declared quantity/time basis.

The request expresses intent only. It must not debit, credit, reserve, or otherwise mutate authoritative state. A requested amount is not proof that the amount is physically realizable.

### 13.37.3 Evaluation interface and physical direction

The evaluator reads a consistent snapshot. Relevant inputs, where represented, include local environmental-water quantity and phase/state; current R1 quantity; membrane existence, integrity/condition, effective permeability and contact area/extent; transmembrane water chemical-potential or equivalent osmotic/water-potential difference derived from modeled state; intracellular/extracellular solute state and other determinants required by the selected physical model; R1/environment source and destination capacities; volume/turgor/wall constraints where explicitly modeled; and the profile-versioned physical relation with declared units, domain and validity conditions.

Define signed realized net transfer q on one common represented water-quantity basis:
- q > 0: environmental patch → organism R1 (influx).
- q < 0: organism R1 → the same local environment patch (efflux).
- q = 0: no net transfer and no material commit effect.

The sign of nonzero passive net transfer must agree with the modeled water-potential driving direction. The operation cannot move water against that direction as passive flux. At zero driving difference or zero effective permeability, represented net flux is zero. Contract v1 records net transfer only; it does not require gross bidirectional molecular counterflux bookkeeping.

**No flux equation is selected here.** If the profile lacks a validated water-potential relation, permeability/area law, units, or required state variables, evaluation returns unresolved/not evaluable; it must not invent a transfer quantity. The interface permits a later approved, versioned physical model without changing ownership.

### 13.37.4 Feasibility and bounds

For influx, q cannot exceed locally available environmental water or available R1 destination capacity. For efflux, abs(q) cannot exceed available R1 or any explicitly modeled local environmental destination capacity. The evaluator must also enforce the physical model's domain and enabled volume/turgor/mechanical constraints.

No source may be overdrawn; no destination may exceed a declared capacity. Missing required capacity or physical-state information is unresolved, not an implicit infinite capacity. Environmental quantities remain local to the identified patch. A request spanning multiple patches requires separately identified/evaluated operations unless a distinct approved contract later defines otherwise.

### 13.37.5 Atomic effects and accounting

For accepted nonzero q, one AUD-089 atomic transaction applies exactly one equal-quantity transfer:
- Influx: debit abs(q) from the identified environmental patch's environmental-water inventory; credit abs(q) to organism-owned R1.
- Efflux: debit abs(q) from organism-owned R1; credit abs(q) to the same identified local environment patch.

Debit and credit use the same represented material identity, quantity basis and amount. This operation transfers water; it does not convert, synthesize, destroy it, or credit another R-pool. Bound or chemically incorporated water is not simultaneously counted as free environmental water or free R1.

Direct ATP delta for passive water passage is exactly zero under AUD-122. This does not claim total energy transfer is zero. If the selected model represents mechanical work, turgor/elastic energy storage, or dissipation, those effects must be separately represented and accounted in the same atomic transaction under the relevant energy model. If outside profile scope, omission must be explicit; no unmodeled ATP surcharge or credit may be invented.

For q = 0, there is no water debit/credit and no material-transfer commit. Any independent diagnostic is not an inventory mutation. Material, any modeled energy effects, ownership, provenance, operation execution and transaction outcome commit atomically for nonzero transfer.

### 13.37.6 Outcomes, failure and retry

Outcomes distinguish:
- accepted: signed realized transfer fully specified and feasible for commit.
- rejected: a defined invariant/feasibility condition is violated (e.g. missing membrane, wrong passive direction, insufficient source quantity, or destination-capacity violation).
- deferred: required state is temporarily unavailable or stale and can be reevaluated against a fresh snapshot.
- unresolved: physical law, units, parameters or state representation is not defined well enough for a defensible transfer.

No debit, credit, partial transfer or implicit reservation occurs for rejected, deferred or unresolved outcomes. A stale snapshot must be reevaluated; prior evaluation cannot authorize commit against changed state. Commit-time validation preserves atomicity and prevents overdraw/capacity races. Repeating the same idempotency key returns the prior recorded outcome/commit and cannot duplicate transfer. A new evaluation after state change requires a new request identity under shared identity rules. No resource reservation is introduced; any future reservation mechanism requires its own typed contract and approval.

### 13.37.7 Output and provenance record

The result/transaction record exposes request and idempotency identity; canonical operation and contract version; organism and local patch; source/destination inventory identities; membrane identity/version; profile and physical-model version; state snapshot/version; evaluation outcome/reason; signed realized q and quantity basis; exact material debit/credit; direct ATP delta (zero); any explicitly modeled non-ATP energy effects; provenance; and commit/transaction identity and resulting state version. Non-committing outcomes explicitly state that no authoritative inventory effect occurred.

### 13.37.8 Process coordination and evolvability

D8 may coordinate membrane/wall maintenance, but exchange remains its own independently requested and committed atomic operation. D8–D10 do not own or directly mutate environmental-water or R1 inventories. Membrane permeability, effective area, integrity, regulation and optional channel realizers may vary heritably subject to biological compatibility, viable intermediate states and ordinary material/energy accounting. Aquaporins/aquaglyceroporins are optional alternatives, not mandatory founder machinery. Active ion transport and compatible-solute uptake/synthesis are separate operations with their own material and energy effects.

### 13.37.9 Acceptance coverage and explicit non-claims

AUD-122 cases R1-01–R1-18 remain applicable. Contract-specific extensions:
- R1-19: Influx transfers equal quantities from one local environmental patch to R1 in one atomic commit.
- R1-20: Efflux transfers equal quantities from R1 to that same local patch in one atomic commit.
- R1-21: Transfer direction agrees with modeled passive driving gradient; opposing passive transfer is never committed.
- R1-22: Missing/invalid physical law, units or required state yields unresolved/not evaluable with no inventory mutation.
- R1-23: Local source exhaustion and destination capacity prevent overdraw/overflow, including commit-time state changes.
- R1-24: Stale snapshots, failures and retries cannot create partial/duplicate effects; idempotency returns prior result.
- R1-25: Direct ATP delta is zero; represented mechanical/other energy effect is separately accounted atomically.
- R1-26: Zero permeability, zero driving difference or zero realized net flux produces no material-transfer commit.
- R1-27: No environmental R1 pool, accessibility scalar, nonlocal pooling or duplicate free/bound-water ownership is introduced.

R1-01–R1-27 are specified acceptance coverage, **not executed tests**. Unresolved: quantity units/basis, water activity/osmotic-potential derivation, flux equation, permeability/area scaling, temperature/time integration, physical-model calibration, founder/environment quantities, cell-volume/turgor/PG mechanics and quantitative energy coupling. No implementation, test passage, quantitative conservation proof, simulation, or organism viability is claimed.

## 13.38 AUD-125 — M1 peptidoglycan synthesis, sacculus assembly and maintenance pathway audit

**Status:** Evidence-based pathway architecture and interface gaps documented. This is a pathway-closure audit and recommendation, not approval of a specific strain, exact PG chemotype, enzyme inventory, quantitative recipe, or implementation.

### 13.38.1 Scope and governing decisions

- Applies to the approved M1 synthetic monoderm, lactic-acid-bacterium-like heterotroph (AUD-117), with one bacterial-type cytoplasmic membrane, external PG sacculus and predominantly cytosolic organization (AUD-119).
- PG is a glycopeptide polymeric mesh surrounding the cytoplasmic membrane. It mechanically supports cell shape and helps resist turgor/osmotic lysis. It is not a selective membrane and is not interchangeable with R8 structural carbohydrate.
- PG is a composite material: alternating GlcNAc/MurNAc glycan strands plus peptide stems and cross-links. Its full constituent vector includes carbohydrate, amino-acid/peptide, and carrier-linked precursor contributions. R8 alone cannot represent the complete PG sacculus.
- PG biosynthesis, D7 structural incorporation, remodeling, recovery and loss remain distinct operations under AUD-089. No free structural status update or implicit material creation is allowed.
- Reference evidence: Chapot-Chartier & Kulakauskas 2014 and 2020; Delcour et al. 1999; Galinier et al. 2023; Rohs & Bernhardt 2021; Kahne & Ruiz 2022; Terrak & Kerff 2025.

### 13.38.2 Evidence-supported pathway stages

The general bacterial pathway is organized into the following coupled stages. Exact enzyme complements and chemistry vary by lineage and are not fixed by this audit.

1. **Cytoplasmic precursor production.** UDP-GlcNAc is produced through an organism-specific amino-sugar pathway. MurA/MurB convert the activated sugar precursor toward UDP-MurNAc. MurC–MurF and relevant racemases/ligases assemble the peptide stem. Additional side-chain or cross-bridge synthesis/attachment may occur at a species-specific point. These steps require declared carbon/nitrogen inputs, amino-acid stereochemistry, cofactors and route-specific energy; the Mur ligase reactions include ATP-dependent steps.
2. **Membrane-carrier loading and lipid-linked precursor assembly.** MraY transfers the MurNAc-peptide precursor to undecaprenyl-phosphate carrier to form Lipid I; MurG adds GlcNAc to form Lipid II. Some lineages add peptide side-chain components at different points in this sequence. Carrier identity, carrier synthesis, activation, availability, use and recycling are material-accounting requirements, not a free shuttle.
3. **Translocation across the cytoplasmic membrane.** Lipid II is moved from the inner to outer membrane leaflet by an appropriate flippase system. MurJ is a major reference; FtsW has a specialized role associated with septal synthesis in characterized systems. The M1 profile must choose compatible machinery rather than assuming all candidate flippases are interchangeable.
4. **Glycan polymerization and peptide cross-linking.** Extracytoplasmic glycosyltransferase activity extends GlcNAc–MurNAc glycan strands. Transpeptidase activity cross-links peptide stems/bridges to the existing sacculus. Class A PBPs can combine glycosyltransferase and transpeptidase activities; class B PBPs provide transpeptidase activity and partner SEDS glycosyltransferases such as RodA/FtsW in relevant systems. The enzyme set and division/shape context are lineage-dependent.
5. **Carrier recycling.** After precursor incorporation, the lipid carrier is released in a phosphorylated state and must be returned to a reusable form by explicit dephosphorylation/recycling chemistry. Carrier molecules are not consumed once per PG repeat unit and cannot be duplicated or silently regenerated.
6. **Controlled remodeling and maintenance.** PG hydrolases and tailoring enzymes create space for insertion, adjust cross-linking/architecture, support septal remodeling and daughter-cell separation, and participate in turnover. Hydrolysis is not synonymous with recovery: every released fragment, soluble product, retained material and residual must receive explicit disposition. Hydrolase activity must be spatially/temporally coordinated with synthesis so that remodeling does not undermine envelope integrity.
7. **Growth/division coordination.** New PG insertion, membrane expansion, cell-shape control and division must be coordinated. In rod-shaped models elongasome and divisome systems are distinguishable; in ovococcal lactic-acid-bacterial references, spatial organization differs and cannot be imported as a generic rod-shaped MreB programme. The chosen M1 morphology and reproductive strategy will determine which spatial machinery is required.

### 13.38.3 Candidate A reference implications

- *Lactococcus lactis* is a useful ovococcal lactic-acid-bacterial reference for the approved metabolic direction, but its PG chemotype is not a universal LAB template.
- LAB PG stem peptides commonly use L-Lys in position three in *L. lactis* and many lactobacilli; *Lactiplantibacillus plantarum* is a contrasting reference with meso-diaminopimelic acid in that position and direct cross-linking in described systems. *L. lactis* commonly uses a D-Asp-containing interpeptide bridge. These are alternative lineage-specific chemistries, not parts to combine arbitrarily.
- LAB PG can also vary in terminal stem residues, peptide amidation, glycan acetylation/deacetylation and accessory wall polymers. Such variation affects structure and physiology. No single chemotype, cross-bridge, modification pattern or accessory polymer is selected here.
- The broad glycan repeat and lipid-carrier pathway are useful conserved reference abstractions; exact M1 stem peptide, cross-bridge, modifications and enzyme complement require a later coherent genotype/pathway selection.

### 13.38.4 Material ownership and D1–D7 interface findings

- PG precursors must be represented as explicitly identified chemical material species with complete composition vectors and inventory ownership. The pathway must account all carbon, nitrogen, phosphorus, sulfur and other represented constituents across substrates, activated intermediates, co-substrates, products, carrier forms, coproducts, residuals and releases.
- D4/D5 remain the environmental acquisition and processing interfaces. They do not automatically supply UDP-GlcNAc, UDP-MurNAc-peptide, amino acids, D-Ala-D-Ala, D-Asp, lipid carrier or any PG precursor. Each source-to-precursor path needs its own validated acquisition/processing route or a declared founder time-zero inventory under G1.
- D6 currently defines target classes R3, R5, R10, R7 and R8. None is approved as a complete PG precursor pool. R8 is not a substitute for glycopeptide PG. No new R-type is introduced by this audit.
- D7 currently defines selective membrane, external support layer and internal machinery target interfaces. The external-support interface is not yet chemically sufficient to represent PG. A PG-specific D7 target/assembly interface is therefore required before PG can be constructed as an authoritative structure-owned sacculus. This may extend D7's target-specific contract; it does not create a new transformation category or authorize R8 double counting.
- The lipid carrier is a reusable pathway participant. Its free, loaded, translocated, released and recycled states must be represented without simultaneous duplicate ownership. Carrier recycling is an operation with material and energy effects, not a zero-cost assumption.
- PG structure-owned composition must include the complete incorporated glycan and peptide/cross-link material. Unincorporated Lipid II, carrier, intermediates and enzymes remain separately owned; enzymes are catalysts/structures, not consumed PG monomers unless the selected chemistry explicitly says otherwise.

### 13.38.5 D8 maintenance and failure interfaces

- D8 coordinates PG precursor supply, localized synthesis, hydrolase-mediated remodeling, repair, replacement and controlled dismantling through separate underlying atomic requests/commits. D8 does not own a PG ledger.
- Repair is not a scalar condition reset. It requires compatible PG precursor, carrier availability, machinery, localized incorporation, hydrolase coordination where required, and explicit energy effects.
- Replacement of a PG region/component requires explicit supersession and disposition of the old material plus incorporation of new material; no silent overwrite.
- Controlled dismantling, normal turnover, accidental damage and causal loss/degradation remain distinct. Material released by hydrolases is not automatically credited to free R-pools; only chemically identified, actually recovered products can be credited.
- Membrane and PG maintenance are mechanically coupled but remain distinct structure/material systems. The PG sacculus constrains turgor/volume; it is not a second selective water barrier under AUD-122.

### 13.38.6 Energy and process dependencies

- ATP/energy costs are route-specific. Cytoplasmic precursor synthesis includes ATP-dependent ligation steps; other activation, carrier recycling, transport and polymerization steps require evidence-based energetic treatment. Do not assign a single generic ATP cost per PG repeat or assume all stages are ATP-neutral.
- ATP is accounted in the energy ledger separately from R1–R10 and from material composition. Any substrate-energy conversion, ion gradient or other energy store used by a route must be explicitly declared and atomically coupled to its material effects.
- Machinery/capabilities required include precursor synthesis, membrane carrier production/recycling, lipid-linked precursor assembly, translocation, polymerization, cross-linking, controlled hydrolase activity and regulation. The founder may possess these as fully formed time-zero state under G1; descendants must acquire/maintain/alter them through ordinary mechanisms.
- PG synthesis and remodeling require an existing functional membrane and appropriate external-face machinery. The fully formed founder can begin with a completed sacculus; post-t0 repair/expansion requires the full selected route. This is a founder initial condition, not a runtime exception.
- No exact ATP coefficients, energy yields, kinetic rates, precursor ratios, enzyme abundances or viability thresholds are approved.

### 13.38.7 Recommended next closure sequence

1. Select a coherent M1 PG chemotype reference bundle (stem peptide, cross-bridge, terminal residue and any essential modifications), using one reference lineage as the anchor rather than mixing species-specific mechanisms.
2. Map every required precursor to either a declared G1 founder inventory or a closed D4/D5/D6 source/synthesis route; explicitly resolve where current R1–R10 pools are insufficient.
3. Define the reusable undecaprenyl-phosphate carrier lifecycle and the lipid I/lipid II material identities and state transitions.
4. Select compatible M1 flippase, glycan polymerase, transpeptidase and hydrolase/remodeling machinery for the chosen cell morphology.
5. Extend D7 with a PG-specific structural assembly target and complete composition/ownership contract; reconcile D8 repair/turnover interfaces.
6. Close route-specific energy and constituent accounting, then define executable acceptance cases and tests.

### 13.38.8 Acceptance coverage and non-claims

Proposed acceptance coverage (not executed):
- **PG-01:** UDP-GlcNAc and UDP-MurNAc-peptide precursor synthesis accounts all inputs, intermediates, cofactors, energy and coproducts.
- **PG-02:** Stem peptide stereochemistry and chemotype match the selected profile.
- **PG-03:** Side-chain/cross-bridge construction occurs at the selected pathway stage and is not duplicated.
- **PG-04:** MraY/MurG-linked carrier loading yields explicitly accounted Lipid I/Lipid II.
- **PG-05:** Carrier availability and recycling prevent creation or double ownership of carrier.
- **PG-06:** Flippase translocation moves the same precursor across the membrane without creating/destroying material.
- **PG-07:** Glycan polymerization and peptide cross-linking consume compatible precursor and credit complete PG composition.
- **PG-08:** PG is not represented as R8 alone and is not counted simultaneously as free precursor and structure-owned material.
- **PG-09:** Remodeling/hydrolase activity creates only explicitly accounted fragments/products and preserves structure/condition invariants.
- **PG-10:** Repair, replacement, dismantling and causal loss are distinct operations with explicit disposition.
- **PG-11:** PG insertion is coordinated with membrane growth and the selected M1 morphology/division machinery.
- **PG-12:** ATP/energy and constituent ledgers commit atomically with each material/structural effect.
- **PG-13:** Failed, stale and retried operations cannot create partial or duplicate material effects under AUD-086–089.
- **PG-14:** Founder time-zero PG may be initialized under G1; post-t0 changes and all descendants use ordinary transactions.
- **PG-15:** The selected precursor, carrier, polymerase, cross-linking and hydrolase machinery form a dependency-closed path for each enabled PG operation.

This audit does not select a PG chemotype, strain, exact precursor recipe, enzyme inventory, carrier quantities, D6/R-pool mappings, D7 implementation, ATP coefficients, kinetics, geometry, wall thickness or mechanical parameters. It does not claim a complete material/energy proof, implementation, test passage, simulation or viable phenotype.


## AUD-126 — M1 peptidoglycan chemotype: *Lactococcus lactis*-like reference target

**Status:** The *L. lactis*-like reference anchor is approved for M1 design. The detailed chemotype below is a proposed coherent target for explicit user review; it is not yet an approved exact strain, genotype, complete recipe, or executable pathway.

### 1. Proposed core chemotype

Use one internally coherent, *L. lactis*-like LAB pattern:

- **Glycan backbone:** alternating N-acetylglucosamine (GlcNAc) and N-acetylmuramic acid (MurNAc), joined through the characteristic beta-1,4 glycosidic linkage. Each MurNAc carries a peptide stem.
- **Peptide stem reference:** L-Ala–gamma-D-Glu–L-Lys–D-Ala–D-Ala. The D-Glu may occur as the corresponding amidated D-isoglutamine form in characterized material; the exact M1 state and maturation rule remain to be selected.
- **Cross-bridge reference:** a single D-Asp residue attached to the epsilon-amino group of position-3 L-Lys, connecting to the D-Ala at position 4 of a neighboring stem. This is the D-Asp-bridged L-Lys pattern documented for *L. lactis* MG1363 and other examined LAB, not a universal LAB rule.
- **Terminal stem:** D-Ala–D-Ala is the M1 reference. Do not import the D-Ala–D-Lac alternative associated with other LAB chemotypes or engineered substitutions.
- **Cross-bridge maturation:** D-Asp amidation to D-Asn is a documented *L. lactis* modification. Treat its extent as an explicit heritable/regulated profile property, not a fixed universal percentage or an assumed all-or-none rule.
- **Glycan/peptide modifications:** O-acetylation, N-deacetylation, and other amidation are optional profile properties. They are not mandatory founder features and require their own chemistry, machinery, and accounting if enabled.
- **Network architecture:** cross-link density, glycan strand length, spatial distribution, and wall thickness remain profile/physical-model parameters. No numeric values are selected.

### 2. Compatibility and anti-mixing constraints

- Do not substitute meso-diaminopimelate (mDAP) at stem position 3 or use the direct D-Ala-to-mDAP cross-link characteristic of the contrasting *Lactiplantibacillus plantarum* reference while retaining the L-Lys/D-Asp bridge.
- Do not substitute L-Orn, L-Ala oligomer bridges, or D-Lac termini without selecting and auditing a different coherent chemotype.
- Enzyme and pathway choices must be compatible with the selected substrate stereochemistry, stem composition, bridge attachment, timing of bridge addition, and morphology. Similar enzyme names across organisms do not prove interchangeable specificity.
- The reference does not require adoption of an entire natural strain genome, its auxotrophies, regulation, or every accessory wall component.

### 3. Precursor and pathway implications

The proposed chemotype requires explicit identities and supply paths for, at minimum:

1. UDP-GlcNAc.
2. UDP-MurNAc and UDP-MurNAc-pentapeptide.
3. L-Ala, D-Glu (or the explicitly selected amidated form), L-Lys, D-Ala and the D-Ala–D-Ala dipeptide.
4. D-Asp for the interpeptide bridge, plus the selected amidation substrate/donor and machinery if D-Asn formation is enabled.
5. Undecaprenyl-phosphate carrier and its loaded, translocated, released, and recycled states.
6. Any selected glycan/peptide modification substrates and cofactors.

The familiar reference pathway uses Glm-family enzymes for UDP-GlcNAc supply; MurA/MurB and MurC–MurF for UDP-MurNAc-pentapeptide production; D-Ala racemase and D-Ala-D-Ala ligase for the terminal dipeptide; RacD/AslA-type activities for D-Asp production and bridge attachment in the characterized *L. lactis* system; MraY/MurG for lipid I/II formation; compatible flippase and polymerization/cross-linking machinery; and carrier recycling. These are pathway reference functions, not yet a selected M1 enzyme/gene inventory.

Every precursor must be supplied by a closed, constituent-balanced D4/D5/D6 route or explicitly declared in the G1 founder manifest. No environmental compound is presumed bioavailable, and no precursor is silently credited to R2, R3, R4, R5, R8, or another existing R-pool. In particular, R8 is not a proxy for the complete glycopeptide sacculus.

### 4. Matrix and transaction consequences

- Preserve PG as a distinct composite structural material owned by the PG sacculus after incorporation. Its full glycan, stem peptide, cross-bridge, and enabled modifications are included in structure-owned composition.
- D6 may synthesize or modify explicitly defined precursor/material species only through separately specified target interfaces; D7 requires a PG-specific structural assembly target extending the current generic external-support contract.
- Undecaprenyl carrier is reusable process material, not a PG repeat-unit constituent. Its state transitions and ownership must be explicit; it cannot be consumed once per repeat or duplicated across free, loaded, translocated, and recycled inventories.
- D8 coordinates precursor supply, insertion, remodeling, repair, replacement, and turnover. The underlying operations retain separate identities and atomic AUD-089 commits. Hydrolase products are not automatically recoverable.
- Material, constituent, carrier, ATP, and any explicitly modeled non-ATP energy effects must be reconciled at each commit. No generic ATP cost per repeat, zero-cost synthesis assumption, or fixed recycling efficiency is approved.
- The time-zero founder may contain a completed sacculus and its declared machinery under G1. All post-t0 synthesis, repair, remodeling, and descendant construction use normal operations and transaction accounting.

### 5. Unresolved before pathway closure

- Exact D-Glu/D-iGln state, D-Asp/D-Asn amidation extent and regulation, and any additional M1 modifications.
- Exact precursor identities, source species, abiotic provenance, D4/D5/D6 mappings, and full composition/energy balances.
- Whether every required precursor is synthesized de novo or selected for defined environmental acquisition; no medium additions are approved here.
- M1 carrier identity/chain-length details, carrier-pool capacity, recycling chemistry and quantitative lifecycle.
- Exact *L. lactis*-compatible M1 enzymes/genes, flippase, glycan polymerase, transpeptidases, hydrolases, localization, regulation, and division coordination.
- D7 PG-specific assembly contract, D8 operation-level contracts, route-specific ATP/energy coupling, kinetic parameters, morphology, mechanical properties, and executable validation.

### 6. Acceptance cases

Proposed PG-16–PG-24 extend the AUD-125 suite; specified, not executed:

- **PG-16:** stem stereochemistry and residue order match the selected chemotype.
- **PG-17:** bridge attachment and cross-link direction are chemically compatible with L-Lys/D-Asp.
- **PG-18:** D-Asp amidation is represented as a declared, balanced modification with no assumed fixed fraction.
- **PG-19:** D-Ala-D-Ala termini are not silently replaced by D-Ala-D-Lac.
- **PG-20:** mDAP-direct, ornithine, and alternative bridge chemotypes cannot enter the M1 route without an explicit profile transition.
- **PG-21:** all precursor identities have either a closed supply route or explicit G1 inventory; unknown is not zero.
- **PG-22:** no precursor is double-counted across R-pools, acquired inventory, free material, carrier states, and structure-owned PG.
- **PG-23:** carrier recycling conserves carrier material and ownership across repeated synthesis cycles.
- **PG-24:** PG assembly and maintenance reconcile the full glycopeptide composition and route-specific energy under AUD-089.

**Evidence:** Chapot-Chartier & Kulakauskas, 2014 (PMCID PMC4155827; DOI 10.1186/1475-2859-13-S1-S9); Chapot-Chartier & Kulakauskas, 2020 (PMCID PMC7476776); Bellais et al., 2009 (PMCID PMC2681893; DOI 10.1128/JB.00126-09); Functional and Morphological Adaptation to Peptidoglycan Precursor Alteration in *L. lactis* (PMCID PMC2911304); Galinier et al., 2016 (PMCID PMC4900277).

**Decision boundary:** AUD-126 approves the *L. lactis*-like reference anchor for M1 design only. The explicit chemotype bundle above is a recommendation awaiting user approval. No exact strain, complete precursor recipe, enzyme inventory, stoichiometry, ATP coefficient, kinetic model, implementation, test passage, simulation, or viability claim is established.


## AUD-127 — Coarse-grained biological representation and adaptive simulation resolution

**Status:** APPROVED by user on 2026-12-04. This is a governing modeling-resolution rule for EvoSim2.0, including the M1 cellular profile and later evolutionary extensions.

### 1. Core rule

EvoSim2.0 is a coarse-grained, functionally explicit, spatially economical biological simulation. It does **not** represent every protein, peptide, lipid, metabolite, or molecular complex as an independently instantiated and spatially located object. Chemical and molecular detail is used to constrain functional identity, compatibility, transformation rules, material/constituent conservation, energy coupling, and evolutionary possibilities—not to mandate molecule-by-molecule simulation.

### 2. Default representation levels

- **Molecular material:** represent as typed aggregate quantities, pools, or explicitly named intermediates when distinct chemical identity is necessary to determine compatibility, transformation, or accounting. Track composition vectors at the level required for conservation; do not instantiate each molecule.
- **Proteins/enzymes and other machinery:** represent primarily as functional machinery/capability realizers with relevant aggregate properties such as abundance or capacity, activity, condition, localization class where consequential, dependencies, and heritable parameters. Do not track each protein molecule or its coordinate by default.
- **Membranes/lipids:** represent membrane as a structural object/interface with aggregate composition and functional properties (e.g. permeability, integrity, area where needed). Lipid classes/precursors may be typed aggregate material pools. Do not simulate each lipid molecule or its position by default.
- **Peptidoglycan and other polymers:** represent as an aggregate organized structure with composition, integrity, architecture/mechanical properties and functional state at the resolution required by the model. Glycan strands, peptide stems, and cross-links are chemical constraints or aggregate structure attributes, not individually located entities by default.
- **Cellular structures:** represent meaningful structures and interfaces (e.g. cytoplasmic membrane, PG sacculus, selected internal structures) as coarse-grained state. Do not introduce organelles, compartments, or molecular spatial coordinates unless the profile actually includes them and their behavior matters.
- **Environment:** retain the explicitly modeled patch-level spatial representation and local material inventories. Organism-level position/footprint and local patch relationships remain spatially meaningful; this does not imply molecular-scale spatial simulation inside a cell.

### 3. When finer detail is justified

Increase resolution only when a biological or simulation requirement cannot be represented faithfully at the current level and the added detail changes a relevant outcome. Examples include a membrane/cytosol distinction for transport, a localized division or wall-growth zone if the selected mechanism requires it, or distinct precursor/intermediate states when pathway order, substrate specificity, or conservation depends on them.

Any refinement must identify: (a) the outcome it enables; (b) why the existing aggregate representation is insufficient; (c) the minimum additional state and spatial resolution needed; (d) material/energy/ownership consequences; and (e) computational cost and validation criteria. Prefer the least detailed representation that preserves the required behavior.

### 4. Evolutionary flexibility without molecular over-simulation

Evolution may alter aggregate machinery abundance/capacity, activity, regulation, affinity/selectivity, structure composition, permeability, mechanical properties, pathway configuration, and alternative functional realizers where biologically justified. These properties may be heritable and variable without instantiating every molecular component. Changes remain constrained by compatible chemistry, realizable machinery, dependencies, conservation, energy, and viable intermediate states. The abstraction must not erase meaningful trade-offs, resource limits, or incompatibilities.

### 5. Binding constraints

- A chemical species named in a pathway is a typed material identity or aggregate intermediate, not a requirement to instantiate each molecule.
- An enzyme named as a reference mechanism identifies a functional catalytic role; exact gene/protein sequence and per-molecule behavior are not required unless a later model layer explicitly needs them.
- Stoichiometric and constituent accounting must remain correct at the aggregate level. Coarse-graining does not permit hidden matter, double counting, free regeneration, or silent zero energy costs.
- Spatial localization is represented only at the coarsest scale that preserves the relevant interaction. Membrane association, cytosolic versus external-face topology, and division-zone localization may be typed states/relationships without molecular coordinates.
- A higher-resolution module may be added selectively and locally; it must not force unrelated subsystems into the same resolution.
- The default is not a permanent ceiling. Model resolution is an explicit, versioned design choice that can be refined or simplified as needs evolve.

### 6. AUD-126 detailed chemotype approval

The user approved the proposed M1 *Lactococcus lactis*-like reference bundle: GlcNAc–MurNAc glycan; L-Ala–gamma-D-Glu–L-Lys–D-Ala–D-Ala stem reference; D-Asp interpeptide bridge attached to position-3 L-Lys; D-Asp-to-D-Asn amidation treated as an explicit variable; D-Ala–D-Ala terminal reference. This is a coarse-grained chemical/structural specification, not a request to instantiate every PG repeat or molecular coordinate. Exact strain, amidation rule, optional modifications, precursor routes, enzyme inventory, carrier lifecycle, energy, geometry and kinetics remain open.

**Decision boundary:** This approval establishes the coarse-grained modeling philosophy and approves the detailed AUD-126 reference chemotype. It does not approve a molecular-dynamics layer, individual molecule agents, exact enzyme/genome inventory, quantitative pathway parameters, or implementation/tests. No simulation or viability result is claimed.


## AUD-128 — M1 coarse-grained state and representation architecture

**Status:** APPROVED by user on 2026-12-04. This audit operationalizes AUD-127 as a cross-subsystem representation contract. It does not select unresolved chemistry, numerical parameters, exact machinery, or an implementation schema.

### 1. Governing representation rule

The simulation stores the smallest set of explicit state needed to reproduce the selected biological, evolutionary, material, energetic, and spatial outcomes. Biological descriptions may be chemically detailed while their simulation representation remains aggregate. A named molecule, enzyme, pathway stage, or structural motif is not automatically an independently instantiated simulation entity.

For every proposed state variable, distinguish:
- **Authoritative state:** independently stored state whose change requires an authorized initialization or committed operation.
- **Derived state:** computed from authoritative state and model rules; it is not independently spendable or separately mutated.
- **Configuration/trait:** versioned inherited or run-level specification that constrains possible behavior but is not itself a current material quantity.
- **Observation/diagnostic:** reported value that does not independently change the simulated world.

Do not duplicate one physical quantity across these classes or across inventories.

### 2. Default state ontology

1. **Environment patch:** explicit spatial unit with local environmental material quantities and conditions. Spatial patch identity and adjacency remain explicit. Do not instantiate molecules or sub-patch fields unless a modeled outcome requires them.
2. **Organism:** explicit identity, location/footprint, orientation where enabled, lifecycle status, and links to its authoritative biological state.
3. **Material inventory:** aggregate quantities of typed material identities, each with a declared composition basis and ownership/location. The one acquired-material inventory remains authoritative; N/P/S are constituent metadata, not separate spendable pools.
4. **Functional resource pools R1–R10:** retain the approved functional abstraction. A typed precursor/intermediate may be represented inside a compatible material inventory or as a separately owned typed state when identity, pathway order, or conservation requires it. It is not a new R-type merely because it has a chemical name.
5. **Energy state:** ATP (E) and any explicitly enabled non-ATP store/potential remain separately typed, with no implicit fungibility or duplicate accounting.
6. **Information state:** heritable payload/template state is distinct from physical carrier material, expression state, and genome-configured traits. Copying information does not create physical carrier or material.
7. **Machinery/capability:** aggregate functional realizers and their consequential properties. Do not create one agent per enzyme/protein by default.
8. **Structure:** aggregate organized material with composition, ownership, condition, integrity, functional properties, and only the mechanical/geometric attributes needed by enabled outcomes.
9. **Process/execution/transaction records:** retain AUD-078–089 identity, provenance, evaluation, commit, and retry distinctions. These are records of requests and state changes, not biological material.

### 3. Subsystem representation contract

| Subsystem | Default authoritative representation | Derived or optional detail |
|---|---|---|
| Cytoplasmic membrane | One aggregate structural interface with composition, integrity, permeability and other enabled properties | Area, local zones, channel classes or topology only where needed |
| PG sacculus | One aggregate composite glycopeptide structure with compatible composition, integrity, cross-link/architecture descriptors and mechanical properties | Strand-length distributions, local insertion zones or finer topology only if required |
| Other cellular structures | Aggregate structure and owned composition | Additional compartments or organelles only when selected and consequential |
| Metabolites/precursors | Typed aggregate quantities and named intermediate states where pathway compatibility/order requires them | Individual molecule identity, trajectory or coordinates are excluded by default |
| Machinery | Functional capability realizers with aggregate abundance/capacity, activity, condition, regulation, selectivity and required localization class | Individual proteins, subunits or molecular interactions only after a refinement case |
| Energy | Aggregate ATP and explicitly declared additional energy states | Gradients, potentials, work or dissipation only when the selected model needs them |
| Information | Distinct payload/template instances or references with explicit ownership and copying semantics | Sequence-level detail only at the resolution required for mutation, compatibility or inheritance |
| Environment | Local patch material inventories and conditions | Within-patch gradients or finer spatial fields only when they change uptake, exposure or ecological outcomes |

The table establishes representation defaults, not a complete runtime schema or a claim that every listed property is required in M1.

### 4. Property ownership and evolutionary layers

Keep the following dimensions separate:
- **Heritable configuration:** genome-configured capacities, pathway alternatives, structural traits, regulatory potential and other inherited parameters.
- **Expressed phenotype:** currently expressed machinery and structure properties resulting from genotype, regulation, development and environment.
- **Physiological state:** current activity, condition, reserves, damage, internal composition and other time-varying state.
- **Environmental state:** local patch materials and conditions.
- **Realized outcome:** actual committed uptake, synthesis, assembly, repair, flux, growth or other event.

A genetic capacity is not a current inventory; an expressed capacity is not a realized flux; a requested operation is not a committed effect. Evolution may alter any biologically mutable layer without overriding physical, chemical, transaction or conservation invariants.

### 5. Material identity, aggregation and conservation

- Aggregate quantities require an explicit identity, quantity basis/units, composition vector or justified composition abstraction, ownership, location, and provenance as applicable.
- Distinct chemical identities must remain distinct when they have different compatibility, transformation, transport, or accounting consequences.
- Chemically equivalent states may be aggregated only when doing so preserves all enabled outcomes and does not erase provenance or ownership distinctions that matter.
- A material may change typed state only through an explicit operation with complete input/output disposition. No silent precursor regeneration, carrier regeneration, coproduct deletion, or conversion between R-pools.
- Structure incorporation transfers ownership from free material to structure-owned composition in the same atomic commit. The same quantity cannot remain spendable in both places.
- Constituent conservation is checked over aggregate quantities and all represented outputs/residuals/releases. Coarse-graining changes representation, not conservation obligations.

### 6. Spatial-resolution contract

- Preserve the existing explicit patch-level world, local material inventories, organism position/footprint and adjacency relationships.
- Intracellular localization defaults to typed relationships/classes (e.g. cytosolic, membrane-associated, membrane external face, structure-incorporated) rather than molecular coordinates.
- Add a spatial zone or gradient only when a selected mechanism or outcome depends on where within the organism/structure an event occurs.
- A membrane/cytosol or inner/outer-face distinction may be represented as a typed interface/state relationship without simulating molecule positions.
- Patch-level spatial resolution and intracellular resolution are independent choices. Increasing one does not force refinement of the other.

### 7. Adaptive refinement test

A proposal to add state, spatial resolution, or molecular detail must document all of the following:
1. The concrete biological/evolutionary/simulation outcome to be represented.
2. The failure mode of the current aggregate representation.
3. The minimum additional state and spatial resolution that resolves that failure.
4. Material, constituent, energy, ownership, dependency and transaction consequences.
5. Computational and data-model cost.
6. Validation cases that distinguish the refined model from the coarser one.
7. Whether the refinement is profile-specific, optional, heritable, reversible, or required.

If no concrete outcome requires the detail, retain the aggregate representation. Refinement is local and reversible where scientifically appropriate; it is not a permanent global increase in model complexity.

### 8. First application: M1 peptidoglycan

The AUD-126 chemotype remains the approved chemical reference, represented as:
- aggregate quantities of compatible glycan and peptide precursor material;
- explicitly typed intermediate/carrier states only where pathway identity and carrier lifecycle require them;
- aggregate functional machinery for precursor synthesis, carrier handling, translocation, polymerization, cross-linking and controlled remodeling;
- one aggregate PG sacculus with composition, integrity, architecture/cross-link descriptors and mechanical properties;
- explicit operation-level material, carrier, constituent and energy accounting.

Do not instantiate individual UDP-sugars, amino acids, peptide stems, lipid carriers, glycan strands, cross-links, enzymes or their coordinates. Do not erase chemical distinctions needed to prevent incompatible chemotypes or invalid precursor use. The undecaprenyl carrier is an aggregate reusable pool/state with explicit free, loaded, translocated, released and recycled quantities; transitions conserve carrier ownership and do not consume one carrier per PG repeat.

The PG application is a representation contract only. It does not close precursor supply, choose D-Glu versus D-iGln, set D-Asp/D-Asn proportions, select exact machinery, define a complete D7 PG recipe, assign ATP coefficients, or establish kinetics/mechanics.

### 9. Cross-audit implications and boundaries

- AUD-086–089 transaction and conservation contracts remain unchanged.
- AUD-090 evolutionary mutability applies to aggregate traits and capacities; no molecular instantiation is implied.
- AUD-105–111 founder, capability and closure-gate contracts remain unchanged.
- AUD-117–124 M1 architecture, environment and water interfaces remain unchanged.
- AUD-126 chemotype remains approved; its pathway descriptions constrain compatibility, not simulation object count.
- AUD-127 remains the governing adaptive-resolution rule; AUD-128 makes its state/property distinctions and subsystem defaults operational.
- This audit does not establish a full software schema, data serialization, exact units, quantitative parameters, executable tests, implementation, or viability.

### 10. Acceptance cases

Specified, not executed:
- **REP-01:** every stored state variable is classified as authoritative, derived, configuration/trait, or observation.
- **REP-02:** no physical material quantity is duplicated across inventories, pools, structures or carrier states.
- **REP-03:** every aggregate material state has sufficient identity/composition/ownership/provenance for enabled accounting.
- **REP-04:** chemical identities remain distinct wherever compatibility or pathway order requires them.
- **REP-05:** enzyme/protein functions are represented by aggregate realizers unless an approved refinement case exists.
- **REP-06:** membrane and PG are aggregate structures; no per-lipid or per-repeat objects are required.
- **REP-07:** machinery capacity, expressed activity and realized operation extent remain distinct.
- **REP-08:** heritable configuration, expressed phenotype, physiological state and environmental state remain distinct.
- **REP-09:** information payload and physical carrier remain distinct and separately owned.
- **REP-10:** intracellular localization is no finer than required by enabled outcomes.
- **REP-11:** patch-level spatial state remains explicit and is not conflated with intracellular molecular resolution.
- **REP-12:** any refinement proposal satisfies all seven adaptive-refinement criteria.
- **REP-13:** material/constituent/energy changes remain atomic under AUD-089.
- **REP-14:** PG aggregate representation preserves the approved chemotype and reusable carrier lifecycle without molecular agents.
- **REP-15:** no unresolved parameter, source route, energy effect or physical law is silently assigned a value.
- **REP-16:** the same biological outcomes can be represented without unnecessary finer detail; any claimed need for refinement has a discriminating validation case.

**Status:** Representation architecture specified at conceptual/contract level. Acceptance cases are NOT EXECUTED. No software schema, implementation, test passage, simulation, or viability result is claimed.


## AUD-129 — M1 coarse-grained peptidoglycan representation and pathway interface

**Status:** APPROVED by user on 2026-12-04 as the next design task. This section defines the minimum conceptual state and interfaces for the approved AUD-126 chemotype under AUD-127/128. It is not a complete biochemical recipe, exact enzyme/genome inventory, parameterization, or executable implementation.

### 1. Design objective and resolution

Represent M1 peptidoglycan (PG) as one aggregate, organized, structure-owned glycopeptide sacculus, supplied by typed aggregate precursor inventories and coordinated aggregate functional machinery. Preserve chemical compatibility, carrier reuse, material/constituent conservation, energy accounting, structural function and evolutionary mutability without instantiating individual molecules, PG repeats, enzymes, glycan strands, peptide stems, cross-links or molecular coordinates.

The simulation must distinguish:
- free precursor material;
- carrier-bound precursor states;
- carrier location/state transitions;
- material incorporated into the PG sacculus;
- structure condition and functional properties;
- machinery capacity/activity and regulation;
- committed material/energy effects.

No additional R-type or D-category is introduced by this audit.

### 2. Minimum typed aggregate precursor representation

The following are chemical identity classes required by the AUD-126 reference. They are aggregate quantities, not molecule agents. A class is instantiated as an authoritative pool only when it is a separately available, consumed, produced, stored or otherwise consequential state in the selected M1 route. Intermediate identities may instead be represented within a validated operation state transition where independent storage is not required.

**Glycan precursor identities**
- UDP-GlcNAc.
- UDP-MurNAc.
- UDP-MurNAc-pentapeptide, carrying an explicitly compatible peptide-stem descriptor.

**Peptide-stem and bridge precursor identities**
- L-Ala.
- D-Glu or the explicitly selected amidated D-iGln form. The M1 choice and any conversion/maturation route remain unresolved; they must not be silently merged where chemistry differs.
- L-Lys.
- D-Ala and D-Ala–D-Ala terminal precursor state.
- D-Asp bridge precursor and, if amidation is enabled, D-Asn bridge form. D-Asp-to-D-Asn extent is a profile trait/state, not a universal fixed percentage.

The model may use aggregate amino-acid/peptide precursor classes only if stereochemistry, identity, stoichiometry and route compatibility remain recoverable. Chemically incompatible forms must remain separately typed. A complete UDP-MurNAc-pentapeptide pool may carry a compact stem-chemotype descriptor rather than separately tracking each residue, provided full represented constituent accounting and compatibility are preserved.

**Conditional additions**
- Substrates, donors, cofactors and intermediates for any enabled glycan/peptide modification.
- Additional precursor forms only where the selected route demonstrably requires them.

This list does not assert that all pools are present in the founder or environmentally acquired. Each enabled input must have a closed D4/D5/D6 supply path or an explicit G1 founder quantity. No source, bioavailability, recipe, quantity, ratio or ATP cost is assigned here.

### 3. Reusable undecaprenyl carrier as aggregate state

Represent the undecaprenyl carrier as one conserved aggregate carrier-equivalent inventory partitioned among mutually exclusive chemical/location states. Do not instantiate individual carrier molecules.

Minimum reference states:
1. **Free undecaprenyl phosphate (UP):** available carrier state for lipid I formation.
2. **Lipid I:** carrier-bound MurNAc-pentapeptide state.
3. **Lipid II:** carrier-bound GlcNAc–MurNAc-pentapeptide state.
4. **Translocated lipid II:** same carrier-bound cargo after a modeled membrane-face transition; location class changes, not carrier identity or ownership.
5. **Released undecaprenyl pyrophosphate (UPP):** carrier after transfer of the PG building block to the growing structure.
6. **Recycled UP:** carrier restored to the reusable phosphate state and available for another cycle.

These are aggregate state quantities or operation intermediates. They are not six separate physical carrier inventories. Each carrier-equivalent occupies exactly one state at a time. The conserved carrier scaffold cannot be created, destroyed, duplicated, or counted as incorporated PG material by ordinary cycling.

Carrier state transitions:
- UP + compatible MurNAc-pentapeptide precursor → lipid I.
- Lipid I + compatible GlcNAc precursor → lipid II.
- Lipid II → translocated lipid II through the enabled translocation capability.
- Translocated lipid II → PG-incorporated glycan/peptide material + released UPP through compatible polymerization/transfer.
- Released UPP → recycled UP through explicit carrier-recycling chemistry.

The transitions above are pathway-level interfaces, not a claim that each is one software transaction or that all reactions have been chemically parameterized. Each independently authoritative state change must be an explicit operation with complete material and energy accounting. If multiple tightly coupled steps are modeled as one atomic operation, its full input/output and carrier-state effects must be committed together. If an intermediate is exposed to failure, delay, regulation or evolutionary variation, represent it as a typed aggregate state.

The carrier scaffold and attached cargo must not be double-counted. Phosphate groups and other chemical constituents transferred during loading, polymerization and recycling remain part of the full constituent balance. Carrier recycling is not a free reset, does not assume 100% recovery, and does not consume one carrier per PG repeat. Any carrier loss, sequestration, damage or inaccessible state requires explicit disposition and a separate causal route.

### 4. Aggregate functional machinery

Represent machinery as functional capability realizers with aggregate properties (capacity/abundance, activity, condition, selectivity, regulation, required localization class and dependencies). Do not instantiate enzyme molecules or infer exact gene inventory.

The minimum functional roles to close for an enabled PG pathway are:
1. UDP-GlcNAc precursor supply.
2. UDP-MurNAc and compatible pentapeptide-stem precursor synthesis.
3. D-amino-acid and D-Ala–D-Ala formation as required by the selected chemotype.
4. D-Asp bridge formation/attachment and optional D-Asp amidation if enabled.
5. Carrier loading to form lipid I and lipid II.
6. Lipid II translocation across the cytoplasmic membrane.
7. Glycan polymerization.
8. Peptide-stem cross-linking/transpeptidation.
9. Carrier dephosphorylation/recycling.
10. Controlled PG hydrolase/remodeling and regulation coordinating synthesis with remodeling.

These are functional roles, not a mandatory one-enzyme-per-role arrangement. One realizer may support multiple roles; a role may have alternative realizers. Exact enzyme families, gene identities, substrate specificity, localization and route topology remain to be selected against the M1 chemotype and G2 capability graph. A missing role may be supplied by G1 founder machinery only if explicitly declared; post-time-zero acquisition, synthesis, alteration and replacement require ordinary operations and AUD-089.

### 5. Aggregate PG sacculus state

Represent the PG sacculus as one aggregate structure with authoritative structure-owned composition and only those properties that affect enabled outcomes. Minimum conceptual fields:
- structure identity/version and organism ownership;
- total represented PG material quantity and declared composition basis/vector;
- glycan and peptide-stem composition descriptors compatible with AUD-126;
- cross-bridge identity and amidation descriptor/state where enabled;
- aggregate cross-linking/architecture descriptor;
- integrity/condition and functional status;
- mechanical properties needed for turgor/shape/lysis outcomes;
- coverage/continuity or thickness only if required by the selected M1 geometry/physical model;
- provenance and committed incorporation history.

Some properties may be derived from committed composition and configuration rather than independently stored. For example, a reported composition fraction or cross-link descriptor should not become a second spendable inventory. Do not select numeric cross-link density, strand length, wall thickness, elastic modulus, strength, insertion coordinates or lysis threshold in this audit.

The PG sacculus is distinct from R8, the cytoplasmic membrane, free precursors, carrier material and machinery. Its composition includes the represented glycan, peptide stems, bridges and enabled modifications. It is not a selective membrane or a generic carbohydrate pool.

### 6. D6/D7 interface boundary

**D6 / precursor synthesis and carrier loading**
- D6-compatible target-specific interfaces may synthesize explicitly typed PG precursor materials when all required inputs, co-inputs, machinery, conditions, coproducts, residuals and energy effects are declared.
- Formation of lipid I/lipid II is represented as an explicit carrier-loading/material-synthesis interface using the carrier state and compatible precursor identities. Its exact canonical operation assignment and atomic granularity must be reconciled with the shared D1–D7 contracts before implementation; no new D-category is created.
- D6 does not silently assemble or enlarge the PG sacculus merely by producing a precursor or lipid II.

**D7 / PG-specific structural assembly**
- Add a PG-specific target interface to D7, distinct from the generic R8 external-support interface.
- D7 consumes compatible carrier-bound building-block material and other declared co-inputs, organizes it into structure-owned PG composition, and accounts for carrier release/recycling state as explicitly modeled.
- The assembly contract validates chemotype compatibility, glycan/peptide/bridge representation, structure continuity/condition, constituent balance, carrier ownership, machinery/capability prerequisites and route-specific energy.
- D7 creates organization and structural ownership, not matter. Incorporated material is debited from free/carrier-bound inventory and credited to PG structure-owned composition in the same atomic commit. No duplicate spendable copy remains.
- If polymerization and cross-linking are separately modeled because an intermediate state has biological consequences, each is a separately accounted transition. Otherwise a coarser combined D7 operation is preferred.

### 7. D8 maintenance, remodeling and lifecycle boundary

D8 coordinates PG-related operations but does not own material, carrier, energy or structural ledgers. Underlying operations retain their own request identity, evaluation and atomic commit under AUD-089.

Keep distinct:
- **Synthesis/insertion:** new PG material is incorporated from available compatible precursors/carrier-bound building blocks.
- **Remodeling:** existing PG bonds/architecture are changed by explicit controlled operations; released fragments and all products/residuals are accounted.
- **Repair:** damaged or deficient structure is restored using compatible material, machinery and energy; not a free integrity reset.
- **Replacement:** superseded PG material receives explicit disposition and new material is separately incorporated.
- **Turnover/deconstruction:** intentional removal with explicit products and disposition.
- **Causal loss/degradation:** loss of function/structure with explicit trigger and physical material disposition; not synonymous with remodeling or recovery.

Hydrolase activity must be coordinated with synthesis and mechanical integrity. Released fragments are not automatically recovered into a usable pool. Any recovery is limited to actually recovered compatible material and is separately committed. Membrane and PG remain distinct but mechanically coupled structures. Cell elongation/division coordination is represented through aggregate capabilities and structure properties unless a specific spatial outcome requires local insertion zones.

### 8. Material, carrier, constituent and energy accounting

Every operation must:
- debit every consumed free precursor and carrier-bound cargo quantity exactly once;
- credit every product, coproduct, retained input, residual, released material and structure-owned quantity to an explicit destination;
- preserve full represented constituent composition across free material, carrier states, PG structure and all other outputs;
- conserve carrier scaffold quantity across free, loaded, translocated, released and recycled states, with explicit loss/inaccessible disposition where applicable;
- distinguish reusable catalysts/machinery from consumed material;
- debit/credit energy effects atomically with material effects under AUD-089;
- prevent duplicate ownership or shadow inventories;
- reject/defer/unresolve proposals lacking required composition, source, capacity, capability, energy or state information rather than assigning implicit zero or inventing a route.

ATP effects remain route-specific and unresolved. ATP-consuming precursor activation/ligation, nucleotide-energy coupling, carrier handling/recycling and polymerization/remodeling must be accounted when selected, but no generic ATP-per-repeat value is set. Chemical energy in material and any nucleotide-triphosphate co-substrates must not be silently double-counted with ATP. This audit does not establish complete thermodynamic closure.

### 9. Evolutionary flexibility and adaptive resolution

Heritable variation may alter:
- precursor-supply pathway configuration and alternative realizers;
- aggregate machinery capacity, activity, regulation, substrate selectivity and efficiency;
- carrier-pool capacity, allocation, recycling and susceptibility to loss;
- PG chemotype only through a compatible heritable transition with viable intermediates and complete precursor/machinery compatibility;
- bridge amidation/modification state;
- aggregate PG architecture, cross-linking, mechanical properties, remodeling and repair capacity;
- coordination with membrane expansion, cell shape and division.

Evolution may also reduce, lose, replace or specialize functions. No mutation may directly bypass chemistry compatibility, resource availability, material/energy accounting, ownership or viable dependency transitions. Exact mutation operators and parameter ranges remain outside this audit.

Refine beyond aggregate state only if a concrete outcome (e.g. localized septal insertion, anisotropic mechanics, heterogeneous damage or spatially distinct remodeling) cannot be represented at the current resolution. The refinement must satisfy all AUD-128 criteria. No molecular coordinates are justified merely by naming the biochemical mechanism.

### 10. Unresolved items and implementation dependencies

Not closed by AUD-129:
- D-Glu versus D-iGln M1 precursor state and maturation route.
- D-Asp/D-Asn amidation substrate/donor, machinery, regulation and profile parameter.
- Exact precursor source routes, G1 initial quantities and constituent bases.
- Exact D6/supporting-operation canonical assignments and transaction granularity for precursor synthesis, carrier loading, translocation, transfer/release and recycling.
- Exact carrier recycling chemistry, losses and any cofactor/energy coupling.
- Exact functional machinery realizers and G2 dependency graph.
- D7 PG assembly implementation contract and D8 operation catalogue details.
- ATP/energy coefficients, total-energy coupling and heat/dissipation where modeled.
- Quantitative PG mechanics, geometry, wall thickness, growth/division coupling, turgor and failure thresholds.
- Calibration, kinetics, capacities, executable state schema and validation implementation.

These remain explicit unresolved dependencies, not permission to assume a value or silently omit a cost.

### 11. Acceptance cases

Specified, not executed:
- **PG-REP-01:** no per-molecule, per-enzyme, per-repeat or molecular-coordinate objects are required by the default PG representation.
- **PG-REP-02:** all required precursor chemical identities remain distinguishable where compatibility or accounting requires it.
- **PG-REP-03:** UDP-MurNAc-pentapeptide carries a compatible chemotype descriptor and does not silently mix D-Glu/D-iGln variants.
- **PG-REP-04:** D-Asp and optional D-Asn bridge forms remain explicit where their chemistry differs; no fixed amidation percentage is invented.
- **PG-REP-05:** free precursor, carrier-bound precursor, incorporated PG and structure-owned material have exclusive ownership.
- **PG-REP-06:** each carrier-equivalent occupies exactly one carrier state at a time.
- **PG-REP-07:** carrier scaffold is conserved through loading, translocation, transfer/release and recycling, with explicit loss disposition.
- **PG-REP-08:** carrier cargo and carrier scaffold are not double-counted.
- **PG-REP-09:** translocation changes the declared location/interface state without duplicating carrier or cargo.
- **PG-REP-10:** PG incorporation debits precursor/cargo and credits structure-owned composition atomically.
- **PG-REP-11:** complete glycan, peptide, bridge and enabled modification composition is represented; PG is not substituted by R8.
- **PG-REP-12:** machinery capacity/activity/regulation and realized operation extent are distinct.
- **PG-REP-13:** D6 precursor production/loading does not silently assemble the PG sacculus.
- **PG-REP-14:** D7 PG assembly is distinct from generic R8 support-layer assembly and membrane assembly.
- **PG-REP-15:** D8 repair, remodeling, replacement, turnover and causal loss remain distinct, with explicit fragment disposition.
- **PG-REP-16:** ATP/energy effects are route-specific, atomic and never silently assumed zero.
- **PG-REP-17:** all represented constituents balance across precursor pools, carrier states, PG and coproduct/residual/release destinations.
- **PG-REP-18:** failure/retry/idempotency cannot duplicate carrier, precursor, PG or energy effects.
- **PG-REP-19:** any spatial refinement has a concrete outcome and discriminating validation case.
- **PG-REP-20:** heritable changes can alter compatible pathway/structure traits without bypassing biological and accounting constraints.

**Status:** Coarse-grained PG representation and pathway interfaces specified. Acceptance cases are NOT EXECUTED. No exact precursor route, enzyme inventory, numeric parameter, runtime schema, implementation, test passage, simulation or viability result is claimed.

## AUD-130 — Cross-subsystem M1 representation and state-ownership reconciliation

**Status:** APPROVED by user on 2026-12-04. This audit reconciles the approved M1 architecture and AUD-127–129 coarse-grained representation rules across environment, spatial world, cellular envelope, PG, material inventories, energy, information, machinery/capabilities, lifecycle and transaction execution. It records no new biochemical recipe or quantitative parameter and does not claim implementation or validation.

### 1. Audit result

No direct contradiction was identified among the reviewed approved M1 contracts. The same state-ownership and adaptive-resolution principles can be applied across the subsystems without requiring molecule-level simulation or duplicated inventories.

This is **architectural consistency, not closure**. Multiple profile-specific interfaces remain unresolved, especially precursor supply, operation granularity, energy coupling, membrane/PG mechanics, exact machinery and quantitative spatial/physical relations. Unresolved does not mean zero, absent, free, or implicitly supplied.

### 2. One cross-subsystem state ontology

Every proposed state variable is classified under AUD-128 as exactly one of:
- **Authoritative state:** independently stored, owned state changed only by authorized initialization or committed operation.
- **Derived state:** computed from authoritative state and versioned model rules; not separately spendable or mutated.
- **Configuration/trait:** versioned inherited or run-level constraint on possible behavior; not current material quantity.
- **Observation/diagnostic:** reported result with no independent world-state effect.

A quantity may have multiple views or summaries, but only one authoritative owner and one spendable representation. A derived diagnostic must never be fed back as an independent inventory or resource.

### 3. Cross-subsystem ownership and representation crosswalk

| Subsystem | Authoritative representation | Derived/configuration/diagnostic boundary |
|---|---|---|
| Environment/world | Patch identity, adjacency, local environmental material quantities, environmental conditions and boundary/reservoir state where enabled | Concentration/activity, gradients, exposure and accessibility are derived from declared local state and model rules unless explicitly represented as independent state |
| Spatial patch geometry | Uniform-depth patch units; additional world depth is represented by stacking patches/layers | No variable per-patch depth or within-patch vertical coordinate by default; spatial summaries and organism footprint are derived/declared separately |
| Organism | Organism identity, position/footprint, lifecycle status and links to owned biological state | Genotype, expression, physiological state and realized events remain distinct dimensions; location does not duplicate patch material |
| Cytoplasmic membrane | One aggregate membrane structure with owned composition, integrity/condition and enabled functional properties | Permeability, effective transport capacity and area may be derived from aggregate composition/condition and traits, or stored only where independently variable and consequential; no lipid agents |
| PG sacculus | One aggregate structure-owned glycopeptide composition, condition/integrity and enabled architecture/mechanical properties | Cross-link descriptors, effective strength, thickness/coverage and lysis predicates may be derived or configured; no per-strand/stem/cross-link agents |
| Other structures | Aggregate structure with exclusive owned composition and condition | Additional compartments/organelles/local zones only when an approved profile outcome requires them |
| Acquired material | One organism-owned acquired-material inventory, with typed material identities and full represented composition/provenance | N/P/S are composition metadata, not separately spendable inventories; source composition summaries do not duplicate material |
| Functional R1–R10 pools | Existing approved functional resource-pool abstractions, each with one authoritative ownership location | Chemically named precursor/intermediate states remain typed aggregate material states; no new R-type and no credit based only on elemental content |
| PG precursor/carrier states | Typed aggregate quantities only where separately available, consumed, produced, stored, delayed or consequential; carrier-equivalent partitioned across exclusive states | Carrier-state totals and pathway summaries derive from the one conserved carrier inventory; carrier scaffold and attached cargo cannot be counted twice |
| Energy | One organism-owned ATP (E) reserve/ledger; any other energy store/potential must be explicitly enabled and separately typed | Substrate chemical energy is not a shadow ATP inventory; gradients/potentials/work/dissipation are represented only if the profile needs them |
| Information | Heritable payload/template instances or references with explicit ownership and copying semantics; physical carrier material separately owned | Genome-configured traits, expression and copy outcomes are distinct; payload copying does not create carrier or material |
| Machinery/capability | Aggregate functional realizers with consequential capacity/abundance, activity, condition, selectivity, localization class and dependencies | Genotype-configured potential, expressed machinery, physiological activity and realized operation flux are not interchangeable |
| Process/transactions | AUD-078–089 request, execution, evaluation, commit, provenance, retry and idempotency records | Process records are not biological material, energy reserves or independent world-state effects |

### 4. Spatial reconciliation

The world remains spatially explicit at the patch level. Each patch has uniform depth. Additional three-dimensional depth is represented by stacking patches/layers; patch depth itself is not a per-patch mutable parameter. At the initial single-cell ecosystem stage, one patch depth is sufficient. This preserves the approved uniform-depth model without forcing intracellular molecular coordinates.

Spatial resolutions are independent:
- World-level patch location, adjacency, local inventory and organism footprint remain explicit.
- Intracellular localization defaults to typed functional classes (e.g. cytosolic, membrane-associated, membrane external face, structure-incorporated).
- Membrane face distinctions can be represented as typed interface states without molecular positions.
- Within-patch gradients, sub-patch fields, intracellular zones, local PG insertion sites or finer geometry require a concrete outcome and AUD-128 refinement case.
- No organism may access material from a neighboring patch merely because its footprint overlaps a region; each material transfer identifies its authoritative local source/destination and follows the relevant operation contract.

This reconciles the patch world with AUD-124 water exchange and AUD-129 carrier translocation: patch-local environmental water is transferred to/from organism R1 through the membrane interface; lipid II translocation changes a typed membrane-face state without requiring molecular coordinates.

### 5. Material and structure ownership reconciliation

- Environmental source material, acquired material, functional R-pools, typed intermediates, carrier states and structure-owned material are distinct ownership/state locations, not parallel copies of the same quantity.
- D4 transfers complete represented source material and co-constituents to the one acquired-material inventory. It does not silently fractionate or credit an R-pool.
- D5/D6 and supporting operations transform explicitly declared inputs into fully dispositioned outputs. A functional R-pool credit requires compatible identity/form mapping, not just a matching element.
- Structure incorporation moves material from its prior authoritative inventory/state into structure-owned composition in the same atomic commit. Material cannot remain spendable after incorporation.
- A typed chemical intermediate may be an authoritative aggregate pool if its independent storage/availability affects behavior. If it exists only inside a single atomic operation, it need not be materialized as a separate persistent inventory.
- PG's UDP-sugar/peptide/carrier states remain chemically distinguishable where required by AUD-126/129; this does not create a separate PG molecule inventory outside the existing material ownership model.
- Reusable catalysts and carrier scaffolds are not consumed as product material. Their condition, state transitions, recycling, loss and coproducts remain explicit.
- Functional status, physical material, structure organization and ownership are separate dimensions. Damage or loss of function does not create free recovered material.

### 6. Water, membrane and PG mechanical interface

- Environmental water is local environmental material in the patch; it is not an environmental R1 pool.
- R1 is the single organism-owned functional water pool. AUD-124's mvs.water.passive_membrane_exchange transfers equal represented quantities between one identified local patch and that organism's R1 inventory.
- Bound/chemically incorporated water is not simultaneously spendable as free R1. Water used or produced by chemical transformations requires explicit route-specific material accounting.
- The cytoplasmic membrane is the selective barrier and the interface governing passive water exchange. PG is the external mechanical sacculus; it is not a second selective membrane.
- Membrane permeability/condition and PG mechanical properties may jointly affect water/volume/turgor outcomes, but they remain properties of distinct structures. A single volume/turgor outcome must not be stored as duplicated independent state in both structures.
- Water activity/osmotic-potential relations, permeability/area scaling, cell volume, turgor, PG mechanics and lysis thresholds remain unresolved quantitative model dependencies. AUD-124 does not authorize an invented flux law or capacity.

### 7. Energy reconciliation

- ATP (E) remains the single intracellular spendable energy currency with one authoritative organism-owned ledger.
- ATP is not an R-pool, acquired-material constituent, environmental resource, or D8/D9/D10 process-owned balance.
- Material substrate and its chemical energy are represented once in the material inventory; its transformation's energy coupling is recorded in the same atomic operation. No duplicate shadow substrate-energy inventory.
- D1 selected passive glucose uptake remains ATP-neutral; D2 strict homolactic v1 retains the approved abstract +2 ATP per glucose-equivalent. These definition-specific rules do not imply that all other operations are neutral.
- Passive water passage under AUD-124 has direct ATP delta zero; this does not assert zero total-energy transfer where mechanical work, turgor storage or dissipation are modeled.
- PG precursor activation/synthesis, carrier handling/recycling, translocation, polymerization, cross-linking and remodeling have route-specific unresolved energy effects. No ATP-per-repeat or generic zero cost is assigned by AUD-129.
- Total thermodynamic closure is not established. Any future model of other energy stores, gradients, work or heat must use explicit non-duplicative state and boundary accounting.

### 8. Information, machinery and evolutionary-state reconciliation

- Heritable payload/template is distinct from physical R10 carrier material. Copying payload does not synthesize or allocate a carrier.
- Genome-configured capability/trait potential is not expressed machinery; expressed machinery is not instantaneous physiological activity; activity is not realized material/energy flux. The latter occurs only through committed operations.
- Aggregate machinery supports evolutionary variation in capacity, activity, selectivity, regulation, localization class and alternative realizers without individual protein agents.
- A capability is grounded in physical realizers, material, energy and environmental prerequisites under G2. A declared trait cannot conjure missing machinery or inventory.
- Genetic, regulatory, developmental, physiological and environmental effects remain separately assessed under AUD-090. Evolution may gain, modify, lose, replace or specialize mechanisms only through biologically coherent transitions and ordinary accounting.
- Founder initialization may include a fully formed cell, membrane, PG, machinery, payload, material and energy as explicit G1 initial conditions. No pre-time-zero causal transaction history is required. This is not an exemption for any post-time-zero event or descendant.

### 9. Process and transaction reconciliation

- D8–D10 remain genome-configured ProcessDefinitions coordinating underlying operations; they do not own material, ATP, structure or carrier ledgers.
- Each underlying atomic operation retains AUD-089 request identity, execution/evaluation, state-version checks, complete input/output disposition, atomic material/energy commit, provenance and idempotency.
- A process request or proposed pathway step is not a committed effect. A failed/deferred/unresolved operation does not partially debit or credit authoritative state unless a separately valid intermediate is explicitly committed as its own operation.
- Prior valid commits are not rolled back when a later process step fails. Retries cannot duplicate material, carrier, energy, structure or information effects.
- Process completion and derived diagnostics must read committed state; they cannot create hidden cleanup, resource reservation or material movement.

### 10. Reconciliation findings and unresolved seams

**No direct contradiction found** across the reviewed approved contracts. The following are explicit open interfaces, not inconsistencies that should be hidden by assumptions:

1. **PG precursor supply:** no complete D4/D5/D6 abiotic source-to-precursor routes or G1 quantities have been selected.
2. **PG operation granularity:** exact canonical operation mapping and transaction boundaries for precursor synthesis, carrier loading, translocation, polymerization/transfer and carrier recycling remain to be decided.
3. **PG machinery graph:** exact M1 functional realizers, alternative routes and bootstrap dependencies remain open under G2.
4. **D7/D8 implementation contract:** PG-specific assembly and the detailed operation catalogue for insertion/remodeling/repair/turnover remain to be formalized against existing D-category contracts.
5. **Energy closure:** PG route-specific ATP/energy coupling and broader total-energy/heat accounting remain open.
6. **Membrane/PG mechanics:** quantitative coupling among permeability, water potential, volume, turgor, wall mechanics and lysis remains open.
7. **Patch/organism geometry:** units, organism footprint rules, movement/contact and any finer spatial resolution remain profile/implementation questions; uniform patch depth and layer stacking are the approved spatial principle.
8. **Information/reproduction:** D9 reproductive strategy, physical carrier synthesis/allocation, candidate establishment and failure disposition remain M2 work; no reproduction is implied by M1.
9. **Executable state schema and tests:** AUD-128/129/130 are conceptual contracts. No implementation, tests or simulation have been run.

### 11. Acceptance cases

Specified, not executed:
- **XSR-01:** every variable has exactly one authoritative/derived/configuration/diagnostic classification.
- **XSR-02:** one physical quantity has one authoritative owner and no duplicate spendable representation.
- **XSR-03:** environmental, acquired, R-pool, typed intermediate, carrier and structure-owned quantities remain distinct.
- **XSR-04:** N/P/S composition metadata is not independently spendable.
- **XSR-05:** R-pool credit requires compatible functional identity/form mapping.
- **XSR-06:** structure incorporation atomically transfers ownership and prevents double spending.
- **XSR-07:** membrane and PG remain distinct structures with distinct selective/mechanical roles.
- **XSR-08:** environmental water remains patch-local and distinct from organism R1; passive exchange follows AUD-124.
- **XSR-09:** bound/chemically incorporated water is not also free R1.
- **XSR-10:** membrane/PG coupled effects do not duplicate volume, turgor or material state.
- **XSR-11:** ATP is the single spendable energy ledger; material chemical energy is not double-counted.
- **XSR-12:** unresolved energy coupling is never silently assigned zero.
- **XSR-13:** payload and physical carrier remain distinct.
- **XSR-14:** genotype, expressed machinery, physiological activity and committed flux remain distinct.
- **XSR-15:** D8–D10 coordinate; underlying operations own atomic state effects.
- **XSR-16:** request, execution, evaluation and commit records cannot themselves mutate biological state.
- **XSR-17:** founder G1 initialization is distinct from all post-time-zero and descendant changes.
- **XSR-18:** patch depth is uniform; 3D depth is represented by stacking patches; one patch depth suffices for the initial single-cell ecosystem.
- **XSR-19:** intracellular and world spatial resolution can vary independently; finer resolution requires an AUD-128 refinement case.
- **XSR-20:** any claimed consistency is distinguished from route closure, implementation, test passage and viability.

**Final status:** Cross-subsystem conceptual representation and ownership contracts reconciled without a direct contradiction in the reviewed approved decisions. Open interfaces are explicitly listed. XSR-01–XSR-20 are specified, NOT EXECUTED. No software schema, implementation, test passage, simulation, full conservation proof or biological viability result is claimed.


## AUD-131 — Balanced cross-system closure baseline (2026-12-04)

**Status:** Method approved by user; baseline recorded. This establishes the next working method and a first-pass roadmap; it does not claim exhaustive source/board reconciliation or closure of the listed gaps.

The project will advance through balanced cross-system closure cycles rather than completing one subsystem in depth before moving to the next. Every cycle reviews environment/world, material and constituent economy, energy, structures/interfaces, information/genetics, transformations/processes, evolution/lifecycle/reproduction, spatial representation, and executable architecture/validation.

The controlling roadmap is [Balanced Closure Roadmap](BALANCED-CLOSURE-ROADMAP.md). It defines separate decision, specification, dependency, accounting, implementation, validation and profile-scope statuses. Unknown is not zero, absent, free or implicitly supplied. Deferred is not closed. Acceptance cases specified but not executed remain unexecuted.

**First-pass cross-system baseline:**
- Environment/world: M1 environment class and uniform stacked-patch depth are approved; exact abiotic source species/routes, environmental conditions, discrete-layer hydrology and numerical geometry remain open.
- Material economy: R1–R10, one acquired-material inventory, constituent metadata, provenance and distinct ownership domains are established; selected source-to-precursor/product/residual routes and complete constituent proof remain open.
- Energy: ATP (E) is the single spendable intracellular energy ledger; selected D1/D2 and passive-water effects are established; PG and other route-specific energy closure and first-maintenance feasibility remain open.
- Structures: monoderm membrane/PG architecture and coarse-grained PG reference are approved; membrane composition/assembly, PG source routes, carrier lifecycle, D7/D8 interfaces and membrane/PG mechanics remain open.
- Information/genetics: payload/carrier and genotype/expression/physiology/realized-flux distinctions are established; founder information/translation dependencies and M2 copying/allocation details remain open.
- Transformations/processes: hierarchy and AUD-089 transaction boundary are established; selected route completeness, supporting operation granularity, process scheduling/failure paths and integrated dependencies remain open.
- Evolution/lifecycle: evolutionary flexibility within biological/accounting constraints and M1/M2 milestone separation are established; M1 maintenance sufficiency, viable transitions and M2 reproductive closure remain open.
- Spatial: patch spatiality, uniform depth and stacking are established; geometry, adjacency/boundary rules, cross-layer interactions and spatial mechanics remain open.
- Executable architecture: coarse-grained state ownership and transaction contracts are specified; canonical runtime schemas, integrated implementation and executed acceptance validation remain open.

**First balanced cycle deliverables:** a shared gap/dependency inventory; source-to-function map; operation-level energy status matrix; structure lifecycle/ownership map; founder information/translation dependency map; integrated process/atomic-operation dependency graph; founder/post-t0/M2 boundary map; minimum spatial contract; and authoritative-variable-to-schema/test traceability matrix. These deliverables are developed together and reconciled across workstreams. No detailed chemistry or numeric parameter is to be selected merely to fill a gap.

**Audit limitation:** this baseline uses the current Transformation Matrix Register, Decision Status Register and category/R1–R10 audit on `implementation/step-0-foundation`. It is a grounded first pass, not an exhaustive audit of all repository artifacts or every board page. During baseline construction, the first tldraw read-back disconnected. A subsequent successful read-back inspected the Governance & Traceability page, where the AUD-131 card was added and read back successfully. This confirms synchronization of the governance card only; the other board pages have not yet been reconciled.


## BCC1-WP-01 — Balanced Closure Cycle 1 shared interface packet (2026-12-04)

**Status:** Cross-system interface map specified; no new biological mechanism or parameter approved. See [Balanced Closure Cycle 1 — Shared Interface Work Packet](BALANCED-CLOSURE-CYCLE-01-SHARED-INTERFACE-PACKET.md).

The packet jointly maps: (1) glucose/lactate, water exchange, D4–D7 structure-material, PG maintenance and information-copying paths; (2) operation-level ATP status; (3) membrane, PG, machinery and information lifecycle ownership; (4) founder capability and information/translation dependencies; (5) minimum spatial fields for patch-local transfer and membrane/PG coupling; and (6) authoritative-variable-to-operation/acceptance traceability.

Key cross-system finding: the glucose/lactate leg and passive water exchange have bounded abstract transaction contracts, but machinery/kinetics/physical calibration remain open. D4→D5→D6→D7 is an abstract preparation spine, not a closed source-to-structure route. Founder time-zero initialization is not proof of post-time-zero maintenance. No post-t0 M1 structural self-maintenance route is currently closed. Only D1, D2 and passive water exchange have the stated direct ATP effects; other required unresolved energy couplings remain unknown, not zero.

This packet specifies no new chemistry, recipe, coefficient, gene/enzyme inventory, kinetic law, geometry calibration or runtime schema. Existing acceptance cases remain specified, NOT EXECUTED. No implementation, simulation, test passage or M1 viability claim is made.


### Board cross-read correction — Cycle 1 (2026-12-04)

The live board's Environment, Structures & Information, Software Architecture, MVS, canonical data-contract, and numerical-specification pages were read back during BCC1-WP-01. This read-back corrects the initial gap inventory: horizontal axial-hex adjacency (six edge-sharing neighbors, no wraparound), twelve organism travel headings, explicit multi-patch organism footprint, footprint-local patch access, adjacent-only redistribution and no automatic pooling are already specified. Uniform patch depth and 3D stacking are now recorded on the Environment page. Open spatial work is vertical inter-layer connectivity/transport/boundaries, footprint-to-layer mapping and quantitative physical coupling—not horizontal adjacency.

The Information Foundation is closed at the functional/opaque abstraction. Step 6 state ownership/integration schemas and Step 7 identity, SI units, entity, transformation, persistence and event/observability contracts are specified. Phase-based execution and active-execution state are also specified. The board records partial Step 0.1 implementation of a patch phase-volume ledger and material-density property; this pass did not verify those claims against source code or executed tests. Governance and Environment amendments were written and read back. Full board-wide parity remains open.


### BCC1-M1-CAP-01 — M1 capability and seed/maintenance disposition (2026-12-04)

**Status:** Functional disposition map recorded; no new biological decision or viability approval. See [Balanced Closure Cycle 1 — M1 Capability and Seed/Maintenance Disposition](BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-DISPOSITION.md).

The approved viability framework requires boundary/internal organization, material acquisition/regulation, energy capture/utilization, metabolic transformation, structural integrity, information integrity/expression, and damage control/renewal. Growth and reproduction are not essential to continued viability. The initial working-simulation design separately includes spatial movement; movement is an MVS scope behavior, not itself an essential viability function. Reproduction/offspring establishment is deferred to M2 under AUD-112; growth remains optional for M1 baseline viability.

A fully formed founder may seed its complete t0 membrane, PG, machinery, information, materials, energy and capabilities without modeled prehistory. Every post-t0 change must use ordinary operations and AUD-089 commits. No post-t0 structural self-maintenance route is currently closed. D1/D2 and passive water exchange have bounded abstract interfaces, but first-action energy/machinery feasibility, source/precursor routes, maintenance operations and the capability graph remain open. No M1 viability result is claimed.


### BCC1-M1-GRAPH-01 — Integrated M1 capability-to-realizer graph (2026-12-04)

**Status:** Functional dependency graph recorded; no new biological mechanism or viability approval. See [Balanced Closure Cycle 1 — Minimum M1 Capability-to-Realizer Graph](BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-REALIZER-GRAPH.md).

The graph connects all seven essential viability functions to candidate realizer classes, founder-seed eligibility, post-t0 continuity operations, material/energy dependencies, structures, information, spatial ownership and acceptance cases. Capability availability is derived from a compatible functional realizer plus its prerequisites; it is not a free-standing boolean. Candidate realizers are classes, not selected enzymes/genes. Growth remains optional, movement remains an MVS scope requirement, and reproduction remains deferred to M2. Shared blockers include glucose transport feasibility, finite source/precursor closure, operation-level energy, membrane/PG/machinery lifecycle, minimum expression machinery, vertical stacked-layer interfaces, exact schema/code reconciliation and executed validation. No M1 viability result is claimed.


### BCC1-IFC-01 — Multi-workstream M1 interface closure pass (2026-12-04)

**Status:** Cross-workstream interfaces specified; biological route closure remains open. See [Balanced Closure Cycle 1 — Multi-Workstream Interface Closure Pass](BALANCED-CLOSURE-CYCLE-01-MULTIWORKSTREAM-INTERFACE-CLOSURE.md).

This pass clarifies source provenance and D4–D7 material handoffs; an operation-level energy status matrix preserving known D1/D2/water effects and unresolved D3–D8 costs; common membrane/PG/machinery lifecycle intents with repair, replacement, remodeling, deconstruction/recovery and causal loss distinct; minimum functional information-expression realizer classes; explicit vertical adjacency/transport/footprint constraints for uniform-depth stacked patches; and state-owner/transaction/acceptance traceability. No nutrient species, recipe, exact expression machinery, ATP coefficient, kinetic law, vertical topology or runtime schema is selected. No implementation, executed test or M1 viability claim.


### BCC1-M1-ROUTE-01 — M1 route feasibility ledger and Step 0.1 source audit (2026-12-04)

**Status:** Initial cross-system ledger populated; Step 0.1 source-level implementation presence verified; tests not executed. See [Balanced Closure Cycle 1 — M1 Route Feasibility Ledger](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).

The ledger maps D1/D2/D3, passive water exchange, D4–D7, membrane and machinery renewal, repair/loss, movement and M1 viability across source/input, output/disposition, realizer, structure, ATP, spatial access, transaction owner and acceptance evidence. D1, D2 and passive water preserve their approved direct ATP effects; unresolved effects remain explicit. Source inspection of environment.rs, configuration.rs, material.rs, quantity.rs and lib.rs on implementation/step-0-foundation verifies the patch phase-volume ledger and version-pinned material-density property, including validation and inline test definitions. The density property does not authorize mass-to-volume conversion without compatible basis/convention. Tests/build/CI were not executed; broader Step 0.1 coverage and runtime integration remain open.


### BCC1-CI-01 — Step 0.1 verification run status (2026-12-04)

**Status:** Latest CI run failed; cause and executed step are unknown. **Authority:** [M1 Route Feasibility Ledger §7](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).

Push-triggered CI run #1244 for commit 620cec3bb61e6b74cd30b876bc001835920e62b0 reports failure in both Rust engine and GUI jobs. Job-step results were empty and job logs unavailable (BlobNotFound); combined commit statuses returned no entries. The workflow is configured to run Rust fmt, Clippy and workspace tests plus GUI npm install/build, but available evidence does not establish which commands started or failed. Do not claim Rust tests or GUI build failed specifically, and do not claim infrastructure-only failure. Source-level feature presence remains verified; CI verification is blocked pending an inspectable successful rerun.


### CI follow-up — run #1248 (2026-12-04)

A subsequent push-triggered CI run #1248 for commit ef96d281ca6a200c33b6f2e811cc0309caf22172 also completed with failure in both Rust engine and GUI jobs. Both job-step queries returned empty arrays; logs were unavailable. This corroborates a repeated job-level failure but still does not identify the failing step or establish whether any format/lint/test/build command began. The cause remains unknown; no specific test failure or infrastructure-only cause is asserted.


### BCC1-M1-ROUTE-02 — evidence-backed candidate route screen (2026-12-04)

**Status:** Candidate mechanisms and shared route constraints screened; no new mechanism selected. **Authority:** [M1 Route Feasibility Ledger §8](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).

- Glucose entry alternatives (PEP-driven PTS, proton-motive-force-dependent GlcU, permease plus glucokinase) have distinct energy and conversion boundaries; D1's zero direct ATP effect does not establish zero total energetic cost.
- The approved D-Asp PG bridge has a reference L-Asp → D-Asp (RacD) → ATP-dependent AslA attachment path; AsnH amidation is separate and profile-variable.
- Amino-acid requirements are strain/profile dependent; no universal *L. lactis* prototrophy or recipe is assumed.
- Membrane fatty-acid synthesis has a distinct acetyl-CoA/malonyl-CoA/ACP/NADPH dependency and an incompletely resolved downstream phospholipid assembly assignment.
- No strain, transporter, nutrient species/recipe, gene inventory, coefficient or new biological mechanism is approved. All candidate routes remain open pending joint material/energy/realizer/structure/spatial/transaction closure.


### BCC1-CI-01 — retry disposition (2026-12-04)

The failed jobs of run #1248 were retried as attempt 2. Both jobs failed again; job-step records remained empty and logs again returned BlobNotFound. The cause and whether any configured command began remain unknown. CI verification remains blocked; source-level presence is not CI validation.


### BCC1-STEP01-02 — Step 0.1 integration boundary audit (2026-12-04)

**Status:** Source-level boundary narrowed; runtime integration not established. **Authority:** [M1 Route Feasibility Ledger §9](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).

- Patch phase volumes are attached to initial Patch/World configuration and checked against geometric capacity; no post-construction transaction-facing update API was found in the inspected environment/configuration modules.
- Decide whether phase volumes are static initial patch metadata or dynamic authoritative state. If dynamic, material and phase-volume effects must commit atomically under AUD-089.
- Density properties are version-pinned metadata with catalog linkage; no mass-to-volume conversion operation was found in the inspected material module.
- Inspected environment code supports horizontal axial adjacency and one effective depth parameter; vertical layer relations were not found. This is not a single-layer M1 blocker.
- These are bounded source-inspection findings, not proof of whole-repository absence or executed test results.


### BCC2-EN-ROUTE-01 — balanced energy and cross-route comparison (2026-12-04)

**Status:** Evidence-backed interfaces and acceptance requirements specified; no new mechanism selected. **Authority:** [Balanced Closure Cycle 2 — Energy and Cross-Route Comparison](BALANCED-CLOSURE-CYCLE-02-ENERGY-AND-ROUTE-COMPARISON.md).

- Compares PTS, GlcU and permease-plus-glucokinase glucose entry without assuming they share the same D1/D2 boundary or energetic cost.
- Preserves the approved +2 ATP homolactic D2 abstraction while requiring a declared boundary so transport/phosphorylation is not omitted or double-counted.
- Maps qualitative energy/cofactor dependencies for UDP-GlcNAc, UDP-MurNAc, MurC–F, D-Asp bridge, fatty-acid synthesis and phospholipid assembly.
- Distinguishes ATP from PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and reusable carrier states.
- Adds 11 cross-workstream acceptance cases; all are specified, not executed.
- No nutrient recipe, strain, transporter, molecular inventory, stoichiometric coefficient, energy law or new mechanism is approved. M1 route closure and viability remain open.


### BCC2-M1-SOURCE-01 — M1 source and precursor candidate inventory (2026-12-04)

**Status:** Coverage inventory specified; chemical species and route choices remain open. **Authority:** [M1 Source and Precursor Candidate Inventory](BALANCED-CLOSURE-CYCLE-02-M1-SOURCE-PRECURSOR-INVENTORY.md).

- Covers environmental water/glucose, inorganic N/P/S and ions; amino acids; PG sugar/stem/carrier precursors; membrane lipid precursors; nucleotides; reducing equivalents; acetyl-CoA, PEP and ACP.
- Distinguishes environmental acquisition, internal biosynthesis and hybrid routes while preserving a single authoritative inventory and AUD-089 transactions.
- Adds ten source/precursor acceptance cases, specified but not executed.
- No exact inorganic species, nutrient recipe, amino-acid profile, transporter, strain, stoichiometry or kinetic law selected. All source routes remain open.


### BCC2-VOL-DEC-01 — approved dynamic patch phase-volume ownership (2026-12-04)

**Decision:** APPROVED by user. Phase volumes are dynamic patch-owned physical occupancy state initialized by environment configuration. Any post-t0 operation that changes phase occupancy must carry an explicit, physically supported aggregate phase-volume effect in the same AUD-089 atomic commit as its associated material/structure effects. Density metadata alone never authorizes conversion. Unknown required effects block quantitative spatial-capacity evaluation. The represented phase-volume sum may never exceed fixed geometric patch capacity.

**Ownership boundary:** material inventories remain authoritative for material identity and quantity; patch phase-volume state is authoritative for geometric occupancy. Phase volume is not a second material inventory and cannot create, destroy or transfer matter. Organism/structure occupancy and environmental material occupancy must be represented as non-overlapping contributors.

**AUD-089 mapping:** the approved transaction already groups all state changes of one successful OperationRequest into one atomic transaction, with complete affected scope, conservation accounting, authoritative starting basis and resulting state reference. A phase-volume effect therefore belongs inside that existing transaction state-change payload, not in a parallel transaction or post-commit side channel. The effect must identify patch, existing phase/category, signed aggregate volume delta in m³, physical basis/provenance, and causal operation/request linkage. Multiple affected patches/categories are represented as a set of effects within the same transaction. Exact schema encoding and runtime integration remain unimplemented and are tracked separately in [Phase-Volume Effect Mapping to AUD-089](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md).

**Status boundary:** decision approved; interface contract mapped; executable transaction/commit integration not implemented or tested. Existing Step 0.1 phase-volume initialization/capacity validation remains distinct from post-t0 mutation.


## BCC23 — Integrated M1 essential-function closure cross-reference (2026-12-04)

The seven essential M1 viability functions are reconciled against D1–D10, founder T0 seeding, required post-T0 behavior, and the nine balanced workstreams in [M1 Route Feasibility Ledger §11](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md#11-bcc23--integrated-m1-essential-function-closure-matrix-2026-12-04). This cross-reference preserves the existing D1–D10 definitions and the distinction between definition, route feasibility, implementation and validation. It does not add a transformation, source, recipe, quantity, coefficient, or kinetic law.

**Current matrix result:** D1/D2 have approved abstract effects; D3 is conditional and incomplete; D4/D5/D6/D7 interfaces are established to varying degrees but source/target-specific routes and complete balances remain open; D8 coordinates but has no demonstrated post-T0 maintenance route; D9 is M2; D10 is optional for baseline M1. The shared AUD-089/BCC21 runtime contract is specified abstractly and mapped to Rust by BCC22, but not implemented. No M1 viability is demonstrated.


### D1 glucose-entry boundary reconciliation — 2026-12-04

The current D1 definition remains selective passive whole-glucose transfer with no chemical-state change and exactly zero direct ATP effect. The physical realizer, gradient basis, capacity and kinetics remain open. The BCC1 literature screen's PTS and proton-coupled GlcU architectures are not realizers of this approved passive D1 definition; they remain alternative research comparators requiring a different explicitly approved operation/composite and energy boundary. A permease-plus-glucokinase architecture must keep passive transport separate from phosphorylation and reconcile any ATP investment against D2's approved net +2 ATP/glucose-equivalent result. No transporter, new operation, coefficient or route is selected. See [M1 Route Feasibility Ledger §11.5](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md#115-d1-glucose-entry-candidate-compatibility-reconciliation).


### BCC24 — source-to-function coverage cross-reference (2026-12-04)

The [M1 Route Feasibility Ledger §11.6](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md#116-bcc24--source-to-function-coverage-reconciliation-2026-12-04) reconciles the approved source directions and typed precursor obligations with D1/D2, D4/D5 conditional processing, target-specific D6 inputs and D7 incorporation. It preserves whole-source D4 ownership, no automatic R-pool credit, direct D6 acceptance only when explicitly configured, and one shared finite constituent/energy ledger. The crosswalk identifies the R9 precursor route as unresolved, with its status as an M1 blocker conditional on whether the selected R10 carrier requires post-T0 material maintenance (information copying itself is M2), PG D-form/bridge realization as a compatibility-sensitive seam, and membrane precursor synthesis versus D2 carbon/energy partition as a coupled energetic seam. No new source, species, quantity, route, coefficient or mechanism is selected; no biological route is marked closed.


### BCC25 — aggregate amino-acid demand and typed PG precursor boundary

The [BCC25 aggregate amino-acid demand envelope](BALANCED-CLOSURE-CYCLE-25-M1-AGGREGATE-AMINO-ACID-DEMAND-ENVELOPE.md) defines R3 proteinogenic L-amino-acid demand from the selected aggregate machinery renewal target and keeps PG-specific precursor demand separately typed. Compatible L forms share one finite owner pool; γ-D-Glu, D-Ala-D-Ala and D-Asp are distinct PG requirements and cannot be credited from L-form presence. Source deficits account for compatible initial stock and complete enabled internal routes before environmental demand. This is a symbolic accounting contract only: no machinery composition vector, PG target/bridge coefficient, environmental amino-acid set, route or energy coefficient is selected. See route-feasibility ledger §11.7.


### BCC26 — machinery-renewal target and PG demand cross-reference

The [BCC26 comparison and PG demand-basis contract](BALANCED-CLOSURE-CYCLE-26-M1-RENEWAL-TARGET-AND-PG-DEMAND-BASIS.md) compares FM-02, FM-03, FM-05/06, FM-08, FM-09 and FM-11 as aggregate candidates for the first post-T0 essential-machinery renewal demonstration. FM-03 is a leading candidate for detailed feasibility comparison, not an approved realizer or selected target; FM-02 and FM-11 enabling dependencies remain part of the same comparison. BCC26 also separates PG target amount/unit, per-target precursor coefficients and bridge-occupancy descriptor/denominator, without selecting a numeric basis or chemotype. No D1–D10 operation semantics, biochemical route, coefficient, runtime implementation or M1 viability is changed or closed.


### BCC27 — PG stereochemical route cross-reference

[BCC27](BALANCED-CLOSURE-CYCLE-27-PG-STEREOCHEMICAL-PRECURSOR-ROUTES.md) separates candidate L→D racemization, D-Ala-D-Ala ligation, D-Glu incorporation, D-Asp ligation to a Lys-bearing precursor, and optional D-Asp amidation. The transformation register must preserve free versus bound precursor states, stereochemical identity, shared L-form debits, PLP dependency for alanine racemase, cofactor-independent candidate MurI/RacD routes, and ATP-dependent Ddl/AslA operations. These are evidence-backed route archetypes only; no species-specific enzyme set, complete D1–D10 route, coefficient, runtime behavior or M1 viability is selected.


### BCC28 — D1/D2 renewal and membrane-energy cross-reference

[BCC28](BALANCED-CLOSURE-CYCLE-28-MACHINERY-AND-MEMBRANE-ENERGY-COMPARISON.md) keeps FM-02/D1 and FM-03/D2 unranked pending common-basis target composition, dependency and finite resource evidence. FM-11 is a shared enabling dependency, not a free or duplicated cost. Membrane carbon allocation, ATP and NADPH/redox effects must reconcile with D2's approved net +2 ATP/glucose-equivalent boundary without double counting carbon or conflating NADH/NADPH, PEP, PMF, UTP, acetyl-CoA or ACP. No new operation, route, coefficient or runtime behavior is approved.


### BCC29 — PG assembly and machinery continuity (2026-12-04)

[BCC29](BALANCED-CLOSURE-CYCLE-29-PG-ASSEMBLY-AND-MACHINERY-CONTINUITY.md) refines the existing D6/D7 and D8/FM-11 mappings without adding a new transformation definition. PG precursor completion, carrier loading, disaccharide completion, translocation, glycan incorporation, cross-linking and carrier recovery are distinct functional state transitions where their typed inputs, owners, carrier states, energy or structure effects differ. D8 coordinates the maintenance process but does not own or create those effects; each child operation remains subject to BCC21/AUD-089.

The current reference PG architecture remains L-Lys with an L-Asp-derived D-Asp bridge; an mDAP-based canonical pathway is not interchangeable. FM-11's T0-seeded expression/production realizer requires a feasible first post-T0 operation, target renewal and an explicit continuity/own-renewal route. No new D1–D10 definition, chemotype, enzyme inventory, coefficient, runtime behavior or M1 viability is selected/closed.


### BCC30 — first-operation dependency boundary (2026-12-04)

[BCC30](BALANCED-CLOSURE-CYCLE-30-T0-FIRST-OPERATION-FEASIBILITY.md) reconciles existing D1/D2 semantics and BCC3's vertical-slice order; it adds no transformation definition. D1 remains selective passive whole-glucose transfer from the local patch to organism R6, equal compatible transfer, no conversion and direct ATP delta exactly zero. D1 evaluation is read-only and must be revalidated before one atomic commit across patch and organism owners. D2 remains a separate conversion operation with approved abstract net +2 ATP/glucose-equivalent, but requires complete co-input, cofactor, product and ATP-ledger closure. Lactate requires explicit retention or supported D3 export. No hidden source, realizer, ATP reserve, energy effect or output disposition is permitted. Current realizer/gradient/capacity/R6 runtime, D2 operation ledger and transaction implementation remain open.


### BCC31 — founder manifest prerequisites for D1/D2 (2026-12-04)

[BCC31](BALANCED-CLOSURE-CYCLE-31-T0-FOUNDER-MANIFEST-FIELD-AUDIT.md) maps T0 declarations to the already-defined D1/D2 contracts without adding a transformation. D1's T0 prerequisites must be declared as functioning founder state (selective boundary, passive glucose-entry realizer, local finite glucose, physical gradient/capacity basis and organism-owned R6 destination); its operation remains equal compatible transfer, no conversion and direct ATP delta 0. D2 separately requires acquired R6, functioning homolactic realizer, complete co-input/cofactor state, explicit lactate/residual destination and an authoritative finite ATP reserve/ledger for the approved abstract net +2 ATP/glucose-equivalent effect. These founder requirements are not yet represented by executable organism-owned runtime state. The T0 manifest cannot encode post-T0 maintenance as preexisting stock; D8 continues to coordinate ordinary child operations only. No route, coefficient, realizer composition, founder quantity or M1 viability is selected.

### BCC32 — shared state-owner contract for D1/D2 and maintenance (2026-12-04)

[BCC32](BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) maps operation effects to one Environment owner and one Organism owner. D1 debits the exact local patch inventory and credits organism R6 equally, with no conversion and direct ATP delta zero; it must not also credit a duplicate acquired-material ledger. D2 uses organism-owned R6, realizer, co-inputs/cofactors, ATP and explicit product/residual destinations, committing the complete effect set once. Cross-owner evaluation is read-only; BCC21/AUD-089 alone stages, revalidates and atomically commits. D8 coordinates child operations but owns no ledger. No runtime implementation or route closure is claimed.

### BCC33 — source-level state-owner integration map (2026-12-04)

[BCC33](BALANCED-CLOSURE-CYCLE-33-SOURCE-LEVEL-FOUNDER-STATE-IMPLEMENTATION-MAP.md) maps future D1/D2 state ownership onto existing primitives and identifies the missing organism-state participant. D1/D2 are not implemented; no transaction coordinator exists. Environment provides World/patch inventory and SpatialOccupancy; organism must own authoritative location and internal state. Cross-owner changes remain reserved for BCC21/AUD-089. No biological execution or checklist completion.

## BCC34 — Founder state and schema crosswalk — 2026-12-04
Canonical contract: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Schema-version ownership is separated conceptually: environment configuration version remains pinned by RunConfiguration; snapshot version belongs to SimulationState/Snapshot and is checked independently. Founder fields map to existing identity/spatial/configuration primitives plus missing organism-owned aggregate state. D1 remains patch debit → equal R6 credit, no conversion, direct ATP effect 0. R1 water mapping retained. All other R-pool identities/quantity bases require canonical source tracing before types are authored. No transformation or route marked implemented/closed by this documentation pass.


BCC34 SOURCE IMPLEMENTATION UPDATE — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Initial Rust correction now separates `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` from `SIMULATION_SNAPSHOT_SCHEMA_VERSION`; `SimulationConfig` validates the former, snapshot initialization/restore validate the latter, and `RunConfiguration::environment_schema_version()` retains only the environment pin. Restore now checks run/environment pin agreement without equating it to snapshot schema. Regression test explicitly retains a supported snapshot schema while testing a mismatched environment pin. CI push run #47456169145 was queued for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`; outcome pending and no tests are claimed passed. Founder R1–R10 type/basis trace and biological state/initializer remain open. This supersedes any earlier BCC34 note saying no source changes; no checklist completion or M1 viability status changes.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


BCC34 RESOURCE IDENTITY CROSSWALK CORRECTION — 2026-12-04
Direct read-back of the authoritative Materials — Resource Families & Accounting board card closes the R1–R10 functional identity mapping. R1 water; R2 amino-acid building blocks; R3 functional proteins; R4 lipid precursors; R5 functional lipids; R6 usable carbohydrates; R7 stored carbohydrates; R8 structural carbohydrates; R9 information-material precursors; R10 heritable information-bearing material/state. ATP remains separate. BCC25's proteinogenic L-amino-acid demand is input demand for R3 machinery and is supplied by R2; it does not redefine R3. R6 and R7 are distinct; R8 is not automatically PG; R9 precursors and R10 physical carrier remain distinct from opaque heritable information content. Functional identities are closed; exact profile-specific quantity bases, typed representations and present/absent/unresolved field semantics remain open. Canonical detail: BCC34 §4.1. This corrects earlier BCC34 synchronization notes that said the remaining pool identities still required source tracing.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.


BCC35 CI FOLLOW-UP — 2026-12-04: Push run #47457271047, triggered by the new organism resource/ATP module and lib export, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began are unknown; no passing test/build or source defect is established. CI observability remains blocked. Canonical BCC35 record §9. No checklist completion or M1 viability status change.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.


BCC36 CI FOLLOW-UP — 2026-12-04: Push run #47457612392, triggered by the OrganismResourceState aggregate/ownership implementation, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began remain unknown; no passing test/build or source defect established. CI observability remains blocked. Canonical BCC36 §6. No checklist completion or M1 viability status change.


### 5.3 D1 evidence-contract cross-reference

BCC55 specifies the minimum source-backed evidence and read-only feasibility evaluator required before the D1 definition can be executed. The D1 row's R6 credit is an accounting destination, not a substitute for a distinct internal free-glucose activity/concentration state. Source availability and destination headroom bound a derived physical uptake proposal; they do not define transporter capacity. D1 remains blocked until the selected M1 profile supplies catalog identity, phase/compartment mapping, comparable external/internal free-glucose state, membrane and FM-02 transport traits, supported passive law/conditions and interval. See [BCC55 — D1 Passive-Uptake Evidence Contract](BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md).


### D1 evidence-screen addendum — BCC56

A literature-backed candidate archetype now exists: *Zymomonas mobilis* Glf. The D1 functional mechanism is compatible with passive whole-glucose transfer, and Glf-mediated transport is separable from glucokinase. Substrate selectivity is not conclusively glucose-exclusive across the studies; reported kinetics are assay-specific and cannot be transferred into M1. No M1 transporter/species/parameter is selected. See [BCC56](BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md).

### BCC57 — M1 reference profile and D1 realizer abstraction

[BCC57 — M1 Reference Profile and D1 Realizer Abstraction](BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md) reconciles the M1 reference organism as a generalized, genome-configured heterotrophic-prokaryote profile without selecting a named species. D1's realizer remains a profile-configured functional capability; the Glf precedent in BCC56 is not promoted into a selected transporter or parameter set. This profile boundary does not establish D1 feasibility, executable uptake or M1 viability.

### BCC58 — D1 realizer trait ownership source map

[BCC58 — D1 Realizer Trait Ownership Source Map](BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md) identifies the next missing reusable runtime concepts: a versioned capability/realizer definition with provenance and status, dynamic expression/abundance state, separate external and internal free-glucose state, and a D1 evaluation context/result pinned to a state revision. These traits should be owned by reusable capability/realizer and compartment state rather than duplicated as D1-specific fields across every FM class. The source map is not implementation: no D1 evaluator, evidence-complete realizer, or uptake route is yet established.

### BCC59 — approved project direction and pre-evolution acceptance

[BCC59 — Approved Project Direction and Pre-Evolution Acceptance](BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md) governs sequencing and acceptance: M1 must demonstrate a functioning, viable, self-maintaining founder in a finite explicit environment; M2 must then demonstrate reproduction, inheritance/material allocation and viable offspring establishment; only after M2 passes may M3 evolution begin. The founder receives finite heterogeneous bootstrap stock sufficient to start enabled essential processes, but not inexhaustible stock or hidden replenishment. This direction changes neither D1–D10 definitions nor their implementation status and does not mark any milestone passed.


### BCC60 — profile-pinned capability/realizer definition foundation

[BCC60](BALANCED-CLOSURE-CYCLE-60-PROFILE-PINNED-CAPABILITY-REALIZER-DEFINITION-FOUNDATION.md) adds a reusable, versioned, profile-pinned capability/realizer definition with explicit substrate-acceptance and response-law evidence status/provenance, a separate expression-state type and host-structure instance binding. It does not select a transporter, species, kinetic law or parameter. The module is not yet integrated into OrganismStateAggregate; environmental/internal free-glucose state and the revision-pinned D1 evaluator remain unimplemented. No D1 route or M1 viability is closed.


### BCC61 — organism capability binding and free-substrate state

[BCC61](BALANCED-CLOSURE-CYCLE-61-ORGANISM-CAPABILITY-BINDING-AND-FREE-SUBSTRATE-STATE.md) integrates typed capability instances into organism machinery ownership and validates each against a matching functional realizer's identity, class and host structure. It adds explicit external-aqueous and internal-cytosol free-substrate state snapshots with material identity/version, amount, phase volume and provenance. It does not derive these values from total inventories, supply a chemical-activity/transport response law, or enable D1. D1 evaluation and accounting integration remain open.


### BCC62 — revision-pinned D1 feasibility evaluation foundation

[BCC62](BALANCED-CLOSURE-CYCLE-62-REVISION-PINNED-D1-FEASIBILITY-EVALUATION-FOUNDATION.md) adds exact substrate material-version references, profile-pinned chemical-activity evidence and a read-only D1 evaluator returning Eligible/Blocked/Unresolved against a specific state revision. Only Approved/Derived evidence may support eligibility. The evaluator does not compute transport rate or commit material transfer. Executable response law, sourced external/internal glucose state, membrane-area model, end-to-end verification and atomic accounting integration remain open.


### BCC63 — founder genome/profile binding

[BCC63](BALANCED-CLOSURE-CYCLE-63-FOUNDER-GENOME-PROFILE-BINDING.md) adds a configuration binding between opaque genome identity/version and generalized M1 profile identity. The organism aggregate requires every typed capability instance to use the bound profile and preserves the binding during revalidation. This does not yet resolve profile/capability-definition versions through a catalog. D1 execution and M1 acceptance remain open.


### BCC64 — D1 evaluator binding and exact-version guard

[BCC64](BALANCED-CLOSURE-CYCLE-64-D1-EVALUATOR-BINDING-AND-EXACT-VERSION-GUARD.md) binds feasibility evaluation to the actual organism-owned functional realizer and enforces capability/profile/host/class/version consistency plus exact accepted substrate identity/version. This is still read-only feasibility classification, not transport execution or transaction publication.


### BCC65 — exact-version organism profile catalog

[BCC65](BALANCED-CLOSURE-CYCLE-65-EXACT-VERSION-ORGANISM-PROFILE-CATALOG.md) adds a versioned ProfileDefinition and ProfileCatalog that resolve profile ID/version and capability ID/definition-version exactly. It reuses the existing MaterialCatalog and CapabilityRealizerDefinition rather than duplicating either catalog. The catalog is not yet retained as a run/snapshot pin; no biological profile or capability set is selected by this schema.

### BCC66 — founder validation against the profile catalog

[BCC66](BALANCED-CLOSURE-CYCLE-66-FOUNDER-PROFILE-CATALOG-VALIDATION.md) adds a read-only founder compatibility gate that checks the supplied ProfileCatalog against an expected CatalogVersionId, resolves the exact profile version, verifies genome/profile binding, and resolves each typed capability instance by exact definition version. The validator is not yet wired into run-pinned founder initialization. It does not establish M1 requiredness or viability.


### BCC67 — run-pinned profile catalog and founder validation integration

[BCC67](BALANCED-CLOSURE-CYCLE-67-RUN-PINNED-PROFILE-CATALOG-AND-FOUNDER-VALIDATION.md) adds the optional explicit profile-version run pin, carries it into RunConfiguration/snapshot matching, retains a matching ProfileCatalog in SimulationState/Snapshot, and binds founder validation to those run-owned pins. This is opt-in for legacy compatibility: no profile version is invented. Required capability completeness and founder publication integration remain open.


### BCC68 — profile-required capabilities and founder completeness

[BCC68](BALANCED-CLOSURE-CYCLE-68-PROFILE-REQUIRED-CAPABILITIES-AND-FOUNDER-COMPLETENESS.md) adds exact required capability ID/version pairs to profile definitions and makes run-bound founder validation reject missing instances. The generic profile requirement list is empty unless explicitly populated; the generalized M1 profile's actual list remains to be reconciled against M1 baseline and D1–D8. Presence does not establish function or viability.


### BCC69 — Profile machinery-class requirement link

The profile catalog now represents required coarse machinery classes separately from exact-version capability requirements. This preserves the existing M1 machinery-class baseline without inventing capability IDs. Founder validation checks class presence; functional host validation remains in the M1 baseline gate. No D1–D10 mapping or executable process route is implied. See `BALANCED-CLOSURE-CYCLE-69-PROFILE-MACHINERY-CLASS-RECONCILIATION.md`.


### BCC70 — Explicit environmental phase material allocation

Patch material stock can now be partitioned by explicit physical phase and reconciled exactly against aggregate ID/version/quantity. This provides an aqueous allocation source for later D1 free-substrate evidence but does not itself establish free/unbound availability or transport. See `BALANCED-CLOSURE-CYCLE-70-PHASE-PARTITIONED-PATCH-MATERIAL-INVENTORIES.md`.


### BCC76 — Board / implementation reconciliation — 2026-12-06

This addendum reconciles the current board and source head without changing the established hierarchy or definitions. D1–D7 remain fundamental transformation definitions; D8–D10 remain coordinating ProcessDefinitions; categories 1–7 remain orthogonal classifications. All use the same Transformation Engine and universal transformation contract. AUD-089 governs each concrete state-changing operation. A process coordinator does not own material/ATP ledgers, and sequential child operations are not implicitly one atomic process-wide transaction.

**D1–D3 abstract ledger (existing approved board contract):**
- D1: Δ environmental glucose = −g; ΔR6 = +g; ΔATP = 0.
- D2: ΔR6 = −ξ; Δ lactate-equivalent product = +2ξ; ΔATP = +2ξ.
- D3: Δ organism lactate = −λ; Δ local environmental lactate = +λ; ATP effect ε3(λ) remains unresolved.

D1, D2 and D3 are separate commits. D3 release is conditional, not a prerequisite for D2. These aggregate equations do not establish kinetic laws, physical transport feasibility, complete constituent/energy closure or sustained viability.

**Implementation evidence at `implementation/step-0-foundation` head `4646b5f37b1d2750800571d1354e6965be6c6427`:** BCC70 phase-partitioned patch inventory; BCC71 finite free-substrate guards; BCC72 public D1 atomic SimulationState entry point; BCC73 stale-proposal regression; BCC74 public-path success and failure atomicity tests (seven regressions; CI #47698577543 passed); BCC75 intact/functional cytoplasmic-membrane host guard (focused regression and CI #47688836506 passed). BCC74 is closed as an integration-test gap only; D1 physical feasibility and the shared Transformation Engine remain open.

Canonical cross-artifact reconciliation: [BCC76](BALANCED-CLOSURE-CYCLE-76-BOARD-DOCUMENTATION-SOURCE-RECONCILIATION.md).


### BCC77 — Existing transformation matrix reconciled against executable source — 2026-12-06

**Purpose:** Trace the already-established D1–D10 contracts and state owners to the current Rust implementation. This is an implementation-status audit of this register, not a replacement matrix, new architecture, or new biological decision.

**Audited source:** branch `implementation/step-0-foundation`, base `c53a51838a324eb1b0d711636d20fd72c9da1551`; `crates/evosim-core/src/{lib,capability,runtime,organism,environment,material,request,operation_execution,transaction}.rs`.

| Existing contract / pathway | Current source implementation | Actual closure status |
|---|---|---|
| Shared resource/state ownership | `OrganismMaterialState` owns R1–R10, ATP reserve and acquired-material inventory; organism aggregate owns structures, PG carrier, machinery, information, condition and cytosol. Environment patches own material inventories and phase allocations. | State representation substantially present; this does not implement transfers or transformations among these owners. |
| AUD-089 transaction boundary | `VersionedState<S>::commit` stages transaction registry, request outcome and execution history before replacing the candidate state and revision. `SimulationState::commit_runtime_state` exposes the generic boundary. | Generic metadata/state publication present. The coordinator does not derive biological effects or validate material/constituent/ATP conservation. |
| Shared Transformation Engine and Universal Transformation Specification | No corresponding executable Transformation Engine, universal executable definition schema, definition registry/evaluator/arbitrator/executor pipeline is present in the audited core source modules. | Architectural contract exists; executable engine is not implemented. Do not mistake the generic commit coordinator for the Transformation Engine. |
| D1 — passive glucose uptake | D1 evaluation/proposal evidence in `capability.rs`; phase-aware patch-to-R6 candidate accounting and D1 candidate staging in `runtime.rs`; run-pinned public commit in `lib.rs`; seven public-entry-point integration regressions in `d1_integration_tests.rs`. | One narrow D1 path and its public commit boundary are integration-tested. Uptake quantity is supplied as evidence, not computed from a kinetic law. Physical feasibility and sustained flux remain open. |
| D2 — homolactic fermentation | No D2 evaluator, proposal, candidate staging, operation executor or public commit path found. | Abstract R6/lactate/+2 ATP equation only; not executable. |
| D3 — lactate release/export | No D3 evaluator, proposal, candidate staging or public commit path found. | Abstract transfer boundary only; mechanism and energetic coupling unresolved. |
| D4 — whole-source acquisition | Generic patch and acquired-material owner types exist; no D4 source-admission/whole-source transfer operation was found. | Not executable. Source-specific transport and energy effects remain open. |
| D5 — constituent processing | Heterogeneous material composition and acquired-material representation exist; no constituent-disposition/conversion operation was found. | Not executable. No route-specific precursor, coproduct and residual disposition. |
| D6 — functional-material synthesis | Typed inventories and ATP reserve can represent state; no synthesis operation/effect evaluator was found. | Not executable. No target-specific precursor/cofactor/energy route. |
| D7 — structural assembly | Aggregate membrane/PG structure and carrier state are represented; no operation transfers compatible material into structure-owned composition. | Not executable. No PG- or membrane-specific assembly transaction. |
| D8 — maintenance/repair/turnover | Request/execution records can carry process references, and machinery/structure states are represented; no D8 ProcessDefinition scheduler or target-specific child-operation graph was found. | Not executable. No post-T0 maintenance trace. |
| D9 — information copying/inheritance | Opaque information and R10 carrier ownership are represented; no D9 process or child-operation implementation was found. | Not executable; outside baseline M1 gate. |
| D10 — conditional growth | Structure and spatial state are represented; no D10 process or child-operation implementation was found. | Not executable; outside baseline M1 gate. |
| Simulation progression | `SimulationState::step` advances the tick only. | No biological/environmental operation scheduling or process execution loop. |

**Interpretation:** the project has much of the state vocabulary and owner model, plus generic transaction publication and a partial D1 acquisition implementation. It does not yet have the shared executable Transformation Engine or the connected D1–D8 M1 operation network. D9/D10 remain later-scope process definitions. No D2–D8 pathway may be marked implemented merely because its resource/structure destination can be represented in state.

**Implementation order preserved from the existing matrix and BCC45:** finish the specified BCC74 D1 public-entry-point regression; implement the shared Transformation Engine against the existing Universal Transformation Specification and AUD-089 boundary; connect D2/D3 carbon/product/energy operations; then close and implement finite source-specific D4/D5 routes and their D6/D7 destination paths, with PG and membrane work proceeding as coupled target-specific slices; then implement D8 child-operation coordination and prove post-T0 renewal/FM-11 continuity. This order does not authorize invented chemistry, coefficients or zero-cost effects. Where existing BCC25–BCC29 and source-route records explicitly leave chemistry or energetics unresolved, the route must remain blocked until that evidence is closed.

**No checklist or milestone status changes:** this audit does not mark BCC74 complete, any D2–D8 pathway implemented, or M1 viable. The Development Roadmap remains the sole implementation checklist.

### BCC78 — D1 public entry-point integration tests verified — 2026-12-06

The existing BCC74 contract is implemented in `crates/evosim-core/src/d1_integration_tests.rs`. Seven public `SimulationState::commit_d1_acquisition` regressions pass: balanced source/R6/cytosol transfer with ATP unchanged; stale-snapshot rejection; commit failure after candidate staging with no partial publication; active run-profile mismatch; missing retained profile catalog; missing D1 definition from the pinned profile; and mismatched accepted-substrate evidence.

**Verification:** commit `ca4e121f8867a55c7be33c4a3bd74ad6dcdb47a9`; [CI #47698577543](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47698577543). Formatting, Clippy, all 229 workspace tests and GUI typecheck/build passed.

**Interpretation:** this proves the narrow public D1 proposal-to-atomic-commit integration and its tested rejection boundaries. It does not supply D1 kinetics, physical feasibility, sustained flux or the universal shared Transformation Engine. D2–D8 remain unimplemented. No M1 viability claim follows.


### BCC79 — Independent port-effect proposal and shared validation implementation — 2026-12-06

**Source correction:** the earlier BCC77 source-audit paragraph stating that no executable shared Transformation Engine was present is superseded. The current Rust source contains the shared profile/snapshot/port/stoichiometry/constituent/ATP validator. `TransformationProposal` now supports independently represented input and output effects with explicit owner references, so a conversion can declare multiple inputs and multiple distinct outputs (including product, coproduct, residual or waste ports) without artificial one-to-one pairing. Legacy paired `TransformationMaterialTransfer` proposals remain supported for existing callers.

The independent-port validator checks each effect against its exact definition port, material reference, quantity basis and stoichiometric coefficient × extent; rejects duplicate/unknown effects and missing required ports; and validates the elemental constituent ledger against the run-retained material catalog. The existing ATP specification check applies unchanged.

**Regression and evidence:** a two-input / product-plus-coproduct proposal is evaluated with explicit elemental closure. Commit `2b0ae8f36c576d887b8e4d2205eec4ca1b5cf928`; [CI #47705810336](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47705810336) passed formatting, Clippy, 258 workspace tests and GUI typecheck/build.

**Boundary:** this is a proposal and validation capability, not a generalized runtime effect applier. Independent port effects are not yet staged across their environmental/acquired/R-pool/product/ATP/structure owners or committed through a complete generic operation path. The narrow R6-to-product public commit path and its synthetic test fixture do not establish the production D2 route. D3 release and D4–D8 execution remain open. No route chemistry, material species, energy coupling, coefficient or kinetic law is newly approved. The existing Development Roadmap remains the sole checklist; no milestone or viability status changes.


**BCC79 rejection coverage follow-up:** the multi-port regression now also verifies rejection of an output quantity that disagrees with coefficient × extent, duplicate use of one output port, and omission of a required coproduct port. Commit `a8091b8d5271db217917c573355712301597097c`; CI [#47706407327](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47706407327) passed formatting, Clippy, all 258 workspace tests and GUI typecheck/build.

### BCC80 — Typed transformation effect-owner resolution — 2026-12-07

**Purpose:** Implement the missing binding between BCC79's independent proposal effects and the exact authoritative owner declared by each transformation port. This does not alter the D1–D10 matrix, resource destinations, chemistry or transaction granularity.

`SimulationRuntimeState::resolve_transformation_effect_owners` now matches every independent input/output effect to its declared definition port, verifies definition identity/version, material identity/version and quantity basis, then resolves the owner reference against the candidate runtime. Owner classes include environmental patches, organism-owned acquired material, R1–R10 pools, product inventories and uniquely owned assembled structures. Canonical organism sublocations are `/acquired`, `/R1`–`/R10` and `/products`. Unknown, blank, wrong-location, unsupported-sublocation and ambiguous structure references fail closed.

**Tests and verification:** Focused runtime tests cover valid and invalid owner references plus a two-input/two-output proposal. The feature-branch source passed [CI #2084](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47814159773). The code was copied to `implementation/step-0-foundation` at commit `8710194ad2a36ad13d78c06a06a673d1c92c6fb0`, which also passed [CI #2085](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47814758012), including Rust engine checks and GUI typecheck/build.

**Open boundary:** this is resolution, not staging or application. All affected owner replacements must still be built in one isolated candidate; environmental phase partitions, acquired material, R-pools, product inventories, structures and ATP must be updated together; owner-specific capacities and cross-owner/cytosol/conservation invariants must be revalidated; and the complete candidate, request outcome, execution history and transaction must publish through the existing AUD-089 boundary. D1 and R6-to-product specialized staging remain unchanged. D2–D8 are not implemented by this slice. No scientific parameter or pathway effect is newly approved.

Canonical implementation status: [BCC80](BALANCED-CLOSURE-CYCLE-80-TYPED-TRANSFORMATION-OWNER-RESOLUTION.md). The Development Roadmap remains the sole implementation checklist; no milestone or viability status changes.


### BCC81 — Shared transformation effect staging and atomic commit path — 2026-12-07

**Purpose:** Close the next implementation gap after BCC79/BCC80: apply independently declared proposal effects to the correct authoritative owners on one isolated candidate, then publish through the existing AUD-089 commit boundary. No D1–D10 matrix entry, resource destination, chemical equation, coefficient, kinetic law or ATP rule is changed.

`SimulationRuntimeState::stage_transformation_effects` applies consumed/transferred input debits and output credits across environmental patch aggregate inventories, acquired material, R1–R10 pools, product inventory and assembled structure composition. Retained/observed inputs are resolved but do not debit. Each affected organism aggregate is rebuilt and revalidated. Product credits require exact-version, execution-ready molar capacity evidence. Non-neutral ATP effects require an explicit organism ATP owner reference in canonical `organism:<id>/atp` form; ATP is staged with material changes, never inferred from the first material port.

The environmental phase contract remains deliberately conservative. A debit updates the aggregate patch inventory and its one exact matching phase allocation when that allocation is unambiguous. If one material is partitioned across multiple phases, the debit rejects rather than choosing a phase. Environmental output into a phase-partitioned patch also rejects because the current transformation port schema does not declare an output phase. No phase is inferred.

`VersionedState::commit_transformation_candidate` joins the shared staging adapter to the existing AUD-089 coordinator. It checks request/proposal/definition identity and snapshot basis, then publishes candidate state, OperationRequest outcome, OperationExecution history and Transaction as one in-memory commit, or publishes nothing. This is not a parallel transaction system.

**Regression and verification:** Tests cover acquired-to-R1 movement, insufficient-source all-or-none rejection, environmental phase debit plus R6/ATP credit, acquired-material incorporation into an existing structure and complete shared stage-and-commit publication. Commit `70577c0beb3e77efb2b4e99bb36f9f642f610428`; [CI #2101](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47817040020) passed formatting, Clippy with warnings denied, all 265 workspace tests and GUI typecheck/build.

**Remaining gaps:** the public D1–D8 dispatcher must call the shared Transformation Engine and this adapter under the run-pinned material/profile catalogs; append-only causal material/energy ledger records and global/local constituent/ATP conservation proofs remain open; cytosol/R6, PG-carrier and other specialized sub-ledgers need definition-specific reconciliation; and public-path conflict/rollback tests must cover the actual dispatcher. D2–D8 are not thereby implemented. No M1 viability claim follows.

Canonical implementation status: [BCC81](BALANCED-CLOSURE-CYCLE-81-SHARED-TRANSFORMATION-EFFECT-STAGING.md). The Development Roadmap remains the sole implementation checklist; the BCC80 owner-resolution item is now complete, while generic commit and owner validation remain partial pending the above boundaries.


### BCC82–BCC84 — generic transformation execution and environmental phase transfer (2026-12-07)

The generic run-pinned public transformation evaluation/commit entry point is implemented and CI verified (BCC82). Explicit phase-qualified environmental material locations and atomic aggregate-inventory/phase-allocation staging are implemented and CI verified (BCC83). A synthetic D3-shaped public product-to-environment phase transfer regression is verified (BCC84). These are shared execution/accounting capabilities, not completion of D1–D8 biological routes. D3 destination phase, route-specific evaluator and biological feasibility remain unresolved. The implementation records and CI evidence are in the Development Roadmap BCC82–84 entries and their linked research records.

**BCC85 source audit — dynamic phase-volume integration gap:** BCC2-VOL-DEC-01 remains approved, but the generic TransformationProposal still has no typed phase-volume effect/disposition and runtime material staging preserves PatchPhaseVolumes unchanged. BCC83 phase-material allocation is not physical occupancy accounting. The same AUD-089 candidate must carry supported signed m³ effects, explicit contract-supported no-effect, or unresolved disposition; unresolved is not zero. Density-only conversion is forbidden. Candidate phase totals must be nonnegative and within fixed patch capacity. See [BCC85](BALANCED-CLOSURE-CYCLE-85-PHASE-VOLUME-RUNTIME-INTEGRATION-AUDIT.md). No D1–D8 biological phase effect is selected, and no route is enabled by this audit.


### BCC85 implementation update — 2026-12-07

The first generic runtime slice is now implemented and CI verified: typed supported signed-volume, explicit-no-effect and unresolved proposal dispositions; isolated-candidate application; checked category arithmetic; unresolved/absent-ledger/underflow rejection; existing fixed-capacity validation; and an AUD-089 PhaseVolume state-change domain plus affected patch scope requirement. CI #2160 passed 275 workspace tests, formatting, Clippy with warnings denied and GUI typecheck/build on `16baf8bca9724dfc87c5900e3cb936934d1f056e`. This is not complete BCC2 closure: public-path paired material+volume verification, per-patch effect-record traceability, durable physical-basis/provenance history, multi-patch/phase-transition/retry tests and structure non-overlap remain open. No biological D1–D8 volume delta is selected. See BCC85 research record.


### BCC85 public transaction verification — 2026-12-07

The public SimulationState transformation commit now has a verified paired material-plus-phase-volume success regression and a verified over-capacity rollback regression. The successful case changes organism product inventory, environmental aggregate/phase material inventory and a synthetic aqueous volume in one AUD-089 transaction. The failure case confirms no state revision, product, environmental material, volume or request outcome is published after capacity rejection. CI #2168 passed all **276 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `4af64301cc55df7504ec0177ffed2ac985249566`. Multi-patch/phase-transition/retry tests, exact per-patch effect-record mapping, durable causal basis/provenance and structure/environment occupancy non-overlap remain open. No biological D1–D8 volume effect is selected.


### BCC86 — D1–D8 executable coverage audit — 2026-12-07

The current source-level coverage is now explicitly reconciled in [BCC86](BALANCED-CLOSURE-CYCLE-86-D1-D8-EXECUTION-COVERAGE-AUDIT.md). D1 has a dedicated evaluator/proposal and specialized atomic commit; D2 has a narrow abstract R6-to-product atomic conversion; D3 has a synthetic generic public product-release transfer; D4 has generic acquired-material transfer primitives; D5/D6 lack complete executable source-processing and functional-synthesis routes; D7 has lower-level structure-composition/integration primitives but no complete assembly pathway; D8 has process/attempt foundations but no complete child-operation coordinator or post-T0 maintenance loop. These are implementation boundaries, not changes to approved biology. D9 remains M2 and D10 optional/phase-dependent.


### BCC85 multi-patch phase-volume candidate atomicity — 2026-12-07

A two-patch runtime regression now confirms a valid first patch effect is not published when a later patch effect exceeds fixed capacity. Phase-volume effect sets stage all-or-none. CI #2185 passed **278 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `67a0a55998fbd2f3b32e31cd5e79bd83894efc5d`. Public multi-patch material-plus-volume transfer, phase transition, retry/idempotency, durable causal effect records and structure/environment occupancy non-overlap remain open.


### BCC85 phase-transition and replay coverage — 2026-12-07

A synthetic explicitly volume-preserving aqueous-to-organic-particle category transition now updates both categories in one candidate and preserves occupied volume for that declared fixture. The public paired material/volume commit is also retried with the same proposal/transaction; the stale/replayed attempt is rejected and does not apply the effect twice. CI #2193 passed **279 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `528898a39138632ab95d8a7e0e2990d6e6dd5fc8`. Remaining: public multi-patch material-plus-volume transfer, durable causal effect records and structure/environment occupancy non-overlap. This does not establish a universal equal-volume rule or biological D1–D8 volume delta.


### BCC85 complete effect payload in AUD-089 transaction history — 2026-12-07

Transaction now retains the typed phase-volume effect payload (patch, category, disposition, signed delta magnitude, exact state-change reference, physical basis and provenance). Public commit requires exact equality between the evaluated proposal and the transaction record; a regression reads the committed payload from TransactionRegistry. CI #2205 passed **279 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `184650e1b4b7ef0fb31a9b3dbc96a5445008cb75`. This is in-memory transaction/snapshot history, not an external durable persistence layer. Remaining: public multi-patch material-plus-volume transfer, specialized D1 path reconciliation, structure/environment occupancy non-overlap and persistence beyond snapshots.


### BCC87 public multi-patch material + phase-volume transaction — 2026-12-07

Public generic transformation regression now transfers one organism-owned resource across two distinct environmental patch owners, updating both material inventories, phase allocations and phase-volume ledgers in one AUD-089 commit. A second public regression proves a later-patch capacity failure rolls back every owner and leaves transaction history/state revision unchanged. CI #2223 passed **281 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66`. See BCC87. Specialized D1 reconciliation, occupancy non-overlap and external persistence remain open; synthetic test values are not biological parameters.


### BCC88 D1 volume boundary + occupancy audit — 2026-12-07

The specialized D1 commit path now rejects any transaction carrying phase-volume effect records because its physical-volume contract is not established; it does not infer a volume delta from molar glucose uptake or silently discard supplied effects. Regression confirms state, request and execution remain unchanged on rejection. CI #2233 passed **282 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `99ec2e8a9a49be4d88cec20e653201896675fc96`. This is not a claim of zero volume effect or completed D1 feasibility. SpatialOccupancy is only a patch-membership/collision index; no authoritative organism/structure volume allocation currently maps to PatchPhaseVolumes.other_occupied. Keep that overlap/double-counting gap open pending an approved ownership/geometry contract. See BCC88.


### BCC89 D1 transport-extent audit — 2026-12-07

D1's current evaluator is an evidence/prerequisite gate, not a quantitative flux calculation. The run-pinned response-law reference contains law ID/version/domain metadata but no executable function; proposal construction accepts a separately supplied derived molar extent and checks positivity/profile/unit/external-pool bounds, without proving derivation from response law, activity gradient, membrane area, time interval or transporter capacity. D1 therefore remains a bounded proposal/atomic-accounting pathway, not a predictive transport model. Do not invent kinetics or parameters; define the approved response-law contract and evaluated extent record first. See BCC89.


### BCC90 specialized D2 volume boundary — 2026-12-07

The specialized intracellular R6-to-product adapter now rejects phase-volume effects supplied on either the proposal or transaction, rather than silently ignoring environmental patch volume state it does not stage. The regression verifies side-effect-free rejection and then exercises the valid conversion. CI #2248 passed **282 workspace tests**, formatting, Clippy with warnings denied and GUI typecheck/build on `376cbce8861e50971f45209870a1add0fd5809ca`. This is not a claim of zero intracellular volume effect; any such model needs its own physical basis and owner. See BCC90.


### BCC91 phase-explicit acquired-material source — 2026-12-07

The public generic environment-to-acquired-material transfer definition now pins its source to `EnvironmentalMaterialInPhase(Aqueous)`, rather than unqualified aggregate environmental stock. The existing integration test verifies the aggregate material debit and matching aqueous allocation debit alongside the identity-preserving credit to the single acquired-material inventory; insufficient source remains rejected. CI #2255 passed Rust engine checks and GUI typecheck/build on `052e5a6ff545999f69787001d3328c391fd3e9d2`. This is a synthetic generic transfer regression, not a completed biological D4 route or a selection of N/P/S source forms, transport capability, bioavailability, kinetics or energy coupling. See BCC91.


### BCC92 D5 constituent-ledger resolution boundary — 2026-12-07

Source audit confirms the shared constituent-balanced conversion engine derives elemental totals from run-pinned material definitions and verifies explicit per-element balance records across all input/output ports. It currently supports only molar quantities with chemically defined elemental stoichiometry; mass/count quantities, heterogeneous mass-fraction composition and unresolved/non-elemental composition fail closed. This limits executable D5 source families and must not be bypassed with invented molecular weights or implicit conversions. Cofactor/redox, ATP/energy, kinetics, residual disposition and D5→D6 compatibility remain route-level requirements. Preserve one shared accounting rule; extend basis semantics only when explicitly specified. See BCC92.



### BCC93 shared heterogeneous mass-fraction accounting — 2026-12-07

The shared Transformation Engine now supports complete heterogeneous material compositions on an explicit mass basis. It derives constituent mass quantities from declared mass fractions and exact constituent material ID/version references, aggregates those constituents across all input/output ports, and validates the proposal's explicit constituent-balance records. The existing molar elemental-stoichiometry path is unchanged. Partial composition, mixed mass/molar effects, count quantities, uncharacterized leaves, identity-changing chemical transformations and implicit mass↔mole conversion remain fail-closed. Chemically defined leaves may be conserved by exact identity and mass. CI #47846843802 passed formatting, Clippy, 283 workspace tests and GUI typecheck/build on cb876bae5380bc8a8b20fbff35aeb993475f8038. This is shared mass-fraction constituent accounting only; it does not prove elemental balance for arbitrary chemistry or close biological D5 routes. See BCC93.



### BCC94 D5 source chemistry versus shared accounting — 2026-12-07

BCC93's mass-fraction extension was checked against approved M1 source directions. It covers complete heterogeneous physical mixtures only; it does not balance chemical transformations of glutamine/glutamate, ammonium, orthophosphate, cysteine or amino acids, nor convert their mass quantities to molar elemental totals. The shared engine now rejects identity-changing chemical conversions, mixed mass/molar ledgers and uncharacterized leaves through the heterogeneous path; chemically defined leaves may be conserved only by exact identity and mass. No molecular weights, species forms or reaction equations were invented. Further shared-contract changes are gated on exact pinned source material definitions, composition, sourced molar-mass basis where needed, selected target demands and complete route effects. See BCC94.


BCC94 verification — CI #47848276075 passed on code commit c7b59624cd5763ead56aadb6567279525a82f6f8: 284 workspace Rust tests, formatting, Clippy with warnings denied, and GUI typecheck/build. Identity-changing chemical conversions and mixed mass/molar ledgers now have verified fail-closed regression coverage; BCC95 permits unchanged chemical leaf identities to be mass-balanced. This does not close D5 chemistry.



### BCC95 hierarchical mass-fraction constituent accounting — 2026-12-07

Shared mass-fraction accounting now recursively traverses nested complete heterogeneous compositions and aggregates chemically defined leaf material identities by exact ID/version and mass. This supports physical partition of a fully characterized composite into its declared chemical constituents. It does not balance chemical reactions, infer elemental totals from mass, or permit leaf identity changes. Partial composition, uncharacterized leaves and mixed bases fail closed. CI #47849346808 passed 284 Rust tests, fmt, Clippy and GUI typecheck/build. See BCC95.


### BCC100 — target-demand completeness assessment (2026-12-07)

The target-demand declaration now supports comparison against an independently supplied required-slot contract. Missing slots and present-but-unresolved slots are returned separately. This closes the software API gap between all-declared-slot readiness and externally defined target completeness; it does not define the required M1 target slots or populate target values. The manifest must be derived from approved profile/acceptance requirements and evidence. No D4–D7 route, recipe, coefficient or M1 viability claim follows. Code commit `2dbd543e6ed15325f8b17e1dbafba8e6846df346`; tests authored, CI verification pending. See [BCC100](BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


### BCC100 verification update — 2026-12-07

CI #2332 / run #47858054214 passed formatting, Clippy with warnings denied, 296 Rust workspace tests and GUI typecheck/build on code commit `454b5fac5e620aa46e2f52d72c0b37bf60a63ca1`. The external required-slot comparison is software-verified. The actual required M1 slot manifest remains to be derived from approved profile/acceptance requirements; no target values, D4–D7 routes, recipes or viability are implied. See [BCC100](BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md).


### BCC101 — profile-owned target requirements and founder gate (2026-12-07)

The independent target-demand requirement manifest is now stored on the exact versioned ProfileDefinition. Founder preflight enforces completeness when a manifest is configured, distinguishing missing declarations, missing slots and unresolved required slots. The manifest is optional and no concrete M1 required-slot list or biological target values are selected. CI #2342 passed 299 Rust tests, formatting, Clippy and GUI build. See [BCC101](BALANCED-CLOSURE-CYCLE-101-PROFILE-OWNED-TARGET-REQUIREMENTS-AND-FOUNDER-GATE.md).


### BCC102 — elemental mass-basis conservation — 2026-12-07

The shared material model now optionally records complete, directly characterized elemental mass fractions for chemically defined materials. The shared transformation validator balances elemental masses across mass-basis input/output ports, including recursively expanded complete heterogeneous mixtures. Where elemental mass fractions are absent, exact identity-and-mass conservation remains the only supported mass-basis behavior. No molecular-weight or mass↔mole conversion is inferred. This closes an accounting-basis capability gap, not D5 N/P/S chemistry or D4–D7 route closure. CI #2350 passed 301 Rust tests, fmt, Clippy and GUI build. See [BCC102](BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 provenance/verification update — 2026-12-07:** Complete elemental mass compositions require a non-empty source reference and evidence context, retained on the composition. This provides traceability metadata but does not replace scientific source-quality or uncertainty assessment. CI #2362 passed formatting, Clippy, 301 Rust tests and GUI build on `a87d2b6057f8695a8843222c2f3e358fde90f17b`. Actual D5 routes remain open. See [BCC102](BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md).


**BCC102 public-engine verification — 2026-12-07:** A public Transformation Engine regression now proves that mass-basis elemental conservation is active in the shared port path: conserved C/H/O mass is accepted and an unbalanced product is rejected. CI #2371 passed 301 tests, formatting, Clippy and GUI build on `6d731b5991cf1270e2c4d8c3b976496a088da283`.


### BCC107 — founder target-to-route coverage

`ProfileDefinition` now supports exact `TargetDemandRouteBinding` edges from independently required constituent-material target slots to exact outputs of required transformation definition versions. The binding validates profile-scoped target declaration readiness, exact material ID/version equality, required producer membership and required output-port identity; target slots and producer output endpoints cannot be reused ambiguously. Bindings are revalidated when the target declaration, target-slot manifest, transformation definitions or required-transformation manifest changes. This closes identity-level target/output coverage only. It does not prove quantity, composition, kinetics, energy, source sufficiency or D4–D7 biological closure. See [BCC107](BALANCED-CLOSURE-CYCLE-107-FOUNDER-TARGET-TO-TRANSFORMATION-OUTPUT-INTEGRATION.md).


## 5.4 BCC108 founder constituent route-coverage gate

Integrated founder preflight now enforces BCC107's exact target-to-required-output bindings for every required `ConstituentMaterial` target slot. A target can be fully declared and resolve against the run-pinned material catalog yet still fail the gate if it has no explicit required transformation output binding. This prevents identity-complete target declarations from being mistaken for an executable material route. The gate does not yet recognize T0/seed stock as an alternative supply path because no complete typed profile-scoped seed-supply contract is established here; nor does it establish output quantity sufficiency, environmental uptake, kinetics, energy/redox balance or D4–D7 biological closure. **BCC108 founder constituent route-coverage gate (2026-12-07):** Integrated BCC107 target-to-output bindings into the existing integrated founder preflight. Every independently required target slot of kind `ConstituentMaterial` must now have exactly one profile-validated binding to an exact required transformation output; missing coverage returns a dedicated fail-closed assessment error. Added a regression proving an execution-ready, catalog-resolved constituent target still fails preflight when no route binding exists. This is identity/topology coverage only: output quantity sufficiency, kinetics, ATP/redox, environmental acquisition evidence, and T0/seed-stock supply remain unproven. No environmental source is credited as acquired inventory, and no implicit seed-stock pathway is inferred. See [BCC108](research/BALANCED-CLOSURE-CYCLE-108-FOUNDER-CONSTITUENT-ROUTE-COVERAGE-GATE.md).


**BCC108 verification update (2026-12-07):** CI run #2404 / run ID 47871520623 executed the BCC108 regression and all **308 workspace tests passed**; formatting passed and GUI typecheck/build passed. Clippy initially failed on a pre-existing BCC107 test's unused import/moved value, then on the recommended slice-reference lint after the first correction. Both diagnostics were corrected in profile test cleanup commits `5f3729e01c822f22df7d73a29c2a4336a2535186` and `322d61ac3e2b1172fa2449592bb8733c08fe9565`. A CI run for the final Clippy-cleanup commit has not yet been returned, so final Clippy/CI success is not claimed.


## BCC109 — Explicit T0 seed-stock target allocations

Added profile-owned `TargetDemandSeedStockBinding` as the alternative to BCC107 transformation-output coverage for a required constituent-material target. Each binding pins the exact target slot and material ID/version, an explicit positive allocation in one material quantity basis, and a nonempty evidence reference. A target slot cannot be assigned to both a transformation output and seed stock, and bindings are revalidated when the target declaration, required-slot manifest, or transformation route bindings change.

Integrated founder preflight now treats a required constituent slot as covered only when it has one of those explicit supply bindings. For every founder candidate, each seed-stock allocation is checked against the candidate's existing acquired-material inventory and `FounderSeedProvenance`: the exact material ID/version must be present, provenance must classify it as `AbioticCompositeStock`, and the sum of allocations for that material must fit within the one authoritative acquired-inventory quantity on the same basis. The preflight does not mint inventory, move stock, or credit environmental source presence as acquired material.

**Boundary:** This is finite-stock identity, provenance-class, and allocated-quantity availability validation. The evidence reference is required but its external scientific content is not adjudicated by this contract. The target declaration still does not carry a required numeric amount for constituent-material slots, so this does not prove that the allocated stock meets total biological target demand, nor does it prove chemical usability, accessibility, residual disposition, conversion, energy/redox coupling, or D4–D7 closure. No material identities or biological quantities have been invented.

Regression added for a constituent target supplied by a finite abiotic stock allocation backed by matching acquired inventory and provenance. CI is pending for the BCC109 implementation commit.


**BCC109 CI correction:** Initial CI #2411 failed because the new founder-preflight helper gained a seed-envelope argument and five older unit-test call sites had not yet been updated. Those call sites now explicitly pass an empty seed slice; the new seed-stock regression supplies its candidate envelope. This was a test-call integration error, not a biological route or inventory validation failure. A fresh CI run for the corrected code is pending.


**BCC109 test extension:** Added a second founder-preflight assertion proving an allocation larger than the candidate's acquired stock inventory is rejected with `TargetDemandSeedStockUnavailable`. The CI #2411 failure was limited to five older test call sites not yet passing the new seed-envelope argument; those call sites were corrected, and the over-allocation regression was added afterward. A fresh workflow result for the final code commits has not yet appeared.


**BCC109 verification complete:** CI run #2424 / run ID 47874451117 passed on the branch after the corrected founder test call sites and over-allocation regression were present. Rust engine checks and GUI typecheck/build both succeeded. This verifies implementation and regression suite execution, not biological target sufficiency or D4–D7 closure.


## BCC110 — Evidence-backed constituent target quantities

Added the profile-scoped `ConstituentRequiredAmount` parameter kind. Every required constituent identity now needs its own independently required, execution-ready, evidence-bearing typed quantity on the exact same target domain and subject; aggregate domain `TargetAmount` is not a substitute. Founder preflight compares each T0 seed-stock allocation against that constituent requirement and rejects under-allocation or incompatible quantity basis, while preserving the existing check against available acquired inventory and abiotic provenance.

**Boundary:** transformation-output bindings remain identity/topology coverage. The producer port does not yet guarantee a quantity, so this increment does not claim output sufficiency for transformation-supplied constituents. Scientific evidence quality, chemical usability, route kinetics, energy coupling and D4–D7 closure remain open. No biological quantities are invented; regression quantities are synthetic. See [BCC110](BALANCED-CLOSURE-CYCLE-110-EVIDENCE-BACKED-CONSTITUENT-TARGET-QUANTITIES.md).

**BCC110 verification update:** CI run ID 47881838043 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. This verifies the typed constituent-demand parameter and founder seed-stock sufficiency regressions; transformation-output quantity sufficiency and biological route closure remain open.


## BCC111 — Constituent target-to-producer quantity-basis compatibility

Profile route validation now requires every transformation-supplied constituent target to have an independently required, execution-ready `ConstituentRequiredAmount` parameter for the exact same domain/subject, and requires its quantity basis to match the exact producer output port. This composes BCC107 route identity with BCC110 target quantity semantics and the engine's existing per-proposal port-basis/stoichiometric checks. A synthetic regression confirms a mass-vs-mole mismatch is rejected. **Boundary:** dimensional compatibility does not prove total output sufficiency, producer capacity or cumulative target fulfillment across multiple executions. See [BCC111](BALANCED-CLOSURE-CYCLE-111-CONSTITUENT-ROUTE-QUANTITY-BASIS.md).

**BCC111 verification update:** CI #2441 / run ID 47882475407 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. This verifies route quantity-basis compatibility, not producer output sufficiency or cumulative target fulfillment.


## BCC112 — Profile-time seed-stock quantity sufficiency

Profile validation now rejects a T0 seed-stock binding unless the exact constituent target has an independently required, execution-ready `ConstituentRequiredAmount` and the allocated stock quantity is at least that amount on the same quantity basis. This moves sufficiency enforcement earlier than founder preflight; founder preflight still verifies actual acquired inventory and abiotic provenance for each candidate. Under-allocation and incompatible-basis regressions are covered. This does not establish scientific evidence quality, material usability, transformation-output sufficiency or D4–D7 closure. See [BCC112](BALANCED-CLOSURE-CYCLE-112-PROFILE-SEED-STOCK-QUANTITY-SUFFICIENCY.md).

**BCC112 verification update:** CI #2449 / run ID 47882919864 passed formatting, Clippy with warnings denied, **309 workspace tests**, and GUI typecheck/build. Profile-time seed-stock amount sufficiency is verified; transformation-output sufficiency remains open.


### BCC113 — D8 process-attempt operation traceability

`ExecutionAttempt` now retains references to each underlying OperationRequest, OperationExecution, disposition and optional committed TransactionId. `ProcessExecution::record_operation` verifies the request's ProcessExecution/ExecutionAttempt origin, the OperationExecution's request/attempt links, and agreement between request and execution outcomes. Duplicate execution references are rejected. A Deferred request may be reevaluated as the same request through a distinct OperationExecution; the deferred and later committed dispositions remain ordered, with the committed transaction linked only to the committed execution. Process records remain reference-only and do not duplicate resource effects or create process-wide atomicity. CI #47891798005 passed Rust formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. This closes operation-history linkage only. ProcessDefinition/configuration, objective/baseline evaluation, D8 child-operation planning/sequencing and an actual maintenance cycle remain open. See [BCC113](BALANCED-CLOSURE-CYCLE-113-D8-PROCESS-ATTEMPT-OPERATION-TRACEABILITY.md).


### BCC114 — Version-pinned ProcessExecution context

`ProcessExecutionContext` now retains selected configuration, mode, objective-contract and evaluation-baseline references. `ProcessExecution::new_with_context` pins that context alongside the exact ProcessDefinition identity/version and owning organism; blank references fail closed. The context remains orchestration metadata and does not evaluate objectives or mutate authoritative state. CI #47892351202 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. This does not yet provide a typed ProcessDefinition or D8 mode schema, objective predicate evaluation, baseline snapshot semantics, child-operation planning or maintenance execution. See [BCC114](BALANCED-CLOSURE-CYCLE-114-VERSION-PINNED-PROCESS-INVOCATION-CONTEXT.md).


### BCC115 — Typed D8 maintenance modes and invocation binding

The four approved D8 modes are now represented by D8MaintenanceMode: baseline maintenance, condition-triggered repair, component replacement and turnover/dismantling. A versioned D8ProcessDefinition carries the selected mode, genome-derived configuration reference and objective-contract reference. ProcessExecution::from_d8_definition pins the exact definition ID/version, organism, mode, configuration, objective and baseline reference. CI #47892814143 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. No trigger, sequence, operation graph, chemistry or resource cost is inferred. See [BCC115](BALANCED-CLOSURE-CYCLE-115-TYPED-D8-MAINTENANCE-MODES.md).

### BCC116 — Evidence-gated ProcessExecution completion

ExecutionAttempt now retains ordered ProcessObjectiveAssessment records, each carrying a satisfied/not-satisfied result and non-empty evidence reference. Completion is rejected unless the latest assessment is satisfied; assessment is allowed only while Evaluating or InProgress. CI #47893106476 passed formatting, Clippy with warnings denied, workspace tests and GUI typecheck/build. The generic guard does not supply the domain-specific D8 objective evaluator or biological predicates. See [BCC116](BALANCED-CLOSURE-CYCLE-116-EVIDENCE-GATED-PROCESS-COMPLETION.md).


## 2026-12-07 — M1 scientific baseline A–N approval

The user approved the complete M1 scientific decision package without exceptions. This section binds the initial reference profile to the approved directions below while preserving unresolved mechanism and calibration work.

| Decision | Approved M1 direction | Still open; must not be inferred |
|---|---|---|
| A — Envelope | Monoderm: one selectively permeable cytoplasmic membrane and one external PG sacculus; predominantly cytosolic internal organization. | Exact membrane lipid/protein composition, permeability, dimensions, PG geometry/mechanics and quantitative composition. Profile choice is not a universal organism restriction. |
| B — D1 | Facilitated passive intact-glucose uptake down an inward glucose-specific gradient; no conversion; direct ATP delta 0. | Exact transporter identity, glucose activity model, rate law, coefficients, selectivity, capacity, expression and membrane/proteome costs. Glf-like transport is precedent, not a fixed species/realizer mandate. |
| C — D2 | Strict homolactic v1: one glucose-equivalent → two lactate-equivalents; net +2 abstract ATP/glucose-equivalent. | Kinetics, calibrated rates/capacity, operating range, machinery and expression/maintenance costs. Existing v1 boundaries remain specific to this definition. |
| D — D3 | Facilitated, gradient-driven lactate export from organism-associated lactate to the same local patch; separate from D2. | Exact driving force, transporter, species/proton/ion coupling, stoichiometry, energy effect, rate law and capacity. Unresolved energy coupling is not zero and blocks quantitative execution. |
| E — D4 source strategy | Abiotic glutamine/glutamate N inputs; orthophosphate P; cysteine reduced S; finite defined amino-acid set derived from actual machinery and PG demand. | Exact source compounds/forms, quantities, uptake mechanisms, phase and energetic consequences. Ammonium/GS-GOGAT and other alternatives remain evolvable, not baseline prerequisites. |
| F — D5 | Only N/P/S processing routes needed by actual M1 founder demands. | Route chemistry, co-inputs, products, constituent vectors, cofactors, energy, coproducts/residuals, rates and capacities. |
| G — D6/D7 | Only functional materials and structures required by the chosen M1 architecture; storage carbohydrate and reproductive R10 carrier synthesis are not baseline M1 requirements. | Complete protein/lipid/PG precursor recipes, machinery, stoichiometry, assembly and energy/mechanical effects. Exclusion from baseline is not a permanent evolutionary prohibition. |
| H — D8 | Condition-based maintenance and repair across the four approved modes; no universal fixed interval. | Condition variables, triggers, thresholds, operation graph, repair/replacement/deconstruction routes, loss/recovery yields and costs. |
| I — Founder | Fully declared, fully formed T0 founder; finite ATP reserve and finite heterogeneous abiotic composite stock; essential post-T0 renewal routes. | Exact seed materials, quantities, provenance, sufficiency, phase/location, bootstrap dependencies and complete capability/machinery manifest. No hidden biological biomass or recurring seed replenishment. |
| J — Environment | Finite, static-initialized, chemically defined, low-oxygen freshwater environment; no hidden/automatic replenishment. | Exact oxygen regime/concentration, temperature, pH, ionic and nutrient composition, source quantities, phase/patch allocation, provenance. Retain the established lake-like evidence framework; low oxygen is not a numerical value or automatic anaerobiosis assumption. |
| K — Homeostasis | Passive membrane water exchange baseline; add ion/pH regulation only when required by the phenotype and supported by a complete physical mechanism/accounting route. | Water-potential/osmotic law, permeability, quantitative flux, ion species/transport, proton coupling, buffering and ATP/energy consequences. |
| L — Capabilities | Minimum coherent capability-to-machinery dependency graph for enabled M1 operations, including essential post-T0 machinery/structure renewal. | Exact required capability manifest, machinery composition, expression state, dependencies, costs, capacities and renewal routes. Capability presence alone is not proof of function. |
| M — Spatial scope | Movement and cross-layer transport are not prerequisites for baseline M1 viability acceptance; stationary single-layer case is sufficient. | Any later movement/vertical transport laws remain separately specified. This does not remove established world topology or permanently prohibit those capabilities. |
| N — M1 exit | Sustained self-maintenance of the founder under finite resources; growth, reproduction and descendants are not M1 requirements. | Scientifically justified observation horizon, operational maintenance predicates, quantitative acceptance tolerances and executed integrated evidence. Reproduction/viable descendants remain M2; evolution remains M3. |

**Cross-system constraints:** all state-changing child operations use the shared Transformation Engine and AUD-089 atomic commit; D8 coordinates multiple child commits but does not create process-wide atomicity or own resource ledgers. All material, constituent, carrier, structure and ATP effects remain explicitly conserved/accounted. Unknown required effects are unresolved, never silently zero. No automatic environmental replenishment, hidden inventory, duplicate ownership or founder-only post-T0 exception is permitted.

**M1 versus pre-evolution gate:** M1 exit is founder self-maintenance. The previously approved pre-evolution proof remains a combined M1+M2 gate, with reproduction and viable descendant establishment required in M2, not M1.

**Status:** Direction/scope decisions A–N are approved. This is not evidence that source recipes, quantitative scientific parameters, D1–D8 pathways, bootstrap feasibility, implementation or M1 viability are complete. Continue the balanced closure cycle and update the board/checklist with verified implementation evidence only.


## 2026-12-07 — General biological simulation architecture requirement

**Approved requirement:** the M1 kernel is a general biological simulation foundation; the approved monoderm prokaryote-like founder is one versioned organism configuration, not the universal cell model.

| Architectural layer | Required generality | M1 reference-profile constraint |
|---|---|---|
| Organism identity/configuration | Versioned, genome/profile-bound organism architecture | One initial monoderm heterotrophic founder |
| Envelope/structures | Extensible collection of structures and membranes with explicit ownership/geometry | One cytoplasmic membrane and one PG sacculus |
| Compartments | Zero or more explicitly defined compartments and nested boundaries | Predominantly cytosolic baseline |
| Machinery/capabilities | Configurable capabilities and physical realizers, not fixed universal machinery classes | Only machinery required by approved M1 functions |
| Resource/energy accounting | Shared conservation and atomic transaction semantics across compartments and organism architectures | M1's approved finite founder/environment accounting |
| Processes/transport | Explicit, versioned, owner- and boundary-aware transformations | D1–D8 initial pathways only |
| Organism composition | Support future symbiotic, colonial and multicellular assemblies | Single founder for M1 viability acceptance |
| Lifecycle/development | Extensible lifecycle and differentiation models | Sustained self-maintenance only; reproduction remains M2 |

**Future compatibility targets:** eukaryotic nucleus and organelles; mitochondria/chloroplast-like compartments and their inventories/processes; internal membranes and cytoskeleton; endosymbiosis; cell-cell adhesion/communication; colonies; multicellularity and differentiated tissues/organs; plant-, fungal- and animal-like organism configurations. These are architecture targets, not M1 feature-completion claims or a fixed evolutionary ladder.

**Implementation test:** a future organism configuration must be representable by data/configuration and explicit structure/compartment/process definitions without changing universal transaction/resource accounting or rewriting the kernel around a second cell type. Any currently shared-layer assumption that violates this is an architectural gap; M1-specific assumptions belong in the M1 profile. No arbitrary biological values are authorized.


**BCC117 implementation progress:** Shared core now has a typed, architecture-neutral compartment topology with explicit parent and membrane-boundary references. M1's membrane/PG cardinality remains profile/founder acceptance logic. Compartment topology does not yet authorize transport or assign material/energy inventories; those must be explicit extensions. CI verification pending. See [BCC117](BALANCED-CLOSURE-CYCLE-117-GENERAL-BIOLOGICAL-SIMULATION-FOUNDATION.md).


**BCC117 organism-state integration:** Validated compartment topology is now attachable to and retained by `OrganismStateAggregate`; its boundary structures must resolve against that organism's structure collection. This does not yet attach separate inventories or transport contracts to compartments. CI pending.


**BCC118 requiredness correction:** Fm12 ion/pH homeostasis is no longer in the unconditional M1 founder machinery set. It remains available as an explicit profile-level requirement when supported by the selected phenotype and a complete physical/energetic contract. This implements decision K without assigning arbitrary ion transport or ATP costs. CI pending; see [BCC118](BALANCED-CLOSURE-CYCLE-118-CONDITIONAL-ION-PH-HOMEOSTASIS.md).


**BCC119 — Founder bootstrap energy presence:** M1 founder readiness now requires a positive explicit T0 ATP reserve. This closes only the zero-reserve loophole; amount sufficiency, pathway startup, ATP demand/cost and finite-horizon bootstrap proof remain unresolved and evidence-gated. CI pending; see [BCC119](BALANCED-CLOSURE-CYCLE-119-T0-ATP-RESERVE-GATE.md).


**BCC120 — Required capability-to-machinery closure:** Each profile-required capability now requires its exact realizer's declared machinery class to also be present in that profile's required machinery-class manifest. The profile catalog rejects incomplete declarations with a typed error; regression tests cover both missing and present machinery declarations. This is a static manifest consistency check only. It does not prove T0 presence, activation, assembly, substrate/ATP supply, temporal availability or renewal. Remaining closure work must connect required transformations to exact capability/machinery prerequisites, then trace initial and post-T0 machinery construction/renewal pathways without inferring unapproved costs or chemistry. CI pending; see [BCC120](BALANCED-CLOSURE-CYCLE-120-REQUIRED-CAPABILITY-MACHINERY-CLOSURE.md).


**BCC121 — Required transformation-to-capability closure:** The immutable profile catalog now checks each exact required transformation's declared capability prerequisites. Each must resolve to an exact profile capability definition and also be present in the profile's required-capability manifest. Missing and optional prerequisites return distinct typed errors. Together with BCC120, this statically closes the declaration chain from required transformation through capability realizer to required machinery class. No T0 instantiation, activation, material/energy sufficiency, temporal scheduling or renewal is inferred. Tests added; CI pending. See [BCC121](BALANCED-CLOSURE-CYCLE-121-REQUIRED-TRANSFORMATION-CAPABILITY-CLOSURE.md).


**BCC122 — T0 functional machinery readiness:** Founder/profile compatibility now checks more than class/instance presence: each required class needs a functional realizer on an intact, functional, positively composed host; each required capability needs its exact profile-scoped instance, positive execution-ready expression and matching functional realizer/host. This remains a state-readiness gate, not proof of catalytic/transport performance, material/ATP sufficiency, bootstrap or renewal. Regression coverage now rejects zero expression abundance and accepts positive execution-ready expression; CI verification remains pending. See [BCC122](BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


**BCC122 extension — capability execution contract:** A required capability is not founder-ready merely because its machinery instance is expressed. Its exact profile definition must also carry Approved/Derived accepted-substrate identities (at least one exact material ID/version) and an Approved/Derived versioned response-law reference. Regression coverage rejects unresolved definition evidence. Material-catalog resolution and executable response-law evaluation remain separate open integration work; CI pending. See [BCC122](BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


**BCC122 material-reference integration:** Required capability accepted-substrate IDs/versions are now resolved during integrated founder preflight against the run-pinned MaterialCatalog. This closes exact material identity/catalog linkage, not source availability, compartment placement, transport accessibility, quantity or energy sufficiency. Unknown-reference regression and CI remain pending. See [BCC122](BALANCED-CLOSURE-CYCLE-122-T0-MACHINERY-READINESS.md).


### BCC123 — D1-to-D2 carbon/energy pathway integration

A public integration regression now executes D1 uptake followed by D2 homolactic conversion in the same version-pinned SimulationState. The test verifies equal environmental glucose debit/R6 credit, the derived cytosolic free-substrate update, subsequent R6/cytosol debit, lactate product credit, ATP credit and separate atomic child commits. CI run 47909005652 passed formatting, Clippy with warnings denied, 330 workspace tests and GUI typecheck/build. This is an executable test-fixture integration, not calibrated kinetics, a production M1 recipe or a viability result. D3 export and D4–D8 pathway closure remain open. See [BCC123](BALANCED-CLOSURE-CYCLE-123-INTEGRATED-D1-D2-CARBON-ENERGY-PATHWAY.md).


### BCC124 — D3 proton-coupled export contract

Added profile-scoped evidence fields and a fail-closed readiness gate for the proton-coupled lactate export candidate: transporter identity, positive configurable proton:lactate ratio, outward-favourable proton-gradient direction, exact lactate/proton material references and versioned response law. Provisional/unresolved evidence and inward/no driving force block readiness. This does not yet execute D3 or change inventory; runtime electrochemical state, material catalog closure, local phase accounting, pH/energetic effects and atomic transaction remain open. See [BCC124](BALANCED-CLOSURE-CYCLE-124-D3-PROTON-COUPLED-EXPORT-CONTRACT.md).


BCC124 follow-up: added snapshot-pinned proton electrochemical driving-force evidence (inside minus external, J/mol). The export gate rejects stale snapshots, mismatched proton material/profile, provisional evidence, zero driving force and inward-favourable gradients. Actual Δμ derivation and inventory-changing D3 commit remain open.


### BCC125 — Cytosolic solute accounting

The shared organism material state now has a distinct cytosolic solute inventory, validated for unique material ID/version ownership against R1–R10, acquired material and products. The transformation accounting enum and runtime staging path can resolve and adjust this account through the explicit `organism:<id>/cytosol` owner reference. This is not R11 and does not classify dissolved species as functional resources. It enables the proton debit side of the approved D3 candidate; lactate remains in the organism product/intermediate inventory. No D3 transaction, proton:lactate transfer, pH response, kinetics or energy coupling is yet implemented. CI run 47916511968 passed formatting, Clippy, 334 workspace tests and GUI typecheck/build. See [BCC125](BALANCED-CLOSURE-CYCLE-125-CYTOSOLIC-SOLUTE-ACCOUNTING.md).


### BCC126 — Multi-material identity-preserving transfer

Added a generic transformation accounting rule for co-transport of multiple distinct material identities in one atomic transaction. The definition requires matched source/destination ports for each exact material version; proposal validation checks stoichiometric extent, per-species identity/quantity preservation, complete required-port coverage, and no chemical-conversion constituent ledger. Regression coverage accepts balanced two-material transfer and rejects mismatched species quantities. This is shared transaction infrastructure, not a completed D3 pathway. D3 still requires a quantity-bearing electrochemical-gradient energy state and supported depletion rule before proton-coupled export can execute; the current snapshot-bound J/mol evidence is insufficient to determine total gradient-energy change. See [BCC126](BALANCED-CLOSURE-CYCLE-126-MULTI-MATERIAL-IDENTITY-TRANSFER.md).


### BCC127 — D3 electrochemical work derivation

The D3 gradient evidence now derives an operation's released electrochemical work as `W = Δμ(H⁺) × n(H⁺)` with canonical joule output. Calculation requires current snapshot-bound execution-ready outward-favourable evidence and positive proton amount. This does not yet debit an authoritative gradient-energy reserve or publish a transaction. D3 must remain blocked until the quantity-bearing energy owner and atomic debit are integrated with lactate/proton movement. CI run 47918247695 passed formatting, Clippy, 337 workspace tests and GUI typecheck/build. See [BCC127](BALANCED-CLOSURE-CYCLE-127-D3-ELECTROCHEMICAL-WORK-DERIVATION.md).


### BCC128 — D3 gradient-energy ownership and atomic debit

D3 remains non-executable until electrochemical work derived under BCC127 has an authoritative finite joule-denominated owner and is debited atomically with the paired lactate/proton material transfers. The owner must be bound to organism, profile, exact proton material version and snapshot; no ATP conversion or implicit replenishment is permitted. The successful operation invalidates its pre-commit gradient evidence, requiring refresh against the new state. Required all-or-none tests and remaining implementation boundary are specified in [BCC128](BALANCED-CLOSURE-CYCLE-128-D3-GRADIENT-ENERGY-OWNERSHIP-AND-ATOMIC-DEBIT.md). No D3 execution or M1 viability claim is made.


### BCC128 implementation update — gradient reserve state owner

Added a finite joule-denominated reserve owner to organism material state, pinned to organism/profile/proton material version/snapshot and validated against the containing organism/profile. Explicit debit creates a positive remaining balance at the resulting snapshot; no ATP conversion or replenishment is implied. This closes the typed owner representation only. D3's reserve initialization, coupled material/energy staging, stale-evidence check at operation entry and all-or-none transaction remain open; D3 is not executable.


### BCC128 implementation update — atomic D3 candidate path

A specialized public D3 commit path now stages the finite gradient reserve debit into the same candidate as the paired lactate/proton material and local aqueous-phase effects, then publishes once through AUD-089. Entry checks require run-pinned exact material/capability definitions, execution-ready profile evidence, matching proton ratio, one local aqueous destination, and declared energy/organism/environment transaction scopes. Exact reserve depletion to zero is explicit; no replenishment or ATP conversion is inferred. End-to-end commit/rollback/stale-evidence regressions and founder reserve initialization remain open, so D3 is not yet verified executable.


### BCC128 evidence-initialization refinement

Added `D3GradientEnergyReserve::from_evidence`: initialization requires an explicit joule-valued reserve with Approved/Derived status and provenance scoped to the selected profile. Provisional/unresolved evidence and incompatible units fail closed. The low-level explicit constructor remains available for controlled construction/tests, but founder/profile initialization does not yet call the evidence-gated constructor. A reserve may be exactly depleted to an explicit zero balance; subsequent positive debit fails. CI run 47929937973 passed Rust engine checks, workspace tests/Clippy and GUI typecheck/build at this code head. End-to-end D3 transaction regressions and T0 reserve initialization remain open.


### BCC128 atomic commit regression

Added a runtime-level success regression through `VersionedState::commit_d3_transformation_candidate`. It stages and commits the paired identity-preserving lactate/proton transfer into one organism-occupied aqueous patch together with the snapshot-bound gradient-energy debit. Assertions verify both organism inventories are debited, both environmental aqueous inventories receive the exact material quantities, the finite reserve decreases by the derived work and is rebound to the resulting snapshot, one transaction is recorded, and the request is committed at the new revision. Separate candidate-stage tests verify insufficient reserve and stale gradient evidence fail without mutating runtime state. CI run 47931282834 passed Rust formatting, Clippy, all 342 workspace tests and GUI typecheck/build.

**Remaining D3 blockers:** the public `SimulationState::commit_d3_transformation` wrapper still needs a full run-pinned integration regression; reserve evidence is not yet wired into T0 founder initialization; destination-capacity/chemistry limits and fresh-gradient evidence after non-D3 state changes need explicit treatment. D3 is not yet closed or claimed as M1-viable.


### BCC129 implementation cross-check — D3 public integration and D4 boundary

D3's public `SimulationState` commit path now has a run-pinned integration regression; runtime and public API tests cover paired lactate/proton transfer, local aqueous destination, finite gradient-work debit, one transaction/revision, insufficient-reserve rollback and stale-gradient rejection. CI #47932189487 passed all 343 workspace tests plus Clippy, formatting and GUI typecheck/build. Actual M1 D3 configuration remains evidence-gated.

D4's generic environmental → acquired-material transfer already executes through the shared transformation dispatcher and atomic commit. This is not a source-specific M1 nutrient pathway. Exact glutamine/glutamate, orthophosphate, cysteine and demand-derived amino-acid material instances and uptake energy/realizer evidence remain open.


### D4 source-route evidence review

Literature supports ATP-coupled GlnPQ uptake of glutamine/glutamate in *Lactococcus lactis* (PMIDs 15795228, 26553850) and ATP-dependent, not PMF-driven, phosphate uptake in *Streptococcus lactis* ML3 (PMID 3119562). Free cysteine remains unsafe as a persistent default: *L. lactis* MG1363 cysteine-transporter expression is conditional/uncertain (PMCID PMC7375092), and free cysteine can oxidize rapidly in oxygenated neutral-pH solutions (DOI 10.1111/mmi.14403). The generic D4 transaction already works; profile-specific source materials/realizers and energetic contracts require a reference-phenotype and cysteine-route decision. No source concentrations, speciation fractions or uptake costs are inferred.


### BCC130 — Approved M1 source strategy / D4 execution gate

Approved first-profile direction: L-glutamine and L-glutamate via ATP-coupled GlnPQ-like uptake; orthophosphate via ATP-dependent uptake with explicit aqueous speciation; no default free-cysteine pool until supported cysteine/cystine/peptide transport and redox/persistence accounting; remaining amino-acid source identities/amounts derived from reconciled R3/PG/T0/internal-route deficits. Generic D4 source-to-acquired transfer already uses the shared atomic transaction path. Profile-specific routes must add ATP debit in that same commit and pin exact source/material/capability/response-law versions. This approval does not supply ATP coefficients, concentrations, transporter identities or phosphate speciation. See [BCC130](BALANCED-CLOSURE-CYCLE-130-APPROVED-M1-D4-SOURCE-STRATEGY.md).


### BCC131 — Demand-derived D4 source deficit

The shared target-demand module now derives an exact-form environmental source deficit as aggregate compatible demand minus compatible T0 stock and enabled internal-route supply, floored at zero. Material identity/version and quantity basis are retained; amount/mass/count bases are supported and mixed bases/overflow fail closed. This prevents universal amino-acid lists and L/D cross-satisfaction. Complete R3+PG aggregation, T0/internal-route binding, exact source identity and D4 transporter/ATP route integration remain open. See [BCC131](BALANCED-CLOSURE-CYCLE-131-DEMAND-DERIVED-SOURCE-DEFICITS.md).


### BCC132 — R3/PG exact-form demand aggregation

The profile target-demand declaration now pairs each constituent material with its same-domain/same-subject required amount and sums identical material ID/version references across R3, PG and membrane demand. Mixed bases, missing/unresolved pairs and overflow fail closed; distinct L/D forms remain separate. CI #47950031659 passed all 347 workspace tests, Clippy, formatting and GUI build/typecheck. Complete profile required-slot binding, T0/internal-route supply reconciliation and D4 source route execution remain open. See [BCC132](BALANCED-CLOSURE-CYCLE-132-CROSS-DOMAIN-CONSTITUENT-DEMAND-AGGREGATION.md).


### BCC133 — D4 demand-to-source-deficit binding primitive

Profile target demand now flows through exact-form cross-domain aggregation into positive environmental source deficits using explicit compatible T0 and enabled internal-route supply records. Missing supply is unresolved rather than zero; exact material ID/version and L/D distinctions are retained. CI #47950259883 passed 348 workspace tests, Clippy, formatting and GUI typecheck/build. Live M1 profile/inventory binding and exact D4 source routes remain open.


### BCC134 — ATP-coupled identity-preserving acquisition

The shared transformation validator now allows identity-preserving material transfer to carry an explicit ATP effect when the definition declares a per-extent ATP specification; neutral definitions still reject non-neutral effects and unresolved ATP specifications remain deferred. This is required to model ATP-coupled D4 uptake without pretending the acquired molecule changes identity. A public SimulationState regression exercises source debit, acquired-material credit and ATP debit in one transaction. CI verification is pending. Test coefficients are synthetic only; M1 source-specific ATP costs remain unresolved. See [BCC134](research/BALANCED-CLOSURE-CYCLE-134-ATP-COUPLED-IDENTITY-TRANSFER.md).


### BCC134 CI verification

CI #47950983539 passed formatting, Clippy, all 350 workspace tests and GUI typecheck/build. The public atomic acquisition regression verifies exact source debit, acquired-material credit and ATP reserve debit in one transaction/revision. The coefficients and material are synthetic test fixtures; no M1 uptake coefficient is selected.


### BCC135 — D5 L-glutamate → D-glutamate processing

Public runtime vertical slice now processes acquired L-glutamate to D-glutamate through a profile-scoped MurI-like Fm06 capability, with explicit elemental conservation and atomic acquired/product inventory movement. The cofactor-independent racemization is separated from ATP-dependent MurD incorporation into UDP-MurNAc precursor. CI #47951534629 passed 351 workspace tests, Clippy, formatting and GUI build/typecheck. Exact M1 aqueous material form, source acquisition, realizer expression/renewal and D6 MurD route remain open. See [BCC135](BALANCED-CLOSURE-CYCLE-135-D5-MURI-GLUTAMATE-RACEMIZATION.md).


### BCC136 — D5 L-aspartate → D-aspartate processing

Public runtime vertical slice now converts acquired L-aspartate to D-aspartate through a profile-scoped RacD-like Fm06 capability, preserving elemental constituents and committing acquired debit/product credit atomically. RacD is PLP-independent. D-Asp incorporation into the L-Lys PG bridge via ATP-dependent AslA is a separate D6 operation and remains open. CI #47951985054 passed 352 workspace tests, Clippy, formatting and GUI build/typecheck. See [BCC136](BALANCED-CLOSURE-CYCLE-136-D5-RACD-ASPARTATE-RACEMIZATION.md).


### BCC137 — Connected D4 L-glutamate acquisition → D5 D-glutamate processing

A public end-to-end test now connects finite local aqueous L-glutamate source debit + acquired-material credit + ATP debit in D4 to exact acquired L-glutamate consumption and D-glutamate product credit in D5. Both operations execute sequentially in one run against successive authoritative revisions. CI #47952666370 passed 353 workspace tests, Clippy, formatting and GUI build/typecheck. Synthetic fixture values are not M1 parameters. Actual profile/source calibration, target-demand binding and D6/D7 assembly remain open. See [BCC137](BALANCED-CLOSURE-CYCLE-137-SEQUENTIAL-D4-D5-GLUTAMATE-PATHWAY.md).


### BCC138 — D4 L-glutamine acquisition

Public runtime integration now verifies finite environmental L-glutamine debit, exact acquired-material credit and ATP debit in one atomic SimulationState transaction through a profile-scoped GlnPQ-like Fm05 capability. CI #47953026456 passed 354 workspace tests, Clippy, formatting and GUI build/typecheck. Synthetic quantities/costs are not M1 parameters. Actual source form/speciation, transporter response/ATP coefficient and initial stock remain open. See [BCC138](BALANCED-CLOSURE-CYCLE-138-D4-GLUTAMINE-ACQUISITION.md).


### BCC139 — Evidence-gated orthophosphate speciation

Added a shared phosphate equilibrium helper that distributes a finite local orthophosphate total across H3PO4, H2PO4-, HPO4²- and PO4³- using profile-scoped approved/derived conditional pKa evidence and the patch pH. The resulting state is pinned to profile, snapshot and patch; no pKa, pH, stock or replenishment is hardcoded. CI #47953486343 passed 358 workspace tests, Clippy, formatting and GUI build/typecheck. This is not yet wired to environmental species inventories or D4 transporter/ATP acquisition. See [BCC139](research/BALANCED-CLOSURE-CYCLE-139-ORTHOPHOSPHATE-SPECIATION.md).


**BCC139 proton accounting extension:** speciation output now also reports the amount of proton equivalents bound to phosphate relative to PO4³-. This exposes the finite buffer/proton burden; it does not debit or replenish the buffer automatically. The environment model must reconcile that amount and pH response before phosphate chemistry is considered closed.

BCC139 verification: CI #47953783142 passed formatting, Clippy, 358 workspace tests and GUI typecheck/build. Speciation state also reports phosphate-bound proton equivalents relative to PO4³-; the finite buffer/proton inventory remains an explicit environment-model obligation.


### BCC140 — D3 atomic export evidence gate

The D3 atomic commit now requires an execution-ready profile-scoped contract, matching transformation profile, and exact required capability ID/version. Provisional/unresolved transporter, coupling ratio, outward gradient direction or response-law evidence is rejected before staging; regression verifies no state or request-history mutation. Existing runtime integration verifies lactate + proton transfer to one local aqueous patch and finite snapshot-bound gradient-energy debit in one atomic transaction. CI #47955340305 passed formatting, Clippy, 359 workspace tests and GUI typecheck/build. Synthetic test evidence/quantities only; M1 transporter, ratio, response law, gradient potential, reserve initialization/quantity and sustainable capacity remain open. See [BCC140](research/BALANCED-CLOSURE-CYCLE-140-D3-ATOMIC-EXPORT-EVIDENCE-GATE.md).


### BCC140+ — D4 exact-source authorization follow-through and status synchronization (2026-12-08)

The public D4 acquisition path now binds an evidence-derived D4AqueousSourceMatch to the run-pinned generic transformation and AUD-089 commit. The adapter checks exact patch ID, material ID/version and molar amount; prevents authorization above the matched aqueous amount; requires the exact aqueous environmental input and acquired-material output; and requires an execution-ready profile capability/accepted-substrate/response-law chain. The generic transaction remains responsible for the atomic environmental debit, acquired-inventory credit and declared ATP effect. It does not invent uptake kinetics or ATP coefficients.

Both existing glutamine and glutamate public integration examples now use this source-authorized adapter. Additional D4 regressions verify that an incomplete phase partition cannot be treated as aqueous stock and that an allocation at a different catalog version cannot satisfy the requested material. Code: crates/evosim-core/src/d4_source.rs, crates/evosim-core/src/lib.rs, crates/evosim-core/src/d1_integration_tests.rs. Exact D4 source-regression commit d28368dd0f8c03a7d4701af08da7a742e39fc23f; CI run 48066287123 completed successfully. This verifies the code/test change, not full M1 source-route closure.

D6 remains specification-only at this boundary. docs/research/M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md records the required exact materials, reaction/coproduct/cofactor balances, energy evidence, PG chemotype alternatives and acceptance gates. It is not executable D6 synthesis. D-aspartate remains distinct from meso-DAP and cannot satisfy a MurE diamino-acid requirement.

Tracking authority: the tldraw Development Checklist is the sole roadmap; docs/research/BALANCED-CLOSURE-ROADMAP.md is its current nine-workstream status mirror; this register is the detailed implementation/evidence index; source/tests/CI establish implementation and verification. The 2026-12-08 synchronized baseline in the roadmap supersedes older conflicting status snapshots without deleting history. M1 remains not demonstrated.


### BCC141 — D6 precursor material/dependency closure audit (2026-12-08)

The D6 chemistry boundary was reconciled against the actual code substrate. The inspected D1 integration `material_catalog()` is a test fixture and explicitly labels glucose/lactate-equivalent formulae as synthetic conservation-test chemistry; its glutamate/glutamine/aspartate definitions are test materials. The general versioned MaterialDefinition, TransformationDefinition and profile dependency/handoff contracts exist, but they do not supply a production PG chemical catalog or reaction network. No D6 reaction was fabricated. BCC141 records the exact missing material branches, profile decisions, source/seed requirements, chemical/protonation conventions, ATP/cofactor accounting, and D6→D7→D8 acceptance tests. Status: dependency audit completed; D6 implementation remains blocked at exact material identity/evidence and explicit profile chemotype selection. See [BCC141](BALANCED-CLOSURE-CYCLE-141-D6-PRECURSOR-MATERIAL-AND-DEPENDENCY-CLOSURE-AUDIT.md).


### BCC142 — PG candidate chemical identity register (2026-12-08)

Added a source-backed candidate identity ledger for fructose-6-phosphate, glucosamine-phosphate intermediates, UDP-GlcNAc, PEP, UDP-MurNAc, meso-DAP, D-Ala-D-Ala and a specific mDAP-containing lipid-II structure. Explicitly distinguishes PubChem parent formulas from physiological ionic species; e.g. parent acid versus phosphate dianion and meso-DAP zwitterionic/dianionic forms. The profile must select its mDAP or L-lysine branch and exact ionic convention. This is a research identity register, not a runtime catalog or executable reaction set. See [M1-PG-CHEMICAL-IDENTITY-REGISTER.md](M1-PG-CHEMICAL-IDENTITY-REGISTER.md).

### BCC143 — Glm reaction identity and balance closure (2026-12-08)

The PG identity register now pins Rhea/CHEBI participant identities, formulae and formal charges for GlmS (RHEA:13238), GlmM (RHEA:23424), GlmU acetyltransferase (RHEA:13725) and GlmU uridyltransferase (RHEA:13509). Formula and charge balances reconcile for each net reaction. This is a chemistry evidence closure only: no runtime material definitions, transformations, finite-source route, kinetics or executed flux were added. GlmM requires a phosphorylated active state, which the fully formed founder may seed at T0 with explicit provenance. The implementation must preserve catalytic regeneration through turnover and connect damage/loss to D8 replacement. Refer to [M1-PG-CHEMICAL-IDENTITY-REGISTER.md](M1-PG-CHEMICAL-IDENTITY-REGISTER.md).

### BCC144 — production Glm species catalog

Added `crates/evosim-core/src/pg_chemistry.rs`: 12 production chemical material definitions for the GlmS/GlmM/GlmU participant set, each with exact ChEBI identity, formula, formal charge and elemental stoichiometry. A catalog-extension function composes them into an existing material catalog using a caller-pinned new catalog version and rejects duplicates. Tests are authored for metadata, exact version resolution and catalog extension; CI is pending. This is production identity representation, not executable D6 flux. No selected run profile, pH/speciation mapping, transformation definitions, source/coproduct routes or kinetic laws have been connected.

**Verification:** implementation commit `0e0129cd9b4f68a0cec663061af57657eab10940` passed exact-commit CI run `48075553361` (workflow #2953); both Rust engine and GUI typecheck/build jobs succeeded. This verifies the new catalog code/tests under repository CI only.
