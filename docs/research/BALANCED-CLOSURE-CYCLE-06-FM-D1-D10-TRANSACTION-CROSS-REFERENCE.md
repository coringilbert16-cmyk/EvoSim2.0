# Balanced Closure Cycle 6 — FM / D1–D10 / Transaction Cross-Reference

**Record:** BCC6-FM-D1-D10-XREF-01  
**Date:** 2026-12-04  
**Status:** Architecture cross-reference and dependency audit; not a new biological approval, complete biochemical route, executable operation set, runtime implementation, test pass or M1 viability claim.  
**Authority:** AUD-078–089, AUD-090, AUD-112, AUD-117–130; BCC4-D1-D10-MATRIX-01; BCC6-M1-DEMAND-CONTINUITY-01; BCC6-M1-MACHINERY-CONTRACT-01.

## 1. Purpose

This matrix connects three architectural views that must remain distinct:

1. **FM-01–FM-13 functional-machinery classes:** what biological capabilities the organism must possess, and what those capabilities depend on.
2. **D1–D10 transformation architecture:** how the simulator classifies state-changing operations and coordinates multi-operation processes.
3. **Seven D1–D7 operation/transaction categories:** the functional classes of state-changing work performed by underlying operations.

AUD-089 supplies the transactional integrity contract across those operations: immutable requests, non-mutating evaluation, consistent owner validation, atomic commit, explicit failure handling, idempotent retry and reconciliation.

This is a cross-reference, not a claim that every FM class has a closed route. A dependency marked as required still needs a compatible realizer, typed inputs/outputs, constituent and energy accounting, capacity/condition bounds, owner effects and executed acceptance tests before it is executable.

## 2. Terminology and non-equivalence

| Term | Answers | Does not mean |
|---|---|---|
| FM capability class | What must the organism be able to do? | A gene, protein, individual molecule, or executable transaction |
| D1–D7 category | What functional kind of state transformation is being performed? | A separate engine, a single fixed reaction, or a specific transaction instance |
| D8–D10 coordinator | Which multi-operation process is being coordinated? | Direct ownership of material or ATP effects |
| Atomic operation | What specific, typed state change is requested and evaluated? | A whole biological process |
| Transaction/commit record | Which validated state change actually committed? | A capability or a process definition |
| AUD-089 | How is a state change validated, committed and safely retried? | A biological pathway or additional material transformation category |

**Naming rule:** “The seven transaction categories” is acceptable shorthand for the seven D1–D7 functional operation categories. More precise wording is **“the seven D1–D7 operation/transaction categories.”** They are not seven atomic transactions and do not form a separate engine alongside D1–D7.

D8–D10 coordinate operations. Their process definitions/executions do not acquire independent material or ATP ownership. The underlying operations remain the owners of their declared effects.

## 3. D1–D10 functional architecture reference

| Category | Functional responsibility | Accounting boundary |
|---|---|---|
| D1 | Acquisition/release interface operations | Explicit environmental or compartment source debit and destination credit; no unbalanced appearance/disappearance |
| D2 | Breakdown and conversion operations | Typed inputs, outputs, coproducts and residuals; constituent conservation and declared energy effects |
| D3 | Energy-transformation operations | ATP and any typed non-ATP carrier/cofactor effects; no implicit energy creation |
| D4 | Material-acquisition operations | Acquired-material inventory ownership and source debit/destination credit |
| D5 | Material-processing operations | Processing of owned constituents; unusable residuals remain accounted |
| D6 | Functional-material synthesis operations | Synthesis of typed functional materials from supported inputs with complete balance and energy/cofactor effects |
| D7 | Structural assembly/construction operations | Transfer of compatible material into structure-owned composition; no duplicate free-inventory ownership |
| D8 | Maintenance/process coordination | Coordinates maintenance operations; underlying operations own all material/ATP effects |
| D9 | Information-replication coordination | Coordinates replication-related operations; not required for the approved M1 baseline |
| D10 | Growth/expansion coordination | Coordinates growth-related operations; not required for the approved M1 baseline |

D1 and D4 are related but not interchangeable: D1 describes the acquisition/release transformation interface, while D4 is the material-acquisition category within the transaction architecture. Likewise, D2 describes breakdown/conversion and D5 describes material processing in the material-lifecycle architecture; a concrete operation must be assigned according to its actual state transition and ownership boundary, not duplicated merely because both descriptions sound relevant.

D3 owns declared energy transformation effects. ATP remains the single abstract spendable energy reserve; UTP/GTP/CTP, NAD(P)(H), PEP, acetyl-CoA, ACP and undecaprenyl carrier remain distinct typed states, not interchangeable ATP.

## 4. FM-to-D cross-reference

Legend:
- **P** = primary required dependency for the capability as defined.
- **S** = supporting/conditional dependency, required only for the selected realization or enabled route.
- **—** = no baseline dependency established by this contract.
- D8 is a coordinator, not an operation that independently owns material or ATP.

| FM class | Functional capability | Primary D categories | Supporting / conditional categories | M1 interpretation and open boundary |
|---|---|---|---|---|
| FM-01 | Selective cell boundary and passive exchange | D1 | D3 only for separately modeled active transport; D7 for membrane construction/renewal | Passive water/solute exchange is not automatically ATP-driven. Active pumps and membrane renewal are distinct operations. |
| FM-02 | Glucose acquisition | D1, D4 | D3 if selected transporter has an energy-coupled effect | Environmental glucose debit and acquired-material credit must be explicit; transport energetics remain route-specific. |
| FM-03 | Homolactic carbon and ATP metabolism | D2, D3 | D5 for any separately represented precursor processing; D6 for downstream functional-material synthesis | Carbon conversion and net ATP production are coupled but separately typed effects. Approved +2 ATP net boundary is applied once, not duplicated. |
| FM-04 | Lactate disposition and local acid/base tolerance | D1, D2 | D3 for active transport or energy-coupled pH regulation; D6 for synthesized buffering/compatible solutes | Lactate export/retention and pH effects need explicit routes and capacities; no free acid disposal. |
| FM-05 | Defined-source acquisition interfaces | D1, D4 | D3 for energy-coupled uptake; D5 for subsequent processing | N/P/S/amino-acid and other defined sources require source debit, destination credit, provenance and route-specific uptake effects. |
| FM-06 | Constituent processing and precursor interconversion | D2, D5 | D3 for energy effects; D6 when processing culminates in synthesis of a functional material | T0 composite constituents are not automatically usable. Unsupported fractions remain owned and accounted. |
| FM-07 | Amino-acid supply and allocation | D2, D5, D6 | D3 for ATP/cofactor effects; D4 for external amino-acid acquisition; D1 for transport interface | Selective hybrid source policy. D-amino-acid stereochemistry and D-Asp bridge supply require explicit conversion/source routes. |
| FM-08 | PG precursor, carrier and sacculus lifecycle | D2, D5, D6, D7 | D3 for ATP/cofactor effects; D4 for external precursors; D1 for transport/translocation interfaces; D8 for maintenance coordination | Requires precursor formation, lipid-carrier state transitions/recycling, assembly, remodeling and repair. AslA D-Asp bridge ligation is ATP-dependent. |
| FM-09 | Membrane lipid synthesis, assembly and renewal | D2, D5, D6, D7 | D3 for ATP/cofactor effects; D4 for external precursors; D1 for membrane insertion/exchange interfaces; D8 for maintenance coordination | Lipid synthesis and membrane assembly are distinct from PG. Structure-owned material cannot also remain in free inventory. |
| FM-10 | Nucleotide and typed cofactor supply/regeneration | D2, D5, D6 | D3 for energy/redox carrier transformations; D4 for external source acquisition | ATP is not a proxy for nucleotide triphosphates or redox/cofactor pools. Each typed pool needs its own balance and regeneration route. |
| FM-11 | Information expression and functional-machinery renewal | D2, D5, D6 | D3 for energy/cofactor effects; D4 for external precursors; D7 where products are assembled into structures; D8 to coordinate maintenance | Aggregate expression/renewal is sufficient; no individual protein simulation. T0 may be seeded, but post-T0 renewal must use ordinary operations. |
| FM-12 | Ion, pH and osmotic homeostasis | D1, D2 | D3 for active ion pumping; D5/D6 for compatible-solute processing/synthesis; D7 for envelope structures; D8 for maintenance coordination | Passive water flux has zero direct ATP effect; active solute regulation is separate. Turgor/PG mechanics must not be hidden in water accounting. |
| FM-13 | Maintenance coordination and transactional execution | D8 | D1–D7 as required by the coordinated maintenance route; D3 only where underlying operations declare energy effects | D8 coordinates a complete maintenance process. AUD-089 validates/commits the underlying operations; FM-13 does not own material or ATP directly. |

## 5. M1 minimum operation coverage

The approved M1 founder does not need every D category active in every process. It needs a coherent, finite, executable subset that closes the selected baseline phenotype and at least one complete D8 maintenance route.

| M1 requirement | Minimum category coverage | Must not be inferred |
|---|---|---|
| Water and passive membrane exchange | D1 | Passive exchange does not imply zero total physical energy transfer in every possible mechanics model; it means zero direct ATP debit for the approved passive water operation |
| Glucose uptake | D1/D4 | Uptake is not automatically passive or energetically free |
| Homolactic fermentation | D2/D3 | No second ATP credit may be added through precursor branches |
| Lactate disposition | D1/D2 | Export alone does not prove pH tolerance or unlimited capacity |
| Defined nutrient acquisition | D1/D4 | Environmental presence does not establish uptake or intracellular usability |
| Composite constituent processing | D2/D5 | Total composite mass is not all usable material |
| Amino-acid and precursor synthesis | D2/D5/D6 | No unsupported route or stereochemical conversion may be assumed |
| PG and membrane construction/renewal | D5/D6/D7, with required D1/D2/D3 support | R8 is not automatically PG; PG and membrane are distinct structures |
| Nucleotide/cofactor regeneration | D2/D3/D5/D6 | ATP cannot stand in for all nucleotide/cofactor pools |
| Machinery renewal | D2/D3/D5/D6, with D8 coordination | Seeded T0 machinery does not establish post-T0 renewal |
| Maintenance process | D8 coordinating the above operations | D8 is not a hidden all-purpose reaction or inventory owner |

D9 replication and D10 growth remain outside the minimum M1 closure gate. Their exclusion from the founder baseline is not a permanent evolutionary prohibition; future heritable capabilities may add them through ordinary, versioned operations and process definitions.

## 6. AUD-089 applies across every category

Every concrete operation, regardless of D category, must follow the same transaction-integrity rules:

1. An immutable semantic request identifies the intended operation and relevant definition version.
2. Evaluation reads a consistent snapshot and does not mutate authoritative state or reserve/debit inventory.
3. Every affected owner validates its part against that same snapshot.
4. Commit is atomic across all affected domains.
5. Failure leaves no partial material, ATP, structure, occupancy or lifecycle effects.
6. Retries are idempotent; duplicate requests cannot duplicate effects.
7. Indeterminate outcomes are reconciled before retry or further mutation.
8. The committed transaction record captures the successful authoritative state change and provenance.

The process coordinator (D8–D10) may create/manage process execution state, but this does not transfer ownership of operation effects to the coordinator. Operation definitions and versions remain distinct from requests, attempts and successful commit records.

## 7. Design rules and audit findings

- **No triple-counting:** an FM class is not an extra operation, and a D category is not an extra material pool or engine.
- **No category-only execution:** assigning an FM class to D2/D5/D6 does not close its chemistry, typed inputs/outputs, energy effects, capacities or tests.
- **No hidden ownership:** D4 acquired material, D5 processed constituents, D6 synthesized functional material and D7 structure-owned composition must remain traceable without duplicate ownership.
- **No hidden energy:** D3 effects must be explicit; ATP and non-ATP carriers remain typed and distinct.
- **No coordinator side effects:** D8–D10 coordinate; underlying operations own direct state changes.
- **No M1 overreach:** D9 and D10 are not required for M1, but remain potential later capabilities.
- **No molecular over-resolution:** FM classes and operation definitions may use aggregate/coarse-grained representations where conservation, causality, capacity and evolutionary mutability are preserved.
- **No false closure:** a cross-reference is a dependency map, not an executed vertical slice or viability proof.

## 8. Next balanced closure work

Use this matrix to advance the next cycle across connected workstreams rather than completing one subsystem in isolation:

- Close one representative D1/D4 source-acquisition route and one D5/D6 processing/synthesis route with exact typed ownership and energy/cofactor effects.
- Close a minimal PG precursor/carrier/assembly/repair vertical slice, including the approved D-amino-acid and D-Asp bridge requirements.
- Close a minimal membrane lipid synthesis/insertion/renewal slice in parallel.
- Bound the D1–D3 glucose-to-lactate/ATP route and lactate/pH operating envelope without double-counting ATP.
- Define a D8-coordinated maintenance trace that renews at least one essential FM class after T0 under AUD-089.
- Derive aggregate demand and finite T0/environment quantities only after the selected realizers and their dependencies are closed.
- Convert the specified acceptance cases into executable tests; do not report them as passing until they have actually run.

**No runtime implementation, executed tests, fully closed D8 maintenance route or M1 viability is claimed by this record.**
