# Shared Material and Transformation Architecture — Consolidated Record

**Source basis:** User-supplied complete consolidated foundations page and canonical extracts for EVO-MAT-001, EVO-STRUCT-001, EVO-INFO-001 and Step 7.4. This document records the supplied architecture; it does not claim a direct tldraw editor read-back.

**Status:** Source-derived foundation record. Preserve established decisions and keep unspecified definition-level details open.

## 1. Core architecture

EvoSim2.0 uses one integrated material-accounting system, one shared Transformation Engine, and genome-configurable biological capabilities and transformation definitions. Materials, Reactions, Structures, Energy and Information are integrated foundations, not independent mini-simulators.

The system distinguishes four material-accounting locations:

1. **Environmental materials** — material identities and quantities in environmental inventories.
2. **Organism resource pools** — organism-owned internal functional resources R1–R10.
3. **Assembled structures** — material incorporated into organized functional structures.
4. **Environmental outputs** — released products, residuals, waste and other outputs returned to the environment.

Acquisition packets are temporary interfaces for acquisition operations; they are not resource types or an additional material-accounting location. Composition, transformation rules and resource pools are distinct concepts.

A material may move between accounting locations only through an explicit, valid, accounted operation. A material incorporated into a structure remains accounted for as structural material; it is not simultaneously counted as a free R-pool quantity. Incorporation does not relabel the material as an R-type. R8 remains the functional resource type for structural carbohydrates, not a universal label for every material in every structure.

## 2. Material identities and R1–R10

The five material families and ten agreed internal functional resource types are:

| Family | R-type | Functional identity |
|---|---|---|
| Water | R1 | Water |
| Amino-acid / protein compounds | R2 | Amino-acid building blocks |
| Amino-acid / protein compounds | R3 | Functional proteins |
| Lipid compounds | R4 | Lipid precursors |
| Lipid compounds | R5 | Functional lipids |
| Carbohydrates | R6 | Usable carbohydrates |
| Carbohydrates | R7 | Stored carbohydrates |
| Carbohydrates | R8 | Structural carbohydrates |
| Information-related materials | R9 | Information-material precursors |
| Information-related materials | R10 | Heritable information-bearing material/state |

These are functional accounting categories, not individual molecules and not a closed environmental-material catalogue. ATP is a separate universal intracellular energy currency, not an eleventh R-type or a material family.

Environmental materials retain their own identities. They may be compounds, mixtures, minerals, particles, dissolved substances or other environmental material forms. They do not become R-types merely because they contain relevant constituents. Environmental material enters an organism resource pool only through a compatible, explicit acquisition/transformation process. Biological usability is organism-relative and depends on capabilities and valid transformations.

Relevant environmental-material descriptors include identity, composition, physical phase/state, accounting location and ownership, and organism-relative accessibility/usability. The environmental material catalogue remains open.

Pools represent usable material. When material is incorporated into structures, its accounting location changes while its composition remains accounted for. Turnover may return recoverable constituents to pools. No material may be counted simultaneously in environmental inventory, a free internal pool and incorporated structure.

## 3. ATP and conservation

ATP is the single abstract intracellular spendable energy currency. It is separate from R1–R10. Substrate chemical energy is not a second ATP-like reserve. If Joule-valued energy is represented for a specific process, it must not duplicate ATP accounting.

Material conservation applies across environmental inventories, internal resource pools, structures and environmental outputs. The model may use selective/coarse constituent accounting, but must preserve the constituents needed to validate the configured profile. No atom-by-atom or exhaustive molecular simulation is required. Detailed chemistry tools such as PHREEQC may be used for initialization or reference validation where useful; they do not define the runtime abstraction boundary.

For each represented conserved constituent, total accounted quantity is conserved in a closed system. Boundary sources, sinks and transfers must be explicit. R1–R10 functional labels do not provide universal elemental stoichiometry; exact composition and constituent balances must support any chemically defined transformation. Do not infer molecular stoichiometry from a broad resource label.

## 4. One shared Transformation Engine

All seven functional categories use the same Transformation Engine and common transaction boundary. Categories describe functional purpose; they are not separate engines or a fixed catalogue of individual transformations.

The world determines what is physically and chemically possible under its material composition and conditions. The organism's inherited and expressed capabilities determine what that organism can attempt. The engine evaluates requests against both. Genome-configurable capabilities and transformation definitions may differ between organisms and change through evolution; universal validity, conservation and transaction rules remain invariant.

### 4.1 The seven functional categories

1. **Acquisition & Release — movement.** Moves environmental material into the organism or internal pools, or moves material outward. Direction is not inherently import/export. Transport is not chemical conversion. If transport is coupled to conversion, account for the operations separately. Exactly four working transport strategies are established:
   - direct permeability;
   - selective passive transport;
   - energy-coupled transport;
   - bulk transport.

   Boundary structural properties govern integrity, permeability and selectivity; Category 1 capabilities govern strategies, rates, capacity and energy coupling. For multiple envelope layers, each required barrier crossing must be feasible. A support/protection layer that is not a selective barrier is not an additional membrane barrier. Ordered layers, interfaces and the most restrictive required crossing may constrain the overall operation. Do not mechanically multiply or sum rates without an explicit model.

2. **Breakdown & Conversion — change of form.** May act on acquired environmental compounds, internal pools, stored materials or compatible functional materials. Category-level possible examples include R7→R6; R3→R2 plus other constituents; R5→R4 plus other constituents; and R10→R9 plus other constituents. These are possible routes, not mandatory, universal, direct or necessarily complete pathways. Intermediates, incomplete recovery, residuals and waste remain accounted for. There is no universal ATP sign for breakdown.

3. **Energy Transformation — capture into ATP.** Captures usable energy into ATP. Potential substrates include carbohydrate-, lipid- and protein-derived materials or processed derivatives, and other valid sources where capabilities permit. Material products, intermediates, residuals and waste are accounted for. Category 2 changes material form; Category 3 captures usable energy into ATP. They may be coupled but are distinct functions. ATP yield and efficiency are definition-specific.

4. **Synthesis — compound production.** Category-level examples include R2→R3, R4→R5, R6→R7, R6→R8 and R9→R10. R1 and other constituents may also be required. ATP is generally consumed, but exact costs and coupled yields are transformation-specific.

5. **Assembly & Construction — organization.** Primarily organizes R3, R5 and R8 plus other required materials into assembled functional structures. It does not create new resource types. Structures retain the composition of their incorporated inputs. Ongoing repair/replacement belongs to Category 7.

6. **Information Copying, Inheritance & Reproduction.** Uses R9 and an existing R10 template, with other resources for cellular components and R1 as required. Additional R10 physically carries copied information; sequence/content is not extra material. No fixed division method or cellular architecture is imposed.

7. **Turnover, Recycling & Repair.** Acts on damaged, worn or obsolete structures and pools. It may recover R2, R4, R6, R9 or other constituents through intermediate steps, with potentially incomplete recovery. Unrecovered matter remains residual/waste. Repair and renewal use the existing synthesis and assembly categories; this category does not introduce a separate construction or breakdown mechanism.

These category descriptions and arrows are functional examples only. They do not establish complete chemical equations, mandatory pathways, exact substrates/coproducts, coefficients, ATP quantities or kinetic laws.

## 5. Universal Transformation Specification

Every individual transformation definition uses a common contract. The contract is the lowest functional resolution that preserves biological behavior, physical/chemical validity and conservation; it does not require molecule-by-molecule detail.

The universal specification covers:

1. **Identity, category and purpose.**
2. **Operation type.**
3. **Inputs:** materials/resource pools, quantities or ranges/ratios, and starting state/location.
4. **Outputs:** products, quantities/destinations, intermediates, residuals, waste and state changes.
5. **Validity and constraints:** physical/chemical validity, material balance, no matter creation/disappearance and energy validity.
6. **Requirements:** machinery/capabilities, compatibility, dependencies, and whether the operation is spontaneous or machinery-/energy-coupled.
7. **Conditions:** environmental/internal conditions and limits.
8. **Kinetics and capacity:** functional rate law, throughput, machinery/condition/substrate dependence, limits and competition.
9. **Energy:** ATP consumed/produced, coupling, yields/costs/efficiency and substrate-derived products.
10. **State effects:** exactly what changes.

Category-specific extensions apply conditionally; they are not mandatory fields for every possible operation unless relevant.

## 6. Step 7.4 — canonical request/evaluation/result/commit boundary

The shared engine implements a common transaction boundary for all seven categories:

1. A versioned transformation definition declares category, typed inputs/outputs, requirements, compatible capabilities, environmental conditions, kinetics, capacity, energy consequences and provenance.
2. A request identifies actor, definition/version, requested quantity, target state and source snapshot. A request does not reserve or debit resources.
3. The engine evaluates the request against an immutable snapshot, including input availability, composition, physical/chemical feasibility, genome capability, structural condition, local environment, rate/capacity and ATP availability.
4. The Core Simulation Engine owns scheduling and time. The Transformation Engine evaluates feasibility and proposes changes; it does not mutate authoritative state.
5. A typed result proposes input debits, outputs, state deltas, ATP yield/cost, material-ledger entries, limiting factors and diagnostics.
6. The owning domain applies committed changes. The Core Engine coordinates validation, conflict arbitration, atomic commit, rollback and idempotency.
7. There are no partial effects. A feasible proposal is a pre-commit execution result, not an authoritative request outcome. The five authoritative OperationRequest outcomes are Committed, Rejected, Deferred, Failed and Indeterminate (see Transformation Matrix Register §10.16). Evaluation errors are OperationExecution diagnostics, not a sixth request outcome: classify as Failed only when authoritative history establishes that no commit occurred; otherwise classify as Indeterminate and reconcile before any retry. Rejected, Deferred and Failed produce no partial authoritative state effects; Committed identifies the successful atomic transaction; Indeterminate must not be blindly retried.

Required tests include shared-engine use across all seven categories; clean rejection of invalid conditions; stale-snapshot/conflict handling without double spending; atomicity and rollback; material and ATP conservation; and deterministic repeated evaluation.

## 7. Structures foundation — EVO-STRUCT-001

The initial reference MVS uses a selective membrane plus external support. A one-boundary software abstraction is provisional; it is not a universal physical-layer restriction. The general model permits multilayer structures.

One integrated, genome-configurable structural system uses shared property groups:

1. composition;
2. organization;
3. physical properties;
4. functional performance;
5. current condition.

Structures may have zero or more distinct layers in an ordered configuration. Not every layer is a transport barrier. Spatial order, adjacency, coverage, continuity, overlap and interfaces matter. Shared material must not be double-counted. Category 5 organizes; Category 7 maintains, repairs and replaces.

## 8. Information foundation — EVO-INFO-001

The information foundation is closed at the approved initial abstraction:

- Heritable information has an established role.
- The initial MVS uses a functional/opaque abstraction; higher resolution in future profiles remains undecided.
- One integrated, genome-configurable system stores, expresses, regulates, copies, transmits and varies heritable information.
- The genome is heritable instruction content; R10 is physical information-bearing material.
- R9 represents abstract precursors; R10 carries finite information-bearing material/state.
- No sequence-/nucleotide-level representation is required in the initial MVS.
- Represent a finite organism-owned abstract information state with material accounting. Expression/regulation aggregate changes to configurable capabilities, not gene/protein inventories.
- Copying, inheritance and variation occur through Category 6 with configured fidelity/variation and explicit material/ATP accounting.

## 9. Evolutionary mutability and invariant validation

Organism-specific expressed transformation rules are heritable, versioned and mutable. Mutations may alter input/output materials and relationships, coefficients, ratios, intermediates, yields, routes, conditions, specificity, rates, capacities, efficiencies, regulation and ATP coupling. Descendants may use alternative substrates/products where physically and chemically valid. Ancestor versions and historical transaction versions are retained; mutations affect future transactions only.

Every proposed rule and execution is validated for material/constituent balance, physical/chemical validity, ATP/energy accounting, capability/conditions/capacity, nonnegative finite inventories and state/transaction consistency. All linked changes commit atomically or have no effect.

Validation is not fitness. There are no preferred pathways, equations or evolutionary outcomes; no novelty, complexity or efficiency reward; no optimality oracle; and no guarantee of evolutionary improvement. Consequences emerge from the environment, organism context, persistence and reproduction.

## 10. Scope boundaries and unresolved work

This source establishes the shared architecture, resource identities, category roles, universal contract, structural/information foundations and Step 7.4 transaction overview. It does **not** enumerate a fixed set or count of individual transformation rules. It does not provide complete rule-specific equations, coefficients, kinetic parameters, operating ranges or calibrated values.

The current board establishes ten initial-profile transformation definitions D1–D10 in Step 7.10.9 and Step 7.11B.3O, each mapped to a canonical versioned mvs.* definition ID. These identifiers are specific to the initial profile and do not impose a universal fixed transformation count. The seven category numbers 1–7 remain functional classifications, not individual-definition IDs. D1–D10 are transformation identifiers, not dependency-type labels. See the Transformation Matrix Register for the authoritative crosswalk.

The next definition-level work is to identify only actual individual rules that exist in the authoritative specification, then map each real rule to the common contract and relevant R-types/state domains. Until those definitions are present, leave rule-specific inputs, outputs, coefficients, ATP effects and kinetics unresolved.

This document does not approve new biological pathways, numerical parameters, stoichiometry or implementation behavior. It records the user's supplied foundations at their stated level of detail.


## Transformation hierarchy — EVO-TRANS-HIER-001 (ESTABLISHED 2026-12-03)

The approved organization has three levels:

1. **Fundamental transformations** — individual defined operations that change material location/form, energy state, information state, structural organization or another declared state.
2. **Composite transformations** — coordinated combinations/sequences of fundamental transformations with explicit dependencies, intermediates, conditions and complete accounting.
3. **Biological processes** — higher-level biological functions composed from fundamental and/or composite transformations and coordinated over time by ProcessDefinitions.

These levels describe organization, not separate execution systems. All transformation definitions use the one shared Transformation Engine and common transaction boundary. ProcessDefinitions orchestrate work; they are not atomic transformations or state owners. The seven functional transformation categories remain orthogonal classifications, not hierarchy levels. A biological process may invoke a fundamental transformation directly where appropriate. Do not require every fundamental operation to belong to a composite or every composite to belong to one process.

## Environmental organic matter provenance — EVO-MAT-002 (ESTABLISHED 2026-12-03)

Biological organic matter must originate from organisms within the modeled evolutionary tree. This excludes pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits from an assumed external ecosystem. Abiotic organic compounds may be included only when scientifically justified and relevant; they must be explicitly distinguished from biological material and do not imply an external biological community. Biogenic material must have traceable lineage/organism or originating-transformation provenance. Provenance does not make biological material automatically accessible or usable: compatible acquisition/processing capabilities and valid transformations remain necessary. Non-organic environmental materials are unaffected.


**Process/request/evaluation scope clarification (AUD-084–AUD-087, 2026-12-03):** The seven approved lifecycle states apply to each ExecutionAttempt within the ProcessDefinition → ProcessExecution → ExecutionAttempt identity hierarchy; older scheduler labels do not add lifecycle states. Evaluation-level validationStatus/evaluationOutcome and OperationExecution diagnostics remain distinct from the five authoritative OperationRequest outcomes. A feasible proposal is not a commit; an evaluation error is not a sixth request outcome. Indeterminate commit status requires reconciliation before further execution. See Transformation Matrix Register §§10.13–10.17.
