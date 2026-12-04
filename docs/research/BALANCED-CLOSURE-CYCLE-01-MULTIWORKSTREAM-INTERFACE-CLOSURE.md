# Balanced Closure Cycle 1 — Multi-Workstream Interface Closure Pass

**Record:** BCC1-IFC-01  
**Date:** 2026-12-04  
**Status:** Cross-workstream interface disposition; no new biological mechanism or quantitative parameter approved.  
**Authority:** AUD-089, AUD-105–130; BCC1-WP-01; BCC1-M1-CAP-01; BCC1-M1-GRAPH-01; authoritative tldraw pages for material, environment, structures/information, viability, transformations/processes, software architecture and data contracts.

## 1. Purpose

Advance shared M1 closure dependencies together after the capability-to-realizer graph. This pass defines the minimum interfaces and honest status across environmental sources, operation energy, structure lifecycle, information expression, vertical spatial relations, and executable traceability. It does not claim any major biological route is closed. Unknown quantities remain unresolved; missing values are not zero. Candidate source and realizer classes are not approved inventory or selected mechanisms.

## 2. Cross-workstream disposition

| Workstream | Established | Interface clarified in this pass | Still open |
|---|---|---|---|
| Environment/source | Controlled aqueous, chemically defined, low-oxygen/anaerobic M1 environment; finite patch-local inventories; no external biological biomass/detritus/waste | Every source candidate requires abiotic provenance, chemical identity, patch ownership, finite quantity/basis, access condition and first acquisition operation | Actual source species/quantities, N/P/S routes, cofactors, gradients and recipe |
| Material/constituents | One acquired-material inventory; N/P/S as constituent metadata; typed precursor identities where compatibility requires | Source → D4 acquired inventory → D5 processed intermediate → D6 functional material → D7 structure-owned incorporation; outputs/residuals require explicit disposition | Complete source-to-precursor routes, constituent partitions, target recipes and capacities |
| Energy | One authoritative ATP ledger; D1 and passive water direct ATP effects are zero; D2 approved +2 abstract ATP per glucose-equivalent reacted | Every operation receives ATP and separately modeled work/energy status; unresolved required effects block quantitative execution | Initial ATP reserve/floor, D3 and D4–D8 effects, D2 co-inputs/capacity and maintenance costs |
| Structures | Aggregate membrane, PG and machinery structures; PG distinct from R8; D7 assembles, D8 coordinates | Common lifecycle intents for assembly, condition change, repair, replacement, remodeling, deliberate dismantling/recovery and causal loss | Concrete routes, triggers, operation decomposition, materials/energy, mechanics and residuals |
| Information | Functional/opaque Information Foundation closed; payload and physical carrier separate; genotype, expression and activity distinct | Essential capability must reference expressed functional machinery; replacement traces through material, energy, assembly and expression | Minimum expression/translation realizer classes, dependency order, replacement route and schema mapping |
| Spatial | Finite pointy-top axial-hex horizontal world, six edge-neighbors, no wraparound; explicit organism position/heading/footprint; uniform depth and stacking | Vertical adjacency/access are explicit relations, never inferred from horizontal adjacency; local access follows actual footprint membership | Inter-layer adjacency/transport/boundaries, footprint-to-layer mapping, vertical movement and physical coupling |
| Executable architecture | State ownership and transaction contracts specified; AUD-089 atomic commit; phase-based execution and active-execution state specified | Each authoritative variable has one owner/mutation authority; each effect maps to request/evaluation/commit and acceptance case | Exact schema/API/serialization reconciliation, code verification, scheduler/conflict policy, persistence/recovery and executed tests |

## 3. Environmental source and precursor interface

A source candidate is not usable merely because a chemical name appears in a profile. Before acquisition, the profile must identify: permitted abiotic provenance; chemical identity and represented form; local patch owner; finite quantity and unit/basis; availability condition; acquisition operation; subsequent processing route; constituent accounting; and outputs, coproducts and residuals.

Do not create separate spendable N/P/S pools. Their elemental content remains constituent metadata within the one acquired-material inventory and typed intermediates.

| Requirement | Candidate source class (not selected) | First interface | Status |
|---|---|---|---|
| Carbon/energy | Defined abiotic glucose source | D1 selective passive uptake into R6; D2 conversion | Abstract profile route selected; source quantity, gradient and transporter realizer open |
| Nitrogen | Chemically defined abiotic inorganic nitrogen candidate(s) | D4 acquisition, then compatible D5 processing or justified direct route | Candidate class only; species and route undecided |
| Phosphorus | Chemically defined abiotic inorganic phosphate candidate | D4 acquisition and compatible processing/synthesis | Candidate class only; source and route undecided |
| Sulfur | Chemically defined abiotic inorganic sulfur candidate(s) | D4 acquisition and compatible processing/synthesis | Candidate class only; species and route undecided |
| PG precursors | UDP-sugar, amino-acid/stem/bridge precursor classes and reusable undecaprenyl carrier states from AUD-126/129 | D5/D6 production/loading; PG-specific D7 incorporation | Required reference identities established; source routes and operation details open |
| Membrane precursors | Compatible glycerophospholipid/ester-linked fatty-acyl and headgroup/backbone constituent classes | D5/D6 production or processing; membrane-targeted D7 incorporation | Reference class established; exact recipe/source route open |
| Essential machinery inputs | Compatible amino-acid, nucleotide, cofactor and other constituent classes | D4/D5/D6 as justified by selected expression/maintenance system | Derive from realizer dependencies; no complete inventory selected |

These are not commitments to particular salts, amino acids, vitamins, cofactors, concentrations or a growth-medium recipe. No complex biological extract is introduced.

## 4. Operation-level energy status matrix

| Operation/path | Material effect | Direct ATP effect | Other work/energy | Feasibility |
|---|---|---:|---|---|
| D1 passive glucose uptake | Local environment debit = organism R6 credit | 0 | Passive gradient/interface; no separate work law selected | ATP known; transporter/gradient/capacity open |
| D2 homolactic fermentation | R6 glucose-equivalent converted to lactate-equivalent product | +2 ATP per glucose-equivalent reacted | No shadow chemical-energy ledger | Yield known at approved abstraction; co-inputs/capacity/machinery open |
| D3 product export | Organism product debit = local environment credit | Unresolved | Transport coupling/work unresolved | Conditional; no ATP-neutral assumption |
| Passive water exchange | Equal local environmental water/R1 transfer | 0 | Turgor/mechanical/storage/dissipation separate if represented | Direct ATP known; flux/physical coupling open |
| D4 source acquisition | Environmental source debit = acquired-material credit | Unresolved | Transport/work if represented | Route-specific effect open |
| D5 source processing | Typed inputs converted to accounted intermediates/products/residuals | Unresolved | Route-specific work if represented | Route-specific effect open |
| D6 functional-material synthesis | Compatible inputs debit; target material and coproducts/residuals credit | Unresolved | Biosynthetic coupling/work if represented | Route-specific effect open |
| D7 structure assembly | Free functional material debited; structure-owned composition credited | Unresolved | Assembly/insertion work if represented | Route-specific effect open |
| D8 lifecycle coordination | D8 changes process state; underlying atomic operations change biology | No independent D8 effect | Underlying operations own effects | No shadow ledger; underlying effects open |
| Deconstruction/recovery | Structure material transferred only where recoverable and explicitly modeled | Unresolved | Work/disposition if represented | Recovery is not universal |
| Causal loss/degradation | Structure/material loss and residual disposition explicit | Unresolved | Degradation/dissipation if represented | Distinct from deconstruction; route open |
| Machinery expression/replacement | Precursors become new functional machinery/structure | Unresolved | Expression, synthesis, maturation and assembly if represented | M1 replacement route open |

Do not infer universal ATP-per-operation, ATP-per-mass or ATP-per-repeat coefficients. Do not assign zero to an unresolved required effect. D8–D10 add no independent ledger effects; their underlying atomic operations do.

## 5. Shared structure lifecycle interface

Apply common lifecycle vocabulary to membrane, PG and essential machinery while retaining target-specific composition and operations.

| Lifecycle intent | Required interface | Prohibited shortcut |
|---|---|---|
| Founder initialization | G1 manifest declares owner, composition/typed constituents, location class, condition, functional properties and capacity | Fabricated pre-t0 transactions or treating founder seed as post-t0 synthesis |
| Functional operation | Capability evaluation reads structure condition and compatible environment | Capability available solely because a name/boolean exists |
| Condition change/damage | Explicit cause/model, versioned condition state and causal record/observation | Silent degradation or unowned mutation |
| Repair | Target-specific inputs, operation, energy, before/after condition and residual accounting | Free condition reset |
| Replacement | D5/D6 supply, D7 incorporation, explicit old-structure disposition | Overwriting old structure without material disposition |
| Remodeling | Explicit removal/addition and constituent/carrier accounting | Untracked structural edit |
| Deliberate deconstruction/recovery | Use existing mvs.functional_structure.deconstruction_recovery; recovered material and residuals explicit | Assuming all structure material is recoverable |
| Causal loss/degradation | Use existing mvs.functional_structure.loss_degradation; cause and residual destination explicit | Treating loss as deconstruction or automatically crediting recovered inventory |

D8 coordinates only; it cannot own structure material, ATP or recovery pools. D7 targets must remain distinct for membrane, PG and other assemblies. No new canonical operation IDs are introduced here.

## 6. Minimum information-expression interface

The Information Foundation remains functionally/opaquely represented. The M1 capability graph requires the following functional realizer classes to be accounted for without choosing exact genes, sequences or molecule agents:

1. **Heritable-template retention/access:** finite payload is distinct from its physical carrier and accessible to expression.
2. **Template reading and message handling:** instructions become expression-usable state.
3. **Monomer activation/delivery:** compatible amino-acid building blocks are made available to polymerization.
4. **Instruction-directed polymerization:** functional protein-like machinery is produced.
5. **Maturation/folding/assembly:** products reach functional condition and correct structure ownership.
6. **Expression/regulatory control:** expressed capability, activity and capacity respond to represented state/environment.

These are functional sub-capabilities, not an adopted gene set. The founder may seed the complete t0 information system and already expressed machinery. After t0, replacement of essential machinery must trace through source acquisition, typed precursor processing, synthesis, energy, assembly and capability re-evaluation.

M1 retention/expression is not M2 reproduction. mvs.heritable_state.template_copy and allocation of a distinct physical R10 carrier remain lineage dependencies unless separately justified. Payload copying does not synthesize or allocate its carrier.

Open: minimum expression machinery/dependency order; which expression functions must operate continuously; amino-acid/nucleotide/cofactor sources; operation granularity/energy; mapping from heritable configuration to expressed capability.

## 7. Vertical stacked-layer spatial interface

Established geometry is unchanged: finite pointy-top axial-hex horizontal patches; six horizontal edge-neighbors; no wraparound; uniform patch depth; 3D by stacking; explicit organism position, heading and multi-patch footprint; local access follows footprint; no automatic pooling.

Minimum additional constraints:
1. Patch identity distinguishes horizontal axial location from vertical layer index.
2. Vertical adjacency is an explicit configured relation, not implied by horizontal six-neighbor adjacency.
3. Inter-layer transfer is allowed only with an explicit vertical connection and compatible transfer rule.
4. Organism occupancy/footprint across layers is explicit and validated; horizontal headings do not imply vertical movement.
5. Top/bottom or disconnected-layer boundaries are explicit where relevant.
6. A single-layer M1 world remains valid without vertical edges or vertical transport.
7. Geometry/volume/contact derive only from approved shared configuration; no layer thickness, inter-layer distance, transport coefficient or cell-to-layer mapping is invented here.

This does not enable vertical movement or inter-layer transport in M1. Exact topology, adjacency, footprint mapping and physical calibration remain open.

## 8. Authoritative state and transaction traceability

Reuse the existing Step 6/7 contract architecture; do not create a parallel schema.

| State/effect | Authoritative owner | Derived/configuration distinction | Mutation/trace |
|---|---|---|---|
| Environmental source inventory/conditions | Environment patch | Geometry/initial profile are configuration; access/gradients are derived | D1/D4 or selected local transfer; atomic environment debit/organism credit |
| Acquired material and typed intermediates | Organism material inventory | Elemental composition is metadata, not a second inventory | D5/D6 with constituent and residual accounting |
| ATP reserve | Organism energy ledger | Diagnostics do not create another ATP pool | Each energy-changing operation records exact effect and basis |
| Membrane, PG and machinery composition/condition | Owning structure | Capability/capacity derived from realizer, expression, structure and environment | D7 and explicit lifecycle/loss operations |
| Heritable payload and physical carrier | Separate authoritative owners | Expressed phenotype/activity are not genotype | Expression authority; template_copy only in approved lineage scope |
| Position/heading/footprint | Organism live spatial state; initial values from versioned run configuration | Occupancy and patch-center geometry derived/validated | Approved spatial transition; local access checked against footprint |
| Process/request/execution/transaction | Existing process/transaction record owners | Process status is not biological inventory | AUD-089 request/evaluation/atomic commit and provenance |

Each acceptance case identifies initial authoritative state, request/operation, expected owner deltas, forbidden side effects, failure behavior, idempotency/retry behavior and evidence source. Tests remain specified until executed against implementation.

## 9. Integrated acceptance additions

| ID | Acceptance requirement | Invariant | Status |
|---|---|---|---|
| IFC-01 | Source provenance and finite inventory | No source without identity, patch owner, quantity/basis and provenance | Specified; inventory open |
| IFC-02 | Constituent conservation through D4–D7 | Inputs, products, coproducts, residuals and incorporation reconcile | Specified; routes open |
| IFC-03 | Operation energy completeness | Every enabled operation has known or unresolved status; unresolved required effects block quantitative execution | Specified; many effects open |
| IFC-04 | Structure lifecycle separation | Repair, replacement, remodeling, recovery and causal loss remain distinct | Specified; detailed routes open |
| IFC-05 | Machinery replacement continuity | Essential replacement traces through expression, materials, energy and assembly | Specified; route open |
| IFC-06 | Payload/carrier separation | Payload copy cannot create or allocate physical carrier | Existing rule; tests not executed |
| IFC-07 | Vertical adjacency explicitness | No inter-layer transfer/occupancy inferred from horizontal adjacency | Specified; topology open |
| IFC-08 | Single-layer baseline | M1 remains valid without vertical edges or vertical movement | Specified; test not executed |
| IFC-09 | Single-owner traceability | One authoritative owner per physical quantity; every mutation has one authorizing transaction | Existing contract; code verification open |
| IFC-10 | Finite-horizon M1 viability | Seven essential functions persist under finite resources without unaccounted changes | Not established; no test/simulation claimed |

## 10. M1 disposition and next pass

**Conceptually established:** source-to-function sequence; energy-status vocabulary; lifecycle intent separation; minimum information-expression functional interfaces; explicit vertical adjacency requirement; owner/transaction mapping through existing contracts.

**Specified but route-open:** abiotic nutrient/precursor supply; D4–D7 routes; D3–D8 energy effects; membrane/PG/machinery repair and replacement; information-system replacement; vertical transfer/occupancy; exact schema and scheduler integration.

**Deferred:** reproduction/template copying and offspring establishment remain M2; growth remains optional for M1. Movement remains an MVS scope requirement but its mechanics/cost are open.

The next deliverable is a compact **M1 route feasibility ledger**: one row per enabled operation/capability carrying source, typed input, output/disposition, realizer, structure, ATP status, spatial access, transaction owner and acceptance case. Use glucose and water as control rows, then open precursor, maintenance and information-replacement rows without selecting unsupported mechanisms. In parallel, inspect repository source to verify the board's partial Step 0.1 implementation claim and map actual code/schema coverage.

No subsystem closes in isolation. A route closes only when material, energy, realizer, structure, spatial and transaction dependencies agree.

## 11. Non-claims

No chemical recipe, nutrient species, enzyme/gene inventory, exact expression machinery, PG operation decomposition, ATP coefficient, kinetic law, vertical adjacency topology, geometry calibration, scheduler policy or runtime schema is selected. No code implementation, executed test, simulation or M1 viability is claimed.


## 12. Evidence-backed route-screen refinement — 2026-12-04

A literature screen has now made four cross-workstream dependencies concrete without selecting new biology:

- **Glucose transport and energy are coupled:** *L. lactis* reference routes include PEP-driven PTS group translocation and proton-motive-force-dependent GlcU transport followed by glucokinase. PTS couples transport to chemical conversion, while GlcU consumes an ion gradient. Therefore D1's zero direct ATP effect must not be misread as zero total energetic cost; D1/D2 mapping remains open until the chosen architecture and conversion boundary are explicit.
- **The approved D-Asp PG bridge consumes ATP:** RacD forms D-Asp from L-Asp and ATP-dependent AslA attaches it to the UDP-MurNAc-pentapeptide precursor. AsnH-mediated amidation is separate and profile-variable. This creates a concrete L-Asp source dependency and D6 energy obligation.
- **Amino-acid availability cannot be generalized from the species label:** defined-medium requirements are strain-dependent; one *L. lactis* C2 study documents multiple supplied amino-acid requirements. The M1 founder profile must not silently assume universal amino-acid prototrophy.
- **Membrane renewal has a distinct precursor/energy path:** the reference fatty-acid pathway uses acetyl-CoA, malonyl-CoA, ACP and NADPH; downstream phospholipid assembly remains incompletely assigned in the cited *L. lactis* study.

References and route implications are recorded in [M1 Route Feasibility Ledger §8](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md). These are candidate-route constraints only; no transporter, strain, nutrient recipe, gene inventory, stoichiometric coefficient or new biological mechanism is selected. No workstream is declared closed.


## 13. Step 0.1 integration boundary refinement — 2026-12-04

Follow-on source inspection establishes that the phase-volume ledger currently belongs to the initial `Patch`/`World` configuration and is validated against geometric capacity; no post-construction transaction-facing update API was found in the inspected environment/configuration code. The next decision is whether this is intentionally static patch metadata or dynamic authoritative environmental state. If dynamic, its changes must commit atomically with associated material changes under AUD-089. No runtime mutator should be added before this ownership question is resolved.

Density properties are version-pinned metadata with catalog linkage; no conversion operation was found in the inspected material module. Conversion remains unestablished and must require a compatible density basis/phase and approved volume convention.

The inspected environment module exposes horizontal axial adjacency and one effective depth parameter, but no vertical layer coordinate/adjacency/transport relation. This does not change the approved uniform-depth stacking model; multi-layer code support is simply unverified and is not needed for the single-layer M1 profile. Detailed source findings are in [M1 Route Feasibility Ledger §9](BALANCED-CLOSURE-CYCLE-01-M1-ROUTE-FEASIBILITY-LEDGER.md).
