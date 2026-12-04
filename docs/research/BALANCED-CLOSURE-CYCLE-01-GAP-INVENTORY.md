# EvoSim2.0 — Balanced Closure Cycle 1 Gap Inventory

**Record:** BCC1-GAP-001  
**Date:** 2026-12-04  
**Status:** Initial integrated inventory; open items are candidates for balanced closure, not a fixed sequential work queue.  
**Authority:** [Balanced Closure Roadmap](BALANCED-CLOSURE-ROADMAP.md), AUD-131, and approved source registers.

## 1. Status interpretation

All entries below are currently **OPEN** unless explicitly described as established context. This inventory records the outstanding dependency, not a decision to select a particular mechanism. “Not required for M1” is a valid disposition where justified; it must not be confused with a closed route. Exact quantities, equations, kinetic laws and machinery remain undecided unless an approved source says otherwise.

Priority is qualitative:
- **P0 — cross-system blocker:** prevents evaluation of a major M1 function or shared invariant.
- **P1 — profile closure:** required to define or validate an enabled M1 route, structure or lifecycle behavior.
- **P2 — milestone/deferred:** required for M2 or a later capability, but not a prerequisite for M1 baseline.

## 2. Integrated gap register

| ID | Workstream | Open gap / required artifact | Cross-system dependencies | Priority | Current boundary |
|---|---|---|---|---|---|
| BCC1-G01 | Environment/world | Define the finite M1 environmental source inventory and boundary conditions, including abiotic N/P/S candidates and any justified precursor/cofactor sources | Material provenance; D4/D5; founder manifest; energy; pH/product handling | P0 | Environment class approved; exact source species, amounts and conditions open |
| BCC1-G02 | Environment/world + spatial | Reconcile the approved finite pointy-top axial-hex horizontal world and explicit organism footprint with uniform-depth stacked layers; define only the unresolved inter-layer/vertical relations and their effect on transport and movement | Patch-local material ownership; six-edge horizontal adjacency; organism footprint/occupancy; adjacent-only redistribution; stacked-layer connectivity | P1 | Horizontal axial-hex topology (six edge-sharing neighbors, no wraparound), twelve organism headings, explicit footprint/local patch access, no automatic pooling, and uniform patch depth/stacking are established. Vertical inter-layer adjacency/transport and its interaction with the existing footprint mapping remain open |
| BCC1-G03 | Material economy | Complete source → acquired material → processed typed precursor → functional material → structure/product/residual mappings for enabled M1 functions | D4/D5/D6/D7; N/P/S; PG; membrane; machinery; waste | P0 | Inventory ownership and provenance contracts established; source-to-product route closure open |
| BCC1-G04 | Material + structures | Define PG precursor identities, compatible source/processing routes and structure-owned constituent accounting | AUD-126/129; D4/D5/D6; carrier; D7; D8; G1 founder | P0 | PG chemotype and coarse-grained aggregate model approved; supply routes and complete composition accounting open |
| BCC1-G05 | Energy | Build one operation-level energy matrix for every selected M1 operation, including justified zeros, ATP costs/yields and any separately modeled non-ATP work | D1/D2/D3; D4/D5/D6; PG carrier and polymerization; D8 maintenance; water/turgor | P0 | ATP ledger and selected D1/D2/water effects established; many route effects unresolved |
| BCC1-G06 | Structures/interfaces | Define common lifecycle and ownership interfaces for membrane, PG and essential machinery: source, synthesis, assembly, function, repair, loss and disposition | Material, energy, D7/D8, G2 capability graph, geometry/mechanics | P0 | Aggregate structure ontology approved; membrane/PG operation details and mechanics open |
| BCC1-G07 | Information/genetics | Map founder information payload, physical carrier, copying/translation machinery and minimum dependencies into G1/G2 | R9/R10, D6 carrier synthesis, template_copy, material/energy, expression | P1 (M1 foundation) / P2 (reproductive copying) | Payload/carrier distinction established; founder machinery and complete dependency map open |
| BCC1-G08 | Transformations/processes | Build one integrated graph of selected D1–D10 and supporting atomic operations, including typed handoffs, feasibility gates, failure and retry | All material, energy, structure, information, spatial and lifecycle workstreams | P0 | Hierarchy and AUD-089 established; integrated route/operation coverage remains partial |
| BCC1-G09 | Evolution/lifecycle | Separate founder t0 contents, required post-t0 maintenance/repair, optional growth, loss/degradation and M2 reproductive lineage requirements | G1–G6; D8–D10; information; material/energy; failure handling | P0 for M1 maintenance; P2 for reproduction | M1/M2 milestones and founder boundary established; profile-specific lifecycle feasibility open |
| BCC1-G10 | Spatial + structures | Reconcile approved SI/hex-patch geometry and organism position/heading/footprint schemas with the physical relations needed for membrane permeability, water exchange, volume/turgor and PG mechanics | Environment water; R1; membrane; PG; axial-hex patch geometry; organism footprint; viability | P1 | SI units, axial patch coordinates, shared spacing/depth parameters, derived regular-hex area/volume and organism footprint/location/heading separation are specified. Exact d/h values, vertical layer relations, capsule-to-footprint mapping, contact/area, volume/turgor and PG mechanics remain open |
| BCC1-G11 | Executable architecture | Reconcile approved Step 6.1–6.8 state-schema/ownership contracts and Step 7.1–7.4/7.6/7.9 data contracts with current transformation records and implementation | AUD-128/130; all workstreams; persistence/versioning; Rust authority | P0 | State-domain ownership and integrated schemas are approved at contract level; SI units and canonical identity/versioning are specified. Exact serialization/API fields, some schema details, implementation coverage and cross-artifact mapping remain open. Board records partial Step 0.1 implementation (phase-volume ledger and material-density property); repository code/test verification is still required |
| BCC1-G12 | Validation | Convert existing REP/PG-REP/R1/XSR and earlier acceptance cases into a cross-system traceability matrix; identify missing integrated cases and execute only when implementation exists | All workstreams; operation contracts; schemas; CI/build/simulation | P0 | Acceptance cases specified but not executed; no test pass or viability claim |
| BCC1-G13 | Capability/machinery | Build the M1 capability-to-realizer graph, including founder bootstrap, expression, capacity, localization class, prerequisites and valid alternatives | G2; information/translation; structures; energy; all enabled operations | P0 | Capability graph contract exists; profile-specific realizers and cycles remain open |
| BCC1-G14 | Process coordination | Reconcile approved execution phases, process/attempt identity and atomic operation commits with exact scheduling, concurrency arbitration and failure recovery semantics | AUD-085–089; D8/D9/D10; Step 6.5–6.8; all ledgers | P1 | Phase-based execution cycle, active-execution schema, ProcessDefinition/ProcessExecution/ExecutionAttempt identity and request outcomes are specified. Exact scheduler policy, deterministic conflict priority/fairness, locking, persistence and implementation remain open |

## 3. Shared dependency clusters

These clusters are the organizing units for balanced work. A single cluster can advance multiple workstreams in the same pass.

### C1 — Source-to-function closure
BCC1-G01, G03, G04, G06, G08, G13.  
Question: can every enabled M1 function trace its material inputs to an explicit environmental source or founder inventory, through compatible operations, into an owned functional destination with all residuals accounted?

### C2 — Energy-feasible operation
BCC1-G05, G08, G09, G13.  
Question: can every enabled operation be evaluated against a single authoritative energy state, with route-specific costs/yields and no implicit energy source or silent zero?

### C3 — Structure lifecycle
BCC1-G04, G05, G06, G08, G09, G10.  
Question: can the membrane, PG and essential machinery be assembled, maintained, repaired, lost and dispositioned without free status changes or duplicated material/energy ownership?

### C4 — Founder-to-lineage continuity
BCC1-G07, G09, G11, G12.  
Question: is the founder's initialized information/structure/material state sufficient for its first post-t0 actions, and are later copying/inheritance operations separate, explicit and auditable?

### C5 — Space-to-transaction interface
BCC1-G02, G10, G11, G12.  
Question: do local transfers use explicit axial-hex patch identities, approved organism footprints and local patch access, while stacked-layer connections and physical dimensions remain consistent with uniform-depth geometry and transaction records?

### C6 — Concept-to-execution traceability
BCC1-G08, G11, G12, G13, G14.  
Question: can each approved capability and process request be traced to authoritative state, evaluated feasibility, atomic commit effects and a discriminating acceptance case?

## 4. First balanced work packet

The first packet should address the interfaces that touch the largest number of workstreams, without choosing detailed chemistry prematurely:

1. Establish a single source-to-function graph template and populate it for the already selected glucose/lactate leg, water exchange, and the minimum structure-maintenance route. Mark unknown source/product/energy edges explicitly.
2. In parallel, create the operation-level energy status matrix for those same paths and any PG steps already required by the maintenance route.
3. Create the shared structure lifecycle/ownership map for membrane, PG and essential machinery, showing which effects are initialization versus post-t0 operations.
4. Map the capability realizers and information/translation prerequisites required to make those operations evaluable.
5. Define the minimum spatial and geometry fields required by the selected interfaces, retaining coarse-grained representation.
6. Map each authoritative variable and transaction effect to a future schema field and acceptance case.

This packet advances all nine workstreams through shared interfaces. It does not require completing the full PG chemistry before the energy, information, spatial or executable contracts can progress.

## 5. Explicit exclusions from this inventory

- No molecule-by-molecule, protein-coordinate, lipid-coordinate or PG-repeat simulation.
- No assumption that every natural pathway or optional cellular module must exist in M1.
- No invented environmental nutrients, founder contents, coefficients, kinetic laws, geometry, energy costs or ATP yields.
- No new R-type, transformation category or transaction engine merely to represent a typed precursor or structural interface.
- No claim that acceptance cases have passed because they are documented.
- No claim of M1 viability or M2 reproduction before the relevant routes and validation are closed.

## 6. Completion condition

This inventory is a baseline. It becomes a closed cycle deliverable only after each item has an evidence-backed disposition (closed for M1, deferred with rationale, or still open), dependencies are reconciled, and the corresponding artifacts have been read back. No item is closed by this document alone.
