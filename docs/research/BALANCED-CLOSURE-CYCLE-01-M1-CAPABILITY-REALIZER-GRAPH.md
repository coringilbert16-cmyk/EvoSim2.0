# Balanced Closure Cycle 1 — Minimum M1 Capability-to-Realizer Graph

**Record:** BCC1-M1-GRAPH-01  
**Date:** 2026-12-04  
**Status:** Functional dependency graph and candidate realizer classes; not a selected molecular inventory, route-closure approval, implementation, test or viability result.  
**Authority:** Approved viability framework; AUD-089, AUD-105–112, AUD-117–130; BCC1-WP-01; BCC1-M1-CAP-01.

## 1. Purpose and graph semantics

This graph identifies the minimum functional capability classes required by the selected M1 founder profile and connects them to plausible coarse-grained physical realizer classes, founder-seeded state, post-t0 continuity, material/energy, structure, information, spatial and transaction dependencies.

It is one integrated graph, not seven independent subsystem designs. Edges are typed:

- **REALIZED-BY:** capability requires one or more physical realizer classes.
- **REQUIRES:** a prerequisite capability, state or condition.
- **USES / PRODUCES:** material or energy flow; no quantity is implied unless already approved.
- **LOCATED-IN / ACCESSES:** coarse spatial and ownership relation.
- **MAINTAINED-BY:** post-t0 continuity operation or capability.
- **EXPRESSED-FROM:** functional machinery availability depends on information expression/regulation where relevant.
- **VALIDATED-BY:** discriminating acceptance evidence.

A realizer class is a functional category, not an enzyme, gene, molecule-level model or selected natural pathway. Alternatives remain alternatives until their whole dependency and accounting path is assessed. A capability is available only when a compatible realizer is present, functional, sufficiently resourced and within its operating conditions.

## 2. Seven essential-function graph

| Essential function | Minimum capability classes | Candidate realizer classes (not selected) | Founder t0 seed boundary | Post-t0 continuity / operation interface | Principal unresolved dependencies |
|---|---|---|---|---|---|
| Boundary and internal organization | Selective compartment boundary; controlled material/water permeability; internal aqueous organization; envelope mechanical support | Cytoplasmic membrane with selective transport realizers; external PG sacculus; coarse internal organization state | Complete membrane, PG, internal organization and functional permeability/mechanical state may be seeded | D1/D4 acquisition and D3 export as enabled; passive R1 exchange; D8-coordinated maintenance with explicit D6/D7 supply, repair/replacement/loss operations | Membrane composition/source/assembly; PG precursor route; permeability and water-potential law; damage triggers; turgor/volume/wall mechanics; maintenance energy |
| Material acquisition and regulation | Local substrate uptake; source-specific acquisition; selective export; uptake/regulatory control | Passive or facilitated membrane transport class for selected glucose route; source-specific transporter or exchange classes for any additional enabled solute; regulatory control class | Functional transport realizers, local substrate inventory and initial usable pools may be seeded | D1 glucose transfer; D4 whole-source acquisition for other required sources; D3 export where enabled; regulation of access and capacity | Glucose gradient/activity, transport mechanism and kinetics; environmental source species/accessibility; N/P/S routes; D3 coupling; local patch access and capacities |
| Energy capture and utilization | Convert usable substrate to spendable ATP; allocate ATP to required work; maintain a finite ATP reserve | Homolactic fermentation machinery class; ATP-generating conversion class; ATP-consuming work interfaces and reserve state | Functional fermentation machinery and finite ATP reserve may be seeded | D2 glucose-equivalent conversion with approved +2 abstract ATP/glucose-equivalent; all other ATP costs/yields explicit per operation; one authoritative ATP ledger | First-operation feasibility and reserve floor; D2 co-inputs/capacity; machinery upkeep; route-specific costs for D4–D8; no silent zero or shadow energy pool |
| Metabolic transformation | Transform acquired substrate into usable products and energy; process other sources only where essential | Homolactic conversion pathway class; typed substrate-processing and precursor-processing classes only where selected routes require them | Functional metabolic machinery, required cofactors/intermediates and initial substrate may be seeded | D2 atomic conversion; D5 processing and D6 synthesis for required non-glucose materials; D3 product export if enabled | Full abstract reaction accounting; essential co-inputs; coproduct/residual handling; source-to-precursor routes; D5/D6 energy and machinery |
| Structural integrity | Maintain functional membrane, PG and essential internal machinery/assemblies; distinguish repair, replacement, remodeling, dismantling and loss | Membrane assembly/insertion class; PG precursor synthesis/loading/polymerization/cross-linking/recycling classes; general assembly and structure-condition classes | Complete functioning membrane, PG and essential machinery may be seeded | D8 orchestration; D5/D6 supply; D7 target-specific assembly; explicit repair/replacement/remodeling and distinct loss/deconstruction operations | No post-t0 self-maintenance route closed; PG and membrane operation granularity; source/precursor closure; carrier states; energy; damage/repair criteria; residual/recovery disposition |
| Information integrity and expression | Retain finite heritable instructions; express/regulate required machinery; preserve genotype/configuration vs expressed phenotype distinction | Physical information-bearing carrier; information-reading/translation machinery class; regulatory/expression control class; already expressed functional machinery | Heritable payload, carrier, expression machinery and required expressed machinery may be seeded | Continue expression/regulation; replace machinery through ordinary material/energy/synthesis/assembly routes; copying remains M2 | Minimum expression realizer set and dependency order; material/energy inputs for replacement; genotype-to-capability mapping; information/carrier maintenance and loss rules |
| Damage control and renewal | Detect/represent condition changes; prevent or limit damage; repair/replace/turn over structures; account loss and recovery separately | Condition/sensing class where needed; protective/repair/remodeling machinery classes; degradation and controlled deconstruction classes | Initially intact structures and functional protection/handling classes may be seeded | D8 coordinates; causal loss_degradation; explicit deconstruction_recovery only for deliberate dismantling; D5/D6/D7 support replacement | Damage model/triggers; repair feasibility; target-specific materials/energy; recovered vs residual disposition; machinery dependencies; no universal recovery assumption |

## 3. Shared realizer clusters and dependency edges

### A. Boundary–transport–water cluster
- Selective membrane boundary is required by glucose uptake, product export and organism/environment water exchange.
- External PG is a mechanical support structure, not a second membrane and not R8.
- D1 transfer does not convert glucose; D2 conversion is separate. D3 export is separate and its coupling remains unresolved.
- Passive water exchange uses organism-owned R1 and local patch environmental water under the approved atomic contract. It is ATP-neutral directly; any separately represented mechanical/turgor work must be accounted elsewhere.
- The membrane and PG must be represented as aggregate structures with functional properties, not molecular coordinates.
- Unclosed: permeability/flux law, cell volume/turgor, PG mechanics, damage and repair.

### B. Substrate–fermentation–ATP cluster
- Local environmental glucose → D1 → organism R6 glucose-equivalent → D2 → lactate-equivalent product plus ATP.
- Approved abstract yield: +2 ATP per glucose-equivalent reacted. D1 is ATP-neutral. D3 is a separate optional export operation.
- Fermentation machinery and initial ATP reserve may be founder-seeded, but all post-t0 substrate conversion and ATP changes require ordinary atomic transactions.
- Unclosed: transporter realizer and gradient, D2 co-inputs/capacity, substrate inventory, initial ATP amount/floor, first-operation and maintenance feasibility.

### C. Structure supply–assembly–renewal cluster
- Environmental source → D4 acquired-material inventory → D5 compatible typed intermediates → D6 target functional material → D7 structure-owned incorporation.
- D8 coordinates lifecycle; it does not own material or energy ledgers and does not directly mutate structure composition.
- Membrane, PG and essential machinery use distinct target definitions and compatible material requirements. PG-specific assembly is not interchangeable with R8 support-layer assembly.
- Carrier inventories (including undecaprenyl carrier states) are mutually exclusive partitions of a conserved carrier-equivalent inventory; cargo is separate.
- Unclosed: source routes, precursor recipes, exact operation decomposition, D6/D7 energy, assembly machinery and repair criteria.

### D. Information–expression–machinery cluster
- Founder payload and physical carrier are separate authoritative objects/quantities.
- Capability availability is derived from realizer presence, condition, prerequisites, expression and environment; it is not a free-standing boolean or material stock.
- The founder may start with already expressed machinery. Replacement after t0 must use ordinary source, synthesis, assembly and energy paths.
- M1 requires retention and expression of the information needed for essential functions; reproductive template copying and destination-carrier allocation remain M2.
- Unclosed: minimum expression machinery class/dependency graph and replacement route.

### E. Spatial–ownership–execution cluster
- Environment owns finite patch-local material; organism owns its internal inventories, structures, information and ATP.
- Horizontal world topology is finite pointy-top axial-hex with six edge-sharing neighbors and no wraparound; local access follows the explicit organism footprint. No automatic pooling.
- Uniform patch depth is established; 3D is represented by stacked patches. Vertical inter-layer adjacency/transport and footprint-to-layer mapping remain open and must not be inferred from horizontal adjacency.
- Only coarse organism position, heading, footprint and required patch relations are needed; no intracellular molecular coordinates.
- Every post-t0 state effect is an operation request evaluated against authoritative state and committed atomically under AUD-089.

## 4. Bootstrap and continuity classification

| Realizer/capability group | Founder-seed eligible? | Must operate after t0 for M1? | M1 status |
|---|---|---|---|
| Membrane, PG, internal organization | Yes, fully formed | Boundary function and condition must persist; repair/renewal route required if damage/loss occurs within declared operating horizon | Seed allowed; continuity route open |
| Glucose transport and fermentation machinery | Yes | Substrate uptake and D2 conversion if ongoing energy supply is required | Abstract D1/D2 interfaces; realizer and feasibility open |
| ATP reserve and ATP allocation | Yes, finite | Required work debits and D2 credits must be committed to one ledger | Initial amount/floor and most costs open |
| Essential metabolic/precursor machinery | Yes | Required transformations and replacement if loss occurs | Functional classes open; source/energy closure open |
| Information payload, carrier, expression machinery | Yes | Essential information must remain retained and expressed; replacement route required for sustained operation | Functional abstraction established; minimum realizer/continuity open |
| Structure maintenance and damage control | Yes, initially functional | Condition-triggered lifecycle effects must use explicit operations | No complete post-t0 maintenance route closed |
| Spatial movement | Initial state may be seeded | Movement behavior required by first working-simulation scope, but not a viability essential | Movement mechanics and cost open |
| Growth | Initial size/state may be seeded | Not required for M1 viability unless a separately approved criterion says otherwise | Optional |
| Reproduction/template copying | Founder identity/state is seeded, not reproduced | No | Deferred to M2 |

A dependency cycle is not automatically a bootstrap deadlock. For each strongly connected group, the profile must identify a valid founder-seeded entry state or a complete alternative construction route. A group is blocked only when all entry routes require unavailable capabilities and no valid seed exists.

## 5. Minimum M1 capability availability rule

A capability is **available** only if all applicable conditions hold:
1. At least one compatible realizer is present and in a functional condition.
2. Required precursor/material inventories and ownership are available.
3. Required ATP and any separately modeled work/energy are available without violating declared reserve/floor constraints.
4. Required structures, location and environmental conditions are compatible.
5. Required prerequisite capabilities are themselves available, or are valid founder-seeded capabilities.
6. The operation interface exists and can be evaluated/committed under the transaction contract.

Failure of any condition makes the capability unavailable for that attempted operation; it does not silently create a substitute route. Multiple realizer alternatives may be retained where they satisfy the same functional contract with distinct dependencies.

## 6. Acceptance-case requirements

| ID | Acceptance case | Pass condition |
|---|---|---|
| M1-CAP-01 | Capability-to-realizer completeness | Every enabled essential capability has at least one typed realizer or is explicitly blocked; no orphan enabled capability |
| M1-CAP-02 | Founder bootstrap validity | Every cyclic dependency cluster has a declared founder-seeded entry or a complete independent construction path |
| M1-CAP-03 | Capability feasibility | Capability availability is derived from realizer condition, material, energy, structure, environment and prerequisites; no free boolean activation |
| M1-CAP-04 | Material traceability | Every operation input traces to founder inventory or a named accessible environmental source; all outputs/residuals have owners/dispositions |
| M1-CAP-05 | Energy traceability | Every selected operation has an explicit ATP/other-work status; unresolved required energy blocks quantitative execution; no implicit zero |
| M1-CAP-06 | Structure lifecycle separation | Assembly, repair, replacement, remodeling, deliberate deconstruction and causal loss remain distinct and correctly owned |
| M1-CAP-07 | Information/machinery dependency | Required expressed machinery traces to founder information/expression state; replacement uses ordinary routes |
| M1-CAP-08 | Spatial locality | Transfers use local patch/footprint access; no nonlocal pooling; vertical relations are not inferred from horizontal topology |
| M1-CAP-09 | Transaction atomicity | Each post-t0 state effect has request identity, evaluation and one atomic commit; retries do not duplicate effects |
| M1-CAP-10 | M1 viability evidence | Under a declared finite resource environment and test horizon, all seven essential functions persist without unaccounted state changes |

These cases are specified, not executed. M1 viability is not demonstrated.

## 7. Integrated open-dependency register

| ID | Dependency | Workstreams touched | Disposition |
|---|---|---|---|
| CAP-01 | Minimum expression/translation realizer class and replacement dependencies | Information, machinery, material, energy, structure | Open |
| CAP-02 | Glucose transport realizer, gradient and operating envelope | Boundary, acquisition, metabolism, energy, space | Open |
| CAP-03 | Finite M1 environmental source inventory and N/P/S/cofactor accessibility | Environment, material, metabolism, structures | Open |
| CAP-04 | D5/D6 precursor and functional-material routes for membrane, PG and machinery | Material, structures, energy, capabilities | Open |
| CAP-05 | PG-specific D6/D7 operation decomposition, carrier and lifecycle interfaces | Structures, material, energy, machinery, processes | Open |
| CAP-06 | Membrane and PG condition, damage, repair and loss criteria | Boundary, structures, renewal, space | Open |
| CAP-07 | Initial ATP reserve/floor and operation-level energy matrix | Energy, all processes and maintenance | Open |
| CAP-08 | Volume/turgor/permeability/PG mechanics and water exchange physical coupling | Boundary, water, structures, space | Open |
| CAP-09 | Vertical stacked-layer adjacency, transport and organism-footprint mapping | Environment, spatial, material access, movement | Open |
| CAP-10 | Exact canonical schema/API mapping and repository implementation verification | Executable architecture, transactions, all ledgers | Open |
| CAP-11 | Deterministic scheduling/conflict/failure semantics for competing operations | Process coordination, transactions, all state owners | Open |
| CAP-12 | Executed integrated acceptance and finite-horizon viability evidence | Validation, all workstreams | Open |

## 8. Balanced next pass

Advance the shared blockers in parallel, without deepening one subsystem at the expense of the others:
1. Define one finite M1 environmental source/precursor candidate inventory and trace each candidate to its first owner and required D4/D5/D6 interfaces; leave species unresolved where evidence is insufficient.
2. Populate one operation-level energy status matrix across glucose uptake/conversion/export, water exchange, precursor processing, membrane/PG/machinery assembly and maintenance. Preserve known values and explicitly mark unknowns.
3. Specify minimum membrane, PG and essential-machinery lifecycle interfaces together, including assembly, repair, replacement, loss and residual disposition.
4. Resolve the minimum information-expression realizer class and capability-expression mapping at the same abstraction level.
5. Define only the vertical spatial relations and physical fields required by those routes, preserving uniform-depth stacked patches and the existing horizontal topology.
6. Map each authoritative field/effect to the existing schemas and acceptance cases; verify board-recorded Step 0.1 implementation against source code before claiming implementation.

Do not choose exact enzymes/genes, detailed recipes, ATP coefficients, kinetic laws or geometry values in isolation. Use natural reference organisms to assess candidate mechanisms only when a concrete unresolved dependency requires that evidence.

## 9. Conclusion and non-claims

This graph provides a minimum functional dependency model across all seven M1 viability functions and their shared material, energy, structure, information, spatial and transaction interfaces. It exposes the critical shared fact: **M1 has a valid founder-seed boundary, but no demonstrated post-t0 structural continuity route and no demonstrated sustained viability.**

No new molecular mechanism, gene inventory, precursor recipe, numeric parameter, kinetic law, geometry calibration, schema implementation, executed test, simulation, M1 viability or M2 reproduction is approved or claimed by this artifact.
