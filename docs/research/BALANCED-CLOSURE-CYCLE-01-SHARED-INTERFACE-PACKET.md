# Balanced Closure Cycle 1 — Shared Interface Work Packet

**Record:** BCC1-WP-01  
**Date:** 2026-12-04  
**Status:** Cross-system interface map specified; route closure, implementation and validation remain open.  
**Authority:** AUD-089, AUD-101–110, AUD-117–130, BCC1-GAP-001.

## 1. Purpose and status rules

This packet advances material, energy, structures, information, processes, spatial representation and executable traceability together. It reconciles existing approved contracts; it does not approve new mechanisms or parameters.

- **Established:** directly stated by an approved contract at its declared abstraction.
- **Specified / open:** an abstract interface exists, but required profile inputs or evidence remain absent.
- **Conditional:** applies only if the selected profile enables the target or mode.
- **Not established:** no defensible route or value is currently available.

Unknown is not zero. Founder time-zero initialization is not post-time-zero synthesis or maintenance. Acceptance cases in prior audits remain specified, not executed.

## 2. Shared source-to-function map

| Path / function | Source and ownership sequence | Established transaction boundary | Energy status | Capability / structure dependencies | Remaining closure |
|---|---|---|---|---|---|
| Glucose fermentation | Local environmental glucose → D1 → organism R6 glucose-equivalent → D2 → organism-associated lactate product + ATP (E) → optional D3 → local environmental lactate output | D1, D2 and D3 are separate atomic operations. D1 transfers; D2 converts; D3 separately exports. | D1 exactly 0 ATP; D2 +2 abstract ATP per glucose-equivalent reacted; D3 export coupling unresolved. | Functional membrane and compatible passive glucose transport; homolactic pathway machinery; optional product-export capability. | Internal free-glucose activity/gradient, kinetics, transporter abundance/assembly, capacities, D3 route/coupling and machinery/bootstrap status. |
| Water exchange | One local patch environmental-water material ↔ organism-owned R1 | mvs.water.passive_membrane_exchange v1: signed net passive transfer, equal source debit/destination credit, one atomic commit. No environmental R1 or nonlocal pooling. | Direct ATP delta exactly 0. Any represented mechanical/turgor/elastic energy effect is separate and accounted. | Cytoplasmic membrane is selective barrier; PG is mechanical wall. Finite membrane permeability baseline; channel realizers optional. | Quantity units, osmotic/water-potential derivation, flux law, permeability/area scaling, time basis, volume/turgor/PG mechanics and calibration. |
| Essential structure creation | Environmental source → D4 acquired-material inventory → D5 typed constituent-bearing intermediates → D6 functional-material pool(s) → D7 structure-owned composition | D4 acquires complete source material; D5 processes compatible acquired source and accounts outputs; D6 target-specific synthesis; D7 separately incorporates compatible material. Each is its own operation/commit. | D4–D7 route-specific ATP/energy effects unresolved unless a particular definition establishes a value. | Acquisition, processing, synthesis and assembly capabilities, each with physical realizers, material/energy prerequisites and maintenance. | Source species/accessibility, D5 products/constituent partitions, complete D6 co-input recipes, D7 target composition/organization, machinery, ATP effects and residuals. |
| PG maintenance / repair | Existing PG + damage/condition event → D8 coordination → precursor supply/synthesis → PG-specific D7 incorporation and/or explicit loss/deconstruction | D8 owns process state only. D7 assembly, deconstruction/recovery and loss/degradation are distinct atomic operations. No automatic recovery or reversal. | PG synthesis, insertion, remodeling, repair and loss energy effects unresolved unless specifically declared. | PG synthesis/assembly/remodeling capabilities and realizers; G2 must resolve valid founder seed or independent bootstrap routes. | Causal damage/loss model, operation granularity, precursor routes, D6/D7 mapping, machinery, repair criteria, dispositions and energy. **No post-t0 self-maintenance route is currently closed.** |
| Information maintenance / copying | Founder heritable payload + physical carrier; for copying, parent template + separately available destination carrier → template_copy creates copied payload → separate allocation/assembly/establishment | Payload and physical R10 carrier are distinct. Copying does not synthesize carrier. D9 coordinates; underlying operations own commits. | Copying requires material and energy in principle; exact source, conversion, ATP and costs unresolved. | Founder may seed information, carrier and expression/translation machinery. Post-t0 copying requires physical realizer and valid destination carrier. | Founder information/translation dependencies, copy chemistry/energy, carrier recipe/allocation, expression-to-capability link; M2 establishment remains separate. |
| Spatial exchange and structure coupling | Environment-local patch material → organism boundary contact → organism-owned pool/structure | Local exchange names one patch and source/destination. No automatic pooling over footprint. Patch depth uniform; 3D by stacking. | Spatial transport does not create energy; underlying operations own energy effects. | Membrane area/contact and PG mechanical response depend on organism/patch geometry. Intracellular resolution remains coarse and independent of world-layer depth. | Vertical inter-layer adjacency/transport/boundaries and how layers compose organism footprint; exact configured d/h values; mapping of reference cell geometry/capsule to occupied hex patches; contact area/transport interface; cell volume, turgor and PG mechanics; numerical environmental transport laws/calibration; any justified sub-patch refinement. |
| Executable traceability | Authoritative snapshot → OperationRequest → evaluation/proposal/validation → atomic Transaction/Commit → resulting authoritative state | ProcessDefinition → ProcessExecution → ExecutionAttempt → OperationRequest → OperationExecution history/outcome → Transaction/Commit. | Energy effects commit atomically with material and structure effects. | Capability availability and conditions evaluated from authoritative snapshot; process metadata does not mutate biology. | Canonical schema, identifiers/versioning, snapshot model, concurrency/arbitration, failure reconciliation, integrated acceptance harness and executed evidence. |

## 3. Operation-level energy status

| Operation | Material/state effect | ATP status | Other energy / physical work | Disposition |
|---|---|---|---|---|
| D1 passive glucose uptake | Environment glucose → R6 | Established zero | Passive gradient and transport capability still required | Abstract ledger specified; kinetics/machinery open |
| D2 strict homolactic v1 | R6 consumed; lactate-equivalent product +2 per glucose-equivalent | Established +2 abstract ATP per glucose-equivalent | Redox recycling within aggregate pathway capability | Abstract ledger specified; route calibration open |
| D3 lactate release | Organism lactate → local environment | Unresolved | Export mechanism/coupling unresolved | Must not be assigned zero |
| D4 acquisition | Local source → acquired inventory | Unresolved | Source access/transport prerequisites | Must not be assigned zero |
| D5 processing | Acquired source → typed intermediates + coproducts/residuals | Unresolved | Processing machinery/cofactors unresolved | Routes open |
| D6 synthesis, each target | Complete typed inputs → functional product(s) + coproducts/residuals | Unresolved per target | Biosynthetic machinery/coupling unresolved | Recipes open |
| D7 assembly, each target | Free functional material → structure-owned material | Unresolved per target | Assembly work/machinery unresolved | Target composition open |
| Passive water exchange | Environmental water ↔ R1 | Established zero direct ATP | Represented mechanical/turgor energy separately | Physical law/parameters open |
| Template copying | Parent payload → copied payload associated with separate carrier | Material/energy required; amount and ATP coupling unresolved | Exact source/conversion unresolved | Not quantitatively executable |
| Deconstruction/recovery | Incorporated structure → actually recovered material + explicit residuals | Unresolved | Recovery mechanism/work unresolved | No assumed yield |
| Loss/degradation | Valid structure → nonfunctional/lost state + actual dispositions | Unresolved | Causal mechanism-specific | No assumed recovery |
| D8/D9/D10 coordination | Orchestration metadata and requests only | No direct ledger ownership | Underlying operations carry physical effects | Process-level sequence is non-atomic |

**Energy gate:** A quantitatively evaluated operation cannot proceed where required energy coupling, reserve requirement or physical realizer is unresolved. A known zero direct ATP effect is not a claim of zero total energetic consequence.

## 4. Shared structure lifecycle and ownership

| Structure/state | Founder time-zero boundary | Post-t0 creation/change | Maintenance/loss | Authoritative owner |
|---|---|---|---|---|
| Cytoplasmic membrane | May be initialized complete and functional with declared composition, condition and permeability | D6-compatible synthesis + D7 membrane-target assembly/extension; recipes open | D8 coordinates; repair/replacement/removal/loss require distinct underlying operations | Membrane structure-owned composition, condition and derived functional properties |
| PG sacculus | May be initialized as complete aggregate sacculus with approved chemotype descriptor | Typed precursors/carrier states via explicit supply and D6-compatible operations; PG-specific D7 assembly | D8 coordinates insertion/remodeling/repair/replacement/turnover; causal loss and deliberate deconstruction distinct | One aggregate PG sacculus, composition, integrity/condition and required mechanical properties |
| Essential machinery | May be initialized as present, functional aggregate realizer(s) | D6 produces functional materials; D7 internal machinery target assembles compatible components | D8 coordinates maintenance/replacement; causal loss and recovery explicit | Structure-owned machinery inventory and condition; capability is evaluated, not a separate physical stock |
| Heritable information | Founder payload may be initialized with provenance | template_copy creates new payload; carrier/material allocation separate | Information version/lineage history; physical carrier has separate lifecycle | Heritable-state record; R10 carrier inventory/structure distinct |
| Environmental water / R1 | Environment water and founder R1 may be independently initialized | Passive exchange transfers equal quantities between one local patch and organism R1 | Bound/chemically incorporated water leaves free pool | Environment patch water and organism R1 are separate owners |

Deliberate deconstruction/recovery removes material from valid structural organization and credits only what is actually recovered. Causal loss/degradation changes valid/functioning status and records actual dispositions; material may remain present but nonfunctional. Neither implies a universal reverse synthesis route.

## 5. Founder information and capability dependency map

For each capability, G2 requires versioned scope/conditions, physical realizer(s), material/cofactor requirements, energy coupling, environmental prerequisites, supporting capabilities, condition/capacity, alternatives and initialization status.

| Capability class | Physical realizer class (not a molecular selection) | Key dependencies | Initial/post-t0 status |
|---|---|---|---|
| Boundary integrity and selective exchange | Functional cytoplasmic membrane + compatible transport realizer(s) | Membrane condition/permeability, local patch access, glucose/water driving conditions | Founder may seed; post-t0 assembly/maintenance open |
| Homolactic fermentation | Aggregate metabolic pathway machinery | R6 glucose-equivalent, required materials/cofactors, ATP state and product headroom | Founder may seed; machinery/upkeep graph open |
| Source acquisition and processing | Acquisition/processing capability realizers | Accessible abiotic source, transport/access, D4/D5 route, cofactors and energy | Selected precursor supply not closed |
| Functional-material synthesis | Target-specific biosynthetic machinery | Typed precursors, co-inputs, energy, capacity and valid products/residuals | Founder may seed; D6 recipes/realizers open |
| Membrane / PG / machinery assembly | Target-compatible assembly machinery | Compatible materials, organization, energy and D7 target contract | Founder may seed; post-t0 routes partial/open |
| Information expression / translation | Information-reading and protein-production capability classes | Founder payload, physical carrier, functional machinery, materials and energy | Founder may seed; exact minimum M1 inventory/dependencies open |
| Information copying | Heritable-information copying machinery | Parent template, distinct destination carrier, material and energy | Not needed merely to initialize founder; M2 route open |
| Osmotic response beyond passive water | Optional solute/ion regulation realizers | Separate material/energy transactions and environmental state | Not assumed mandatory; enable only if M1 criteria require |
| Maintenance / repair / loss | Condition/damage handling, repair/replacement realizers and causal loss pathways | Structures, materials, energy, operation graph and explicit triggers | Post-t0 sufficiency open |
| Coordination | Regulation/process control physically realized by founder machinery | Genome-configured process definitions, current state, capability and operation contracts | Founder may seed; expression/realizer dependencies open |

**Bootstrap rule:** a dependency cycle is not automatically impossible. A valid founder-seeded capability or independent alternative may resolve it. The founder allowance applies only at t0; descendants and post-t0 changes require ordinary operations and accounting. A capability label alone is not proof that a realizer exists.

## 6. Minimum spatial contract

| Spatial field / relation | Purpose | Status |
|---|---|---|
| Patch identity and local material inventories | D1/D3/D4/water exchange name specific source/destination patch | Stable patchId and axial (q,r) identity; local ownership and patch schema approved |
| Horizontal patch topology | Identify finite pointy-top axial-hex set, six edge-sharing neighbors and no-wrap boundary | Established; not an open gap |
| Uniform depth and layer identity | Preserve approved uniform-depth patch geometry and represent 3D by stacking | Uniform depth/stacking approved; vertical inter-layer connection rules open |
| Organism footprint/contact boundary | Identify accessible local material and membrane contact extent | Explicit multi-patch footprint and local access established; contact-area/transport mapping open |
| Organism position, heading, footprint and movement | Determine patch access and validate movement through the world | Cartesian position, heading and explicit footprint are separate; twelve 30° headings and patch-center mapping are specified. Exact movement/interpolation/path mechanics and cell-geometry-to-footprint mapping remain open |
| Geometry and physical quantities | Shared World d/h reference; regular-hex side/area/volume and patch-center coordinates derived; SI units | Framework specified; numeric d/h and calibration open |
| Membrane area, cell volume and PG mechanics | Couple transport contact, R1/osmotic state, turgor, wall constraints and damage | Required relations identified; quantitative model open |
| Intracellular spatial coordinate | Not needed by current coarse-grained contracts absent a discriminating outcome | Not required by default; refinement case needed |

Refine spatial resolution only when an outcome cannot be represented faithfully at current resolution and a test can discriminate the finer representation. No molecule/protein/lipid coordinates are introduced.

## 7. Authoritative-variable and transaction traceability starter

| Quantity | Authoritative owner | Derived/configuration distinction | Updating operation / record | Acceptance evidence |
|---|---|---|---|---|
| Environmental glucose/water/lactate and abiotic sources | Specific environment patch material inventory | Local quantity authoritative; accessibility derived from spatial/contact and capability | D1/D3/D4/water exchange or explicit boundary transaction | Locality, finite source, equal transfer, no nonlocal pooling |
| Acquired source material | Organism acquired-material inventory | N/P/S are composition metadata, not separate spendable pools | D4 | Whole-source transfer; no duplicate inventory |
| Typed intermediates / functional R1–R10 pools | Organism-owned material pool by identity/form | Amount authoritative; compatible descriptors typed | D5/D6 and explicit operations | Complete input/output constituent and residual balance |
| ATP reserve E | One organism-owned energy ledger | Spendable energy; no substrate-energy shadow inventory | Owning atomic operation | No overdraw/duplicate credit; unresolved cost not zero |
| Membrane / PG / machinery composition and condition | Each structure's incorporated composition and structural state | Capability/function derived from structure + machinery + conditions | D7, repair/replacement, deconstruction, loss operations | Free-pool debit equals incorporated amount; loss dispositions explicit |
| Carrier states | One conserved carrier-equivalent inventory partitioned into mutually exclusive states | Carrier scaffold and cargo distinct | Explicit loading/translocation/recycling operations where defined | No carrier duplication or cargo/carrier double ownership |
| Heritable payload and lineage | Heritable-state record | Genotype/configuration separate from expression and physiology | template_copy and any separately approved modification | Payload copy does not create physical carrier |
| Physical information-bearing carrier | R10/carrier material inventory and allocation owner | Carrier distinct from payload | D6 carrier synthesis or transfer/allocation | Source and destination ownership reconcile |
| Capability availability | Derived from realizer(s), condition, dependencies, expression and environment | Not a free-standing boolean or material stock | Evaluation against authoritative snapshot | Every required capability maps to realizer or remains unresolved/disabled |
| Process invocation and attempts | ProcessDefinition / ProcessExecution / ExecutionAttempt | Orchestration metadata, not biological inventory | Process lifecycle transitions | Identity, retry, failure and prior-commit preservation |
| Operation request and transaction | OperationRequest / OperationExecution / Transaction | Request is intent; transaction is authoritative committed effect | AUD-089 engine | Idempotency, atomicity, provenance, owner and state version |
| Patch and organism geometry | World configuration owns shared d/h and patch geometry; patches own axial identity; organism owns Cartesian position, heading and explicit footprint; occupancy is derived/validated | Patch-center coordinates and regular-hex area/volume are derived from shared configuration; contact/area/volume remain derived where the physical model supports them | World/organism spatial transitions and underlying operations | Exact d/h, vertical-layer mapping, cell-to-footprint mapping and physical contact/volume relations |

This is a traceability starter, not a new schema proposal. Canonical identity/reference rules, SI units, entity schemas, transformation, persistence and event contracts already exist on the board. Remaining work is to reconcile exact field/API/serialization details with current decisions, verify board-reported Step 0.1 implementation against repository code, and attach each authoritative field to mutation authority, derivation rule and acceptance evidence.

## 8. Integrated acceptance and validation matrix

| Test family | Required cases | Cross-system invariant | Evidence status |
|---|---|---|---|
| Material transfer/conversion | D1 source debit = R6 credit; D2 R6/product/ATP equation; D3 bounded by product; water equal transfer | No creation/destruction/duplicate ownership at declared abstraction | Specified in prior contracts; not executed |
| Source/precursor closure | D4 whole-source acquisition; D5 every constituent to products/intermediates/coproducts/residuals; D6 complete target inputs/outputs | No untyped/unowned material or assumed source route | Abstract contract specified; routes open |
| Structural assembly/lifecycle | D7 free-pool debit/structure credit; valid incomplete structure; repair/replacement; distinct deconstruction and causal loss | No free + incorporated double count; no assumed recovery | Cases specified; routes/energy open |
| Energy | D1/D2/passive-water known effects; unresolved required costs block quantitative execution; reserve/headroom and concurrent arbitration | One ATP ledger; atomic material-energy coupling | Partial ledger specified; full closure open |
| Capability/bootstrap | Every enabled operation has capability, realizer, source/energy/environment prerequisites and valid seed/prior construction | No capability appears from a label; no unexamined bootstrap deadlock | G2 abstract contract specified; profile graph open |
| Information/candidate | Payload/carrier distinct; copying consumes configured material/energy; allocation no duplication; failure preserves commits | Lineage/provenance and ownership across attempts | Contract specified; exact M2 route open |
| Spatial | Local patch source, finite axial-hex six-neighbor/no-wrap topology, organism footprint-local access, uniform depth/stacking, vertical-layer interface and water/volume/wall relations | Spatial reachability and inventory ownership agree; no nonlocal pooling | Horizontal topology and footprint contracts specified; vertical stacking interface and physical calibration open |
| Transactions/execution | Idempotency, atomic commit, stale-state reevaluation, no blind replay of Indeterminate requests, prior commits survive process failure | Every state effect has one request/transaction owner | Abstract contract specified; implementation/tests open |

Existing D1–D3, R1, PG-REP, XSR and transaction acceptance cases remain specified, not executed unless separate execution evidence proves otherwise.

## 9. Integrated findings

1. The glucose/lactate leg is the most fully specified material/ATP route, but transport machinery, kinetics, source conditions and whole-cell bootstrap dependencies remain open.
2. Passive water exchange has a clear ownership and atomic-transfer boundary, but no quantitative physical law or cell-volume/turgor model.
3. D4→D5→D6→D7 is a coherent abstract material-preparation spine, not a closed source-to-structure pathway. It cannot yet support a claim that PG or membrane can be repaired after t0.
4. The founder may be initialized with complete membrane, PG, machinery, information and energy state. This is a t0 boundary, not a post-t0 maintenance route or proof a descendant can reproduce the architecture.
5. ATP is the single spendable energy ledger. Only D1, D2 and passive water exchange have the stated direct effects. Required unresolved energy coupling blocks quantitative execution.
6. The capability graph is the shared bridge among information, machinery, structures, operations and evolution. Populate it as a many-to-many typed graph, not a fixed enzyme list or binary capability flags.
7. Spatial state should remain minimal: approved axial-hex patch identity/locality, uniform depth/stacking, organism footprint, local access, and only geometry required by an enabled physical relation. Vertical layer connections and cell/wall mechanics remain open. Intracellular molecular coordinates remain unjustified.
8. Transaction identity and atomicity provide a strong abstract execution boundary. Canonical state schemas and data contracts are specified; some Step 0.1 implementation is recorded on the board but needs code-level verification. Executed integrated validation is not established.

## 10. Balanced disposition and next pass

This packet advances all nine workstreams but closes no major biological route. The next balanced pass should resolve the shared ambiguity of the **minimum post-t0 M1 capability set and its seed/maintenance boundary**. For each selected M1 function, classify it as:
- supplied as t0 founder state;
- required after t0 and supported by a closed operation route;
- optional and deferred; or
- unresolved and therefore blocking the corresponding viability claim.

In the same pass, keep source, energy, schema and spatial dependencies attached to each capability. Check glucose transport/fermentation, water exchange, membrane integrity, PG maintenance, essential machinery upkeep and information expression together. M2 copying/reproduction remains visible but need not be forced into M1 unless the milestone requires it.

**Non-claims:** No new chemistry, exact enzyme/gene inventory, precursor recipe, numeric parameter, ATP value, kinetic law, geometry calibration, runtime schema, code implementation, executed test, simulation or M1 viability result is approved by this document.
