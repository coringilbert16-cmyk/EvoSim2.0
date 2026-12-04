# Documentation Guide

This page is the navigation index for the EvoSim2.0 repository documentation. It explains which document to use for each question and prevents parallel documents from becoming competing sources of truth.

## Authority and document roles

The project uses distinct, complementary sources:

1. **tldraw developmental board** — scientific decision authority: approved requirements, rationale, diagrams and open questions. Repository documentation must not claim board synchronization without successful board read-back.
2. **Decision Status Register** — authoritative repository index of decision status, scope, boundaries and stable decision IDs.
3. **Scientific specifications and architecture contracts** — detailed descriptions of the approved model and the software contracts that implement it.
4. **Development Roadmap** — implementation task list and progress evidence; it does not approve scientific decisions.
5. **Cross-Artifact Audit** — chronological record of inconsistencies, corrections and synchronization findings. Later correction entries supersede earlier findings where stated.
6. **Research documents** — evidence, source coverage, extraction status and methodological analysis. Research findings are not automatically scientific approvals.
7. **Source code and tests** — executable behavior and verification evidence, not authority to redefine the scientific model.

When documents differ, use the board for scientific authority, the Decision Status Register for the current repository status, and the relevant detailed specification for the full approved contract. Record and resolve discrepancies; do not silently choose whichever wording is most convenient.

## Start here

| If you need to know… | Start with |
|---|---|
| What EvoSim2.0 is and how the repository is organized | [Root README](../README.md) |
| What is established, provisional or undecided | [Decision Status Register](DECISION-STATUS-REGISTER.md) |
| What work remains and what has been implemented | [Development Roadmap](DEVELOPMENT-ROADMAP.md) |
| How board, register, checklist, code and tests stay aligned | [Traceability and Synchronization Protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) |
| What inconsistencies have been found and corrected | [Cross-Artifact Synchronization Audit](STEP-0.1-CROSS-ARTIFACT-AUDIT.md) |
| The governing scientific model and initial MVS | [Master Charter](EVOSIM-2.0-MASTER-CHARTER.md) |
| Software ownership and architecture boundaries | [Software Architecture](ARCHITECTURE.md) |
| How specifications map to software responsibilities | [Specification-to-Implementation Map](SPECIFICATION-IMPLEMENTATION-MAP.md) |

## Scientific foundations and environmental model

- [Environment-First Blueprint](ENVIRONMENT-FIRST-BLUEPRINT.md) — conceptual identity, scope, environmental domains and approved material/recipe framework for the lake-like reference.
- [Environmental Model and Generation Specification](STEP-0.1-ENVIRONMENT-MODEL-AND-GENERATION-SPECIFICATION.md) — detailed environmental state, material catalogue, recipes, spatial assignment and generation contract.
- [Shared Material and Transformation Architecture](research/SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md) — four material-accounting locations, R1–R10, ATP, seven transformation categories, shared engine, universal definition contract, Step 7.4 transaction boundary, Structures and Information foundations.
- [Transformation Matrix Register](research/TRANSFORMATION-MATRIX-REGISTER.md) — approved three-level hierarchy, ten identified initial-MVS definition IDs, per-definition matrix fields, and remaining R1–R10/dependency/ATP/equation audit sequence.
- [Transformation-Category and R1–R10 Relationship and Equation Audit](research/TRANSFORMATION-CATEGORY-R1-R10-RELATIONSHIP-AND-EQUATION-AUDIT.md) — category-level resource relationships and general accounting equations. It does not define a fixed individual-rule catalogue or invent identifiers.
- [Initial Organism–Environment Dependency Audit](research/INITIAL-ORGANISM-ENVIRONMENT-DEPENDENCY-AUDIT.md) — preliminary environmental dependencies of the initial organism, with unresolved chemical and capability details kept explicit.
- [Step 7.8 Configuration and Parameters](STEP-7.8-CONFIGURATION-AND-PARAMETERS.md) — general configuration contract and initial-MVS profile overlay.
- [Step 7.8 Recovery Record](STEP-7.8-RECOVERY-RECORD.md) — provenance and limits of the reconstructed configuration contract.

## Scientific research and evidence

- [Reference Freshwater Dataset Research](REFERENCE-FRESHWATER-DATASET-RESEARCH.md) — candidate datasets, source metadata and research progress.
- [Lake Reference Data Coverage Assessment](research/LAKE-REFERENCE-DATA-COVERAGE-ASSESSMENT.md) — coverage and suitability assessment for the lake-like reference.
- [Lake Raw-Data Extraction Log](research/LAKE-RAW-DATA-EXTRACTION-LOG.md) — what data were retrieved, parsed or remain unextracted.
- [Reference Freshwater Profile Methodology Review](research/REFERENCE-FRESHWATER-PROFILE-METHODOLOGY-REVIEW.md) — evidence comparability and profile-construction methodology.
- [Step 0.1 Coarse-Grained Modeling Research](research/STEP-0.1-COARSE-GRAINED-MODELING-RESEARCH.md) — scientific rationale for the model's abstraction level.
- [Step 0.1 Research Source Inventory](research/STEP-0.1-RESEARCH-SOURCE-INVENTORY.md) — source inventory and intended use.

## Software and implementation contracts

- [Step 0.1 Executable Foundation Contract Design](STEP-0.1-EXECUTABLE-FOUNDATION-CONTRACT-DESIGN.md) — ownership, state, transaction, persistence, GUI and test contracts.
- [Step 0.1 Configuration Implementation](STEP-0.1-CONFIGURATION-IMPLEMENTATION.md) — implemented configuration/provenance behavior and remaining work.
- [Step 0.1 Environment Foundation Implementation](STEP-0.1-ENVIRONMENT-FOUNDATION-IMPLEMENTATION.md) — implemented world/environment primitives and remaining work.
- [Step 0.1 Quantity and Material Implementation](STEP-0.1-QUANTITY-MATERIAL-IMPLEMENTATION.md) — implemented quantity/material primitives and boundaries.
- [Step 0.1 Reconciliation Record](STEP-0.1-RECONCILIATION-RECORD.md) — specification-to-architecture reconciliation history.
- [Development Workflow](DEVELOPMENT.md) — local formatting and development commands.

## Maintenance rules

- Keep one current status for each stable decision ID in the Decision Status Register.
- Keep detailed scientific or implementation content in its appropriate specification; link to it rather than duplicating it in checklists.
- Keep the roadmap task-focused. Do not use it as a second scientific decision register.
- Keep audit findings chronological, but label superseded assumptions clearly and link to the correction.
- Research documents must distinguish measured evidence, source limitations, analysis, recommendations and user-approved decisions.
- Do not infer missing identifiers, equations, coefficients, pathways, values or implementation completion.
- Update links and affected cross-references whenever a file is renamed or a contract changes.
- The active documentation branch is `implementation/step-0-foundation`. The default `main` branch is not assumed to contain this documentation set until it is explicitly reconciled.


## Spatial architecture amendment

- [EVO-WORLD-002 — Uniform Patch Depth and Stacked Spatial Layers](EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md): approved 2026-12-04. Uniform patch depth, 3D stacking, variable vertical stack count per horizontal column, one-depth initial MVS, and unresolved cross-layer mechanics.


## December 4 M1 balanced-closure records

- [BCC7 route dependency crosswalk](research/BALANCED-CLOSURE-CYCLE-07-ROUTE-DEPENDENCY-CROSSWALK.md)
- [BCC8 source-to-precursor map](research/BALANCED-CLOSURE-CYCLE-08-SOURCE-TO-PRECURSOR-MAP.md)
- [BCC9 maintenance feasibility integration](research/BALANCED-CLOSURE-CYCLE-09-MAINTENANCE-FEASIBILITY-INTEGRATION.md)
- [BCC10 M1 integration dependency closure](research/BALANCED-CLOSURE-CYCLE-10-M1-INTEGRATION-DEPENDENCY-CLOSURE.md)
- [BCC11 configured source inventory](research/BALANCED-CLOSURE-CYCLE-11-CONFIGURED-SOURCE-INVENTORY-D4-D5-RECONCILIATION.md)
- [BCC12 environmental source provisioning principle](research/BALANCED-CLOSURE-CYCLE-12-ENVIRONMENTAL-SOURCE-PROVISIONING-PRINCIPLE.md)
- [BCC13 initial source-form assessment](research/BALANCED-CLOSURE-CYCLE-13-INITIAL-SOURCE-FORM-ASSESSMENT.md)
- [BCC14 environmental source placement and route compatibility](research/BALANCED-CLOSURE-CYCLE-14-ENVIRONMENTAL-SOURCE-PLACEMENT-AND-ROUTE-COMPATIBILITY.md)
- [BCC15 D4/D5 source compatibility reconciliation](research/BALANCED-CLOSURE-CYCLE-15-D4-D5-SOURCE-COMPATIBILITY-RECONCILIATION.md)
- [BCC16 R2 amino-acid handoff and PG boundary](research/BALANCED-CLOSURE-CYCLE-16-R2-AMINO-ACID-INPUT-HANDOFF-AND-PG-BOUNDARY.md)
- [BCC17 aggregate R3 machinery and N/P/S requirements](research/BALANCED-CLOSURE-CYCLE-17-AGGREGATE-R3-MACHINERY-AND-NPS-REQUIREMENTS.md)
- [BCC18 reference R3 composition and amino-acid source boundary](research/BALANCED-CLOSURE-CYCLE-18-REFERENCE-R3-COMPOSITION-AND-AMINO-ACID-SOURCE-BOUNDARY.md)
- [BCC19 amino-acid route boundary and N/P/S compatibility](research/BALANCED-CLOSURE-CYCLE-19-AMINO-ACID-ROUTE-BOUNDARY-AND-NPS-SOURCE-COMPATIBILITY.md)
- [BCC20 PG stereochemical precursors and bridge-ligation boundary](research/BALANCED-CLOSURE-CYCLE-20-PG-STEREOCHEMICAL-PRECURSORS-AND-BRIDGE-LIGATION-BOUNDARY.md)
- [Generalization audit](research/GENERALIZATION-AUDIT-2026-12-04.md) and [coarse-grained implementation refinement](COARSE-GRAINED-IMPLEMENTATION-REFINEMENT-2026-12-04.md)
- [BCC21 shared operation/runtime state interface](research/BALANCED-CLOSURE-CYCLE-21-SHARED-OPERATION-RUNTIME-STATE-INTERFACE.md)
- [BCC22 M1 authoritative state-to-Rust map](research/BALANCED-CLOSURE-CYCLE-22-M1-AUTHORITATIVE-STATE-TO-RUST-IMPLEMENTATION-MAP.md)

These are supporting closure records. The live board remains the scientific authority; the Decision Status Register remains the decision index; the Development Roadmap remains the implementation checklist. No route or viability claim is implied by documentation synchronization.
