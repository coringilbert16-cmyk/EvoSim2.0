# Balanced Closure Cycle 4 — D1–D10 Mathematical Definition Matrix

**Record:** BCC4-D1-D10-MATRIX-01  
**Date:** 2026-12-04  
**Status:** INTEGRATED FIRST-PASS MATRIX RECORDED — specification audit only; not all equations closed; no biological runtime or executable kinetics claimed.  
**Authority:** Approved transformation hierarchy and AUD-078–089 transaction contract; AUD-121, AUD-122, AUD-124, AUD-126–130; Cycle 3 equation audit; AUD-131 balanced-closure method.

## 1. Purpose and governing rules

This matrix brings every registered initial-profile definition to the same minimum level of mathematical and systems scrutiny. It is deliberately a gap map, not permission to fill unknowns with assumed chemistry or convenient constants.

Keep these distinctions explicit:

1. **Decision:** user-approved scientific or architectural rule.
2. **Specification:** sufficiently defined inputs, outputs, effects and constraints.
3. **Dependency closure:** source, machinery, structure, energy, information and spatial prerequisites exist.
4. **Implementation:** the shared runtime can evaluate and commit the operation.
5. **Validation:** executed tests demonstrate conservation, bounds, determinism and expected behavior.

A status at one level does not imply closure at another. Unknown ATP/cofactor effects are unknown, not zero. A deferred route is not closed. The initial founder may be fully formed at T0, but every post-T0 action uses ordinary operations and the same continuity requirements.

The representation remains coarse-grained and functionally explicit. Typed aggregate pools, aggregate structures and functional machinery are preferred over molecule-by-molecule simulation unless a concrete modeled outcome requires more detail.

## 2. Shared mathematical contract

For operation (j), let \(\xi_j\) be its committed extent in a declared quantity basis and let \(\nu_{ij}\) be the signed effect coefficient on authoritative state quantity \(x_i\):

\[
\Delta x_i=\sum_j\nu_{ij}\xi_j,\qquad
x_i'=x_i+\Delta x_i.
\]

The vector is partitioned by authoritative owner, not by duplicate conceptual ledgers:

- \(R\): organism-owned functional resource pools R1–R10;
- \(E\): patch-local environmental material and conditions;
- \(S\): structure-owned composition and structural state;
- \(A\): the single spendable abstract ATP reserve;
- \(C\): typed non-ATP cofactors/carriers (e.g. NAD(P)(H), UTP, PEP, acetyl-CoA, ACP, undecaprenyl carrier), only where a selected route requires them;
- \(V\): dynamic patch-owned phase-volume occupancy, only when a physically supported volume effect exists;
- \(I\): information payload/state, distinct from its physical carrier.

The shared effect record is a projection of one complete effect vector into existing AUD-089 owners. It is not a second transaction architecture.

For each conserved constituent \(e\), every operation must satisfy a route-specific balance:
\[
\sum inputs_e=\sum outputs_e+\text{explicitly accounted retained/change terms}.
\]
For pure transfer, source debit equals destination credit on the same quantity basis. For conversion, all products, coproducts, residuals and unprocessed remainder must be represented. A density value alone does not authorize mass/amount/count-to-volume conversion.

A rate law is definition-specific:
\[
\frac{d\xi_j}{dt}=v_j(\text{substrates, products, conditions, capability, machinery, parameters}).
\]
The law must have a declared time and quantity basis, be bounded by available sources/destinations and capacity, and be evaluated from a consistent snapshot. No numeric constant is selected in this matrix.

## 3. D1–D10 integrated definition matrix

### D1 — mvs.glucose.selective_passive_uptake v1

**Function:** selectively transfer environmental glucose into organism-owned R6 without conversion.

**Known effect for extent \(\xi_1\):**
\[
\Delta E_{glucose}=-\xi_1,\quad
\Delta R6=+\xi_1,\quad
\Delta A=0,\quad
\Delta glucose_{converted}=0.
\]

- **Inputs:** local patch environmental glucose; compatible selective membrane transport capability; favorable glucose-specific driving basis (not yet defined).
- **Outputs:** equal glucose-equivalent quantity in R6.
- **Dependencies:** cytoplasmic membrane; selective transporter/permeability realizer; local source quantity; declared glucose quantity basis.
- **Energy/cofactors:** direct ATP effect is exactly zero for the approved passive strategy. This does not imply every possible evolved glucose-acquisition strategy must remain passive; alternative heritable strategies may be added as distinct versioned definitions when biologically justified.
- **Constraints:** local source and R6 capacity; no remote pooling; no implicit chemical conversion; one AUD-089 atomic transfer.
- **Rate/capacity:** unresolved. Need a physically meaningful glucose-specific driving relation, permeability/area/capacity, saturation or linear regime decision, time basis and bounds.
- **Status:** strategy and equal-transfer accounting established; quantitative equation/kinetics and realizer not closed.

### D2 — mvs.glucose.homolactic_fermentation v1

**Function:** aggregate glucose-equivalent conversion to lactate-equivalents through homolactic fermentation.

For extent \(\xi_2\):
\[
\Delta R6=-\xi_2,\quad
\Delta Lactate_{org}=+2\xi_2,\quad
\Delta A=+2\xi_2.
\]
Approved net chemical shorthand:
\[
C_6H_{12}O_6\rightarrow 2C_3H_6O_3.
\]

- **Inputs:** R6 glucose-equivalent; compatible homolactic pathway capability and functional machinery; required redox/cofactor regeneration capability abstracted within the pathway boundary.
- **Outputs:** two lactate-equivalents and +2 abstract ATP units per glucose-equivalent.
- **Dependencies:** glucose pool; pathway machinery; ATP ledger; product storage/export capacity; operating conditions.
- **Energy/cofactors:** +2 ATP is approved at the aggregate pathway boundary. Internal redox recycling is abstracted, not omitted; if later state variables expose NADH/NAD+ or other intermediates, regeneration must be explicit without double-counting ATP.
- **Constraints:** glucose availability; product/ATP capacity; declared operating window; no O2 or CO2 input/product in this approved aggregate net route.
- **Rate/capacity:** unresolved; requires substrate/product dependence, inhibition or operating limits only where consequential, maximum flux and time basis.
- **Status:** aggregate net stoichiometry and ATP yield established; machinery, kinetic law and calibrated limits not closed.

### D3 — mvs.lactate.release_export v1

**Function:** transfer organism lactate product to the same local environmental patch.

For export extent \(\xi_3\):
\[
\Delta Lactate_{org}=-\xi_3,\quad
\Delta E_{lactate}=+\xi_3,\quad
\Delta A=\epsilon_3\xi_3.
\]
\(\epsilon_3\) is **unknown**, not zero.

- **Inputs:** organism-owned lactate; a biologically supported export/permeability capability.
- **Outputs:** equal local environmental lactate quantity; no chemical conversion is implied.
- **Dependencies:** membrane/interface; lactate pool; local environmental destination; pH/acid-base state if modeled.
- **Energy/cofactors:** ATP and any ion/proton coupling unresolved. Do not presume passive diffusion or active export before selecting a coherent mechanism.
- **Constraints:** export cannot exceed organism pool or destination capacity; no nonlocal export.
- **Rate/capacity:** unresolved; mechanism, gradient/direction, permeability/carrier behavior, product tolerance and time basis required.
- **Status:** transfer boundary specified; physical mechanism, energy and kinetics open.

### D4 — mvs.essential_constituent.selective_uptake v1

**Function:** acquire chemically identified environmental source compounds into one organism-owned acquired-material inventory, preserving source identity and all co-constituents.

For each selected source species \(s\), a pure acquisition route has:
\[
\Delta E_s=-q_s,\quad \Delta M_{acquired,s}=+q_s.
\]
No conversion is implied by D4.

- **Inputs:** finite patch-local abiotic source species; selective uptake capability and compatible interface.
- **Outputs:** same source species in acquired-material inventory; co-constituents remain accounted for.
- **Dependencies:** source chemistry and provenance; membrane/interface; transport machinery; quantity basis; source-to-function mapping.
- **Energy/cofactors:** route-specific ATP/PEP/PMF/other coupling unresolved; must be declared per selected route. Do not infer zero.
- **Constraints:** environmental debit and organism credit equal; source depletion and destination capacity; explicit selectivity and coproduct/co-ion handling.
- **Rate/capacity:** route-specific and unresolved; substrate availability, transport mechanism, capacity and time basis.
- **Status:** abstract acquisition boundary specified; source species, route selection, effect equations and kinetics open.

### D5 — mvs.essential_constituent.processing_conversion v1

**Function:** convert acquired source compounds into usable constituent-bearing intermediates/precursors.

For each configured N, P or S route:
\[
M_{acquired}+coinputs
\rightarrow
precursors+coproducts+residuals+unprocessed\ remainder.
\]
Coefficients and species must be route-specific; N/P/S are not interchangeable scalar currencies.

- **Inputs:** D4-acquired typed compounds, water/ions and any required carbon skeletons, ATP and typed cofactors.
- **Outputs:** typed usable precursors; all coproducts, residuals and remaining substrate accounted.
- **Dependencies:** complete route chemistry; functional machinery; downstream D6 target demands; source provenance.
- **Energy/cofactors:** ATP and redox/nucleotide/carrier effects unresolved by route. UTP, NAD(P)(H), PEP and other carriers remain distinct from ATP.
- **Constraints:** element/constituent conservation; no source duplication; finite substrate and product capacity; compatible pH/conditions.
- **Rate/capacity:** per-route; unresolved.
- **Status:** three processing families identified; no N/P/S species-level route equation closed.

### D6 — mvs.functional_material.biosynthesis v1

**Function:** synthesize a declared functional material from compatible precursor/co-substrate/cofactor inputs.

Generic effect form:
\[
\sum_k a_k P_k+\sum_l b_l C_l+\epsilon A
\rightarrow
F+\sum_m c_m Q_m+\sum_n d_n R_n.
\]
Every target requires its own composition, coefficients, cofactor/carrier lifecycle and energy disposition. \(\epsilon\) is target/route-specific and currently unresolved.

- **Inputs:** D5 or other explicitly sourced precursors; water/ions; ATP where required; typed cofactors/carriers.
- **Outputs:** typed functional material, coproducts/residuals and carrier/cofactor state changes.
- **Dependencies:** target identity; precursor routes; functional machinery; information expression/availability where machinery itself must be synthesized; compartment/localization class.
- **Energy/cofactors:** not a generic ATP debit. Each synthesis route must account for ATP, GTP/UTP, reducing equivalents, PEP, acetyl-CoA and reusable carriers as applicable, without conflation.
- **Constraints:** target-specific stoichiometry; precursor compatibility; constituent conservation; product capacity; no material creation from an R-pool label.
- **Rate/capacity:** target-specific and unresolved.
- **Priority targets:** PG precursors and membrane lipids, essential protein/machinery, nucleotide/cofactor supply. Approved PG chemotype and aggregate sacculus representation do not close these precursor synthesis routes.
- **Status:** boundary specified; target recipes, source routes, coefficients, realizer and kinetics open.

### D7 — mvs.functional_structure.assembly_construction v1

**Function:** move already synthesized compatible material from free pools into structure-owned composition and update aggregate organization/condition.

For each material \(m\):
\[
\Delta M_{free,m}=-q_m,\quad
\Delta S_{target,m}=+q_m.
\]
No material is created by assembly.

- **Inputs:** free typed functional materials and any explicitly required organization/energy inputs.
- **Outputs:** target structure-owned composition and structural-state change; unused/rejected material remains in its authoritative pool or is explicitly dispositioned.
- **Dependencies:** target composition, compatibility, spatial location, assembly machinery, geometry/volume and existing structure state.
- **Energy/cofactors:** route-specific ATP/other effects unknown until target-specific assembly mechanisms are selected.
- **Constraints:** exclusive ownership (no free-pool and structure double-credit); composition ratios; physical/phase-volume feasibility; atomic material and structure effects.
- **Rate/capacity:** target-specific; unresolved.
- **Priority targets:** PG sacculus, cytoplasmic membrane and essential aggregate machinery/structures.
- **Status:** aggregate assembly boundary established; PG-specific D7 chemistry/assembly and membrane assembly remain open.

### D8 — mvs.lifecycle.maintenance_repair_replacement_turnover ProcessDefinition

**Function:** coordinate maintenance, repair, replacement and turnover operations across structures and machinery.

D8 itself has no direct material or ATP coefficient:
\[
\Delta R_{D8,direct}=0,\quad
\Delta E_{D8,direct}=0,\quad
\Delta A_{D8,direct}=0.
\]
This means no direct D8-owned effect, not that its underlying operations are free.

- **Inputs/dependencies:** condition/damage/loss observations; target structure/machinery; D1–D7 or supporting atomic operations; available sources, precursors, energy and carriers.
- **Outputs:** coordinated sequence of individually committed operations and updated target condition/lifecycle state.
- **Energy/cofactors:** owned by the underlying operations and explicitly represented in their commits.
- **Constraints:** no process-wide atomicity; each operation has its own AUD-089 commit; earlier commits persist if a later operation fails; idempotent retries; repair/replacement must not silently create material.
- **Rate/capacity:** scheduling/priority/condition thresholds are unresolved; underlying operation rates govern physical work.
- **Priority closure:** at least one complete membrane, PG or essential-machinery maintenance route is required for M1 continuity; preferably map all three in the same cycle.
- **Status:** coordinator role established; target-specific operation graph and route equations open.

### D9 — mvs.lifecycle.copy_inheritance_offspring_establishment ProcessDefinition

**Function:** coordinate information copying, carrier/material provisioning, allocation and candidate offspring establishment. Reproduction remains M2.

D9 itself owns no direct material or ATP effect. Its child operations must distinguish:
- information payload copy (new distinct payload; original remains);
- physical R10 carrier synthesis/allocation;
- material and energy requirements of replication/expression;
- parent/offspring ownership and establishment.

- **Inputs/dependencies:** viable parent state, copyable payload, functional copying machinery, carrier/material supply, energy and candidate viability criteria.
- **Outputs:** distinct candidate information payload and separately provisioned physical carrier/material state; established descendant only after viability gate.
- **Energy/cofactors:** owned by copying/synthesis operations; not specified as zero.
- **Constraints:** candidate failure disposition; no duplicate ownership; parent commits persist; no founder exemption; retry/idempotency under AUD-087–089.
- **Rate/capacity:** not an M1 requirement; unresolved for M2.
- **Status:** coordinator boundary established; detailed copying, variation, allocation and establishment chemistry/criteria deferred to M2.

### D10 — mvs.lifecycle.conditional_net_growth ProcessDefinition

**Function:** coordinate material acquisition, processing, synthesis and assembly that produce net structural addition after losses. Growth is distinct from repair and reproduction.

D10 itself owns no direct material or ATP effect. Underlying D1–D7 operations own all effects.

- **Inputs/dependencies:** target biomass/structure composition; sources; D4–D7 routes; spatial capacity; phase-volume effects; energy and maintenance state.
- **Outputs:** net increase in structure-owned composition/defined size or biomass state after subtracting losses; no implied offspring.
- **Energy/cofactors:** entirely inherited from underlying operations; no process-level free energy.
- **Constraints:** positive net growth must be demonstrated after degradation/turnover; phase-volume changes share AUD-089 atomic commit with associated material/structure effects; patch capacity invariant holds.
- **Rate/capacity:** underlying operation kinetics plus explicit net-growth criterion; unresolved.
- **Status:** coordinator boundary established; target composition, growth criterion and route equations open; not required for M1 viability.

## 4. Cross-cutting supporting operation: passive water exchange

AUD-122 approved the environmental-water/R1 ownership boundary. AUD-124 specifies:
\[
q>0:\quad \Delta E_{water}=-q,\;\Delta R1=+q
\]
\[
q<0:\quad \Delta R1=-|q|,\;\Delta E_{water}=+|q|.
\]
This is a supporting atomic transfer operation, not an extra D-category or R-pool. Net direction follows a modeled passive water-potential gradient; direct ATP delta is zero. Mechanical/turgor/dissipation effects, if modeled, remain separate explicit effects. Quantitative water-activity/osmotic relation, units, permeability/flux law, time integration and calibration remain open. R1-01–R1-27 are specified, not executed.

## 5. Cross-cutting structure and carrier interfaces

- **Peptidoglycan:** AUD-126 approved the M1 L. lactis-like reference bundle: GlcNAc–MurNAc glycan; L-Ala–γ-D-Glu–L-Lys–D-Ala–D-Ala stem; D-Asp bridge on L-Lys³; D-Asp→D-Asn amidation is a variable; D-Ala–D-Ala terminus. AUD-129 specifies one aggregate structure-owned glycopeptide sacculus, not individual molecule agents. Exact precursor production, Mur pathway, lipid I/II transitions, translocation, polymerization/crosslinking, carrier recycling, D7 assembly effects and D8 remodeling/repair remain open.
- **Undecaprenyl carrier:** conserved through exclusive UP, lipid I, lipid II, translocated lipid II, released UPP and recycled UP states. No simultaneous carrier ownership across states. Carrier is not consumed as ordinary PG mass.
- **Membrane:** one bacterial-type cytoplasmic membrane, distinct from external PG; aggregate membrane composition/interface. Exact lipid/headgroup chemistry, fatty-acid and glycerol-phosphate routes, assembly, turnover and transport machinery remain open.
- **Machinery:** proteins/enzymes represented as functional aggregate capabilities with consequential properties. Their synthesis, renewal and energy/cofactor costs remain D6/D8 dependencies.
- **Information:** payload is distinct from R10 physical carrier; genotype, expression, activity and realized flux are separate state layers.

## 6. Nine-workstream dependency and closure status

| Workstream | Established interface | Major open dependency | M1 relevance |
|---|---|---|---|
| Environment/world | finite patch-local world; aqueous defined low-O2/anaerobic class; dynamic phase-volume ownership | source species/amounts, chemistry/conditions, quantitative water and local environmental response | essential |
| Material/constituents | R1–R10 distinct from environmental matter; one owner per quantity; constituent accounting | finite N/P/S, amino-acid, PG, membrane, nucleotide/cofactor source routes | essential |
| Energy | one ATP reserve; other carriers distinct; D2 +2 ATP; passive water direct 0 | founder reserve, maintenance ATP, route-specific non-ATP cofactor supply/regeneration | essential |
| Structures/interfaces | membrane + external PG; aggregate PG chemotype and carrier states | precursor chemistry, PG assembly/remodeling, membrane assembly/renewal, functional transport realizers | essential |
| Information/genetics | payload/carrier separation; inherited capability and definition versioning | minimum expression/copying dependencies for machinery renewal; M2 copying/variation | machinery renewal essential; reproduction M2 |
| Transformations/processes | D1–D10 roles and AUD-089 commit contract | D1–D7 route equations/rates; D8 graph; D9/D10 coordinator semantics | essential D1–D8 slice |
| Evolution/lifecycle | mutability maximized where biologically plausible; founder T0 allowed | viable heritable variation and continuity mechanisms; no artificial passive-update ceiling | continuity essential; lineage M2 |
| Spatial representation | axial hex patches, six neighbors/no wrap; uniform-depth patches stack for 3D; continuous organism position/heading/footprint; phase-volume owner | minimum volume-effect basis, local transport/access and cell geometry/turgor interface | single-layer M1 |
| Executable architecture/validation | AUD-078–089 records and atomic commit contract; existing Rust foundation identified | field-to-Rust mapping, state owners, evaluator, rate integration, commit/retry runtime, CI observability and executed tests | essential |

## 7. Founder, post-T0 and M2 boundary

- **T0 seed:** founder may be initialized fully formed, with declared composition, machinery, information, ATP reserve and structure state. This is a run initial condition, not a special post-T0 operation.
- **Post-T0 M1:** every material/energy/structure change uses ordinary versioned operations and AUD-089 commits. At least one real material/energy-changing transaction and one D8-coordinated maintenance action must execute. The founder must have a feasible first action and sufficient declared reserve/route support.
- **M2:** D9 copying, carrier provisioning, variation/allocation and descendant establishment. No reproductive capability or lineage claim is inferred from M1.

## 8. Integrated first-pass closure priorities

Advance these together in the next pass:

1. **Source-to-function coverage:** choose and compare finite abiotic source candidates for N/P/S, amino acids, PG sugars/stem/carrier, membrane lipids, nucleotides and redox/cofactor precursors. Do not select a medium recipe until every candidate's provenance, transport, processing, coproduct and energy effects are visible.
2. **Energy and carbon allocation:** reconcile D1 glucose acquisition, D2 carbon-to-lactate/ATP boundary, D3 lactate retention/export/pH, and carbon/PEP/reducing-equivalent demand for biosynthesis. Keep all non-ATP carriers distinct.
3. **Structure and machinery lifecycle:** map complete PG precursor/carrier/assembly/remodeling and membrane precursor/assembly/turnover paths; include machinery needed to realize transport and synthesis.
4. **Information and expression:** identify the minimum aggregate translation/expression dependencies required to renew essential machinery, without creating molecule-level simulation.
5. **D8 maintenance graph:** build at least one viable target-specific maintenance route, while mapping membrane, PG and machinery gaps together.
6. **Spatial and volume interface:** tie structure/material changes to explicit physically supported phase-volume effects; preserve uniform-depth patches and single-layer M1.
7. **Executable trace:** map each effect variable, source, dependency and test to AUD-089 fields and existing Rust owners; do not implement parallel ledgers.
8. **Validation:** restore CI diagnostics; distinguish specified acceptance cases from actually executed tests.

## 9. Immediate scientific questions requiring separate approval

This matrix makes no new scientific selection. The next proposals should be brought one at a time for approval, with alternatives and cross-system consequences:

- D1 glucose driving force and minimal transporter realizer.
- D3 lactate export versus retention as the M1 baseline, including proton/ion/ATP coupling.
- A coherent finite abiotic N/P/S and amino-acid source strategy.
- PG precursor and undecaprenyl carrier route.
- Membrane lipid precursor and assembly route.
- Minimal energy/cofactor regeneration and founder ATP reserve.
- First D8 maintenance target and complete child-operation graph.

## 10. Acceptance gate

A route is not closed until it has: exact versioned typed inputs/outputs; compatible units and quantity basis; constituent balance; explicit ATP and cofactor/carrier disposition; realizer and structural dependencies; condition/spatial bounds; rate/capacity and time basis; one AUD-089 atomic effect set; idempotent failure/retry behavior; and executed tests for conservation, limits, rejection and numerical stability.

**Disposition:** D1–D3 remain partly defined; D4–D7 have functional boundaries but not complete route equations; D8–D10 are coordinators with underlying operation dependencies open. The passive-water contract and PG representation are materially more mature than the earlier Cycle 3 audit reflected, but quantitative water physics and PG precursor/assembly routes remain open. This first-pass matrix is a synchronized specification baseline, not proof of executable chemistry, M1 viability or passing CI.
