# D1–D10 and R1–R10 Relationship and Equation Audit

**Status:** ARCHITECTURAL FRAMEWORK — equations below establish the common accounting and relationship model. The definition-specific D1–D10 mapping, coefficients, executable rules and kinetic parameters remain subject to canonical board read-back and individual approval. No D-number is assigned a function by assumption.

## 1. Purpose and governing architecture

This audit establishes how the ten canonical internal functional resource types (R1–R10) relate to the ten approved transformation definitions (D1–D10).

The architecture already established by the Master Charter and Decision Status Register is:

- One shared Transformation Engine.
- Seven functional transformation categories: acquisition/release; breakdown/conversion; energy transformation; synthesis; assembly/construction; information copying/inheritance/reproduction; turnover/recycling/repair.
- D1–D10 are individual definition records using the common transformation contract, not ten separate engines and not a one-to-one mapping to R1–R10.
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

For each transformation definition D_j, j ∈ {1,…,10}, establish:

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

Let R_i be the quantity of internal resource type i. Let ξ_j be the committed extent/count of transformation D_j over a defined interval, and let ν^R_{ij} be the signed change in R_i per unit extent of D_j.

Then:

```
ΔR_i = Σ(j=1..10) ν^R_ij · ξ_j
```

In vector form:

```
ΔR = N_R · ξ
```

where N_R is the resource-change matrix for the ten D definitions.

This is the central D-to-R relationship. A transformation may:
- consume one or more R-types;
- produce one or more R-types;
- convert between R-types;
- move material between an R-pool and a structure;
- leave R-pools unchanged while changing ATP or information/state;
- or affect multiple domains in one atomic transaction.

A zero coefficient means no direct effect on that resource pool. Indirect dependencies must be represented through other explicitly committed transformations, not hidden inside a coefficient.

### 4.2 Environmental acquisition and release

Let E_k denote an environmental material inventory k, and ν^E_{kj} the signed environmental inventory change caused by D_j.

```
ΔE_k = Σ(j=1..10) ν^E_kj · ξ_j + T_k
```

T_k represents separately accounted environmental transport/boundary transfers, not organismal resource conversion. Organism acquisition/release must debit and credit the corresponding environmental and organism-owned domains in the same committed transaction. A material cannot appear in R without a corresponding source or valid transformation.

Environmental identity is retained. The fact that an environmental compound contains carbon, nitrogen, phosphorus or another element does not make it an R-type.

### 4.3 Structure incorporation and recovery

Let S_l denote the quantity/composition of structural or incorporated material l, and ν^S_{lj} its transformation change.

```
ΔS_l = Σ(j=1..10) ν^S_lj · ξ_j
```

Assembly may move material out of an internal resource pool and into a structure. Turnover, repair or breakdown may move recoverable constituents back into resource pools or other explicit material inventories. Those transfers must be represented as paired, conserved state changes where material is conserved.

Structures are not duplicate free resource pools. A functioning protein incorporated into machinery, for example, is represented as structure/functional machinery, not simultaneously as an unassembled R3 stock.

## 5. ATP and energy accounting

Let A be the organism's ATP reserve. Let ε_j be the signed ATP change per committed extent of D_j (positive for ATP generation, negative for ATP consumption).

```
ΔA = Σ(j=1..10) ε_j · ξ_j
```

If ATP costs and yields are represented as explicit inputs/outputs in a definition, they must not be charged a second time by a generic engine overhead. Any additional universal process cost, if later approved, must be separately identified and consistently applied.

Key constraints:

- ATP is the one intracellular spendable energy currency.
- Substrate chemical energy is not a second ATP-like pool.
- Energy transformation definitions must account for substrate/material changes and ATP consequences together.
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

For every D_j, committed extent ξ_j must satisfy all relevant constraints:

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
D_j executable ⇔ inputs ∧ capability ∧ conditions ∧ machinery
                 ∧ capacity ∧ ATP feasibility ∧ conservation
```

A process that is valid in principle may still be deferred because resources, machinery, space or ATP are currently committed elsewhere. Scheduling/arbitration must prevent two accepted requests from spending the same available quantity.

## 8. Kinetics are separate from stoichiometry

Stoichiometry/state-transition rules describe what changes for a committed extent. Kinetics describe how quickly or how much transformation can occur under current conditions.

For each D_j:

```
dξ_j/dt = v_j(state, conditions, capabilities, parameters)
```

The rate-law family, limiting factors, capacity, units, time basis, stochasticity (if justified), calibration and validation are selected per transformation. Do not treat a balanced equation as a rate law, or assume a universal kinetic equation for all D definitions.

## 9. D1–D10 × R1–R10 mapping matrix — required audit deliverable

The definition-by-definition matrix must be completed from the canonical approved D records. No function is assigned to a D-number until the source definition is read back.

| Transformation | Category | R-types consumed | R-types produced | Environmental materials debited/credited | Structures / information affected | ATP effect | Capabilities / conditions | Lifecycle role | Equation / kinetics status |
|---|---|---|---|---|---|---|---|---|---|
| D1 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D2 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D3 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D4 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D5 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D6 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D7 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D8 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D9 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| D10 | Verify canonical record | TBD | TBD | TBD | TBD | TBD | TBD | TBD | TBD |

For each row, also record:
- canonical source card/record ID and version;
- exact definition text or rule;
- balanced equation or explicit abstract state-transition rule;
- direct versus indirect R-type dependencies;
- required environmental source forms;
- whether the process is necessary for initial viability, maintenance, growth, reproduction or turnover;
- unresolved conflicts or missing parameters;
- tests that prove the relationship and conservation behavior.

## 10. R1–R10 dependency register — required audit deliverable

| Resource | Established functional identity | Required relationship questions |
|---|---|---|
| R1 | Water | Which D definitions acquire, release, consume or move water? Is water a reaction input, medium, transported material or all where explicitly defined? |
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

- Every D definition has explicit, versioned inputs, outputs, capabilities, conditions and ATP effects.
- Every R-pool delta is derivable from committed transformation extents.
- Environmental acquisition debits the correct environmental inventory and credits the organism without loss or duplication.
- Assembly moves material into structures without duplicate free-pool accounting.
- Turnover/recycling returns only explicitly recoverable constituents.
- Failed/deferred transformations make no partial changes.
- Competing transformations cannot overdraw a shared resource or ATP reserve.
- ATP cannot be created or consumed outside explicit approved energy consequences.
- Elemental/material conservation holds across environmental inventories, internal pools, structures and explicit products.
- Evolutionary changes to a D definition remain validatable by the same common engine contract.
- A mathematically balanced transformation that lacks capability, conditions, machinery or capacity is rejected/deferred.
- A transformation may affect state without changing R-pools, and this must be represented explicitly rather than forced into a false resource conversion.

## 12. Audit sequence and current limitations

Recommended order:

1. Read back the canonical D1–D10 records and their source versions from the tldraw board / canonical contract index.
2. Read back the exact R1–R10 definitions and resource accounting rules.
3. Populate the D1–D10 × R1–R10 matrix without assuming one-to-one correspondence.
4. Validate each definition's input/output equation, ATP consequences, composition balance and kinetic status.
5. Resolve cross-definition dependencies and simultaneous transaction conflicts.
6. Build the combined dependency graph and verify lifecycle coverage: initial viability, maintenance, growth, reproduction and turnover.
7. Only then derive the final organism environmental dependency list and numerical calibration needs.

**Important limitation:** The repository confirms the common transformation contract, seven categories, D1–D10 register existence, R1–R10 identities and the accounting constraints, but does not contain the full canonical per-definition D1–D10 record contents needed to populate the matrix reliably. The tldraw board read-back was attempted but its editor did not become available in this session. Accordingly, the matrix is intentionally unpopulated rather than fabricated.

## Audit conclusion

The shared mathematical framework is now explicit: each committed transformation has a defined extent and signed state-change vector across environmental materials, R1–R10 pools, structures/information and ATP. The sum of those state changes determines system evolution, subject to capability, condition, capacity, atomicity and conservation constraints.

The next substantive task is not to invent ten equations from their labels. It is to retrieve the approved D1–D10 definitions and map each one into this common framework, then verify the resulting D-to-R dependencies and equations against the canonical decisions.


## 13. Canonical source retrieval attempt — 2026-12-02

The canonical EvoSim2.0 tldraw board was located at https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW and opened twice through the board integration. Both attempts returned an opening request, but the editor view did not connect: the open-board listing remained empty/loading and execution returned “That board is not open.” No board content was read, edited or synchronized.

A targeted search of the accessible GitHub repository for D1, D10, transformation definitions, the seven categories and the R1/R2 resource labels returned no matching canonical definition records. Existing repository documentation therefore remains a secondary framework/reference, not a substitute for the approved board cards.

**Disposition:** D1–D10 definitions, exact card IDs/versions and their definition-specific equations remain unverified. R1–R10 functional identities already transcribed from the approved material board record remain the working resource register, but must be checked against the canonical cards during the same source read-back. Do not populate any D-row or assign coefficients until that read-back succeeds. Retry board access before requesting the user to reproduce or re-enter decisions.


## 14. Canonical source retrieval retry and current session disposition — 2026-12-02

The canonical board `EvoSim2.0` was located at https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW. Open requests were issued again during the session-wide audit. The board integration returned an opening request, but the open-board listing remained empty/loading and editor execution returned that the board was not open. No board content was read or edited in this session.

The repository audit confirms that the current active branch contains the research framework and environmental decisions but not the canonical per-definition D1–D10 record contents. The repository's default `main` branch is not the active documentation baseline; use `implementation/step-0-foundation` for current research documents and checklist until branch strategy is explicitly changed.

**Current disposition:**
- Preserve the common accounting framework and its equations as a general bookkeeping contract.
- Preserve the D1–D10 × R1–R10 matrix as TBD for every definition-specific field.
- Read back exact D1–D10 and R1–R10 card text, identifiers and versions from the canonical board before mapping.
- Do not infer a transformation's function, inputs, outputs, ATP effect or lifecycle role from its identifier or from an assumed biological pathway.
- After read-back, map one transformation at a time and verify material/constituent conservation, ATP consequences, structure/information effects, capability and condition constraints, and dependencies.
- Keep stoichiometry/state-transition definitions separate from kinetics and numerical calibration.
- Only after the ten transformations have been reconciled should the initial organism–environment dependency audit be finalized.

This is an access/status update only. It does not approve or alter any biological definition, equation, pathway, coefficient, rate law or numerical parameter.
