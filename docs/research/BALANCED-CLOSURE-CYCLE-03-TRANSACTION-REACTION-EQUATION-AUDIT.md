# Cycle 3 — Transaction and Reaction Equation Audit

**Record:** BCC3-EQ-AUDIT-01  
**Date:** 2026-12-04  
**Branch:** implementation/step-0-foundation  
**Status:** Mathematical accounting framework established; D1–D3 have partial explicit state/stoichiometric equations; most definition-specific chemistry and all executable kinetic calibration remain incomplete.

## 1. Executive finding

We have real mathematical equations, but not a complete executable equation set for every transaction and reaction.

There are three levels:

1. **Shared transaction/accounting mathematics — established as a specification.** State changes are represented by committed extents and signed effect coefficients; environmental, structural, ATP and constituent balances are explicit. Atomic commit, idempotency, ownership and snapshot rules are separately specified.
2. **Definition-specific stoichiometry/state effects — partly populated.** D1 has an exact equal-transfer rule; D2 has an approved aggregate homolactic net stoichiometry and net ATP yield; D3 has an exact equal-transfer rule but unresolved coupling. D4–D10 remain abstract or target/route-dependent and lack complete numerical equations.
3. **Kinetics and numerical integration — not closed.** D1, D2 and D3 rate laws, capacities, time basis and calibration remain unresolved. No executable rate law or numerical reaction model has been demonstrated.

## 2. Shared transaction and state-change equations

Let x be the vector of authoritative state quantities across environment, organism pools, ATP, structures, information and other declared owners; T_j an individual fundamental transformation; ξ_j its committed extent; and ν_ij the signed state change in component i per unit extent.

    Δx_i = Σ(j=1..n) ν_ij ξ_j
    Δx   = N ξ
    x_after = x_before + N ξ

This is the general state-effect / stoichiometric matrix contract. It applies to material, energy, structural and information state domains. Discrete structural/information changes still require typed effects and validation in addition to numeric balances.

Separate ledger projections:

    ΔR_i = Σ(j=1..n) νᴿ_ij ξ_j       internal R1–R10 pools
    ΔE_k = Σ(j=1..n) νᴱ_kj ξ_j + T_k environmental materials
    ΔS_l = Σ(j=1..n) νˢ_lj ξ_j       structure-owned material/state
    ΔA   = Σ(j=1..n) ε_j ξ_j         ATP reserve

T_k is an explicitly accounted boundary transfer, not an unexplained source/sink. Environmental debit and organism credit for a transfer must be in the same atomic transaction.

For each conserved constituent e, the closed-system invariant is:

    Σ(k) B_ek X_k = constant

For each chemically defined transformation:

    Σ(inputs of constituent e) = Σ(outputs of constituent e)

unless an explicitly represented boundary transfer or justified non-material state change applies.

Generic feasibility:

    feasible(T_j) =
      inputs_available
      AND capability_compatible
      AND conditions_valid
      AND machinery_available
      AND extent_within_rate_and_capacity
      AND ATP_feasible
      AND ownership_and_spatial_constraints_valid
      AND material_and_energy_conservation_valid

The kinetic layer is separate:

    dξ_j/dt = v_j(x, conditions, capabilities, parameters)

The rate function v_j is selected and calibrated per definition. A balanced stoichiometric equation does not supply its rate law.

## 3. Definition-level equation status

### D1 — mvs.glucose.selective_passive_uptake v1

For committed extent ξ₁:

    Environmental glucose:  ΔE_glucose = -ξ₁
    Organism R6:             ΔR6          = +ξ₁
    ATP:                     ΔA           = 0
    Chemical conversion:    none

Source debit and R6 credit are equal; material identity/composition is preserved at the approved abstraction. This is a location transfer, not chemical conversion.

**Unresolved:** glucose-specific internal free-activity basis, transporter traits/expression, effective permeability, kinetic law, saturation, capacity, operating range, extent per evaluation interval and canonical time unit. The approved M1 strategy is selective passive inward uptake under a favorable gradient.

### D2 — mvs.glucose.homolactic_fermentation v1

For committed glucose-equivalent extent ξ₂:

    Glucose-equivalent consumed:  ΔR6       = -ξ₂
    Lactate-equivalent produced: ΔLactate   = +2ξ₂
    ATP reserve:                 ΔA         = +2ξ₂
    CO₂:                         ΔCO₂       = 0
    O₂ input:                    none

Approved aggregate material shorthand:

    C₆H₁₂O₆  →  2 C₃H₆O₃

This expresses the net glucose-to-two-lactate-equivalent material relationship. The model separately credits +2 abstract ATP units per glucose-equivalent. ATP is not an extra material product in that elemental equation. Internal redox recycling is abstracted within the configured pathway; individual glycolytic stages are not simulated in this MVS definition.

**Unresolved:** executable kinetic law, maximum conversion rate/capacity, substrate dependence/saturation, inhibition, operating range, product accumulation tolerance/capacity, ATP reserve capacity, canonical extent/time units, trigger/scheduling and environmental pH coupling. Net stoichiometry and +2 abstract ATP yield are approved; D2 is not yet executable.

### D3 — mvs.lactate.release_export v1

For committed export extent ξ₃:

    Organism lactate product:  ΔLactate_org = -ξ₃
    Local environmental pool:  ΔE_lactate   = +ξ₃
    Chemical conversion:       none
    ATP:                       ΔA = ε₃ ξ₃, ε₃ unresolved

This is a conserved location transfer. Export cannot exceed the organism's committed lactate product or destination capacity.

**Unresolved:** export mechanism, directionality/gradient, permeability or carrier behavior, ATP coupling (unknown, not zero), rate law, capacity, destination limits, product tolerance, time basis and environmental acid/base/pH coupling.

### D4 — mvs.essential_constituent.selective_uptake v1

The abstract source-material transfer is specified: debit the complete environmental source material and credit one organism-owned acquired-material inventory, preserving all co-constituents. No conversion is implied.

**Not yet an equation:** exact source compounds, N/P/S mappings, uptake selectivity, co-constituent handling per route, coefficients, ATP effects and kinetics remain open.

### D5 — mvs.essential_constituent.processing_conversion v1

Three configurable processing families (N, P, S) are established. Each configured route needs a complete constituent balance from acquired source material through intermediates to usable precursor(s), coproducts, residuals and unprocessed remainder.

**Not yet an equation:** no approved source species, products, reaction stoichiometry, recovery fraction, R-pool mapping, ATP effect or kinetic law. N/P/S are not interchangeable.

### D6 — mvs.functional_material.biosynthesis v1

The target-specific synthesis boundary is specified: debit all declared compatible precursor/co-substrate/cofactor inputs and ATP where declared; credit target functional material and all coproducts/residuals.

**Not yet a complete equation:** target recipes, precursor ratios, exact chemical species, carrier states, coefficients, ATP costs/yields and kinetics remain open. Category-level examples such as R2→R3 or R4→R5 are not complete chemical equations.

### D7 — mvs.functional_structure.assembly_construction v1

Assembly transfers already synthesized compatible material from free pools into structure-owned composition, plus organization/condition changes. No matter is created.

**Not yet a complete equation:** target composition, ratios, spatial/assembly constraints, ATP effect, rate/capacity and incomplete-assembly rules remain open. Material cannot remain simultaneously in free pools and structure composition.

### D8 — maintenance/repair/replacement/turnover ProcessDefinition

D8 owns no direct material or ATP equation. It coordinates underlying D1–D7 and approved supporting atomic operations; each operation commits its own effect vector.

**Not yet closed:** target-specific operation graph and route equations for membrane, PG and machinery maintenance, recovery fractions, residuals and energy effects.

### D9 — copying/inheritance/offspring establishment ProcessDefinition

D9 owns no direct material or ATP equation. It coordinates information copying, carrier/material synthesis, allocation and establishment operations. Information payload and physical R10 carrier remain separate.

**Not yet closed:** copy chemistry/fidelity/variation, material and energy coefficients, parent/offspring allocation, candidate establishment and failure disposition.

### D10 — conditional net growth ProcessDefinition

D10 owns no direct material or ATP equation. It coordinates acquisition, processing, synthesis and assembly operations; growth is net structural addition after losses, not repair or reproduction.

**Not yet closed:** target-specific biomass composition, required additions, structural loss accounting, quantitative net-growth criterion and associated operation equations.

## 4. Transaction mathematics is not reaction chemistry

A Transaction/Commit records the complete successful effect of one OperationRequest. It pins the exact definition version, request/evaluation lineage, participating owners, state basis, resulting state and event evidence. All linked debits, credits and state changes commit atomically or none do.

This provides correct bookkeeping and commit semantics. It does not supply missing biochemical equations. Atomicity can guarantee that glucose debit, lactate credit and ATP credit happen together; it cannot determine whether a coefficient is biologically correct or whether a transporter rate is plausible.

The Rust foundation does not yet implement the biological transaction engine, evaluator, typed effect matrix, atomic multi-owner commit or kinetic execution. These equations are specification-level, not executed runtime behavior.

## 5. Correct equation granularity

The simulator does not need an atomistic reaction list or one simulated entity per protein. It needs the lowest abstraction that preserves meaningful behavior and conservation:

- Aggregate stoichiometric/state-change equations for each configured operation.
- Element/constituent conservation for chemically defined material and composition-bearing aggregates.
- Explicit ATP and typed cofactor/carrier effects, without treating UTP, NAD(P)(H), PEP, PMF or acetyl-CoA as ATP.
- A rate/capacity function for each enabled operation, using only variables that materially control it.
- Condition and capability constraints.
- Atomic transaction effect sets and reproducible numerical integration.

This allows one aggregate D2 fermentation transaction rather than separately simulating every glycolytic enzyme and intermediate, unless a particular intermediate is necessary to preserve a meaningful dependency or evolutionary route.

## 6. Next balanced closure work

1. Complete the definition-level matrix: extract each existing D1–D10 card's declared inputs, outputs, state effects, dependencies, energy and unresolved fields. Do not invent missing chemistry.
2. Close the initial energy/carbon route: D1 gradient/capacity boundary; D2 approved aggregate net equation and ATP result; D3 lactate export/retention and pH boundary; reconcile glucose carbon and shared precursor/cofactor demands.
3. Close precursor and structural equations in parallel: finite D4 source candidates; D5 N/P/S processing routes; D6 PG/membrane/machinery target synthesis; D7 aggregate assembly and structure ownership; D8 first maintenance route.
4. Specify rate laws only after each operation's physical boundary and state variables are stable. Choose the simplest scientifically valid law at the required abstraction; calibrate and validate it. Do not assign arbitrary constants to make the simulator run.
5. Map approved effect vectors to the existing AUD-089 transaction schema and Rust owners. One shared engine; no parallel reaction or transaction architecture.

## 7. Acceptance gate

A definition is quantitatively executable only when it has:
- exact versioned input/output/state-effect semantics;
- compatible quantity bases and units;
- constituent/material balance where applicable;
- explicit ATP and typed cofactor/carrier disposition;
- capability, machinery, condition and spatial prerequisites;
- a valid rate/capacity rule and time basis;
- bounded evaluation and conflict arbitration;
- atomic AUD-089 commit and idempotent retry behavior;
- tests for conservation, boundary cases, rejection and numerical stability.

**Conclusion:** transaction/accounting equations are established as a general framework; D1 and D3 have explicit transfer equations; D2 has an approved aggregate homolactic stoichiometry and +2 abstract ATP yield. D4–D10 lack complete definition-specific equations, and D1–D3 lack executable kinetic closure. The full initial-profile reaction/transaction equation set is **PARTIALLY DEFINED, NOT EXECUTABLE OR COMPLETE**.
