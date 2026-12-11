# EvoSim2.0 — Balanced Closure Roadmap

**Record:** BCR-001  
**Date:** 2026-12-04  
**Branch:** `implementation/step-0-foundation`  
**Status:** Method approved by user; baseline pass initiated. This is a first-pass roadmap, not a claim that every repository artifact or the live planning board has been exhaustively reconciled.

## 1. Governing method

EvoSim2.0 will close architectural, biological, accounting, spatial, evolutionary and implementation gaps through balanced cross-system cycles. Work is not sequenced as “finish one subsystem, then begin the next.” Each cycle advances the most consequential gaps across all workstreams, prioritizing shared dependencies and interfaces.

A cycle must:
1. inventory open questions and contradictions across all workstreams;
2. classify each item by evidence and closure level;
3. identify cross-system dependencies and shared blockers;
4. select a balanced workload that advances multiple workstreams;
5. make only decisions supported by biological, physical and architectural reasoning;
6. run a cross-system consistency review;
7. record decisions, remaining gaps, acceptance criteria and evidence;
8. distinguish specification from implementation and executed validation.

## 2. Closure vocabulary

Every item is tracked separately across these dimensions:
- **Decision:** undecided / proposed / approved / superseded.
- **Specification:** absent / partial / contractually specified / source-grounded.
- **Dependency closure:** open / partially mapped / closed for the selected profile.
- **Accounting:** unproven / partially reconciled / conserved at the declared abstraction.
- **Implementation:** not started / in progress / implemented.
- **Validation:** not specified / specified-not-executed / executed-pass / executed-fail.
- **Profile scope:** founder initialization / M1 post-time-zero operation / M2 reproduction / later evolutionary extension.

No single “complete” label may conceal an open dimension. Unknown is not zero, absent, free, or implicitly supplied. A mechanism can be deferred if it is not required for the selected milestone; deferral is not closure.

## 3. Workstreams and first-pass baseline

### W1 — Environment and world
**Established:** M1 environment class is controlled, aqueous, chemically defined and low-oxygen/anaerobic; glucose is the baseline fermentable substrate; biological external biomass/detritus/waste is excluded by provenance rules. The finite horizontal world uses pointy-top axial-hex patches, six edge-sharing neighbors and no wraparound; organisms have explicit multi-patch footprints, twelve travel headings and local patch access without automatic pooling. Patch depth is uniform and 3D is represented by stacking; one layer suffices for the initial single-cell ecosystem. Environment design is recorded as closed at the approved conceptual level.

**Open:** selected abiotic N/P/S source species, accessibility and organism-compatible source routes; nutrient/precursor availability and provenance; final validated aqueous composition/quantities and environmental condition coupling; water quantity basis; vertical inter-layer adjacency/transport and its reconciliation with organism footprint/movement; numerical d/h and physical calibration. Horizontal axial-hex adjacency, no-wrap boundaries, footprint-local access and SI geometry/unit framework are already specified.

**Balanced-cycle contribution:** define the minimum environmental source/condition contract needed by every selected M1 route, and reconcile the stacked-layer world model with local material ownership without prematurely implementing hydrodynamics.

### W2 — Material economy and constituent accounting
**Established:** R1–R10 functional identities; one authoritative acquired-material inventory; N/P/S are constituent metadata rather than separately spendable pools; environmental, acquired, R-pool, typed intermediate, carrier and structure-owned material are distinct; organic biological provenance is constrained.

**Open:** complete selected source-to-usable-precursor routes; exact D4/D5 product and coproduct mappings; PG precursor source and ownership; complete constituent basis and units; residual/waste disposition; route-level conservation proof beyond the already specified examples.

**Balanced-cycle contribution:** map source → acquisition → processing → typed intermediate/functional pool → structure/product/residual for each enabled M1 function, marking unsupported edges rather than assuming them.

### W3 — Energy
**Established:** ATP (E) is the single spendable intracellular energy ledger; material chemical energy is not a second spendable ledger; D1 passive glucose uptake has zero direct ATP delta; D2 has the approved abstract net yield of +2 ATP per glucose-equivalent; passive water exchange has zero direct ATP delta.

**Open:** route-specific ATP costs/yields for PG precursor activation, carrier handling, translocation, polymerization, cross-linking, repair and other selected synthesis; first-transaction and first-maintenance feasibility; reserve/availability constraints; non-ATP work/gradient/heat representation if needed; full energy closure.

**Balanced-cycle contribution:** construct a shared energy-dependency table for every currently enabled operation and identify which M1 functions cannot yet be evaluated for lack of energy evidence.

### W4 — Structures and interfaces
**Established:** one bacterial-type cytoplasmic membrane and external PG sacculus; membrane is the selective barrier, PG is the mechanical sacculus; aggregate/coarse-grained representation is the default; PG chemotype reference and carrier-state ontology approved; uniform-depth patches do not imply molecular-scale intracellular geometry.

**Open:** membrane composition/source/assembly and permeability model; PG precursor supply, carrier lifecycle detail, compatible aggregate machinery, PG-specific D7 assembly interface, D8 operation granularity; membrane/PG mechanics, cell volume/turgor and lysis constraints; other machinery structures required by selected functions.

**Balanced-cycle contribution:** close the common structure lifecycle contract across membrane, PG and essential machinery—source, synthesis, assembly, function, maintenance, loss and material disposition—at the same abstraction level.

### W5 — Information and genetics
**Established:** the Information Foundation is closed at the approved functional/opaque abstraction: finite organism-owned heritable information is carried by accounted physical material; information content and R10 carrier are distinct; expression, regulation, copying, inheritance and variation are defined as shared functions without nucleotide/protein-level simulation. Copying requires material/energy and is not equivalent to carrier synthesis. Heritable configuration, expression, physiology and realized committed flux remain distinct.

**Open:** selected founder information/translation machinery and its dependencies; complete material/energy requirements for copying; mutation/variation boundaries and inheritance representation at the executable schema level; linkage between genotype, expression and capability; exact M2 copying/allocation interfaces.

**Balanced-cycle contribution:** define the minimum information-to-expressed-function chain needed for an initialized founder and the shared representation/ownership contract that will later support M2, without prematurely closing reproductive strategy.

### W6 — Transformations and processes
**Established:** transformation hierarchy and shared engine/transaction contract; D1–D7 Fundamental Transformations and D8–D10 coordinating ProcessDefinitions; D8–D10 do not own material/energy ledgers; AUD-085–089 process/attempt identity, request outcomes, idempotency, atomic commit, provenance and recovery contracts; phase-based execution cycle and active-execution state schema are specified.

**Open:** exact selected operation routes and per-operation inputs/outputs; supporting-operation mapping where target routes remain unresolved; D7 PG target recipe and D8 lifecycle decomposition; deterministic conflict priority/fairness, exact scheduler policy, locking/persistence and failure-reconciliation implementation; complete source-to-product and structure-to-function dependencies.

**Balanced-cycle contribution:** build one integrated operation/process dependency graph covering energy, material, structures, information, environment and failure, rather than deepening one process in isolation.

### W7 — Evolution, lifecycle and reproduction
**Established:** maximum evolutionary flexibility within biological constraints; variable mechanisms and alternative realizers should remain possible; D10 growth is optional; M1 baseline organism and M2 reproductive lineage are separate milestones; founder may be initialized fully formed at t0 without fictitious prehistory.

**Open:** M1 maintenance/repair sufficiency and lifecycle failure closure; viable transitions among alternative capabilities; M2 reproductive strategy, candidate establishment, physical carrier/material allocation and failure disposition; selection and inheritance validation.

**Balanced-cycle contribution:** distinguish what the founder receives at initialization from what it must subsequently maintain, acquire, synthesize, repair or reproduce; map lifecycle dependencies in parallel with material and energy closure.

### W8 — Spatial representation
**Established:** finite pointy-top axial-hex horizontal world; six edge-sharing neighbors and no wraparound; organism position, heading and explicit multi-patch footprint are separate; patch access follows footprint; local interactions and adjacent-only redistribution; uniform patch depth with 3D represented by stacking; SI unit framework; shared d/h geometry reference with derived regular-hex area/volume; intracellular spatial resolution remains independently coarse/typed by default.

**Open:** vertical inter-layer adjacency/transport/boundaries and how layers compose organism footprint; exact configured d/h values; mapping of the reference cell geometry/capsule to occupied hex patches; contact area/transport interface; cell volume, turgor and PG mechanics; numerical environmental transport laws and calibration; any sub-patch resolution justified by a concrete outcome.

**Balanced-cycle contribution:** establish the minimum spatial contracts required by transport, water/osmotic effects, structures and organism-environment interaction, without adding molecular coordinates or premature fluid simulation.

### W9 — Executable architecture and validation
**Established:** AUD-089 transaction contract, AUD-127–130 coarse-grained state ontology and cross-system ownership invariants; acceptance suites exist for multiple areas but are explicitly specified-not-executed.

**Open:** exact schema field/API/serialization details and full crosswalk to current approved biological state; code-level verification of board-recorded Step 0.1 implementation; remaining implementation coverage; integrated test harness and cross-system acceptance cases; actual build/test/CI/simulation evidence. Step 6 state schemas and Step 7 data contracts are specified at contract level; the board records partial Step 0.1 implementation, which still requires repository/code verification.

**Balanced-cycle contribution:** translate the shared state and transaction contracts into a minimal implementation-neutral schema map and integrated acceptance matrix, keeping software design aligned with the conceptual model.

## 4. Cross-system blockers to track together

The following are shared dependency clusters, not a fixed sequential work order:
1. **Source-to-function closure:** environment → acquisition → processing → typed precursor/material → synthesis → structure/function.
2. **Energy-feasible operation:** every selected operation must have a declared energy effect or a justified exact zero, and be feasible from the available energy state.
3. **Structure lifecycle:** material source → assembly → functional state → maintenance/repair → loss/deconstruction → recovered/residual disposition.
4. **Founder versus post-t0 boundary:** initial manifest may establish a completed founder; all subsequent and descendant changes must use ordinary operations and accounting.
5. **Capability realization:** heritable potential → expressed machinery → operating conditions/capacity → requested operation → evaluated feasibility → committed effect.
6. **Spatial/material interface:** patch-local source and organism/structure ownership must remain explicit across movement, exchange and stacked layers.
7. **Executable traceability:** every conceptual variable and effect must map to an authoritative owner, schema field, operation and acceptance criterion.

## 5. Balanced first-cycle workload

The first cycle should produce a set of mutually consistent intermediate deliverables, not complete any one subsystem:

- **Environment/world:** source-and-condition boundary table for the approved M1 environment and uniform stacked-patch world.
- **Material:** integrated source-to-precursor/product/residual map for every enabled M1 function, with each edge labelled supported, conditional, unresolved or not required.
- **Energy:** operation-by-operation ATP/other-energy accounting status matrix, including first-operation and first-maintenance feasibility.
- **Structures:** common membrane/PG/machinery lifecycle and ownership map, including D7/D8 interface questions.
- **Information:** founder information/translation dependency map and the distinct physical-carrier/copying boundary.
- **Processes:** integrated dependency graph across D1–D10 and supporting atomic operations, including failure and retry paths.
- **Evolution/lifecycle:** founder initialization versus post-t0 maintenance versus M2 reproduction boundary map.
- **Spatial:** minimum geometry/adjacency/transport contract required by the above functions.
- **Executable architecture:** authoritative-variable inventory and acceptance-test traceability matrix, explicitly marked unexecuted until run.

The cycle may close some small decisions, but must not select unsupported chemistry, equations, coefficients, kinetics, geometry, or implementation details merely to make the table look complete.

## 6. Governance and completion criteria

A cycle is complete only when:
- all nine workstreams have been reviewed;
- the selected cross-system gaps have explicit owners, dependencies and status;
- changes are reconciled against approved decisions and invariants;
- unresolved assumptions and deferred items are visible;
- acceptance criteria are attached to each material contract;
- documentation is updated and read back;
- the live tldraw planning board is reconciled with GitHub, with both read back before synchronization is claimed.

The board remains the authoritative planning space. GitHub is the durable decision/register and implementation record. A tool timeout or failed read-back means synchronization is unverified, not successful.

## 7. Initial audit limitations

This baseline was prepared from the current Transformation Matrix Register, Decision Status Register and category/R1–R10 audit on the active implementation branch. It is therefore a grounded first pass over the current architecture, not yet a complete audit of every source page, code module, test file or board page. During baseline construction, the first tldraw read-back disconnected. A subsequent successful read-back inspected the Governance & Traceability page, where the AUD-131 card was added and read back successfully. This confirms synchronization of the governance card only; the other board pages have not yet been reconciled.

## 8. Next action

Run **Balanced Closure Cycle 1** using the nine deliverables in §5. Start by establishing a single integrated gap/dependency inventory and status vocabulary; then select a balanced batch of cross-system questions for joint resolution. Do not restart the former one-subsystem-at-a-time AUD-131–135 sequence.


## 9. Cycle 1 integrated gap inventory

The first integrated gap inventory is now recorded in [Balanced Closure Cycle 1 Gap Inventory](BALANCED-CLOSURE-CYCLE-01-GAP-INVENTORY.md). It contains 14 cross-workstream gap records, six shared dependency clusters and a balanced first work packet. These are candidate gaps and dependencies, not approvals of new mechanisms or evidence of closure. Each item remains open until its evidence-backed disposition and cross-artifact reconciliation are recorded.


## 10. Cycle 1 shared interface packet

The first balanced work packet is recorded in [Balanced Closure Cycle 1 — Shared Interface Work Packet](BALANCED-CLOSURE-CYCLE-01-SHARED-INTERFACE-PACKET.md). It reconciles the glucose/lactate path, passive water exchange, D4–D7 structure-material spine, PG maintenance boundary, founder information/capability dependencies, minimum spatial interface, authoritative-variable traceability and integrated acceptance matrix. It advances all workstreams without claiming that any major biological route is closed. The next pass addresses the minimum post-t0 M1 capability set and seed/maintenance boundary across all enabled functions.


## 11. Authoritative board cross-read and baseline corrections

A direct read-back of the live tldraw board has refined the first-pass baseline. The horizontal world topology was already specified: finite pointy-top axial-hex patches, six edge-sharing neighbors, no wraparound; organism position, heading and explicit multi-patch footprint are distinct; local patch access follows the footprint; environmental redistribution is adjacent-only; no automatic pooling. Twelve travel headings are established. Uniform patch depth and 3D stacking are now represented by an explicit amendment on the Environment page. The remaining spatial questions concern vertical inter-layer adjacency/transport/boundaries, footprint-to-layer mapping, configured physical scale and the cell/PG mechanics needed by enabled outcomes—not horizontal adjacency.

The board also confirms that the Information Foundation is closed at the functional/opaque abstraction; Step 6.1–6.8 state ownership/integration schemas and Step 7.1 identity, 7.2 SI units, 7.3 entity schemas, 7.4 transformation contracts, 7.6 persistence and 7.9 event/observability contracts are specified. The execution architecture includes phase-based scheduling and active-execution state. The board records partial Step 0.1 implementation of a patch phase-volume ledger and material-density property; GitHub code-level implementation and test verification were not established by this read-back.

The Governance & Traceability page now contains AUD-131 and BCC1-WP-01 cards; the Environment page contains the uniform-depth/stacking amendment. Both were read back successfully. Other board pages were inspected for relevant contracts but have not all been exhaustively reconciled or amended.


## 12. M1 capability and seed/maintenance disposition

The next balanced deliverable is recorded in [Balanced Closure Cycle 1 — M1 Capability and Seed/Maintenance Disposition](BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-DISPOSITION.md). It maps the seven approved essential viability functions against founder-seed eligibility, post-time-zero operation requirements, MVS-only capabilities and M2-deferred reproduction. It does not approve a new founder manifest or claim M1 viability. Its principal finding is that a fully formed t0 founder is permitted, but no post-t0 structural self-maintenance route is currently closed; the combined capability/material/energy/operation dependency graph remains the shared blocker.


## 13. Integrated M1 capability-to-realizer graph

The next balanced artifact is [Balanced Closure Cycle 1 — Minimum M1 Capability-to-Realizer Graph](BALANCED-CLOSURE-CYCLE-01-M1-CAPABILITY-REALIZER-GRAPH.md). It connects the seven essential viability functions to candidate realizer classes, founder-seed boundaries, post-t0 continuity operations and shared material, energy, structure, information, spatial and transaction dependencies. It adds ten capability acceptance cases and twelve integrated open dependencies without selecting molecular machinery or numerical parameters.

The graph reinforces the central M1 status: a fully formed founder is a valid initialization boundary, but sustained viability is not demonstrated and no post-t0 structural self-maintenance route is closed. The next pass should continue balanced closure across source inventory, operation-level energy, structure lifecycle, information expression, vertical spatial interfaces and executable schema/validation mapping.


## 14. Multi-workstream M1 interface closure pass

[BCC1-IFC-01](BALANCED-CLOSURE-CYCLE-01-MULTIWORKSTREAM-INTERFACE-CLOSURE.md) advances source provenance and D4–D7 handoffs, operation-level energy status, common structure lifecycle intents, minimum information-expression interfaces, vertical stacked-layer constraints, and authoritative state/transaction traceability together. It preserves unresolved energy effects as unknown, keeps N/P/S as constituent metadata, and does not select nutrient species, recipes, exact expression machinery, vertical topology or numerical parameters.

The next balanced deliverable is an M1 route feasibility ledger, one row per enabled capability/operation with source, typed inputs/outputs, realizer, structure, ATP status, spatial access, transaction owner and acceptance evidence. Repository source inspection is also required to verify the board's partial Step 0.1 implementation claim; no code-level verification or executed tests are claimed by this interface pass.


## 15. M1 route feasibility ledger and Step 0.1 source audit

[BCC1-M1-ROUTE-01](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md) maps each enabled/conditional M1 route to source, typed input/output, realizer, structure, ATP status, spatial access, transaction owner and acceptance evidence. It preserves D1/D2/passive-water known effects and leaves unresolved D3–D8/source/maintenance/information effects open.

The board's partial Step 0.1 implementation claim is now **verified at source level** on implementation/step-0-foundation: explicit patch phase-volume categories with absent-vs-zero semantics, checked arithmetic and geometric capacity validation; field/provenance/status configuration validation; and version-pinned material-density metadata with basis, phase, reference conditions, source and uncertainty plus exact catalog linkage. Density metadata does not itself authorize mass-to-volume conversion. Inline test definitions exist, but no tests/build/CI were executed. Broader Step 0.1 coverage, transaction integration of phase-volume updates, density conversion usage and vertical-layer implementation remain open.


### CI verification blocker — 2026-12-04

Push-triggered CI run #1244 (prior commit) and subsequent run #1248 (later commit) both report failure in both Rust and GUI jobs. Job-step records and logs were unavailable, and no individual commit status entries were returned. The workflow is configured for Rust formatting, Clippy, workspace tests and GUI install/build, but the failing step and whether those commands started are unknown. Source-level implementation remains verified; CI/test verification is not. See [M1 Route Feasibility Ledger §7](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).


### Evidence-backed route-screen update — 2026-12-04

BCC1-M1-ROUTE-01 §8 adds a literature-grounded screen across glucose transport/energy, the approved D-Asp PG bridge, amino-acid source dependence and membrane fatty-acid supply. It identifies cross-workstream coupling and leaves candidate mechanisms unselected. Immediate next work is to compare complete alternative routes against shared material, energy, machinery, structure, spatial and transaction criteria; no nutrient recipe or strain is approved.


### CI retry outcome — 2026-12-04

A failed-job rerun of CI #1248 (attempt 2) again ended with both Rust and GUI jobs failed; step arrays were empty and log downloads returned BlobNotFound. This retry did not reveal the failing command. Keep CI/test verification blocked and do not infer a specific code or infrastructure cause. See [M1 Route Feasibility Ledger §7](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).


### Step 0.1 integration boundary refinement — 2026-12-04

The follow-on source audit found phase-volume data attached to the initial Patch/World configuration with geometric capacity validation, but no post-construction transaction-facing update API in the inspected environment/configuration code. Resolve whether phase volumes are static initial patch metadata or dynamic authoritative environmental state before adding runtime mutation. Density metadata/catalog linkage exists, but a conversion operation was not found in the inspected material module. The inspected environment module has horizontal axial adjacency and one effective depth parameter, but no vertical layer relations; this is not a blocker for single-layer M1. See [M1 Route Feasibility Ledger §9](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).


## 16. Balanced Closure Cycle 2 — energy and cross-route comparison

[BCC2-EN-ROUTE-01](BALANCED-CLOSURE-CYCLE-02-ENERGY-AND-ROUTE-COMPARISON.md) compares glucose uptake alternatives, homolactic fermentation, D3 export, PG precursor synthesis, D-Asp bridge installation, membrane lipid renewal, information expression and structure lifecycle together. It distinguishes ATP from PEP, PMF, UTP, NAD(P)(H), acetyl-CoA and reusable ACP/undecaprenyl carriers; preserves unknown energy effects; and defines eleven integrated acceptance cases. No transporter, strain, recipe, coefficient or new mechanism is selected. M1 route closure and viability remain unestablished.

The source/precursor inventory and phase-volume ownership decision have since been completed as Cycle 2 deliverables. Cycle 3 now advances the shared founder-bootstrap, transaction-effect and executable vertical-slice interfaces; CI diagnostics remain an independent validation workstream.


### Cycle 2 source/precursor coverage inventory

[BCC2-M1-SOURCE-01](BALANCED-CLOSURE-CYCLE-02-M1-SOURCE-PRECURSOR-INVENTORY.md) now identifies the required source and precursor families across water, glucose/carbon, N/P/S, ions, amino acids, PG sugars/stem/carrier, membrane lipids, nucleotides, reducing equivalents, acetyl-CoA, PEP and ACP. It distinguishes environmental acquisition, internal biosynthesis and hybrid alternatives, and adds ten acceptance cases. This is a route-coverage checklist only: no exact inorganic species, amino-acid medium, transporter, strain or recipe is selected. It links directly to the Cycle 2 energy comparison; neither artifact declares M1 viability.


### Patch phase-volume ownership decision packet

[BCC2-VOL-DEC-01](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-OWNERSHIP-PROPOSAL.md) compares static initial metadata with dynamic patch-owned occupancy state. Recommendation: dynamic authoritative phase-volume state, initialized from configuration and updated only by explicit, physically supported aggregate volume effects in the same AUD-089 atomic commit as material/structure effects. Density metadata alone cannot authorize conversion. The proposal was subsequently approved by the user under BCC2-VOL-DEC-01. The semantic effect mapping is specified in BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md; runtime mutation and atomic commit integration remain unimplemented.


### BCC2-VOL-DEC-01 — phase-volume ownership decision (2026-12-04)

**Status:** APPROVED. Dynamic patch-owned phase-volume occupancy is initialized by environment configuration; post-t0 occupancy changes require explicit physically supported aggregate effects in the same AUD-089 atomic commit as associated material/structure changes. Fixed geometric capacity is a hard post-commit invariant. Density metadata alone does not authorize conversion; unknown required effects block quantitative spatial-capacity evaluation.

**Next implementation boundary:** map the effect into the existing AUD-089 transaction payload. Do not create a parallel transaction model or infer per-material coefficients. The detailed interface mapping is recorded in [Cycle 2 Phase-Volume Effect Mapping](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md). Decision and interface specification are approved; runtime mutation/atomic commit integration and validation remain open.


## 17. Balanced Closure Cycle 3 — founder bootstrap, transaction boundary and executable vertical slice

[BCC3-M1-INTEGRATION-01](BALANCED-CLOSURE-CYCLE-03-FOUNDER-BOOTSTRAP-TRANSACTION-INTEGRATION.md) establishes the next integrated pass across all nine workstreams. It consolidates the founder-seed versus post-t0 continuity boundary; maps the canonical AUD-089 effect envelope across materials, ATP/cofactors, structures, information, spatial ownership and dynamic phase volumes; and defines the candidate first executable M1 vertical slice without selecting unsupported biological mechanisms or numerical coefficients.

The cycle's shared deliverables are:
- one founder/bootstrap matrix for all essential capabilities;
- one source-to-operation-to-output dependency map;
- one target-specific structural and machinery lifecycle map;
- one information-expression and replacement dependency map;
- one single-layer spatial/phase-volume contract;
- one canonical transaction-to-code trace using the existing AUD-089 model;
- acceptance cases tied to executable schemas and tests;
- explicit CI diagnostics and validation status.

The current Rust `SimulationState::step()` advances only the discrete clock; biological/environmental execution and the transaction runtime remain unimplemented. No M1 viability, post-t0 self-maintenance, passing CI or executed acceptance tests are claimed. Reproduction remains M2 and growth is not required for M1 viability.

Cycle 3 is an integration/closure work package, not authorization to add a parallel transaction model or to treat unresolved route effects as zero.


### Cycle 3 WP1/WP2 source trace and founder manifest (2026-12-04)

[BCC3-WP12-TRACE-01](BALANCED-CLOSURE-CYCLE-03-WP1-WP2-CONTRACT-TRACE-FOUNDER-MANIFEST.md) records the source-verified mapping from canonical AUD-089 records to the current Rust foundation, the current authoritative state-owner map, and an expanded M1 founder manifest/continuity checklist. Existing ID wrappers are explicitly distinguished from missing runtime records and behavior. The current exported core modules are configuration, environment, identity, material and quantity; no biological operation/transaction runtime is exported. Patch-local environmental inventories and initial phase-volume/capacity foundations exist, while organism-owned pools, ATP ledger, structure/information owners and atomic effect coordinator remain implementation gaps. The manifest incorporates approved AUD-122 water ownership, AUD-126 PG reference bundle and AUD-129 aggregate PG representation without presuming quantities or source routes. CI run #1255 was inspected: Rust and GUI jobs report failure but expose no steps/logs, so cause is undetermined. This advances WP1/WP2 documentation only; it does not implement runtime behavior or establish M1 viability.


### Cycle 3 equation audit — BCC3-EQ-AUDIT-01 (2026-12-04)

[BCC3 Transaction and Reaction Equation Audit](BALANCED-CLOSURE-CYCLE-03-TRANSACTION-REACTION-EQUATION-AUDIT.md) distinguishes shared accounting mathematics, definition-specific stoichiometry/state effects and kinetic laws. The shared state-change matrix, environmental/material/structure/ATP balance equations, constituent conservation and per-definition rate-function contract are established as specification-level mathematics. D1 has an exact equal-transfer equation (environment glucose debit = R6 credit; ATP delta 0); D2 has approved aggregate homolactic net stoichiometry (1 glucose-equivalent → 2 lactate-equivalents; +2 abstract ATP; no CO2); D3 has equal lactate transfer but unresolved ATP coupling. D4–D10 do not yet have complete definition-specific chemical/effect equations. D1–D3 kinetics/capacities/time basis remain unresolved. No equation runtime or biological execution is implemented. Next balanced closure work is the full D1–D10 field/effect matrix, D1–D3 rate/operating boundaries, and D4–D8 source/precursor/structure equations in parallel.


## 18. Balanced Closure Cycle 4 — integrated D1–D10 mathematical definition matrix

[BCC4-D1-D10-MATRIX-01](BALANCED-CLOSURE-CYCLE-04-D1-D10-MATHEMATICAL-DEFINITION-MATRIX.md) records the first integrated D1–D10 matrix against the current approved baseline, including AUD-124 passive-water exchange, AUD-126/129 PG chemistry and aggregate carrier-aware sacculus representation, and AUD-127–130 coarse-grained ownership/reconciliation decisions. It separates each definition's known effects from unresolved route chemistry, ATP/cofactor disposition, dependencies, constraints, rates and implementation/validation status. D8–D10 remain coordinators whose underlying operations own effects. The matrix also updates the nine-workstream dependency view and T0/post-T0/M2 boundary.

This is a first-pass specification baseline, not complete equation closure or runtime implementation. The next balanced pass is to compare finite source-to-function routes, reconcile glucose/carbon/energy/cofactor allocation, map PG and membrane lifecycle routes, close minimum machinery-expression dependencies, build a target-specific D8 maintenance graph, and trace all effects to AUD-089/Rust/tests in parallel. No new biological route or numeric parameter is approved by this record.


### BCC4-SOURCE-LIFECYCLE-01 — integrated source-to-function and lifecycle comparison (2026-12-04)

[BCC4 Source-to-Function and Lifecycle Comparison](BALANCED-CLOSURE-CYCLE-04-SOURCE-TO-FUNCTION-LIFECYCLE-COMPARISON.md) compares finite abiotic source candidates and downstream routes across water, glucose/carbon, N/P/S, amino acids, PG sugars/stem/carrier, membrane lipids, nucleotides, redox cofactors, machinery and ions. It maps the candidate paths through acquisition, precursor conversion, structural incorporation and post-T0 maintenance. Evidence highlights that sulfate assimilation is absent in studied Lactococcus references and highly variable across 439 modeled strains; reduced-sulfur amino-acid sources are a stronger candidate than assuming sulfate-only support. Amino-acid requirements are strain-dependent. The L. lactis fatty-acid route is supported upstream but downstream phospholipid acyl processing remains incompletely assigned. D1 passive uptake compatibility, D2 +2 ATP boundary, D-Asp/AslA ATP dependency and PG carrier lifecycle are reconciled.

No source species, transporter, recipe, pathway, strain or parameter is approved. The next balanced packets are source strategy (N/P/S/amino acids), carbon/energy/D3, PG and membrane lifecycle, minimum machinery expression/D8 maintenance, and AUD-089/Rust/test trace. No M1 viability or executable runtime is claimed.


## BCC5 decision update — nitrogen strategy and T0 composite stock (2026-12-04)

**Status:** Nitrogen source direction approved; T0 composite-stock initialization approved; implementation and validation open.

- M1 adopts a staged hybrid nitrogen strategy: defined abiotic glutamine/glutamate are candidate direct inputs; ammonium uptake and GS/GOGAT-like assimilation remain an alternative heritable route. Neither route is executable until transport, material, constituent, energy and transaction dependencies close.
- The founder may contain a finite aggregate heterogeneous composite-material stock inside the cell at T0, seeded once into the authoritative acquired-material inventory. It must contain both route-usable constituents and currently unusable constituents.
- Composite composition is not equivalent to usability. Only compatible constituents with valid enabled D5/D6 routes may be processed. Unusable fractions remain explicitly owned/accounted; no silent conversion, disappearance or automatic cleanup.
- T0 initialization is not a post-T0 D4 transaction. All subsequent processing uses ordinary D5/D6 and AUD-089 semantics; no founder-only operational exception.
- This advances W1/W2/W3/W6/W7/W9 together: abiotic provenance and local sources, heterogeneous composition and conservation, route-specific energy, ordinary transformation/atomic commit, founder versus post-T0 lifecycle, and executable failure/retry tests.
- Exact composite species/fractions/amounts, usable fraction, residual representation, route stoichiometry/energy, manifest schema and executed tests remain open. No M1 viability or runtime implementation is claimed.


### BCC5-P-DEC-01 — approved primary environmental phosphorus source (2026-12-04)

The user approved inorganic orthophosphate as the primary defined environmental phosphorus source for M1. Alternative phosphate-acquisition routes remain evolvable heritable capabilities, without implying they are enabled in the founder. Uptake must not be assumed passive or energy-free: Lactococcus evidence supports energy-coupled uptake, but transporter identity, coupling mechanism and quantitative energetic effect remain open. No direct ATP/PMF debit or zero-cost effect is assigned before realizer closure. Any eventual uptake transaction must debit environmental orthophosphate and credit the authoritative acquired-material inventory equally. The finite T0 composite stock may contain separately accounted phosphorus-bearing constituents for selective processing/recovery tests; it does not replace environmental orthophosphate as the primary source. Concentrations, kinetics, downstream allocation, route chemistry, runtime and tests remain open. This is a source-direction decision, not an M1 viability or implementation claim.


### BCC5-S-DEC-01 — approved primary environmental reduced-sulfur source (2026-12-04)

The user approved cysteine as the primary defined environmental reduced-sulfur source for M1. Methionine acquisition and other sulfur-acquisition routes remain evolvable heritable capabilities, without implying they are enabled in the initial founder. Sulfate reduction is not a hidden M1 prerequisite; sulfate assimilation remains an optional evolvable capability if a complete route is later selected and closed. The approval selects source direction only: transporter, uptake energetic effect, concentration, kinetics and internal conversion routes remain open. Any eventual uptake transaction must debit environmental cysteine and credit the authoritative acquired-material inventory equally, preserving sulfur constituent accounting. Downstream sulfur allocation to protein and sulfur-containing cofactors requires explicit material, coproduct and energy/redox accounting. No runtime, test pass or M1 viability is claimed.

### BCC5-AA-DEC-01 — selective hybrid amino-acid source strategy (2026-12-04)

**Status:** APPROVED BY USER at source-policy direction level; exact source set, amounts, transport, biosynthesis routes, implementation and validation remain open.

- M1 uses a finite, chemically defined abiotic amino-acid source set sufficient for the actual selected founder functional machinery and approved PG chemotype.
- Internal amino-acid biosynthesis remains an evolvable heritable capability wherever a complete route can be closed; this does not imply every route is enabled in the founder.
- No universal auxotrophy list and no assumption that all 20 amino acids must be supplied externally. Derive requirements from selected machinery, PG chemistry and enabled pathways.
- Aggregate/coarse-grained amino-acid demand is sufficient; no individual protein/peptide/molecule simulation is required.
- Approved PG stem/bridge demand includes L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and an L-Asp-derived D-Asp bridge. D-Asp production and ATP-dependent AslA ligation require explicit route accounting; do not assume free environmental D-Asp or zero cost.
- Exact source species/amounts, transport energetic effects, biosynthetic routes, cofactors, provenance and AUD-089 transaction effects remain open. T0 composite fractions are usable only through valid enabled D5/D6 routes.
- No exact recipe, runtime implementation, executed tests or M1 viability is claimed.

### BCC6-M1-DEMAND-CONTINUITY-01 — M1 founder demand and continuity matrix (2026-12-04)

**Status:** Integrated dependency audit/work plan; no new biological mechanism, recipe, coefficient, kinetic parameter, implementation or M1 viability claim. **Authority:** [Cycle 6 M1 Founder Demand and Continuity Matrix](BALANCED-CLOSURE-CYCLE-06-M1-FOUNDER-DEMAND-CONTINUITY-MATRIX.md).

- Maps the approved M1 functional architecture to aggregate T0 machinery/structure needs and ordinary post-T0 continuity requirements across boundary/water, D1–D4 acquisition, D5/D6 processing/synthesis, PG, membrane, nucleotides/cofactors, expression and D8 maintenance.
- Preserves the approved staged-hybrid N, orthophosphate-primary P, cysteine-primary reduced-S and selective-hybrid amino-acid policies without treating them as closed transport or reaction routes.
- Makes PG stereochemistry explicit: L-Ala, γ-D-Glu, L-Lys, D-Ala-D-Ala and L-Asp-derived D-Asp bridge. D-Ala/D-Glu/D-Asp availability cannot be assumed from L-amino-acid supply; conversion/direct-source routes must be explicit. D-Asp bridge ligation via AslA is ATP-dependent.
- Identifies the minimum founder functional-machinery set and aggregate amino-acid demand as the key next dependency; exact source set/amounts must follow actual machinery and PG needs, not a universal 20-amino-acid recipe.
- Integrates PG carrier/assembly/remodeling, membrane lipid synthesis/insertion, nucleotide/cofactor regeneration, D1–D3 energy boundaries and AUD-089 atomicity.
- Next work proceeds across connected gaps in parallel: founder demand contract, PG precursor graph, membrane renewal, carbon/energy, nutrient transport/processing, machinery renewal, executable trace and tests.
- No route closure, runtime implementation, executed acceptance test, D8 maintenance success or M1 viability is claimed.

### BCC6-M1-MACHINERY-CONTRACT-01 — M1 minimum functional-machinery contract (2026-12-04)

**Status:** Functional-class contract approved as the next work artifact; not a molecular inventory, strain/genome selection, complete route closure or M1 viability claim. **Authority:** [M1 Minimum Functional-Machinery Contract](BALANCED-CLOSURE-CYCLE-06-M1-MINIMUM-FUNCTIONAL-MACHINERY-CONTRACT.md).

Defines 13 aggregate classes: (FM-01) selective boundary/passive exchange; (FM-02) glucose acquisition; (FM-03) homolactic carbon/ATP metabolism; (FM-04) lactate disposition/local acid-base tolerance; (FM-05) defined-source acquisition; (FM-06) constituent processing/precursor interconversion; (FM-07) amino-acid supply/allocation; (FM-08) PG precursor/carrier/sacculus lifecycle; (FM-09) membrane lipid synthesis/assembly/renewal; (FM-10) nucleotide/cofactor supply/regeneration; (FM-11) information expression/machinery renewal; (FM-12) ion/pH/osmotic homeostasis; (FM-13) D8 maintenance coordination/AUD-089 execution.

The contract distinguishes T0 seeded capability from post-T0 ordinary-operation renewal. M1 does not require genome replication, D9, D10 growth, motility, sporulation, dormancy or excluded metabolic modes. It explicitly retains unknown transport/energy effects as open, preserves PG D-amino-acid stereochemistry and ATP-dependent AslA bridge ligation, and requires at least one complete D8 maintenance route plus essential machinery renewal before M1 viability can be claimed.

Next work: select compatible realizers and bound aggregate amino-acid/nucleotide/cofactor/PG/membrane demand; close PG, membrane, D1–D3, nutrient and expression/maintenance dependencies in parallel. Exact genes/proteins, recipes, quantities, kinetics, runtime and executed tests remain open.


### BCC6-FM-D1-D10-XREF-01 — FM / transformation / transaction cross-reference (2026-12-04)

**Status:** Architecture cross-reference and dependency audit; not a new biological approval, closed biochemical route, runtime implementation, executed test or M1 viability claim. **Authority:** [FM / D1–D10 / Transaction Cross-Reference](BALANCED-CLOSURE-CYCLE-06-FM-D1-D10-TRANSACTION-CROSS-REFERENCE.md).

Maps all 13 FM functional-machinery classes to their primary and conditional D1–D10 dependencies, distinguishes the seven functional categories (1–7) from the ten named initial-profile D1–D10 definitions, and separates D8–D10 process coordination from direct material/ATP ownership. AUD-089 is identified as the integrity protocol applied across all concrete operations, not another biological transformation category.

The matrix preserves D1/D4 and D2/D5 distinctions, the typed ATP/cofactor boundary, single ownership of acquired/processed/synthesized/structure-owned material, and the M1 exclusion of D9 replication and D10 growth without imposing a permanent evolutionary prohibition. Mapping a dependency does not close its route or establish executability.

Next balanced work: close representative acquisition/processing/synthesis, PG and membrane renewal, D1–D3 carbon/energy, and one D8-coordinated post-T0 maintenance trace in parallel; then execute acceptance tests. No runtime implementation, test pass, complete maintenance route or M1 viability is claimed.


### BCC6-FM-D1-D10-XREF-01 — namespace correction (2026-12-04)

**Correction:** The initial cross-reference text incorrectly described the seven functional transformation categories as D1–D7. The authoritative Transformation Matrix Register and Transformation-Category/R1–R10 Equation Audit establish that these are separate namespaces. D1–D7 are seven named fundamental transformation definitions in the initial M1 profile; D8–D10 are three ProcessDefinitions. The seven category numbers classify these definitions: D1/D3/D4 → category 1; D5 → category 2; D2 → category 3; D6 → category 4; D7/D10 → category 5; D9 → category 6; D8 → category 7.

The corrected [FM / D1–D10 / Transaction-Category Cross-Reference](BALANCED-CLOSURE-CYCLE-06-FM-D1-D10-TRANSACTION-CROSS-REFERENCE.md) supersedes the earlier wording. FM-01–FM-13 remain capability classes; D1–D10 remain named initial-profile definitions; categories 1–7 remain orthogonal functional classifications; AUD-089 remains the shared transaction-integrity contract. This correction changes no approved biological mechanism or runtime behavior.


### BCC7-M1-CROSS-SYSTEM-VERTICAL-SLICE-01 — representative membrane-renewal vertical slice (2026-12-04)

**Status:** Target-specific interface/closure contract and parallel dependency ledger; not a selected lipid chemistry, closed route, quantitative recipe, implementation, executed test or M1 viability claim. **Authority:** [Cycle 7 M1 Cross-System Vertical Slice](BALANCED-CLOSURE-CYCLE-07-M1-CROSS-SYSTEM-VERTICAL-SLICE.md).

Selects membrane lipid renewal as the representative route: abiotic source → D4 whole-source acquisition (category 1) → D5 constituent processing (category 2) → D6 functional-material synthesis R4→R5 (category 4) → D7 membrane assembly (category 5), coordinated by D8 maintenance (category 7). The document defines symbolic conservation/ownership interfaces and AUD-089 child-operation requirements without inventing source compounds, lipid chemistry, stoichiometry, ATP costs or kinetics.

Parallel work remains active across PG precursor/carrier/sacculus renewal, D1–D3 carbon/energy/lactate/pH, defined nutrient acquisition/processing, machinery renewal and local spatial/material conditions. D8 is not presumed to make the entire multi-step process one atomic transaction; each underlying operation commits atomically across its affected owners. Acceptance cases are specified, not executed. No route closure, runtime implementation, test pass, complete D8 maintenance or M1 viability is claimed.


## 19. Balanced Closure Cycle 23 — integrated M1 essential-function closure matrix (2026-12-04)

The [M1 Route Feasibility Ledger](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md#11-bcc23--integrated-m1-essential-function-closure-matrix-2026-12-04) now contains the reconciled seven-function × nine-workstream closure matrix. It crosswalks each viability function to founder T0 provision, required post-T0 behavior, existing D1–D10 interfaces, current evidence state and blocking closure evidence. It also records the minimum proof chain for M1 and the balanced next work.

**Reconciliation result:** The authoritative board records BCC1–BCC22, including D4 whole-source ownership, conditional D5 processing, R2 handoff boundaries, aggregate R3 composition/functional requirements, PG stereochemical precursor obligations, the shared AUD-089 runtime contract and the Rust state-to-module map. BCC8–BCC22 repository synchronization remains in open PR #3 and is not merged. These specifications are not equivalent to closed biological routes or executable implementation. No source-to-functional-precursor-to-structure route is fully closed; no quantitative shared material/constituent/energy budget is complete; no D8-coordinated post-T0 maintenance cycle has been demonstrated; and no M1 viability test has been executed.

**Nine-workstream disposition:** W1 world/configuration has a substantial initial-state foundation; W2 source/constituent economy has approved source directions and functional handoffs but incomplete membership, quantities and route balances; W3 energy has D1/D2 abstract effects but incomplete whole-operation energy closure; W4 aggregate membrane/PG structures are specified but renewal is open; W5 information abstraction is specified but minimum expression/machinery replacement is open; W6 D1–D10 definitions and accounting contracts are substantially specified but source/target-specific operation routes remain open; W7 lifecycle semantics are specified but maintenance feasibility is open; W8 horizontal locality/footprints are specified with single-layer M1 sufficient; W9 Step 0.1 foundations and BCC21/BCC22 contracts are mapped but runtime, biological state, execution and integrated tests remain unimplemented.

**Next balanced closure work:** (1) reconcile the finite source/founder manifest against R2/R3/R4/R5/R9 and PG demand; (2) close a representative source-to-usable-precursor route and its constituent/energy balance; (3) advance D1–D3 energy/product disposition alongside PG and membrane route interfaces; (4) close the minimum aggregate expression/machinery dependency and a post-T0 renewal route; and (5) map every effect to the shared AUD-089 owner/commit boundary and BCC22 implementation map. No new biological mechanism or quantity is selected by this cycle.

This cycle closes the integrated audit/crosswalk deliverable only. It does not mark biological routes, implementation, tests or M1 viability complete. The existing Development Checklist remains the sole development roadmap; this section and the route-feasibility ledger do not create a parallel checklist.

### D1 glucose-entry boundary reconciliation — 2026-12-04

Current D1 remains selective passive whole-glucose transfer (no chemical-state change; direct ATP effect exactly zero); its physical realizer, gradient basis, capacity and kinetics remain open. PTS group translocation and proton-coupled GlcU are not realizers of this passive D1 definition and remain alternative research comparators only. Permease plus glucokinase must keep passive transport separate from phosphorylation and reconcile any ATP investment against the approved net D2 +2 ATP/glucose-equivalent effect. No new route, operation or coefficient is selected. Full reconciliation is in M1 Route Feasibility Ledger §11.5 and Transformation Matrix Register.


### BCC24 — M1 source-to-function coverage reconciliation (2026-12-04)

The M1 Route Feasibility Ledger §11.6 now maps the approved source directions and typed precursor obligations to their receiving functions and D1/D2/D4/D5/D6/D7 handoffs. It explicitly distinguishes source presence, composition, accessibility, whole-source acquisition, conditional processing, target compatibility and usable output. The crosswalk also identifies three shared closure seams: (1) no complete R9 information-material precursor source route identified, with its M1 necessity conditional on the selected post-T0 R10 carrier-maintenance/turnover contract (information copying itself is M2); (2) PG D-form and D-Asp bridge realization remains open; and (3) membrane precursor carbon/redox demand must be reconciled with D2 fermentation and ATP generation. R2/R3/PG/R4-R5/R9 share one finite constituent and energy ledger; no constituent may be allocated twice. T0 composite is finite founder initialization, not environmental replenishment.

**Next balanced closure work:** derive the minimum R3 amino-acid demand envelope from the actual aggregate essential-machinery target; reconcile shared L-Ala/L-Lys with separate PG D-form requirements; identify a supported R9 source-to-precursor candidate; advance membrane precursor carbon/redox and D2 energy partition together; and resolve cysteine source persistence/form. No new source, quantity, pathway, coefficient or mechanism is selected by BCC24. No route, post-T0 maintenance cycle, implementation, executed test or M1 viability is claimed complete.


### BCC25 — symbolic amino-acid demand envelope (2026-12-04)

The new [BCC25 demand-envelope contract](BALANCED-CLOSURE-CYCLE-25-M1-AGGREGATE-AMINO-ACID-DEMAND-ENVELOPE.md) formalizes R3 machinery demand as the aggregate composition of the selected machinery renewal target and separates it from the PG-specific L/D precursor demand. Compatible L-amino-acid forms share one finite owner pool; D-Ala-D-Ala, γ-D-Glu and D-Asp remain distinct typed requirements. A source-deficit identity subtracts only compatible initial inventory and complete enabled internal synthesis before calculating environmental supply needs.

This is a meaningful closure of the accounting method, not the numerical demand vector or source recipe. Next work is to bound the first essential machinery renewal target, define its evidence-backed aggregate composition basis, define the PG target/bridge occupancy basis, and continue PG stereochemical, membrane, D2 energy and source-acquisition closure in parallel.

### BCC26 — first machinery renewal comparison and PG demand basis (2026-12-04)

[BCC26](BALANCED-CLOSURE-CYCLE-26-M1-RENEWAL-TARGET-AND-PG-DEMAND-BASIS.md) establishes a common comparison basis for the first post-T0 machinery renewal target and separates PG target amount, per-target precursor coefficients and bridge-occupancy descriptor. FM-03 is a leading candidate for detailed comparison, not a selected target; FM-02 and the shared enabling burden of FM-11 must be compared on the same finite resource horizon. The selected FM-09 membrane vertical slice and PG closure remain parallel workstreams. No target, chemotype, coefficient, biochemical route, runtime behavior or M1 viability is approved/closed by this cycle.


### BCC27 — PG stereochemical precursor routes (2026-12-04)

[BCC27](BALANCED-CLOSURE-CYCLE-27-PG-STEREOCHEMICAL-PRECURSOR-ROUTES.md) decomposes PG D-form supply and incorporation into distinct candidate operations: alanine racemization, D-Ala-D-Ala ligation, glutamate racemization and incorporation, aspartate racemization, D-Asp ligation to a Lys-bearing precursor, and optional species-specific D-Asp amidation. The accounting preserves stereochemical identity, shared L-form pools, PLP dependency for alanine racemase, cofactor independence of characterized MurI/RacD routes, and ATP coupling of Ddl/AslA. No organism, enzyme inventory, PG chemotype, numerical coefficient, or complete route is selected. Downstream PG assembly, cofactor lifecycle, AslA energy ledger, and shared finite resource feasibility remain open.


### BCC28 — machinery and membrane/fermentation resource comparison (2026-12-04)

[BCC28](BALANCED-CLOSURE-CYCLE-28-MACHINERY-AND-MEMBRANE-ENERGY-COMPARISON.md) compares FM-02/D1 and FM-03/D2 on a common qualitative basis and leaves them unranked because their target compositions, dependency graphs and renewal resource burdens are not yet comparable. FM-11 is a shared enabling dependency and must be charged once. BCC28 also defines the shared carbon, ATP and redox accounting obligations between D2 and membrane synthesis; the endogenous FASII plus glucose-derived G3P route remains a candidate proposal, not an adopted route. Cysteine source direction remains approved, while persistence/acquisition/use are open. No target, membrane route, flux, coefficient, runtime behavior or M1 viability is selected/closed.


### BCC29 — PG assembly and machinery continuity (2026-12-04)

[BCC29](BALANCED-CLOSURE-CYCLE-29-PG-ASSEMBLY-AND-MACHINERY-CONTINUITY.md) advances PG beyond D-form precursor supply by separating nucleotide-precursor completion, lipid-carrier loading, disaccharide completion, translocation, glycan incorporation, cross-linking, carrier recovery and repair/remodeling. It records the former L-Lys/D-Asp architecture as the superseded AUD-126 first-profile reference. BCC145 now selects mDAP at MurE for the first profile only; no named species or downstream cross-link topology is implied.

The same pass makes FM-11's post-T0 bootstrap and own-renewal obligations explicit: seeded expression machinery is finite, must perform a feasible first operation, renew other essential machinery, and have a supported continuity/repair path of its own. D8 coordinates the sequence; each child operation retains BCC21/AUD-089 atomic ownership and commit behavior.

Next balanced work remains across PG route/chemotype and carrier selection, membrane-interface and energy coupling, FM-11 aggregate target/dependency burden, source acquisition and cysteine persistence, D2 carbon/ATP partition, and executable runtime/acceptance tests. No route, target, quantity, coefficient, implementation or M1 viability is closed by this cycle.


### BCC30 — T0-to-first-operation feasibility (2026-12-04)

[BCC30](BALANCED-CLOSURE-CYCLE-30-T0-FIRST-OPERATION-FEASIBILITY.md) reconciles the BCC3 first vertical-slice sequence with the BCC29 machinery/PG continuity requirements. D1 remains the existing first-operation candidate (local patch glucose → organism R6; equal transfer; no conversion; direct ATP delta 0), but is not yet executable. Its realizer, gradient/capacity basis, finite local source and R6 runtime owner must all be present. D2 is a separate gate requiring acquired R6, complete co-input/cofactor/product effects and a finite ATP reserve/ledger. Lactate disposition must be explicit.

The first-operation gate now requires one authoritative starting basis, independently functional T0 prerequisites, read-only evaluation, revalidation, complete atomic commit, no-effect rejection and idempotent retry. Actual founder/environment quantities, D1/D2 runtime feasibility, lactate handling, post-T0 maintenance/FM-11 renewal, transaction runtime and executed tests remain open. This is not a checklist completion or M1 viability result; the existing Development Checklist remains the sole roadmap.


### BCC55 — D1 passive-uptake evidence contract (2026-12-05)

[BCC55](BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md) specifies the minimum physical evidence needed before the existing D1 transfer-accounting primitive can be used as passive glucose uptake. It distinguishes internal free glucose from aggregate R6 and requires source-backed phase accessibility, external/internal activity, membrane area/selectivity, FM-02 expression/abundance and kinetic response, inward gradient, operating conditions and evaluation interval. The next code step is a read-only tri-state feasibility evaluator pinned to a SimulationState revision; only Eligible proposals may proceed to transaction staging/commit. No arbitrary capacity or parameter is introduced. D1 execution and M1 viability remain unproven; no checklist completion is recorded.


### BCC56 — Bacterial passive glucose-facilitator evidence screen (2026-12-05)

[BCC56](BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md) identifies *Zymomonas mobilis* Glf as a real bacterial facilitated-diffusion glucose-transport archetype. Evidence supports passive glucose entry independent of glucokinase, but cross-study substrate selectivity differs and kinetic values are not transferable to M1. No organism, transporter or numerical profile parameter is selected. The next closure is to resolve the model's abstract-vs-reference-organism profile strategy and the remaining BCC55 physical evidence inputs.

### BCC57 — M1 reference-profile and D1 realizer abstraction (2026-12-05)

[BCC57](BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md) resolves the M1 profile ambiguity from the Master Charter. The MVS is a genome-configured heterotrophic-prokaryote reference profile, not a named species. Therefore Glf is a mechanistic/calibration precedent only; the D1 realizer should be a generalized, profile-configured passive facilitated-transport capability with aggregate traits. No named species, protein or numeric value is selected.

### BCC58 — D1 realizer-trait ownership source map (2026-12-05)

[BCC58](BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md) maps the source boundary for implementing BCC55/BCC57. The current FM realizer state has no trait payload; generic parameter provenance exists but belongs to environment/run configuration; opaque information is not a genome configuration. The next reusable schema layer is a versioned genome-configured capability/realizer definition, with organism-owned dynamic expression and free-glucose state kept separate.

### BCC59 — Approved direction and milestone sequencing (2026-12-05)

[BCC59](BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md) records the user's approved project direction: generalized quantitative/coarse-grained biology; finite explicit environmental resources with no spontaneous creation or implicit replenishment; finite heterogeneous T0 bootstrap stock that does not replace acquisition; sustained founder maintenance; successful reproduction and viable offspring before evolution. M1, M2 and M3 remain distinct gates. Evolutionary dynamics are deferred until M2 reproduction acceptance is evidenced. Unknown quantities and scientific mechanisms remain unresolved rather than guessed.


### BCC75 — Phase-aware D1 acquisition accounting (2026-12-06)

[BCC75](BALANCED-CLOSURE-CYCLE-75-PHASE-AWARE-D1-ACQUISITION-ACCOUNTING.md) hardens the patch-to-R6 candidate transfer: the organism must occupy the source patch, the exact material version must have an explicit aqueous allocation in a complete phase partition, and the transfer must use a positive molar amount. The aggregate environmental inventory and aqueous allocation are debited together; non-aqueous allocations remain untouched; the matching exact-version amount is credited to R6. Candidate state construction is validated before assignment, and publication remains behind AUD-089. Regression coverage includes unresolved phase partitions, non-aqueous sources, mixed-phase debit, non-molar basis, and spatially inaccessible patches. This is not yet complete D1 execution: uptake amount is caller-supplied, cytosolic free-substrate state is not updated, and evaluator-to-transaction orchestration remains open.


### BCC100 — Target-demand completeness contract (2026-12-07)

[BCC100](BALANCED-CLOSURE-CYCLE-100-TARGET-DEMAND-COMPLETENESS-CONTRACT.md) adds a typed comparison between a target-demand declaration and an independently supplied required-slot set. Missing and present-but-unresolved slots are distinguished. This avoids treating a partial declaration as complete merely because all declared entries are resolved. CI #2332 passed 296 Rust tests, formatting, Clippy and GUI build.

### BCC101 — Profile-owned target requirements and founder gate (2026-12-07)

[BCC101](BALANCED-CLOSURE-CYCLE-101-PROFILE-OWNED-TARGET-REQUIREMENTS-AND-FOUNDER-GATE.md) gives the required-slot manifest an exact ProfileDefinition/version owner and integrates it into founder preflight. A configured manifest blocks a missing target declaration, missing required slots or unresolved required slots. The manifest remains optional until the profile's approved acceptance requirements are established; no M1 target values or required components are inferred. CI #2342 passed 299 Rust tests, formatting, Clippy and GUI build.

### BCC102 — Elemental mass-basis conservation (2026-12-07)

[BCC102](BALANCED-CLOSURE-CYCLE-102-ELEMENTAL-MASS-BASIS-CONSERVATION.md) adds an optional complete elemental mass-composition representation for chemically defined materials and balances elemental masses across mass-basis conversion ports, including recursively expanded complete heterogeneous mixtures. Without explicit elemental mass fractions, exact identity-and-mass conservation remains the only supported mass-basis behavior. No molecular weights or mass↔mole conversions are inferred. CI #2350 passed 301 Rust tests, formatting, Clippy and GUI build. This is shared accounting capability, not a completed D5 route.


### AUD-113 reconciliation — BCC57/BCC98 scope clarification (2026-12-07)

AUD-113 is the governing M1/M2 design direction: a scientifically constrained synthetic unicellular phenotype, with no single extant species as the fixed blueprint. BCC57 remains applicable to D1's aggregate passive-transport abstraction and use of Glf as a mechanistic precedent only; its earlier prokaryotic reference-profile wording does not override AUD-113. BCC98's evidence gaps remain, but its first evidence action is now mechanism-specific evidence mapping and explicit cross-taxon compatibility review, not organism selection. See the addenda in BCC57 and BCC98.


**BCC102 final verification update — 2026-12-07:** Elemental mass compositions also require retained source and evidence-context metadata. CI #2362 passed formatting, Clippy, 301 Rust tests and GUI build on `a87d2b6057f8695a8843222c2f3e358fde90f17b`. This metadata improves traceability but does not replace scientific source-quality or uncertainty review.


**BCC102 public-path verification update — 2026-12-07:** Added a regression through the public shared Transformation Engine proving that the mass-basis elemental ledger accepts conserved C/H/O mass and rejects a mismatched elemental distribution after exact port identity validation. CI #2371 passed formatting, Clippy, 301 Rust tests and GUI build on `6d731b5991cf1270e2c4d8c3b976496a088da283`.


## CURRENT SYNCHRONIZED EXECUTION BASELINE — 2026-12-08

This section supersedes the older implementation-status snapshots above where they conflict. Historical entries remain intact. The tldraw Development Checklist is the sole project roadmap; this document is its repository-side status mirror. The Transformation Matrix Register is the detailed technical evidence index. GitHub source, tests and CI are authoritative for implementation/verification; board decisions and approvals remain authoritative for project direction. Every balanced pass must reconcile all three in place. Do not create a parallel checklist.

### Evidence and status rules

Track each item separately as: decision approved; specification closed; dependency/route closed; implemented; tests authored; tests executed/passed; exact-commit CI passed; finite-horizon organism behavior demonstrated. A later state never follows automatically from an earlier one. Unknown is not zero. Synthetic fixtures validate software behavior, not biological calibration. M1 remains **not demonstrated**.

### Current nine-workstream position

1. **Environment & world — foundations implemented; biological sufficiency open.** Finite patch inventories and phase-aware aqueous source accounting exist. D4 source matching now requires a complete phase ledger and exact material version. The configured environment is not yet proven sufficient for the founder's aggregate demands; source accessibility, placement and dynamic environmental/volume coupling remain route-specific gates.
2. **Material / constituent economy — shared accounting and demand primitives implemented; full source-to-function closure open.** Exact-form demand aggregation and demand-derived environmental deficits exist. L-glutamine and L-glutamate D4 source acquisition, phosphate speciation, and selected D5 conversions are implemented in profile-scoped test pathways. The complete configured source set, T0 stock reconciliation, all precursor routes and full constituent closure remain open. Cysteine remains blocked pending supported form, persistence and acquisition evidence.
3. **Energy — atomic accounting support implemented; whole-founder closure open.** ATP effects can accompany identity-preserving transfer in one transaction; D1–D3 have increasingly integrated accounting paths. M1-specific uptake costs, D3 coupling parameters/reserve evidence, redox/carrier regeneration and finite-horizon energy sufficiency remain unresolved. Synthetic coefficients are not profile parameters.
4. **Structures & interfaces — ownership primitives and target declarations implemented; biological construction/renewal open.** Aggregate structure ownership, PG carrier accounting concepts and profile-scoped target-demand declarations exist. D6 has no complete PG or membrane recipe; D7 has no complete biological incorporation/assembly route; D8 repair/renewal remains open.
5. **Information & genetics — abstraction and provenance boundaries specified; operational expression/renewal open.** Opaque heritable information remains distinct from R9 precursor material and physical carrier. Minimum expression realizer, its complete input/energy dependencies, and post-T0 machinery/information renewal are not closed.
6. **Transformations & processes — shared engine substantially implemented; biological network partial.** D1→D2 sequential handoff is tested; D3 atomic export has a profile-evidence gate; D4 glutamine/glutamate acquisition and D5 glutamate/aspartate racemization examples execute through public transactions. D-aspartate is not mDAP and cannot satisfy MurE. D6 PG precursor synthesis, D7 target assembly and D8 target-specific maintenance coordination remain incomplete. These examples do not constitute a complete D1–D8 network.
7. **Evolution, lifecycle & reproduction — T0/post-T0 boundary specified; M1 continuity open.** T0 may seed a complete founder, but every post-T0 change must use ordinary operations. Damage/loss disposition and sustained membrane/PG/machinery repair are not closed. Reproduction/offspring establishment remains M2, not an M1 prerequisite.
8. **Spatial representation — finite horizontal world and occupancy foundations implemented; full physical coupling open.** Single-layer M1 remains valid. Dynamic occupancy/volume consequences and physical access constraints must be represented only where supported by a concrete route; molar transfer alone does not imply volume change.
9. **Executable architecture & validation — shared transaction/runtime foundations implemented; integrated viability proof open.** The shared Transformation Engine, run-pinned definitions, typed ports/constituent/ATP validation and AUD-089 atomic commits are in place. D4 authorization now binds exact environmental source evidence to that commit path. Regression coverage and CI are substantial, but the newest source changes must be verified on their exact commit; no end-to-end finite-horizon founder viability demonstration exists.

### Recent verified pathway/evidence milestones

- **BCC130:** approved profile source strategy: L-glutamine/L-glutamate via ATP-coupled uptake and orthophosphate with explicit speciation; no default free-cysteine pool absent route/persistence evidence.
- **BCC131–133:** exact-form demand aggregation and source-deficit derivation; missing supply evidence fails closed.
- **BCC134:** ATP-coupled identity-preserving acquisition supported by the shared validator and public transaction path.
- **BCC135–136:** profile-scoped L-glutamate→D-glutamate and L-aspartate→D-aspartate D5 conversions.
- **BCC137:** sequential finite-source D4 glutamate acquisition → D5 D-glutamate conversion.
- **BCC138:** D4 L-glutamine acquisition.
- **BCC139:** evidence-gated orthophosphate speciation and proton-equivalent reporting; not yet a complete phosphate uptake route.
- **BCC140:** D3 atomic export evidence gate and local aqueous lactate/proton transfer with finite snapshot-bound gradient-work accounting.
- **D4 follow-through after BCC140:** exact-source authorization and public atomic D4 acquisition adapter now require source patch/material/version/quantity and execution-ready profile capability/response-law evidence. Existing glutamine and glutamate integration tests route through it. Additional regressions reject unpartitioned source stock and wrong catalog versions. The D4 source-regression commit d28368dd0f8c03a7d4701af08da7a742e39fc23f passed exact-commit CI run 48066287123 (workflow run 2926). This verifies formatting, Clippy, workspace tests and GUI checks as configured by CI; it does not close all M1 source routes.
- **D6 boundary:** M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md records the chemistry and evidence needed before any PG recipe is executable. This is a specification boundary, not D6 implementation.

### Immediate integrated priority

Close a real, finite source → D4 → D5 (where required) → D6 functional-material → D7 structure → D8 maintenance chain for one selected M1 target, while reconciling shared material/constituent/ATP/redox budgets, founder stock, information/machinery availability, spatial access and causal loss. Do not add disconnected infrastructure or mark a pathway closed because a generic primitive exists. The next D6 step requires exact versioned materials, chemically supported reaction balances, explicit coproducts/cofactors and evidence-backed energy effects; unresolved chemistry blocks execution.

**Latest known verification boundary:** BCC140 CI run 47955340305 passed formatting, Clippy, 359 workspace tests and GUI typecheck/build. The D4 source adapter/integration regression commit d28368dd0f8c03a7d4701af08da7a742e39fc23f separately passed exact-commit CI run 48066287123. The D6 boundary document is a documentation/specification change, not executable D6 verification. Confirm CI against the exact current branch head before reporting them as passed.


**BCC141 — D6 precursor material/dependency closure audit (2026-12-08):** Audited the material-definition, transformation, profile and D1 integration fixture substrate. The inspected catalog is explicitly test-only (including synthetic glucose/lactate-equivalent chemistry); it does not provide the production, exact-version PG species catalog needed for D6. The next blocker is therefore Gate 1 material identity and evidence, plus explicit profile chemotype/route choices—not another generic transaction primitive. BCC141 defines exact material, route, energy/cofactor and D7/D8 acceptance gates. It is an audit/dependency closure artifact, not executable D6. See [BCC141](BALANCED-CLOSURE-CYCLE-141-D6-PRECURSOR-MATERIAL-AND-DEPENDENCY-CLOSURE-AUDIT.md).


**BCC142 — PG candidate chemical identity register (2026-12-08):** Added source-backed candidate identities for core Glm/Mur species, meso-DAP, D-Ala-D-Ala and a specific mDAP-containing lipid-II record. Parent molecular formulas are explicitly distinguished from physiological ionic forms; exact protonation, species identity and profile chemotype remain gates. No production material definitions or reaction coefficients were added. See [M1-PG-CHEMICAL-IDENTITY-REGISTER.md](M1-PG-CHEMICAL-IDENTITY-REGISTER.md).

**BCC143 — Glm reaction identity and balance closure (2026-12-08):** Extended the PG identity register with Rhea/CHEBI participant identities, formulae and formal charges for GlmS, GlmM and both GlmU activities. Independently checked atom and formal-charge balance for all four net reactions. This closes reaction-identity/balance evidence for these steps, not production catalog readiness or executable flux. GlmM requires an active phosphorylated state. The fully formed M1 founder may seed this state at T0 with explicit provenance; no unsupported pre-T0 activation reaction is needed. The implementation must preserve catalytic regeneration through turnover and connect damage/loss to D8 replacement. Finite sources for F6P, glutamine, acetyl-CoA and UTP, coproduct handling, profile pH mapping, cofactor readiness and kinetics remain open. No pathway code was added. See [M1-PG-CHEMICAL-IDENTITY-REGISTER.md](M1-PG-CHEMICAL-IDENTITY-REGISTER.md).

**BCC144 — production Glm species catalog (2026-12-08):** Added `crates/evosim-core/src/pg_chemistry.rs` with 12 production `MaterialDefinition` species for GlmS, GlmM and both GlmU activities. Each carries exact ChEBI ID, formula, formal charge and elemental stoichiometry. Added an explicit immutable catalog-extension function requiring a caller-supplied new catalog version; duplicate identities reject rather than overwrite. Tests cover species identity/version resolution and safe extension. Tests are authored, execution/CI pending. No profile run has yet selected the combined catalog, and no reaction/flux route is executable. Remaining: profile pH/speciation, finite F6P/glutamine/acetyl-CoA/UTP supply, coproduct destinations, profile-scoped transformation definitions and kinetic/capacity evidence.

**BCC144 verification:** exact implementation commit `0e0129cd9b4f68a0cec663061af57657eab10940` passed GitHub Actions CI run `48075553361` (workflow #2953): Rust engine job and GUI typecheck/build job both completed successfully. The Rust job's captured checks passed; this verifies compilation, formatting, Clippy and workspace tests as configured by CI, not biological flux.

 
**BCC145 — first-profile PG chemotype decision (2026-12-08; user reaffirmed 2026-12-10):** The first M1 profile selects meso-2,6-diaminopimelate (mDAP) at the MurE diamino-acid position. This is profile-owned, not a universal engine invariant or a complete named-species selection. The older AUD-126 L-Lys/D-Asp-bridge reference is superseded for this profile. D-Asp remains a separate D5 product and cannot substitute for mDAP. Cross-link architecture, species/speciation mapping, source/synthesis route, and executable MurE chemistry remain open. See [BCC145](BALANCED-CLOSURE-CYCLE-145-APPROVED-MDAP-PROKARYOTIC-PROFILE-DECISION.md).

**BCC182 — mDAP succinylase participant identity closure (2026-12-10):** Added exact ChEBI version-1 participant identities for the four downstream succinylase-pathway reactions DapD, DapC, DapE and DapF, reusing the existing THDPA, CoA, water, L-glutamate and mDAP entries. Formula/formal-charge regression tests cover all four reactions; catalog tests cover exact identity reuse and duplicate rejection. This closes participant identity and reaction-balance evidence only. Finite L-aspartate/pyruvate/ATP/NADP(H)/succinyl-CoA/glutamate/2-oxoglutarate supply, PLP pool/renewal, DapE metal catalytic support, enzyme capability, kinetics, profile source bindings and runtime transactions remain open. D6 remains non-executable. See [BCC182](BALANCED-CLOSURE-CYCLE-182-MDAP-SUCCINYLASE-IDENTITY-CLOSURE.md).


**BCC183 — DapC retained PLP cofactor decision (2026-12-10):** The first-profile succinyl-DAP aminotransferase function pins retained pyridoxal 5'-phosphate(2-) as its catalytic cofactor (ChEBI:597326; C8H8NO6P; charge −2). This is supported by the Rhea:11960 publication record and Fuchs et al. 2000's PLP-binding motif/enzymatic characterization. Added the exact version-1 PLP material definition, catalog extension/duplicate-rejection tests, a profile-owned `PeptidoglycanDapCCofactor` slot, and an exact material binding test. This is a catalytic cofactor, not a net reaction debit. Finite PLP amount/source/renewal and DapE's Zn/Co metal choice/occupancy remain open; no D6 reaction execution is claimed. See [BCC183](BALANCED-CLOSURE-CYCLE-183-DAPC-PLP-COFACTOR-DECISION.md).


**BCC184 — first-profile DapE zinc cofactor identity (2026-12-10):** Selects Zn2+ (ChEBI:29105; Zn; charge +2) as the first profile's retained catalytic metal identity for DapE. Evidence includes reviewed E. coli DapE annotation and tightly bound zinc in characterized M. tuberculosis DapE; Co2+ remains a valid alternative in other DapE homologues and may yield higher activity in some assays. Added exact catalog identity, duplicate-rejection test, profile-owned `PeptidoglycanDapEMetalCofactor` slot and exact material binding test. This is an identity decision only: metal occupancy (mono-/dinuclear), finite pool, source, replenishment, enzyme capacity and D6 execution remain open. See [BCC184](BALANCED-CLOSURE-CYCLE-184-DAPE-ZINC-COFACTOR-DECISION.md).

 
**BCC185 — finite environmental L-aspartate source evidence (2026-12-10):** The approved first-profile environmental uptake strategy now has a specific freshwater calibration reference: Lake Zurich field observations report ~2 nM mean dissolved free aspartate and 12–18 nM local peaks. This supports a heterogeneous aqueous source candidate, not a universal freshwater constant or an adopted M1 stock. Finite inventory remains `n = C × V_{aqueous}`; production M1 patch aqueous volume and hotspot distribution are not yet pinned. D4 exact aqueous L-aspartate source matching remains distinct from a transport/acquisition capability. See [BCC185](BALANCED-CLOSURE-CYCLE-185-L-ASPARTATE-FINITE-SOURCE-EVIDENCE.md).


**BCC186 — M1 reference patch geometry approved (2026-12-10):** First-profile M1 adopts 100 µm hex centre spacing and 100 µm effective depth. Derived area is 8.660254 × 10^-9 m² and geometric volume is 0.866025 nL per patch. `WorldGeometry::m1_reference(origin)` now exposes this calibrated geometry and a regression checks its derived dimensions. This does not set aqueous phase occupancy: finite inventories must use each patch's explicit aqueous volume. Fully aqueous L-aspartate calculations are upper bounds only. See [BCC186](BALANCED-CLOSURE-CYCLE-186-M1-REFERENCE-PATCH-GEOMETRY.md).


**BCC187 — initial suspended-phase evidence and biogenic-material boundary (2026-12-09):** The first-profile M1 world remains water-dominant at the BCC186 geometry (100 µm centre spacing × 100 µm depth; 0.866025 nL geometric capacity). Lake Zurich monitoring reports 2020 mean TSS 4.5 mg/L and median surface NVSS 0.47 mg/L; 2015 NVSS averaged 0.97 mg/L, so suspended loading varies by period. TSS includes biogenic material and must not be treated as mineral mass. Under EVO-MAT-002, do not seed pre-existing biological detritus; particulate biomass must originate from modeled organisms. Current monitoring evidence does not resolve the mineralogical split among quartz, kaolinite and calcite, so it does not authorize mineral-specific mass, density, size or phase-volume assumptions. Per-patch aqueous volumes and finite dissolved inventories remain open pending mineralogical evidence or an explicit decision to omit suspended minerals from the first M1 configuration. See [BCC187](BALANCED-CLOSURE-CYCLE-187-INITIAL-SUSPENDED-PHASE-EVIDENCE.md).


## BCC182 — Current M1 execution checkpoint (2026-12-09)

M1 work is active again; the immediate integration target is Issue #66, not another broad adaptive-resolution rewrite. The current implementation branch entering this work is `implementation/step-0-foundation` at `226f5a70ad336616e7588dc9fa585da4a01af479`. Merged PR #38/BCC162, PR #50/BCC164 and PR #53/BCC167 provide verified supported aggregate transaction accounting and D3 coupling (post-merge CI 48351442779 passed). ARF-1 policy/snapshot v4 is implemented; ARF-2 remains partial for amount/count and uncertainty semantics; ARF-3 remains partial for uncertain correlated-output inventories and interval-valued cofactor execution. Those unsupported classes are not blanket M1 prerequisites.

Existing proofs: D1→D2→D3 through mixed R6; D4→D5 through mixed R2. Issue #66 combines them into one founder/environment run with continuous revisions, exact ownership/material/quantity accounting, unchanged unresolved remainders/evidence, and rollback tests for insufficient stock, stale snapshots, wrong material/version/destination, ATP underflow and late commit failure. Synthetic coefficients remain software fixtures only.

After Issue #66: proceed with D6 using the approved mDAP succinylase route, then D7 assembly and D8 maintenance. Issue #67 engine-backed rendering is a required M1 acceptance artifact. M1 remains NOT DEMONSTRATED pending the full biological lifecycle and finite-horizon proof. Glm runtime compatibility and population scaling remain deferred absent a concrete dependency.


## BCC183 — Issue #66 positive-path integration verified (2026-12-10)

Draft PR #68 combines the existing D1→D2→D3 mixed-R6 proof and D4→D5 mixed-R2 proof in one founder, one finite environment, one SimulationState and one continuous revision chain. The integrated regression asserts each operation's committed revision and request/execution outcome, transaction history, finite aqueous L-glutamate debit, ATP debit/balance, and final preservation of the unresolved R6/R2 remainders and their evidence. Exact head `a9eb31f3fa2cdd1dbc23ef56beaec671a2cad030` passed CI run `48442183971`: `cargo fmt`, Clippy with warnings denied, all 503 workspace tests, and GUI typecheck/build.

PR #68 remains draft and Issue #66 remains OPEN. Remaining acceptance work: explicit combined-state failure/rollback cases for insufficient source, stale proposal/snapshot, wrong material version and destination, ATP underflow, and late commit failure. Each must assert no changes to affected environmental/organism owners, ATP, state revision, transaction registry, request outcome or execution history. Synthetic fixture quantities and coefficients remain test-only; no biological calibration claim is made.


**BCC187 provenance correction — 2026-12-10:** The 2015/2020 Lake County TSS/NVSS reports cited in the initial BCC187 draft refer to Lake Zurich, Illinois, not the Swiss Lake Zurich used by BCC185. Those values are not transferable and must not be used for M1 initialization. Swiss Lake Zurich particle evidence from Pronk et al. (2006; DOI 10.2166/ws.2006.004) is qualitative (clay particles/Al-Si composition and aggregation), while Wieland et al. (2001; DOI 10.1007/PL00001347) concerns settling-particle composition/flux, not baseline suspended concentration. A 2022 whiting-event mineralogy paper found during audit concerns Lake Geneva and is excluded. No defensible Swiss Lake Zurich baseline suspended mineral concentration plus mass-fraction set is currently established; keep solid loading and phase occupancy unresolved pending directly applicable evidence or an explicit first-M1 omission decision. No phase volume or finite inventory is inferred.


## M1 D6 finite-input gate — 2026-12-10

The current [D6 finite-input budget and phase-volume audit](M1-D6-FINITE-INPUT-BUDGET-AND-PHASE-VOLUME-AUDIT.md) consolidates exact material identities and open finite-source, energy, cofactor, coproduct and phase-volume dependencies. D6 remains non-executable. BCC187's Lake County TSS/NVSS references were corrected: they concern Lake Zurich, Illinois, not the Swiss Lake Zurich used by BCC185. The Illinois values are excluded from first-profile calibration; Swiss Lake Zurich particle sources are qualitative or settling-particle evidence only. No suspended mineral mass or aqueous phase volume is inferred.

**Immediate decision gate:** obtain directly applicable Swiss Lake Zurich water-column concentration/mineralogy to retain suspended mineral solids at M1 T0, or explicitly omit those solids from the initial M1 state while retaining suspended-phase capability for later inputs. Then derive per-patch aqueous volumes and close finite L-aspartate, pyruvate, succinyl-CoA, ATP/NADPH, L-glutamate, PLP and Zn2+ budgets before D6 execution. M1 remains NOT DEMONSTRATED.


## 2026-12-10 M1 D6 phase-volume decision update

The user approved omitting suspended mineral solids from the initial M1 T0 environment only; suspended-phase support remains in the engine for later environmental inputs. The approved 100 µm × 100 µm reference geometry gives 0.8660254… nL geometric capacity per patch. This does not establish the aqueous volume: V_aq = V_g − V_organic − V_organism/structure − V_other under the selected initial policy. BCC88 confirms spatial footprint is not volumetric occupancy and no authoritative organism/structure-to-patch volume mapping exists. Therefore exact per-patch aqueous volume, finite L-aspartate stock conversion and D6 execution remain blocked; no geometric-equals-aqueous assumption or guessed occupancy is permitted. See M1-D6-FINITE-INPUT-BUDGET-AND-PHASE-VOLUME-AUDIT.md.

## 2026-12-10 founder-volume scale check

Levin & Angert (2015; doi:10.1101/cshperspect.a019216) report 0.4–3.0 fL for several widely used bacterial models. Relative to the 866,025.4 fL M1 patch, this is 0.46–3.46 ppm. This supports evaluating a profile-scoped sub-grid founder-volume convention, but is not a measured M1 founder volume and is not a universal bacterial bound. No convention is approved yet; exact V_aq remains unresolved pending explicit founder size/occupancy and organic/other phase policy. See M1-D6-FINITE-INPUT-BUDGET-AND-PHASE-VOLUME-AUDIT.md.
## 2026-12-10 BCC188 — T0 aqueous volume decision closed

The user approved the complete profile-scoped T0 convention in [BCC188](BALANCED-CLOSURE-CYCLE-188-APPROVED-M1-T0-AQUEOUS-VOLUME-CONVENTION.md): omit suspended mineral and suspended organic particles; retain dissolved organics in solution; treat founder body volume as sub-grid at 100 µm environmental resolution while retaining intracellular state; and initialize no other non-aqueous environmental occupancy. Thus V_aq = V_g = 0.8660254… nL per patch is now closed for this T0 profile. Suspended-phase engine support remains available for later environmental inputs. The previous occupancy/aqueous-volume blocker is superseded for this initialization.

BCC185 concentrations convert to 1.73205×10⁻¹⁸ mol per patch at 2 nM, and 1.03923×10⁻¹⁷–1.55885×10⁻¹⁷ mol per patch at 12–18 nM. These are conditional per-patch values, not a world total. Next: select explicit hotspot locations/count and construct the finite heterogeneous L-aspartate environment stock. D6 remains non-executable until remaining input, cofactor, energy/redox, coproduct and capability gates close.

## Balanced closure follow-up — 2026-12-11: founder material and renderer

This follow-up preserves the existing nine-workstream roadmap and adds no new parallel checklist. Detailed evidence is in `docs/research/M1-MATERIAL-IDENTITY-AND-RENDERER-BRIDGE-NEXT-CLOSURE.md`.

**Material/structure result:** do not add generic PE/PG/cardiolipin class labels as exact production material stocks. Current membrane evidence supports only a broad glycerophospholipid reference class and candidate surface-density estimate; exact species/acyl-chain distribution and profile composition remain unresolved. Likewise, the PG surface-density estimate is not a complete polymer formula or mass: repeat-unit/crosslink chemistry, carrier lifecycle and constituent boundary remain unresolved. Keep the existing MreB identity reference separate from scaffold stock; total cellular MreB abundance does not establish polymerized scaffold quantity or mechanical resistance. Reuse existing material catalog, target-demand, constituent and structure-owned regional allocation machinery when these boundaries are resolved.

**Renderer result:** confirmed that `SimulationSnapshot` already exposes the authoritative world, runtime state, tick, engine/schema versions and revision; runtime owns organism aggregates and spatial occupancy; the versioned state owns the transaction registry. The current snapshot is a Rust clone/restore object, not a wire format. The inspected workspace contains only `evosim-core`, with no renderer-specific serialization projection, WASM wrapper or local API. Implement a small versioned Rust-owned renderer projection from the snapshot and existing transaction registry, then expose it through the smallest compatible bridge. Evaluate WASM first, subject to target compatibility; use a local API only if WASM is impractical. Do not serialize the entire domain object graph or create parallel simulation/transaction state.

**Next visible acceptance slice:** render the actual 721-patch world and exact-profile founder at T0 from the authoritative Rust state; show approved capsule geometry, explicit unresolved membrane/PG thickness and composition, local material provenance, state revision and committed transaction inspection. No mock founder/world or fabricated thickness. The initializer and renderer bridge are not yet implemented.

**Status boundary:** this pass is source/documentation audit only. No founder initializer, production membrane/PG inventory, renderer projection, serialization bridge or new test/CI result is claimed. M1 remains NOT DEMONSTRATED.
