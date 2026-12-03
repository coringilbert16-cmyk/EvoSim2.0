# EvoSim2.0 — Transformation Matrix Register

**Status:** STRUCTURE ESTABLISHED; definition-level relationship population IN PROGRESS.  
**Scientific authority:** Live tldraw board, especially **03 — Reactions Foundation**, **02 — Shared Material System**, **14.4–14.5 — Transformations & Processes**, and the initial MVS transformation cards.  
**Decision IDs:** EVO-TRANS-001, EVO-TRANS-HIER-001, EVO-MAT-001, EVO-MAT-002, EVO-ENER-001, EVO-EVOL-001.

## 1. Purpose and scope

This is the working register for connecting the approved transformation architecture to material resources, biological capabilities/dependencies, structures, ATP, environmental conditions and higher-level processes. It is a linked matrix, not a second specification or execution engine. The universal transformation contract remains authoritative for every individual definition.

The initial MVS has ten registered transformation definitions D1–D10, identified in Step 7.10.9 and Step 7.11B.3O. Each D-number is a stable initial-profile shorthand mapped to a canonical, versioned mvs.* definition ID. D1–D10 are transformation identifiers, not dependency types, and do not establish a universal fixed count for all organisms or future profiles. The canonical definition IDs remain the authoritative identity.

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

These ten named definition cards are present on board page **14.4–14.5 — Transformations & Processes**. Their hierarchy-level assignment is not yet audited; category and definition status below follow the board-card headings.

| D-ID | Canonical definition ID | Category | Board card | Current scope/status |
|---|---|---:|---|---|
| D1 | `mvs.glucose.selective_passive_uptake` | 1 — Acquisition & Release | `shape:mvs-tx-glucose-selective-uptake-v1` | Definition structure established; profile quantities and kinetics unresolved |
| D2 | `mvs.glucose.homolactic_fermentation` | 3 — Energy Transformation | `shape:mvs-tx-homolactic-fermentation-v1` | Pathway and net stoichiometry approved; executable kinetics, product handling and costs unresolved |
| D3 | `mvs.lactate.release_export` | 1 — Acquisition & Release | `shape:mvs-tx-lactate-release-export-v1` | Release function and conserved transfer defined; transport mechanism, coupling, kinetics and capacity unresolved |
| D4 | `mvs.essential_constituent.selective_uptake` | 1 — Acquisition & Release | `shape:mvs-tx-essential-constituent-uptake-v1` | Generic acquisition contract established; element-specific source mappings, transport capabilities and kinetics unresolved |
| D5 | `mvs.essential_constituent.processing_conversion` | 2 — Breakdown & Conversion | `shape:mvs-tx-essential-constituent-processing-conversion-v1` | Functional contract established; source-specific chemistry, mappings, stoichiometry and kinetics unresolved |
| D6 | `mvs.functional_material.biosynthesis` | 4 — Synthesis | `shape:mvs-tx-functional-material-biosynthesis-v1` | General synthesis contract established; target-specific routes, input mappings, stoichiometry and costs unresolved |
| D7 | `mvs.functional_structure.assembly_construction` | 5 — Assembly & Construction | `shape:mvs-tx-functional-structure-assembly-construction-v1` | General assembly contract established; target-specific organization, material requirements and kinetics unresolved |
| D8 | `mvs.functional_structure.maintenance_repair_turnover` | 7 — Turnover, Recycling & Repair | `shape:mvs-tx-structural-maintenance-repair-turnover-v1` | General maintenance contract established; damage, turnover, recovery and kinetic parameters unresolved |
| D9 | `mvs.heritable_state.copy_inherit_offspring_establishment` | 6 — Information Copying, Inheritance & Reproduction | `shape:mvs-tx-heritable-copy-inherit-offspring-v1` | General lifecycle contract established; copying fidelity, allocation, material requirements and event parameters unresolved |
| D10 | `mvs.functional_structure.conditional_growth` | 5 — Assembly & Construction | `shape:mvs-tx-conditional-growth-v1` | General optional growth contract established; target extent, material requirements and kinetics unresolved |

This is the complete ten-definition initial-profile register specified by the current board's Step 7.10.9 and Step 7.11B.3O. D1–D10 map one-to-one to the canonical definition IDs above. The wider evolutionary model remains extensible and may acquire additional definitions or variants.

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
| D1 | R6 receives glucose-equivalent material; no other R-type is directly changed | Equal environmental glucose debit and organism-owned R6 credit; transport only | **0 exactly** for the selected passive uptake definition | Uptake rate/capacity, permeability/selectivity mapping, source amount and operating range |
| D2 | R6 consumed; lactate product is not an R1–R10 type | R6 glucose-equivalent converted to two lactate-equivalent material products | **+2 abstract ATP per glucose-equivalent** reacted; approved net yield | Rate/capacity, product tolerance/handling, operating range and kinetics |
| D3 | No R-type conversion or creation | Equal lactate-equivalent debit from organism-associated product/intermediate inventory and credit to local environmental output | Unresolved; only changes if configured route explicitly declares coupling | Transport mechanism, direction/gradient, ATP coupling, kinetics, destination capacity and tolerance |
| D4 | No canonical R-type mapping is yet fixed; selected N, P or S remains separately identified in an organism-owned constituent/precursor inventory | Environmental source material is debited and organism-owned acquired constituent inventory credited; no conversion | No ATP cost/yield unless an explicitly configured route declares it | Element-specific source compounds, receiving-pool mapping, transport strategy and rates |
| D5 | Outputs may map to established R1–R10 pools only where the compatible usable precursor function is defined; exact R mapping unresolved | Acquired constituent-bearing source material is converted to usable constituent-bearing intermediates/precursors; all coproducts/residuals remain accounted | Rule-specific; no cost or yield assumed | Source-specific chemistry, product mappings, stoichiometry, ATP and kinetics |
| D6 | Explicit target mappings: R2→R3; R4→R5; R9→R10; R6→R7 (if storage configured); R6→R8. Other inputs may include R1 and additional constituents | Synthesizes functional materials into organism-owned pools; does not assemble structures | Rule-specific; generally energy-coupled but exact costs/yields unresolved | Target-specific combinations, co-inputs, constituent balances, coproducts, ATP and kinetics |
| D7 | Target inputs include R4/R5 for the selective membrane, R8 for external support, and R2/R3 for machinery; exact combinations/quantities unresolved | Transfers compatible free pools into newly organized or modified structures; no matter creation and no duplicate free-pool count | Only where a target rule explicitly requires it | Target-specific organization, compatibility, quantities, interfaces, incomplete assembly and kinetics |
| D8 | Acts on existing structures; recovered material may return to compatible pools, but exact R mappings are unresolved | Maintains/repairs/replaces/dismantles structural material; removed material cannot remain counted as incorporated; residuals/recovery are explicit | Only as declared by the particular maintenance/repair/turnover rule | Damage model, targets, recovery fractions, residual mapping, replacement materials, ATP and rates |
| D9 | Uses a valid R10-associated heritable template/state; R9 and other R2–R8 material inputs may be required by configured stages; exact quantities/mappings unresolved | Copies/transmits heritable state, allocates material and establishes candidate offspring; parent/offspring/environment/residual accounting required | As required by configured copying, allocation and establishment rules; unresolved | Copy fidelity, variation, material mapping, allocation, strategy, ATP and event parameters |
| D10 | Uses compatible synthesized materials from configured R-pools; exact target-specific R mappings unresolved | Net structural additions only when organized, functioning structure increases; matching pool debits and occupancy updates | Only where configured; unresolved | Growth targets, material/constituent requirements, thresholds, spatial tolerances, ATP and kinetics |

**Interpretation constraints:** D1–D10 are initial-profile transformation definitions. A row's unspecified mapping must remain open, not be filled by category-level examples alone. A transformation can affect structures, intermediates or ATP without changing an R-pool. ATP is E, not an R-type. The exact molecular/constituent composition needed for conservation must be drawn from the relevant material definition and transformation card.

### 5.2 Dependency/workload crosswalk already established on the board

The board's Step 7.11B.3O workload matrix establishes these functional dependency relationships. They describe the initial-profile workload, not an inflexible universal execution order:

- **D1 → D2:** glucose acquisition supplies the R6 substrate used by homolactic fermentation.
- **D2 → D3:** fermentation produces lactate; D3 provides separately configured product export/clearance. Product headroom and export capacity can constrain D2.
- **D4 → D5 → D6 → D7:** constituent acquisition, source processing where required, functional-material biosynthesis, then assembly/incorporation.
- **D8:** recurring maintenance plus condition-triggered repair/turnover; may require D5–D7 for processing, replacement synthesis and assembly.
- **D9:** lifecycle-event workload; may invoke shared D4–D8 capabilities and resources, but is not continuous baseline maintenance.
- **D10:** optional/phase-dependent growth; may invoke D5–D7 and is separate from repair and reproduction.

These links are dependency candidates specified at workload level. Exact source-specific constituent mappings, per-definition capability/machinery links, permissible concurrency and numerical scheduling parameters remain governed by Steps 7.4–7.5 and the relevant unresolved calibration gates.
