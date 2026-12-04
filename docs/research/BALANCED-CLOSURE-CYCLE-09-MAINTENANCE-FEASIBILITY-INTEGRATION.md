# Balanced Closure Cycle 9 — Source, Precursor, and Maintenance Feasibility Integration

**Date:** 2026-12-04  
**Status:** Functional integration audit completed; source inventory and quantitative closure remain open. No new biological route or quantity approved. M1 viability remains unproven.

## Governing constraints

Apply the approved coarse-graining rule: research may be chemically detailed, but runtime state remains the minimum aggregate typed material, constituent, energy, ownership, and functional-capacity state needed to preserve biological behavior. Do not invent coefficients, quantities, ATP costs, zero-cost effects, or pathway shortcuts. D4 acquires finite local material; D5 creates only declared compatible usable pools; D6 performs synthesis; D7 assembles/incorporates products; D8 coordinates but supplies nothing. ATP is separate from R1–R10.

## 1. Environmental inventory reconciliation

The provisional dissolved recipe and approved biological source directions are not yet a reconciled usable-source inventory.

| Requirement | Approved source direction | What the provisional recipe contains | Finding |
|---|---|---|---|
| R2 amino-acid building blocks | Finite chemically defined abiotic amino-acid set sufficient for founder machinery and PG reference | The listed dissolved analytical recipe does not instantiate that amino-acid set | Missing from the specified source inventory; exact membership and loading remain open |
| Nitrogen constituent supply | Staged glutamine/glutamate candidate inputs; ammonium plus GS/GOGAT remains an evolvable alternative | Ammonium-N and nitrate-N | Not equivalent to the approved primary candidate inputs. Their presence does not close uptake, assimilation, D5 outputs, or usable N supply |
| Phosphorus | Orthophosphate primary source | Orthophosphate-P | Source class is aligned; accessibility, D4 uptake, D5 usable output, loading, and sufficiency remain open |
| Reduced sulfur | Cysteine primary source; alternatives remain evolvable | Sulfate | Sulfate is not cysteine and does not establish sulfate assimilation. Approved primary source is not instantiated |
| Carbon for biomass and renewal | Finite carbon-bearing source with explicit allocation between fermentation and biosynthesis | Glucose/R6 is present in the environmental strategy; detailed precursor allocation is open | Glucose cannot be counted simultaneously as fermented substrate and biosynthetic carbon. D5 must expose an explicit partition and conserved outputs |

**Reconciliation decision:** preserve the approved source strategies and mark the provisional environmental inventory as incomplete relative to them. Do not infer that glutamine/glutamate, cysteine, or the defined amino-acid set are present. Do not silently promote ammonium/nitrate or sulfate into primary assimilated sources. The project must later choose and approve a finite inventory integration: add the approved candidate source pools to the configured environment, or separately approve a changed source strategy with its complete assimilation route. No concentrations or quantities are assigned in this cycle.

Dissolved presence is not organism usability. Every source still requires local availability, compatible acquisition/transport, D4 ownership transfer, and any required D5 processing.

## 2. Minimum aggregate constituent requirements

These are constituent *classes* for conservation and compatibility, not molecular recipes or fixed stoichiometric vectors. The actual configured vectors and amounts remain to be evidenced.

### R9 — information-material precursor pool

Minimum functional constituent basis for a conventional phosphate-bearing information-material precursor is:
- carbon-bearing material;
- nitrogen-bearing material;
- phosphorus-bearing material;
- oxygen- and hydrogen-bearing material as part of the compatible chemical material basis.

Sulfur is not established as a universal R9 requirement. Do not add it by default. The R9 pool must carry an aggregate constituent vector and compatibility class; D5 outputs only material meeting the configured R9 input contract. R9 is physical precursor material, not the opaque heritable payload itself. R9-to-R10 material conversion and heritable-state copying remain distinct operations with their own material, carrier, and energy accounting.

This is a functional minimum for the selected phosphate-bearing information-material representation, not approval of nucleotide-level simulation, a specific nucleotide recipe, or a specific pathway.

### R4/R5 — membrane precursor and lipid material

Use a configurable aggregate membrane-material requirement rather than a universal lipid recipe:
- carbon-bearing scaffold and hydrophobic material;
- compatible oxygen-/hydrogen-bearing material;
- a compatible polar/headgroup constituent class;
- phosphorus where the configured membrane material is phospholipid-based.

Do not make phosphorus universal to every possible membrane chemistry; retain compatible alternative membrane chemotypes as evolvable configurations. Nitrogen or sulfur is required only where the selected headgroup chemistry or associated protein composition requires it; it is not a blanket requirement for all lipid material. Membrane-associated R3 protein has its own R3 constituent demand and must not be counted again in the membrane lipid pool.

D5 must output typed compatible precursor pools for the selected membrane chemistry. D6 makes aggregate lipid-functional material; D7 incorporates it into the membrane. The existing provisional membrane mass anchor is not a constituent recipe, a D5 route, or proof of supply.

### Cross-system constituent accounting

- R2/R3 machinery: amino-acid and other declared co-input constituent vectors; do not assume R2 alone supplies every constituent.
- PG/R8: approved reference chemotype and its stereochemical precursor constraints remain; PG demand shares the same finite R2 and constituent inventory.
- R9: separately typed information-material precursor demand.
- R4/R5: separately typed membrane precursor and lipid demand.
- Shared elemental/constituent inventories are conserved across all targets. A constituent allocated to one target is unavailable to another unless a declared transformation releases and returns it to a usable pool.

## 3. D5-to-D6 handoff contract

D5 is closed at the interface level only when each output is represented as a typed usable pool with:
1. compatible target class (R2, R9, membrane precursor, or another explicitly configured class);
2. aggregate constituent vector and amount;
3. source ownership/provenance and finite-inventory debit;
4. any required cofactor, redox, and energy effects;
5. coproduct and residual outputs with ownership;
6. conversion limitations, capacity/condition dependency, and failure behavior.

D6 may consume only compatible D5 outputs plus explicitly declared co-inputs. It must debit all consumed pools, debit ATP/other energy carriers where required, and create target material plus accounted coproducts/residuals. D7 transfers synthesized material into the target structure's ownership without duplicating it in free pools.

This closes the *shape of the handoff*, not any missing biochemical route. In particular:
- amino-acid source material is not automatically R2 unless compatible and processed as required;
- ammonium, nitrate, sulfate, and orthophosphate are not automatically usable N/P/S contributions;
- environmental glucose is not directly R3, R4/R5, R8, or R9;
- a D5 output cannot be allocated to both machinery and membrane/PG/R9;
- unknown conversion, redox, coproduct, or ATP effects remain unresolved rather than zero.

## 4. Shared precursor and ATP demand reconciliation

The following targets compete for shared finite inputs and energy:

| Renewal workload | Shared material demand | Additional constraints |
|---|---|---|
| PG repair/renewal | R2-compatible amino-acid precursors, including approved chemotype-specific stereochemical/bridge precursor needs; other declared constituents | Aggregate carrier-equivalent states; ATP-dependent AslA bridge ligation; assembly/repair energy and coproduct accounting |
| Membrane renewal | Carbon-bearing and chemistry-compatible R4/R5 precursor pools; phosphorus for phospholipid configuration; any configured headgroup constituents | Lipid synthesis redox/ATP requirements; membrane-associated R3 counted once; incorporation and turnover |
| Essential machinery renewal | R2 plus declared carbon and other co-inputs for D6 R3 synthesis; target-specific D7 assembly inputs | Functional target composition, capacity, damage/turnover, and synthesis/assembly energy |

The three workloads must be evaluated against one common finite ledger, not three independent sufficiency calculations. Shared inputs are partitioned once. ATP generated by fermentation is credited only through the configured transformation and must be reduced by every synthesis, ligation, transport/coupling, maintenance, and other declared energy cost. Do not treat substrate as ATP, infer ATP from source presence, or assume an unknown cost is zero.

A complete common budget requires at least:
- initial finite source pools and accessible local fractions;
- D4 acquisition and D5 usable yields for each constituent class;
- constituent vectors and amounts consumed/produced by each target operation;
- ATP and redox input/output/dissipation for each operation;
- coproduct/residual disposition and any explicit recycling yields;
- maintenance/turnover/repair workload over the chosen viability interval;
- operation capacities, sequencing/competition, and failure behavior.

None of the missing numerical values are supplied by this cycle.

## 5. One post-T0 maintenance-cycle feasibility test

### Required cycle

Starting from an ordinary post-T0 state (not a founder-only exception), demonstrate all of the following in one shared finite-resource run:

1. Acquire environmental sources through D4 and transfer them into organism-owned acquired inventory.
2. Process compatible sources through D5 into the typed R2, R9, membrane-precursor, and other required usable pools.
3. Generate usable ATP through the configured energy transformation and account for substrate partition, ATP gains, consumption, and dissipation.
4. Complete at least one defined PG maintenance/repair workload using compatible material and aggregate carrier accounting.
5. Complete at least one defined membrane renewal/repair workload using compatible material and accounted energy/redox.
6. Complete renewal/assembly of at least one essential functioning machinery class through D6/D7, preserving functional-realizer ownership and condition.
7. Preserve R10 integrity through the appropriate information-maintenance operation, with R9 and any carrier/material requirements accounted separately from general R3 production.
8. Commit all effects atomically; show no negative pools, duplicated constituents, free material/ATP, hidden replenishment, or silent zero-cost operations.
9. Demonstrate that after the cycle the organism remains capable of continuing ordinary operation, or explicitly record which capability is lost and why.

### Feasibility result

**Not yet demonstrably feasible; not demonstrated infeasible.** The dependency structure is conceptually compatible, but the test cannot be numerically or executably closed because:
- the configured environment omits the approved candidate amino-acid, glutamine/glutamate, and cysteine source pools;
- source-to-D4/D5 usable-output mappings are incomplete;
- R9 and membrane precursor constituent vectors are now constrained at aggregate class level but have no approved configured amounts or complete source mappings;
- D6/D7 target composition, co-inputs, yields, coproducts, and energy/redox costs are incomplete;
- PG, membrane, and machinery renewal demands have not been placed on one calibrated shared material/ATP budget;
- turnover/repair workload, capacities, viability interval, and executable atomic ledgers are not yet established.

The result is a clear closure gap, not permission to guess values. No route, source concentration, constituent quantity, ATP coefficient, or viability claim is approved here.

## 6. Balanced next closure actions

1. Present an explicit environmental-inventory integration decision for the missing approved amino-acid, glutamine/glutamate, and cysteine sources; preserve ammonium/nitrate and sulfate as present analytical species without claiming assimilation.
2. Define the configured aggregate constituent-vector schema and compatibility classes for R2, R9, membrane precursor, R3, and PG precursor demands.
3. Map each existing finite source through D4/D5 to the typed outputs it can actually supply, including residuals and failure conditions.
4. Build one shared constituent and ATP demand ledger for PG, membrane, and essential machinery renewal, leaving unsupported coefficients unresolved.
5. Translate the maintenance-cycle test into executable acceptance criteria and only then calibrate evidence-backed quantities and run it.

## Evidence status

| Evidence level | Cycle 9 status |
|---|---|
| Functional specification | Partially integrated; D5/D6 interface and aggregate constituent classes clarified |
| Source/dependency closure | Open; environment and source strategies are not reconciled |
| Quantitative material/energy closure | Open; no approved new quantities or coefficients |
| Implementation | Not established by this cycle |
| Tests executed/passed | Not established by this cycle |
| M1 viability demonstrated | No |

**Explicit non-claims:** This cycle does not approve new source routes or quantities, complete any pathway, prove one maintenance cycle feasible, implement transactions, execute tests, or demonstrate M1 viability.
