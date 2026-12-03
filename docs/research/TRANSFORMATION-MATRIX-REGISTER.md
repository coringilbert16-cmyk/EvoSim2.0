# EvoSim2.0 — Transformation Matrix Register

**Status:** STRUCTURE ESTABLISHED; definition-level relationship population IN PROGRESS.  
**Scientific authority:** Live tldraw board, especially **03 — Reactions Foundation**, **02 — Shared Material System**, **14.4–14.5 — Transformations & Processes**, and the initial MVS transformation cards.  
**Decision IDs:** EVO-TRANS-001, EVO-TRANS-HIER-001, EVO-MAT-001, EVO-MAT-002, EVO-ENER-001, EVO-EVOL-001.

## 1. Purpose and scope

This is the working register for connecting the approved transformation architecture to material resources, biological capabilities/dependencies, structures, ATP, environmental conditions and higher-level processes. It is a linked matrix, not a second specification or execution engine. The universal transformation contract remains authoritative for every individual definition.

Do not invent D1–D10 identifiers, a fixed dependency catalogue, or additional transformation IDs. The board establishes ten named initial-MVS transformation definitions listed below; their canonical mvs.* IDs are used. This is not a universal fixed count of transformations. If D1–D10 are later established as a separate dependency vocabulary, they must be defined and cross-referenced independently rather than substituted for transformation IDs.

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

Environmental organic matter is admitted to the modeled inventory only when it originates from the modeled evolutionary tree. Organic matter without traceable evolutionary-tree provenance is excluded; it is not a generic background nutrient or feedstock. Initial organic compounds (including glucose), complex dissolved organic matter, particulate organic matter, humic material and detritus therefore require an explicit provenance source before inclusion. Where provenance is absent or cannot be established, keep the material excluded pending a decision. Lineage-derived material is not automatically accessible or usable; acquisition and processing still require compatible capabilities and valid transformations. Non-organic environmental materials remain governed by the open environmental-material catalogue.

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
