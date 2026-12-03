# Transformation-Category and R1–R10 Relationship and Equation Audit

**Status:** CATEGORY-LEVEL AUDIT — the seven approved functional categories and their possible R1–R10 relationships are mapped below. Individual transformation records, coefficients, executable rules and kinetic parameters are not represented by an assumed individual transformation records catalogue and remain to be identified from the authoritative specification.

## 1. Purpose and governing architecture

This audit establishes how the ten canonical internal functional resource types (R1–R10) relate to the seven approved functional transformation categories and to individual transformation rules when those rules are explicitly identified.

The architecture already established by the Master Charter and Decision Status Register is:

- One shared Transformation Engine.
- Seven functional transformation categories: acquisition/release; breakdown/conversion; energy transformation; synthesis; assembly/construction; information copying/inheritance/reproduction; turnover/recycling/repair.
- Individual transformation rules use the common transformation contract. The seven categories classify their function; category numbers are not individual transformation IDs.
- The genome configures capabilities and versioned transformation rules. Capabilities govern what an organism can attempt; the engine evaluates validity.
- R1–R10 are internal functional resource pools, distinct from environmental material identities, external environmental inventories, structures and ATP.
- ATP is the single abstract intracellular spendable energy currency.
- Failed or deferred work has no committed effect. Simultaneous requests require explicit scheduling, arbitration and atomic cross-owner commits.
- Transformation definitions remain mutable through evolution; no substrate, product, pathway or evolutionary outcome is privileged by the engine.

## 2. State domains that must remain distinct

For accounting, represent the relevant state as separate domains:

| Symbol | State domain | Meaning |
|---|---|---|
| E | Environmental material inventories | Material identities and quantities held in environmental patches/phases |
| R | Internal resource pools | Organism-owned quantities of functional resource types R1–R10 |
| S | Structures and incorporated material | Functional boundary, machinery, structural components and other assembled material |
| A | ATP reserve | Single intracellular spendable energy currency |
| G | Genome and heritable information state | Information-bearing state and configured definition/capability references |
| C | Capabilities and conditions | What may be attempted and whether the operation is currently valid |
| P | Process/transaction state | Proposed, accepted, deferred, failed or committed transformation work |

A material must not be counted simultaneously as a free environmental inventory, an internal resource pool and incorporated structural material. Transfers between these ownership/state domains must be explicit.

## 3. General transformation contract

For each individual transformation rule T_j, where j indexes the rules actually defined in the model, establish:

- Input requirements and their source domains.
- Output products and destination domains.
- Any byproducts, waste, released material or changed state.
- Required genome-configured capabilities and compatible machinery.
- Required environmental/internal conditions.
- Stoichiometry or explicit abstract state-transition rule.
- ATP generation, consumption or coupling.
- Kinetic law, rate/capacity limits and units where it is executable.
- Validity checks, failure/defer behavior and atomic commit semantics.
- Definition version and provenance.

A transformation is not valid merely because its equation is mathematically balanced. Its inputs, capabilities, conditions, machinery, capacity and ownership constraints must all be satisfied.

## 4. Resource-flow equations

### 4.1 Internal resource balance

Let R_i be the quantity of internal resource type i. Let ξ_j be the committed extent/count of individual transformation rule T_j over a defined interval, and let ν^R_{ij} be the signed change in R_i per unit extent of T_j.

Then:

```
ΔR_i = Σ(j=1..n) ν^R_ij · ξ_j
```

In vector form:

```
ΔR = N_R · ξ
```

where N_R is the resource-change matrix for the n individual transformation rules actually defined.

This is the general transformation-to-resource relationship. A transformation may:
- consume one or more R-types;
- produce one or more R-types;
- convert between R-types;
- move material between an R-pool and a structure;
- leave R-pools unchanged while changing ATP or information/state;
- or affect multiple domains in one atomic transaction.

A zero coefficient means no direct effect on that resource pool. Indirect dependencies must be represented through other explicitly committed transformations, not hidden inside a coefficient.

### 4.2 Environmental acquisition and release

Let E_k denote an environmental material inventory k, and ν^E_{kj} the signed environmental inventory change caused by T_j.

```
ΔE_k = Σ(j=1..n) ν^E_kj · ξ_j + T_k
```

T_k represents separately accounted environmental transport/boundary transfers, not organismal resource conversion. Organism acquisition/release must debit and credit the corresponding environmental and organism-owned domains in the same committed transaction. A material cannot appear in R without a corresponding source or valid transformation.

Environmental identity is retained. The fact that an environmental compound contains carbon, nitrogen, phosphorus or another element does not make it an R-type.

### 4.3 Structure incorporation and recovery

Let S_l denote the quantity/composition of structural or incorporated material l, and ν^S_{lj} its transformation change per unit extent of T_j.

```
ΔS_l = Σ(j=1..n) ν^S_lj · ξ_j
```

Assembly may move material out of an internal resource pool and into a structure. Turnover, repair or breakdown may move recoverable constituents back into resource pools or other explicit material inventories. Those transfers must be represented as paired, conserved state changes where material is conserved.

Structures are not duplicate free resource pools. A functioning protein incorporated into machinery, for example, is represented as structure/functional machinery, not simultaneously as an unassembled R3 stock.

## 5. ATP and energy accounting

Let A be the organism's ATP reserve. Let ε_j be the signed ATP change per committed extent of T_j (positive for ATP generation, negative for ATP consumption).

```
ΔA = Σ(j=1..n) ε_j · ξ_j
```

If ATP costs and yields are represented as explicit inputs/outputs in a definition, they must not be charged a second time by a generic engine overhead. Any additional universal process cost, if later approved, must be separately identified and consistently applied.

Key constraints:

- ATP is the one intracellular spendable energy currency.
- Substrate chemical energy is not a second ATP-like pool. Energy transformation definitions must account for substrate/material changes and ATP consequences together.
- No ATP is generated from a material merely because it is present; a valid configured transformation must produce it.
- No ATP is transferred between organisms or environmental pools unless an explicit approved mechanism says so.
- Joule-valued energy, if represented for a particular process, is distinct from ATP and must not duplicate the same energy accounting.

## 6. Material conservation and composition accounting

R1–R10 are functional abstractions and do not themselves provide a universal elemental stoichiometry. Therefore conservation must be checked against the underlying material/constituent composition wherever chemically defined material is represented.

Let B_{ek} be the amount of conserved constituent e contained in state item k, and X_k the corresponding quantity of that item across environmental inventories, internal resource pools, structures and explicit products/byproducts.

For a closed system with no external boundary source/sink:

```
Σ(k) B_ek · X_k = constant, for each conserved constituent e
```

Across a committed transformation:

```
Σ(inputs of e) = Σ(outputs of e)
```

unless the model explicitly represents a boundary transfer, source, sink, or a justified non-material state change. Such exceptions must be explicit and accounted.

For heterogeneous materials, constituent accounting follows the declared composition hierarchy and mass fractions. Do not infer exact molecular stoichiometry from a broad functional R-type label.

## 7. Feasibility, capacity and transaction limits

For every T_j, committed extent ξ_j must satisfy all relevant constraints:

1. Input availability: no required pool is debited below its permitted minimum.
2. Capability compatibility: the organism's configured genome/capabilities permit the operation.
3. Condition compatibility: temperature, pH, phase, local access and other required conditions are valid.
4. Machinery/catalyst availability: required structures and catalysts exist and are available.
5. Capacity/rate: extent does not exceed the selected kinetic law or capacity over the interval.
6. ATP feasibility: ATP consumption does not exceed available ATP after any explicitly permitted coupled generation.
7. Space/ownership: spatial and entity constraints are met.
8. Conservation: all material and energy consequences satisfy the definition's accounting contract.
9. Atomicity: all linked debits, credits and state changes commit together or none commit.

The generic feasibility statement is:

```
T_j executable ⇔ inputs ∧ capability ∧ conditions ∧ machinery
                 ∧ capacity ∧ ATP feasibility ∧ conservation
```

A process that is valid in principle may still be deferred because resources, machinery, space or ATP are currently committed elsewhere. Scheduling/arbitration must prevent two accepted requests from spending the same available quantity.

## 8. Kinetics are separate from stoichiometry

Stoichiometry/state-transition rules describe what changes for a committed extent. Kinetics describe how quickly or how much transformation can occur under current conditions.

For each T_j:

```
dξ_j/dt = v_j(state, conditions, capabilities, parameters)
```

The rate-law family, limiting factors, capacity, units, time basis, stochasticity (if justified), calibration and validation are selected per transformation. Do not treat a balanced equation as a rate law, or assume a universal kinetic equation for all individual transformation rules.

## 9. Seven-category × R1–R10 relationship map

This is a category-level map, not a list of individual reactions or a claim that every organism expresses every route. “Possible relationship” means the canonical Reactions foundation explicitly gives the relationship as a category role or example. Exact substrates, coproducts, coefficients, ATP effects and kinetics remain definition-specific.

| Approved category | R-types explicitly implicated by the canonical category description | Relationship established at category level | What remains unspecified |
|---|---|---|---|
| 1. Acquisition & Release | Any R-type may be a destination/source where a compatible rule makes acquired or released material usable; R1–R10 are not all implied inputs | Moves environmental material or internal pools across the organism boundary. Movement is not chemical conversion. | Which environmental materials map into which R-pools; exact transport selectivity, quantities, rates, capacity and energy coupling for each rule |
| 2. Breakdown & Conversion | R7→R6; R3→R2 plus other constituents; R5→R4 plus other constituents; R10→R9 plus other constituents | Changes material form; examples are possible routes, not mandatory or necessarily direct/complete | Exact routes, intermediates, recovery fractions, residuals/waste, coefficients and ATP consequences |
| 3. Energy Transformation | Carbohydrate-, lipid- and protein-derived materials, including processed derivatives; potentially other valid sources | Captures usable energy into ATP (E), while accounting for material products and residuals | Which specific R-types/rules are substrates; ATP yields, efficiencies, coproducts and conditions |
| 4. Synthesis | R2→R3; R4→R5; R6→R7; R6→R8; R9→R10; R1 and other constituents may also be required | Produces compounds/resources; ATP is generally consumed, but exact costs/coupled yields are rule-specific | Exact inputs beyond the illustrative links, coefficients, intermediates, ATP amounts and conditions |
| 5. Assembly & Construction | Primarily R3, R5 and R8, plus other required resources | Organizes materials into functional structures; does not create new resource types; assembled structures retain input composition | Which structures use which combinations, composition/ratios, assembly constraints and ATP consequences |
| 6. Information Copying, Inheritance & Reproduction | R9 and an existing R10 template; other resources and R1 as required | Copies information into additional physical information-bearing material; sequence/content is not an additional material resource | Exact copying rule, fidelity/mutation representation, resource quantities, ATP effects and division/reproduction mechanics |
| 7. Turnover, Recycling & Repair | May recover R2, R4, R6, R9 and other constituents from structures/pools | Recovers material with potentially incomplete recovery; repair/renewal then uses existing synthesis and assembly categories | Target-specific recovery pathways, yields, residuals/waste, repair requirements and ATP effects |

### 9.1 Important interpretation limits

- Category numbers 1–7 are category identifiers only; they do not imply individual transformation IDs.
- The arrows above are canonical category-level examples, not universal pathways or fully specified balanced chemical equations.
- A category may contain multiple individual transformation rules, and a rule may have effects across multiple state domains.
- A transformation may change ATP, structure, information or location without changing an R-pool.
- R1 (water) may function as a reaction input, medium or transported material where a particular rule specifies it; the category framework does not imply that every reaction consumes water.
- ATP is E, not an R-type.
- Do not infer exact stoichiometry from functional resource labels. Underlying constituent composition must support conservation checks.

## 10. R1–R10 dependency register — required audit deliverable

| Resource | Established functional identity | Required relationship questions |
|---|---|---|
| R1 | Water | Which transformation rules acquire, release, consume or move water? Is water a reaction input, medium, transported material or all where explicitly defined? |
| R2 | Amino-acid building blocks | Which definitions synthesize, consume, assemble or recover amino-acid building blocks? What environmental elemental sources and capabilities feed synthesis? |
| R3 | Functional proteins | Which definitions synthesize, assemble, deploy, repair, turn over or recover functional proteins? How are catalysts distinguished from structural incorporation? |
| R4 | Lipid precursors | Which definitions acquire/synthesize/consume precursors and which constituents must be available? |
| R5 | Functional lipids | Which definitions synthesize, assemble, maintain, incorporate or recycle functional lipids? |
| R6 | Usable carbohydrates | Which definitions acquire/convert usable substrate, ferment it, or consume it for synthesis and ATP generation? |
| R7 | Stored carbohydrates | Which definitions store, mobilize or consume reserves? Is storage optional for baseline viability? |
| R8 | Structural carbohydrates | Which definitions synthesize, assemble, modify, incorporate or recover structural carbohydrates, if configured biology uses them? |
| R9 | Information-material precursors | Which definitions produce, acquire, consume or recycle the configured information-system precursors? |
| R10 | Heritable information-bearing material/state | Which definitions establish, copy, inherit or alter heritable information? What is represented as an opaque functional state in the initial MVS? |

The resource register must not presume that all ten R-types are free environmental inputs or that every transformation touches every R-type.

## 11. Required interaction and system tests

At minimum, the eventual executable contracts should test:

- Every individual transformation rule has explicit, versioned inputs, outputs, capabilities, conditions and ATP effects.
- Every R-pool delta is derivable from committed transformation extents.
- Environmental acquisition debits the correct environmental inventory and credits the organism without loss or duplication.
- Assembly moves material into structures without duplicate free-pool accounting.
- Turnover/recycling returns only explicitly recoverable constituents.
- Failed/deferred transformations make no partial changes.
- Competing transformations cannot overdraw a shared resource or ATP reserve.
- ATP cannot be created or consumed outside explicit approved energy consequences.
- Elemental/material conservation holds across environmental inventories, internal pools, structures and explicit products.
- Evolutionary changes to a individual transformation rule remain validatable by the same common engine contract.
- A mathematically balanced transformation that lacks capability, conditions, machinery or capacity is rejected/deferred.
- A transformation may affect state without changing R-pools, and this must be represented explicitly rather than forced into a false resource conversion.
## 12. Audit sequence and current limitations

Recommended order:

1. Read back the canonical individual transformation records records and their source versions from the tldraw board / canonical contract index.
2. Read back the exact R1–R10 definitions and resource accounting rules.
3. Populate the individual transformation records × R1–R10 matrix without assuming one-to-one correspondence.
4. Validate each definition's input/output equation, ATP consequences, composition balance and kinetic status.
5. Resolve cross-definition dependencies and simultaneous transaction conflicts.
6. Build the combined dependency graph and verify lifecycle coverage: initial viability, maintenance, growth, reproduction and turnover.
7. Only then derive the final organism environmental dependency list and numerical calibration needs.

**Current limitation:** The live board confirms ten initial-profile definitions D1–D10 and their canonical mvs.* IDs. The category-level matrix below is intentionally distinct from the named-definition register. Full per-definition R1–R10 effects, dependencies, hierarchy levels, equations, coefficients, ATP consequences and kinetics remain to be audited from the authoritative cards.

## Audit conclusion

The shared mathematical framework is now explicit: each committed transformation has a defined extent and signed state-change vector across environmental materials, R1–R10 pools, structures/information and ATP. The sum of those state changes determines system evolution, subject to capability, condition, capacity, atomicity and conservation constraints.

The next substantive task is to inventory the actual named transformation rules in the authoritative specification and map those rules into this common framework. Do not assume a fixed count or invent identifiers.


## 13. Canonical source retrieval attempt — 2026-12-02

The canonical EvoSim2.0 tldraw board was located at https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW and opened twice through the board integration. Both attempts returned an opening request, but the editor view did not connect: the open-board listing remained empty/loading and execution returned “That board is not open.” No board content was read, edited or synchronized.

A targeted search of the accessible GitHub repository for D1, D10, transformation definitions, the seven categories and the R1/R2 resource labels returned no matching canonical definition records. Existing repository documentation therefore remains a secondary framework/reference, not a substitute for the approved board cards.

**Disposition:** individual transformation records definitions, exact card IDs/versions and their definition-specific equations remain unverified. R1–R10 functional identities already transcribed from the approved material board record remain the working resource register, but must be checked against the canonical cards during the same source read-back. Do not populate any D-row or assign coefficients until that read-back succeeds. Retry board access before requesting the user to reproduce or re-enter decisions.


## 14. Canonical source retrieval retry and current session disposition — 2026-12-02

The canonical board `EvoSim2.0` was located at https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW. Open requests were issued again during the session-wide audit. The board integration returned an opening request, but the open-board listing remained empty/loading and editor execution returned that the board was not open. No board content was read or edited in this session.

The repository audit confirms the current active branch contains the research framework and environmental decisions. The current live board establishes D1–D10; actual rule-level detail must be taken from the authoritative specification. The repository's default `main` branch is not the active documentation baseline; use `implementation/step-0-foundation` for current research documents and checklist until branch strategy is explicitly changed.

**Current disposition:**
- Preserve the common accounting framework and its equations as a general bookkeeping contract.
- Preserve the individual transformation records × R1–R10 matrix as TBD for every definition-specific field.
- Read back exact individual transformation records and R1–R10 card text, identifiers and versions from the canonical board before mapping.
- Do not infer a transformation's function, inputs, outputs, ATP effect or lifecycle role from its identifier or from an assumed biological pathway.
- After read-back, map one transformation at a time and verify material/constituent conservation, ATP consequences, structure/information effects, capability and condition constraints, and dependencies.
- Keep stoichiometry/state-transition definitions separate from kinetics and numerical calibration.
- Only after the ten transformations have been reconciled should the initial organism–environment dependency audit be finalized.

This is an access/status update only. It does not approve or alter any biological definition, equation, pathway, coefficient, rate law or numerical parameter.


## 14. Canonical Reactions foundation extract — source read-back 2026-12-02

**Source status:** The user supplied the authoritative Reactions foundation extract from the canonical planning board in this conversation (attachment reference: `turn17file0`). This supersedes the earlier statement that no canonical Reactions material was available. It is a read-back of the approved category architecture, universal transformation contract and R1–R10 key; it is **not** the ten individual individual transformation records definition cards.

### 14.1 Verified R1–R10 identities

| Resource | Canonical functional identity |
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
| R10 | Information-bearing polymers |

ATP is separately designated **E**, the universal abstract energy currency, not an R-type or an eleventh material resource. Environmental material identity remains open beyond R1–R10; only compatible, configured transformations can make environmental constituents enter an internal resource pool. Non-R-type materials may be incorporated into structures where a valid configured transformation supports this; structural function does not automatically make a material R8.

### 14.2 Verified category-level architecture

The supplied source confirms one shared Transformation Engine and seven functional categories, with no category-specific engines:

1. **Acquisition & Release — movement.** Environmental material or internal pools may be moved across the organism boundary in either direction. Boundary structural properties determine integrity, permeability and selectivity; Category 1 capabilities determine available transport strategies, rates, capacities and energy coupling. Four strategies are retained: direct permeability, selective passive transport, energy-coupled transport, and bulk transport. Transport is not chemical conversion. Multi-layer envelopes are evaluated as ordered required barrier crossings; non-barrier support/protection layers are not treated as additional membranes. Overall feasibility requires all necessary crossings; the most restrictive required crossing may limit rate/capacity, without mechanically summing or multiplying rates absent a supported model.
2. **Breakdown & Conversion — change of form.** May act on acquired environmental compounds, internal pools, stored materials and compatible functional materials. Approved examples include R7→R6, R3→R2 plus other constituents, R5→R4 plus other constituents, and R10→R9 plus other constituents. These are possible routes, not mandatory direct or complete pathways. Intermediates, incomplete recovery, residuals and waste remain accounted. ATP sign/yield is transformation-specific; no universal breakdown cost or yield.
3. **Energy Transformation — capture into ATP.** Potential substrates include carbohydrate-, lipid- and protein-derived materials (or processed derivatives), plus other chemically valid sources where capabilities exist. ATP yield and efficiency are transformation-specific. Substrate-derived material products, nitrogen-containing outputs where relevant, intermediates, residuals and waste remain accounted. Category 2 changes material form; Category 3 captures usable energy into ATP. They may be coupled but remain distinct operations.
4. **Synthesis — compound production.** Category-level examples: R2→R3, R4→R5, R6→R7, R6→R8, R9→R10, with R1 and other constituents as required. ATP is generally consumed, but exact costs and any coupled yields are definition-specific.
5. **Assembly & Construction — organization.** Primarily uses R3, R5 and R8, plus other required resources, to produce assembled functional structures, not new resource types. Assembled structures retain input composition. Ongoing repair/replacement belongs to Category 7.
6. **Information Copying, Inheritance & Reproduction.** Uses R9 and an existing R10 template, with other resources and R1 as required. Copied information is carried by additional physical material; sequence/content is not an extra material resource. No fixed division method or cellular architecture is prescribed.
7. **Turnover, Recycling & Repair.** Acts on damaged, worn or obsolete structures and pools; may recover R2, R4, R6, R9 and other constituents through intermediates, with variable/incomplete recovery. Unrecovered material remains residual/waste. Repair/renewal uses existing synthesis and assembly categories; this is not a separate construction or breakdown mechanism.

### 14.3 Universal definition and evolution contract verified

Every individual transformation uses the approved universal definition contract: identity/category/purpose; operation type; inputs; outputs; validity/constraints; requirements/dependencies; conditions; kinetics/capacity; energy; and exact state effects. Category-specific extension fields apply only where relevant. Machinery is described as organism-specific heritable functional properties within integrated biological systems; no fixed molecular inventory or molecular-level recognition detail is required. Functional resolution is the lowest level preserving meaningful biological behavior, physical/chemical validity and conservation.

The shared execution/transaction engine and invariants remain fixed, while expressed organism-specific transformation rules are heritable, versioned and evolvable. Mutations may alter accepted inputs/outputs, coefficients, ratios, yields, routes, conditions, rates, capacity, efficiency, regulation and ATP coupling, subject to material/constituent conservation, physical/chemical validity, energy accounting, state/transaction invariants and the fixed R1–R10 vocabulary. Descendant rules are validated; ancestors and historical transaction rule versions are preserved. Validity is not fitness or advantage; the simulation must not privilege preferred equations, novelty, complexity, efficiency or predetermined evolutionary outcomes.

### 14.4 What this source does and does not resolve for the category/resource relationship map

The extract establishes category-level examples and accounting principles, but does not identify which specific individual transformation records record implements each operation or example. Category numbers 1–7 are **not** individual transformation-rule identifiers. Therefore:

- The ten R-type identities and seven category-level functional rules above are source-verified from the supplied canonical extract.
- Category-level example relationships can be recorded as possible routes, not assigned to any transformation identifier and not treated as universally active pathways.
- The actual individual rule identities/source locations, input/output versions, coefficients, ATP effects, conditions, dependencies and kinetic/capacity rules remain open until those rules are inventoried and read back.
- Do not infer a one-to-one mapping, assign invented IDs, or convert illustrative category examples into fixed rule-specific equations.

**Next step:** retrieve the actual individual transformation rules (including unique IDs, versions and exact rule contents). Then audit each actual rule against this verified universal contract and extend the category/resource relationship map. The earlier editor-connection failure remains a tooling limitation only; it does not block use of the supplied category-level canonical extract.


## 15. Correction: no D1–D10 catalogue is established

**Correction recorded 2026-12-02:** The user clarified that the authoritative tldraw board contains no items labelled D1–D10. The earlier audit introduced D1–D10 as an assumed ten-definition catalogue and built a proposed matrix around it. That framing was incorrect and is withdrawn.

The project currently establishes:
- ten functional resource types, R1–R10;
- seven functional transformation categories;
- one shared Transformation Engine and one universal definition contract;
- category-level example relationships recorded in Section 9.

The project does **not** establish a ten-item D1–D10 transformation catalogue. No D1–D10 identifiers, rows, one-to-one mapping, or assumed count should be used unless the user later explicitly introduces such a scheme.

The generic accounting equations remain useful, but their index now denotes however many individual transformation rules are actually defined (n), not an assumed ten. The next audit stage is to inventory the actual named/defined rules from the authoritative Reactions specification and map those real rules to the category/resource framework. Where only a category-level example exists, retain it at that level and do not fabricate a rule record.

The tldraw editor could not be read during this session, so this correction is grounded in the user's direct clarification and the supplied canonical Reactions foundation extract. It does not claim a fresh board read-back or board synchronization.

## 16. Consolidated source reconciliation — 2026-12-02

The complete supplied material/transformation foundations are now consolidated in [Shared Material and Transformation Architecture — Consolidated Record](SHARED-MATERIAL-AND-TRANSFORMATION-ARCHITECTURE.md). That source record is the reference for the four material-accounting locations, packet/interface distinction, R1–R10 identities, ATP separation, seven category descriptions, Category 1 transport strategies, universal transformation contract, Step 7.4 transaction boundary, Structures and Information foundations, evolutionary mutability and invariant validation.

**Important correction to this audit's historical framing:** there is no established D1–D10 catalogue and no fixed count of individual transformation rules established by the supplied page. Any earlier wording in this document that refers to “D1–D10 records,” a ten-row D/R matrix, or a requirement to retrieve ten D-labelled definitions is withdrawn. The seven numbered categories are functional categories, not individual transformation identifiers.

The source mentions “all ten initial-profile transformation definitions” in its Step 7.4 overview but does not include ten definition records or assign D-style identifiers. Do not treat that phrase as evidence for a D1–D10 catalogue. Inventory only individual rules that actually exist in the authoritative specification, using their real identifiers or source locations. Until those are available, retain the general accounting equations below using the actual number n of rules eventually inventoried, and leave definition-specific coefficients, equations, ATP effects, kinetic laws and capacities unpopulated.

The category-level R1–R10 map in this document remains a functional relationship map only. Its arrows are examples, not complete chemical equations, mandatory pathways or evidence that every organism expresses each route. The shared mathematical framework remains valid independently of any individual-rule catalogue.

This correction supersedes the earlier D1–D10 catalogue framing and the D-specific retrieval sequence in §12. It records the supplied source and repository reconciliation; it does not claim a direct tldraw editor read-back or board synchronization.


## 11. Three-level transformation hierarchy and named-definition register

The user approved **EVO-TRANS-HIER-001** on 2026-12-03: fundamental transformations → composite transformations → biological processes. The levels describe the organization of operations, not separate engines. All use the same shared Transformation Engine and transaction contract. Seven functional categories remain orthogonal classifications. ProcessDefinitions coordinate work over time and are not atomic transformations or state owners.

Direct board read-back of **14.4–14.5 — Transformations & Processes** confirms ten named initial-MVS transformation-definition cards. Their canonical IDs and categories are recorded in [Transformation Matrix Register](TRANSFORMATION-MATRIX-REGISTER.md). They are not D1–D10 IDs and do not establish a universal fixed transformation count. Their hierarchy-level classification and full per-definition resource/dependency/equation extraction remain open.

The category-level R1–R10 equations and relationships in this document remain an overview. The named-definition matrix is a separate linked register. Do not infer exact stoichiometry, coefficients, ATP effects, kinetic laws or capabilities from category-level arrows.

## 12. Organic material provenance — EVO-MAT-002

Biological organic matter must originate from organisms within the modeled evolutionary tree. This excludes pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits. Abiotic organic compounds may be included only when scientifically justified and relevant, explicitly distinguished from biological material. Biogenic material requires traceable lineage/organism or originating-transformation provenance. Provenance does not make biological material automatically accessible or usable; compatible acquisition and processing remain necessary. Non-organic environmental material is unaffected.


## 16. Current board read-back correction — D1–D10 are established initial-profile definitions

**Direct live-board read-back: 2026-12-03.** The previous §15 correction was based on the earlier source set and user clarification that the Reactions Foundation page did not contain D1–D10. The current board read-back shows that D1–D10 are explicitly registered on **14.9–14.10 — Events, Observability & Acceptance** (Step 7.10.9) and fully mapped by workload on **14.11B — Initial World & Numerical Calibration** (Step 7.11B.3O and 3P). Therefore, §15 is retained as a historical audit entry but its claim that no D1–D10 register exists is **SUPERSEDED** by this direct read-back.

The ten initial-profile definitions are:

| D-ID | Canonical definition ID | Category |
|---|---|---:|
| D1 | mvs.glucose.selective_passive_uptake v1 | 1 |
| D2 | mvs.glucose.homolactic_fermentation v1 | 3 |
| D3 | mvs.lactate.release_export v1 | 1 |
| D4 | mvs.essential_constituent.selective_uptake v1 | 1 |
| D5 | mvs.essential_constituent.processing_conversion v1 | 2 |
| D6 | mvs.functional_material.biosynthesis v1 | 4 |
| D7 | mvs.functional_structure.assembly_construction v1 | 5 |
| D8 | mvs.functional_structure.maintenance_repair_turnover v1 | 7 |
| D9 | mvs.heritable_state.copy_inherit_offspring_establishment v1 | 6 |
| D10 | mvs.functional_structure.conditional_growth v1 | 5 |

D1–D10 are initial-profile transformation identifiers, not dependency-type labels. The seven category numbers remain functional classifications. The ten-definition register is complete for the current initial profile; it does not limit future profiles or evolutionary variants. The canonical mvs.* definition IDs and immutable versions remain the authoritative definition identities.

The current [Transformation Matrix Register](TRANSFORMATION-MATRIX-REGISTER.md) maps D1–D10 to R1–R10 and the shared transformation contract. Definition-specific resource effects, dependency/capability links, hierarchy-level classification, equations, coefficients, ATP consequences, kinetics and capacities must still be extracted and validated from the full board cards; do not fill gaps by inference.


## 17. Current process/request contract cross-reference — 2026-12-03

This audit's category-level resource relationships and historical correction sequence remain subordinate to the current [Transformation Matrix Register](TRANSFORMATION-MATRIX-REGISTER.md). The current board confirms D1–D10 as the ten initial-profile definitions; §15 above is historical and superseded by §16. D1–D7 are fundamental transformations and D8–D10 are biological ProcessDefinitions. The current process lifecycle, identity hierarchy, OperationRequest idempotency, five authoritative request outcomes and legacy schema/recovery crosswalk are maintained in Transformation Matrix Register §§10.13–10.17. Do not derive request outcomes, process states, transaction identity or recovery behavior from the older category-level examples in this document. Definition-specific equations, ATP effects, dependencies and kinetics remain open where the matrix marks them UNDECIDED.


## 18. Definition-level crosswalk reconciliation — 2026-12-03

The category-level relationship map in §9 remains valid as a map of possible functional relationships, not as a definition-level assignment. The named initial-profile D1–D10 definitions and their current direct/conditional/unresolved resource, state-domain and ATP relationships are reconciled in [Transformation Matrix Register §13](TRANSFORMATION-MATRIX-REGISTER.md#13-typed-r1r10-material-domain-and-energy-crosswalk). That register is the current definition-level crosswalk.

The following interpretation rules now govern both documents:

- Category arrows (for example R2→R3, R4→R5, R9→R10, or R7→R6) are possible category-level routes. They become an actual dependency only when a named definition/target rule configures that route.
- “Unresolved” is not equivalent to zero. “No direct effect” is used only where the declared operation boundary establishes no direct pool change. Conditional routes must name their configured target/source before execution.
- R1–R10 pool changes, environmental material, acquired-material inventory, incorporated structures, information payload, physical information-bearing carrier, product inventories, residuals and environmental outputs remain distinct accounting domains.
- D8–D10 are ProcessDefinitions. Their workload dependencies do not authorize the process coordinator itself to debit/credit R-pools or ATP; the underlying committed atomic operations own those changes.
- ATP is E. The selected passive D1 definition has exactly zero ATP delta; D2 has the approved net +2 abstract ATP per glucose-equivalent. Other ATP consequences remain definition-/route-specific where the source has not established them.
- The Information Foundation requires copying to use material and energy and distinguishes copied information content from its physical R10 carrier. D9 coordinates the copy and separate carrier/material operations; R9→R10 synthesis, where configured, supplies carrier material, not the copied information payload by itself.

This reconciliation does not revise the seven functional categories, resource identities, hierarchy, or transaction contract. It does not approve additional pathways, coefficients, chemical equations, ATP values, kinetic laws or capabilities. The full constituent/energy conservation proof remains open until source-specific compositions, recipes, coproducts, residuals and energy mappings are specified.


### Definition-level coverage note — 2026-12-03

The category-level possible Category 2 routes R7→R6, R3→R2, R5→R4 and R10→R9 are not assigned to a specific D1–D10 initial-profile definition. D5 is limited to the configured processing of acquired constituent-bearing source materials (including N/P/S families); it is not a general-purpose implementation of those four routes. D8 deconstruction/recovery does not imply chemical conversion, and D6's R6→R7 storage synthesis does not imply R7→R6 mobilization. See Transformation Matrix Register §13.8 for the explicit profile-coverage gap and next decision gate.

These routes remain possible category-level evolutionary options. They are not assumed necessary for the current initial organism; their need must be determined from lifecycle requirements before creating any new atomic definition.


## 18. Current definition-level crosswalk reconciliation — 2026-12-03

The initial-profile definition cards have now been read back and their direct resource/state relationships, energy statements, target-specific structure mappings and workload dependencies have been consolidated in [Transformation Matrix Register §§13.2–13.12](TRANSFORMATION-MATRIX-REGISTER.md).

The most important distinctions are:
- D4 transfers complete source material into one acquired-material inventory; it does not directly credit an R1–R10 pool. N/P/S are constituent metadata.
- D5 processes acquired materials through distinct N/P/S families, but exact products and R1–R10 mappings remain unresolved.
- D6's five category-level synthesis examples are target-specific mappings with additional co-inputs as required; they are not complete one-substrate equations.
- D7's initial structure targets are membrane (compatible R4/R5), external support (R8), and internal machinery (R2/R3), each with its own structural accounting.
- D8–D10 are process coordinators, not direct material ledger owners; D10 growth is optional.
- D9's copied information payload is distinct from its physical R10 carrier.

The category-level map in §9 remains intentionally broader than the initial-profile definition map. It must not be used to fill missing D4/D5/D6/D7 recipes or to imply that every category-level example is active in the initial profile. Full constituent/energy conservation proof and the target-specific machinery/bootstrap graph remain open. See the Transformation Matrix Register for the current typed crosswalk and explicit dependency edge statuses.
