# Balanced Closure Cycle 1 — M1 Route Feasibility Ledger

**Record:** BCC1-M1-ROUTE-01  
**Date:** 2026-12-04  
**Status:** Initial route ledger populated; only abstract D1/D2/water interfaces have established direct effects. Most biological routes remain open.  
**Authority:** AUD-089, AUD-105–130; BCC1-M1-GRAPH-01; BCC1-IFC-01; branch implementation/step-0-foundation source inspection.

## 1. Ledger rules

Each row carries source, typed input/output, realizer, structure, ATP, spatial access, transaction owner and acceptance evidence. The ledger distinguishes:
- **Established:** approved interface/effect at its stated abstraction.
- **Specified/open:** a contract or functional class exists, but route inputs/evidence are incomplete.
- **Unresolved:** no defensible route/effect is available.
- **Conditional:** applies only if the profile enables that operation.
- **Founder-seeded:** permitted in G1 t0 state; not proof of post-t0 continuity.

A route is feasible only when every required material, realizer, structure, energy, environment/spatial and transaction dependency is satisfied. A capability label does not create machinery. Unknown is not zero. D8–D10 coordinate operations and do not own underlying material/energy effects.

## BCC145 supersession — first-profile peptidoglycan chemistry (2026-12-10)\n\nThe earlier AUD-126/BCC1 route-screen references to an L-Lys stem with a D-Asp bridge are superseded for the first M1 profile. BCC145 selects mDAP at the MurE position; BCC182 records and tests the selected succinylase-pathway participant chain. D-Asp remains a separate D5 product; it is not mDAP and is not an approved first-profile PG bridge. L-Lys/D-Asp bridge chemistry remains a supported alternative-profile research branch only. No named bacterial species or downstream cross-link topology is selected by the mDAP decision.\n\n## 2. Initial M1 route feasibility table

| Route / capability | Source and typed inputs | Output / disposition | Candidate realizer class | Structure dependency | ATP / other energy | Spatial access | Transaction / owner | Status and acceptance |
|---|---|---|---|---|---|---|---|---|
| D1 glucose uptake | Local patch abiotic glucose; represented chemical identity and finite quantity | Equal environment debit / organism R6 glucose-equivalent credit; no conversion | Selective passive glucose transport class; exact transporter/kinetics open | Selective cytoplasmic membrane; condition/permeability | Direct ATP = 0; no gradient/transport law selected | Organism footprint must include source patch; local access only | D1 atomic transfer; Environment patch + organism R6; AUD-089 | **Specified/open**: internal free-glucose activity/gradient, realizer, capacity and source quantity. D1-01+ |
| D2 homolactic fermentation | Organism R6 glucose-equivalent; any required co-inputs still to be resolved | Lactate-equivalent product plus approved abstract ATP yield | Homolactic fermentation machinery class | Functional internal machinery; expression/precursor continuity | +2 ATP per glucose-equivalent reacted; other effects/co-inputs not fully closed | Organism internal; no patch transfer in conversion | D2 atomic conversion; organism material + ATP owners | **Partially established**: abstract yield; full reaction/co-input/machinery/capacity feasibility open. D2 acceptance set |
| D3 product export | Organism lactate-equivalent product | Equal organism debit / same local patch credit | Product export transport class, conditional on export | Cytoplasmic membrane and export machinery | Unresolved; not assumed ATP-neutral | Destination is local patch in organism footprint | D3 atomic transfer; organism product + Environment patch | **Conditional/open**: export disposition, transporter and energy coupling. D3 acceptance set |
| Passive water exchange | Local environmental water ↔ organism R1 | Equal quantity debit/credit; signed passive net flux | Baseline membrane permeability; optional channel realizer not required | Cytoplasmic membrane selective barrier; PG mechanical support | Direct ATP = 0; mechanical/turgor energy separate if modeled | Same local patch; no pooling | mvs.water.passive_membrane_exchange; Environment water + organism R1; AUD-089 | **Contract specified/open**: quantity basis, water-potential/flux law, permeability and cell mechanics. R1-01–27 specified |
| D4 abiotic source acquisition | Explicit finite abiotic source species at local patch | Whole compatible source material to organism acquired-material inventory | Source-specific acquisition/transport class | Compatible membrane/interface and capacity | Unresolved | Patch-local access via footprint | D4 atomic transfer; Environment patch + acquired-material owner | **Unresolved** for N/P/S/cofactor/precursor source species and routes. IFC-01/02 |
| D5 source/precursor processing | Typed acquired materials and required co-inputs | Typed intermediates/products plus coproducts/residuals; constituent balance | Target-specific processing machinery class | Internal machinery/assembly condition | Unresolved | Internal; source acquisition already local | D5 atomic conversion; organism acquired/intermediate owners | **Unresolved** complete recipes, constituent partitions, route capacity and energy. IFC-02/03 |
| D6 PG precursor synthesis/loading | Compatible typed D5 intermediates and precursor/cofactor inputs; reusable carrier state | UDP-sugar/stem/bridge precursor and mutually exclusive carrier/cargo state changes | Aggregate precursor synthesis, stem/bridge formation and carrier-loading classes | Functional machinery; carrier partition ownership | Unresolved | Internal | D6 atomic synthesis/loading; organism material/carrier owners | **Specified/open** by AUD-126/129; exact source route, operation mapping, carrier chemistry/energy open. PG-REP-01–20 specified |
| D7 PG incorporation | Compatible PG precursors, lipid-carrier state and existing sacculus | Structure-owned aggregate PG composition/architecture updated; carrier/cargo reconciled | Translocation, polymerization and cross-linking capability classes | PG sacculus; cytoplasmic membrane interface; carrier states | Unresolved | Internal membrane/wall interface | PG-specific D7 atomic assembly; free precursor/carrier + PG structure owners | **Specified/open**: operation granularity, insertion/assembly contract, energy and mechanical outcome open. PG acceptance cases |
| Membrane renewal | Compatible membrane constituent pools and assembly inputs | Structure-owned membrane composition/condition updated; old material disposition explicit | Lipid/headgroup production, membrane assembly/insertion and remodeling classes | Cytoplasmic membrane | Unresolved | Internal membrane boundary | D5/D6 supply + membrane-targeted D7; D8 coordinates | **Unresolved** route/recipe, assembly and lifecycle/energy. IFC-04 |
| Essential machinery replacement | Amino-acid/other typed precursor and cofactor inputs; finite heritable instructions | New functional machinery structure/realizer; old structure explicitly repaired/replaced/lost | Template reading, translation/monomer activation, polymerization, maturation/folding and assembly classes | Information system plus internal machinery/assembly structures | Unresolved | Internal | Expression/synthesis/assembly atomic operations; material/energy/structure owners; D8 coordinates maintenance | **Specified/open** functional interfaces; minimum dependency order and full source/energy route open. IFC-05 |
| Repair / remodeling | Existing structure, damage/condition evidence, compatible replacement constituents | Target condition/composition changes with explicit before/after and residual accounting | Target-specific repair/remodeling machinery class | Membrane, PG or machinery target | Unresolved | Target structure location/interface | D8 process coordination; underlying D5/D6/D7 and lifecycle operation own commits | **Unresolved** triggers, granularity, feasibility and energy. IFC-04 |
| Deliberate deconstruction/recovery | Structure selected for controlled dismantling | Explicit recovered fraction to owned material inventory; unrecovered fraction to residuals | Controlled deconstruction machinery class | Target structure | Unresolved | Target structure location | mvs.functional_structure.deconstruction_recovery; structure/material owners | **Operation identity established; route/yield/energy open**. Recovery never presumed complete |
| Causal loss/degradation | Structure/material under explicit causal loss event | Explicit loss and residual disposition; no automatic recovered credit | Degradation/loss machinery or modeled causal damage class | Target structure | Unresolved | Target structure location/environment as defined | mvs.functional_structure.loss_degradation; structure/residual owners | **Operation identity established; causes, products/residuals and energy open** |
| Spatial movement (MVS scope) | Organism live position, heading, footprint and local world topology | Validated new position/heading/footprint/occupancy | Movement/locomotion realizer class; not selected | Cell envelope and organism geometry | Unresolved; no movement ATP cost assumed | Existing horizontal twelve headings; vertical transition only if explicitly enabled | Spatial transition authority and transaction mapping to be reconciled | **Scope requirement; mechanics, footprint translation, collision/path and cost open** |
| M1 viability horizon | All seven essential functions, finite environment and founder seed | Sustained functioning without unaccounted state changes | Combined capability graph | All essential structures | Full operation-level energy closure required | Valid local patch access and physical operating envelope | All underlying atomic operations under AUD-089 | **Not established**; no simulation or executed viability test claimed |

## 3. Route-closure dependency clusters

### RFL-A — Glucose and energy control path
D1 → R6 → D2 → lactate-equivalent + ATP; optional D3 export. D1/D2 are the strongest abstract control rows. Close the glucose gradient, transporter class, D2 co-inputs/capacity and first-operation ATP feasibility together. D3 remains independent and conditional.

### RFL-B — Water and envelope stability
Local environmental water ↔ R1 via the approved passive exchange operation; membrane is selective barrier, PG mechanical support. Close water basis/flux, volume/turgor and envelope mechanics without duplicating water or energy ownership.

### RFL-C — Source-to-structure supply
D4 → D5 → D6 → target-specific D7. Must be populated separately for membrane, PG and essential machinery. Each row traces whole-source provenance, typed constituents, compatible intermediates, coproducts/residuals and energy. No route closes by assuming precursor presence.

### RFL-D — Information-to-machinery continuity
Founder payload/carrier/expression machinery may be seeded; post-t0 essential machinery replacement requires expression, precursor, energy, assembly and old-structure disposition. M2 payload copying/carrier allocation remains separate.

### RFL-E — Lifecycle and spatial continuity
D8 coordinates; underlying operations commit. Explicit loss differs from deliberate recovery. Local material access follows footprint. Uniform-depth stacked layers add no implied vertical transfer or movement.

## 4. Step 0.1 source-code verification

Repository: coringilbert16-cmyk/EvoSim2.0  
Branch: implementation/step-0-foundation  
Inspected source files:
- crates/evosim-core/src/environment.rs
- crates/evosim-core/src/configuration.rs
- crates/evosim-core/src/material.rs
- crates/evosim-core/src/quantity.rs
- crates/evosim-core/src/lib.rs

### 4.1 Patch phase-volume ledger — source implementation verified

- PatchPhaseVolumes stores explicit aqueous, mineral-solid, organic-particle and other-occupied volumes, plus optional unoccupied/non-liquid volume.
- The API distinguishes an absent ledger from an explicitly present all-zero ledger.
- Occupied/represented volume is summed with checked arithmetic.
- World construction compares represented phase volume with geometric patch volume and rejects over-capacity values.
- Configuration metadata is field-specific and carries status/provenance; validation checks patch identity, profile scope, duplicate/missing fields and consistency between status and value presence. Required unresolved values block configuration validation.
- Simulation snapshot/restore copies phase-volume metadata.
- Inline unit tests are present for category preservation, occupied/represented totals, over-capacity rejection including explicit unoccupied space, optional absence, absent-vs-explicit-zero semantics, required unresolved values, missing/duplicate fields, unit/profile mismatch and status/value mismatch.

### 4.2 Material-density property — source implementation verified

- MassDensityKgPerCubicMetre is a distinct positive finite typed quantity.
- MaterialDensityProperty is pinned to material ID/version and carries density, semantic basis, physical phase, reference temperature/pressure, source and uncertainty.
- Density bases distinguish pure-substance reference, particulate bulk, effective aggregate and mixture/solution; phases distinguish aqueous, liquid, gas, solid and mixed.
- Uncertainty is either an explicit range or a nonempty rationale for unreported uncertainty.
- MaterialCatalog verifies that a density property references an exact existing material definition/version.
- The source explicitly states that the property does not itself authorize mass-to-volume conversion; callers must choose a compatible density basis and approved volume convention.
- Inline unit tests are present for positive/finite typing, metadata retention, version/source validation and exact catalog resolution/rejection.

### 4.3 Verification boundary

**Source-level implementation presence is verified.** The board's partial Step 0.1 claim is supported by the inspected branch source. The relevant test definitions are present in source, but **tests were not executed in this audit**. No cargo test/build/CI result is claimed.

### 4.4 Remaining implementation questions

- Whether every intended Step 0.1 contract is covered beyond these two features.
- Whether density-to-volume conversion is implemented anywhere else and, if so, whether it requires an explicit compatible basis/profile convention.
- Whether phase-volume ledger updates are transactionally tied to material inventory changes or remain configuration-time state only.
- Whether vertical stacking/layer topology is represented in code; no evidence was inspected establishing it.
- Whether runtime schema serialization, persistence and acceptance tests fully reconcile with board contracts.

## 5. Immediate next work

1. Populate the source and precursor rows with evidence-backed candidate routes only after identifying which source species are necessary for the selected M1 capabilities.
2. Close the operation energy matrix in lockstep with those rows; retain unknown effects as blockers.
3. Map each membrane/PG/machinery lifecycle operation to an exact underlying atomic operation contract without giving D8 ownership of biological effects.
4. Reconcile the functional information-expression classes to the current canonical schema and realizer/capability representation.
5. Inspect the remaining Step 0.1 code and tests, then run the approved repository test/build workflow when an execution environment is available.
6. Add vertical-layer code only after the spatial relation is approved; the single-layer M1 profile does not require inventing it now.

## 6. Non-claims

This ledger does not select exact environmental species, precursor recipes, genes/enzymes, molecular machinery inventory, ATP coefficients, kinetic laws, vertical topology, geometry values or scheduler rules. Source inspection is not test execution. No M1 viability or simulation result is claimed.


## 7. CI verification status — 2026-12-04

The repository CI workflow is configured for pushes to implementation branches. Its Rust job runs formatting, Clippy across all targets with warnings denied, and workspace tests; its GUI job installs dependencies and builds the web application.

The latest observed push run for commit 620cec3bb61e6b74cd30b876bc001835920e62b0 is CI run #1244. GitHub reports the run completed with conclusion **failure**; both the Rust engine and GUI typecheck/build jobs report failure. The connector returned no job-step records and the job-log artifacts returned BlobNotFound. The commit combined-status endpoint returned no individual status entries. Therefore the failure is real at job/run level, but the failing step/cause and whether any test/build command actually started are **unknown**. Do not infer that Rust tests failed, that GUI compilation failed, or that the failure is infrastructure-only.

**Current verification disposition:** source implementation present; inline tests present; latest CI run failed with diagnostics unavailable; test execution/result unknown. A successful rerun with inspectable job steps/logs is required before treating these source changes as verified by CI.


### CI follow-up — run #1248 (2026-12-04)

A subsequent push-triggered CI run #1248 for commit ef96d281ca6a200c33b6f2e811cc0309caf22172 also completed with failure in both Rust engine and GUI jobs. Both job-step queries returned empty arrays; logs were unavailable. This corroborates a repeated job-level failure but still does not identify the failing step or establish whether any format/lint/test/build command began. The cause remains unknown; no specific test failure or infrastructure-only cause is asserted.


## 8. Evidence-backed candidate route screen — 2026-12-04

**Disposition:** candidate mechanisms screened; none selected or approved as the M1 implementation. The purpose is to expose cross-workstream coupling before any one route is chosen.

### 8.1 Glucose entry and the D1/D2 boundary

Reference literature describes at least three glucose-entry architectures in *Lactococcus lactis*:

1. Mannose/cellobiose PTS: glucose is transported and phosphorylated together using phosphoenolpyruvate (PEP).
2. GlcU permease: glucose transport is proton-motive-force dependent; imported free glucose is subsequently phosphorylated by glucokinase.
3. Permease plus ATP-dependent glucokinase is also described as an alternative route in the broader *L. lactis* sugar-transport literature.

These are not energetically interchangeable. A PTS route changes glucose's chemical state during import and therefore cannot be represented as a pure D1 whole-material transfer without an explicit coupled-operation mapping. A GlcU route preserves the free-glucose identity at transport but consumes proton-motive force; the subsequent glucokinase investment must be included in the D2 energy balance. The approved statement that D1 has zero *direct ATP* effect does not establish that every candidate uptake mechanism is energetically free.

**Interface consequence:** retain D1 as the abstract transfer contract, but do not assign a realizer until the model states whether transport is passive, ion-coupled or group-translocating and maps any coupled conversion to an atomic operation. D2's +2 ATP/glucose-equivalent remains the approved abstract homolactic yield, not permission to omit required co-inputs or double-count ATP investment. A quantitative implementation must declare whether +2 is net across the complete glucose-to-lactate route or a narrower reaction segment; the current ledger treats it as the approved abstract net effect and leaves detailed reaction decomposition open.

Reference: Overview on sugar metabolism and its control in *Lactococcus lactis*, FEMS Microbiology Reviews, https://academic.oup.com/femsre/article/29/3/531/546375 ; characterization of glucose uptake systems, https://onlinelibrary.wiley.com/doi/10.1111/j.1365-2958.2008.06564.x .

### 8.2 Former D-Asp PG bridge candidate — superseded for the first profile\n\nThis section is retained as evidence for an alternative L-Lys/D-Asp-bridge profile only. It is not the first M1 profile's selected PG route after BCC145. The first profile selects mDAP at MurE and the succinylase biosynthesis branch; it does not require RacD/AslA bridge installation for its current PG stem specification. D-Asp remains an independent D5 product and cannot substitute for mDAP. The historical route description below must not be treated as active first-profile requirements.

For an alternative profile that selects the L-Lys/D-Asp bridge, literature supports the following functional sequence:

- L-Asp is converted to D-Asp by RacD.
- ATP-dependent AslA ligates D-Asp to the epsilon-amino group of the position-3 L-Lys in the UDP-MurNAc-pentapeptide precursor.
- AsnH can amidate incorporated D-Asp; this is a separable modification, not a prerequisite to silently assume at a fixed fraction.

For alternative profiles that select this bridge architecture, the evidence clarifies that the bridge is not simply an imported D-Asp pool. It introduces a specific ATP-consuming precursor operation and an L-Asp supply dependency. AsnH status/modification fraction remains profile-specific. None of these bridge requirements is assigned to the first mDAP profile.

**Alternative-profile interface consequence:** where enabled, D4/D5 supply L-Asp and D6 represents RacD and AslA with explicit ATP accounting before D7 receives the bridge-bearing precursor. This is not the selected first-profile route.

References: Bellais et al., *Identification of an essential gene responsible for D-Asp incorporation in the Lactococcus lactis peptidoglycan crossbridge*, https://pubmed.ncbi.nlm.nih.gov/17083466/ ; Veiga et al., *Identification of the asparagine synthase responsible for D-Asp amidation*, https://pmc.ncbi.nlm.nih.gov/articles/PMC2681893/ ; *Cell wall homeostasis in lactic acid bacteria*, https://academic.oup.com/femsre/article/44/5/538/5851275 .

### 8.3 Amino-acid supply is strain/profile dependent

A published *L. lactis* C2 defined-medium study reports a requirement for multiple supplied amino acids and additional supplementation in its experimental medium. This is sufficient to reject the assumption that a generic *L. lactis*-like founder can synthesize every required amino acid from glucose and inorganic nitrogen. It does not establish the requirements of every *L. lactis* strain or of the abstract EvoSim2.0 founder.

**Interface consequence:** keep amino-acid supply as a route comparison between abiotic uptake and internally synthesized supply, with strain/profile dependence explicit. L-Asp, L-Lys, L-Ala, D-Glu/D-iGln and D-Ala/D-Ala requirements must be individually covered; no universal auxotrophy list or complete recipe is selected.

Reference: *A Deficiency in Aspartate Biosynthesis in Lactococcus lactis subsp. lactis C2 Causes Slow Milk Coagulation*, https://pmc.ncbi.nlm.nih.gov/articles/PMC106214/ .

### 8.4 Membrane lipid precursor route

The *L. lactis* fatty-acid-biosynthesis literature describes acetyl-CoA carboxylase production of malonyl-CoA, ACP-linked fatty-acid elongation and reductive steps involving NADPH. The same study notes that parts of the downstream acyl-ACP-to-phospholipid assignment were not resolved for *L. lactis* in that work.

**Interface consequence:** membrane renewal needs its own D4/D5/D6 route and energy/reducing-equivalent accounting; it cannot be inferred from the PG route or from a generic membrane-lipid pool. The current evidence is not sufficient to select an exact phospholipid recipe or close the full membrane assembly route.

Reference: *Transcriptional Regulation of Fatty Acid Biosynthesis in Lactococcus lactis*, https://journals.asm.org/doi/full/10.1128/jb.02043-12 .

### 8.5 Shared blockers exposed by this screen

| Shared dependency | New evidence | What remains unresolved |
|---|---|---|
| Glucose import ↔ energy | PTS, proton-coupled GlcU and permease/kinase alternatives have different coupling and conversion boundaries | Selected transport architecture; energy carrier representation; D1/D2 atomic mapping |
| First-profile mDAP ↔ precursor supply ↔ ATP/redox | Aspartate-derived common spine (LysC/Asd/DapA/DapB) plus DapD/DapC/DapE/DapF succinylase steps; MurE later incorporates mDAP | Finite L-Asp/pyruvate/succinyl-CoA, ATP/NADPH budgets, L-glutamate/2-oxoglutarate, PLP(2-) cofactor selected for DapC by BCC183; Zn2+ identity selected for DapE by BCC184; finite PLP/Zn pools and occupancy, complete MurE context |
| Amino acids ↔ founder/profile ↔ environmental recipe | Defined-medium requirements vary by strain | Chosen reference profile and uptake-versus-biosynthesis disposition for each required amino acid |
| Membrane ↔ carbon/reducing power ↔ assembly | Fatty-acid synthesis requires acetyl-CoA, malonyl-CoA, ACP and reducing power | Full phospholipid route, energy/reducing-equivalent ledger, assembly/insertion mechanism |
| All routes ↔ transaction/schema | Every coupled conversion and carrier/intermediate state needs one authoritative owner and atomic commit | Exact operation decomposition and canonical schema binding |

**Cycle rule:** no candidate is promoted to selected mechanism until its complete material, energy, functional-realizer, structure, spatial and transaction path is jointly feasible. These findings refine route requirements; they do not amend AUD-117/126/128/129 or select a strain, transporter, nutrient recipe, enzyme inventory or coefficient.


### CI retry — run #1248 attempt 2 (2026-12-04)

The failed jobs were re-run using GitHub's failed-job rerun action. Attempt 2 again completed with failure in both Rust engine and GUI typecheck/build. The new job IDs (145169205680 and 145169206268) again returned empty step arrays; both log downloads again returned BlobNotFound. The retry therefore did not improve observability or establish a failing command. CI verification remains blocked; no code defect or infrastructure-only cause is inferred.


## 9. Step 0.1 follow-on integration audit — source findings

A follow-on inspection of `environment.rs`, `configuration.rs` and `material.rs` narrows the implementation boundary:

### 9.1 Phase-volume ledger is currently an initial-world property

- `Patch` owns an optional `PatchPhaseVolumes`; construction attaches it through a builder and public access is read-only.
- `World::new` validates the represented phase-volume sum against geometric patch volume.
- `EnvironmentConfiguration` owns the initial world and separately validates phase-volume status/provenance metadata against that initial world.
- In the inspected `World`/patch API, no post-construction phase-volume mutation or transaction-facing update operation was found.

**Disposition:** geometric capacity validation and initial-configuration provenance are source-verified. Dynamic phase-volume conservation/updates are not established. Before adding a runtime mutation path, decide whether the approved phase-volume ledger is (a) static initial patch geometry/composition metadata, or (b) dynamic authoritative environmental state that must change with material transfers and phase transitions. If (b), updates must be part of the same AUD-089 atomic transaction as the corresponding material changes; no shadow or independently committed volume ledger is acceptable. Do not add a runtime mutator until that ownership/scope decision is made.

### 9.2 Density is metadata, not a conversion implementation

- `MaterialDensityProperty` stores version-pinned density, basis, phase, reference temperature/pressure, source and uncertainty.
- `MaterialCatalog` validates exact material-definition linkage and exposes density-property lookup.
- The inspected material module contains no mass-to-volume conversion operation; its API explicitly does not authorize conversion by merely possessing a density property.

**Disposition:** typed density metadata is implemented at source level; actual density-based conversion behavior is not established by this audit. Any later conversion must require a compatible density basis/phase and approved volume convention, and must not conflate pure-substance density with particulate bulk, effective aggregate or solution density.

### 9.3 Vertical stacking is not established in the inspected environment model

The inspected environment source represents axial horizontal coordinates, six horizontal neighbors, pointy-top geometry and one effective depth parameter. No layer coordinate, vertical adjacency, inter-layer transport or vertical boundary relation was found in the inspected environment module. This does not invalidate the approved uniform-depth, stacked-patch conceptual model; it means code support for multiple stacked layers is not yet verified. The single-layer M1 profile does not require vertical links.

### 9.4 Updated implementation disposition

| Feature | Source-level finding | Status |
|---|---|---|
| Initial patch phase-volume representation and capacity validation | Present | Verified |
| Initial configuration status/provenance validation | Present | Verified |
| Dynamic phase-volume transaction integration | No update API found in inspected environment/configuration code | Unverified / scope decision required |
| Version-pinned density metadata and catalog linkage | Present | Verified |
| Mass-to-volume conversion operation | Not found in inspected material module | Not established |
| Vertical stacked-layer topology | Not found in inspected environment module | Not established; not required for single-layer M1 |

These are source-inspection findings, not executed tests or whole-repository proof of absence. See the approved uniform-depth decision: implement vertical relations only when the profile actually enables multiple layers and their adjacency/transport contracts are approved.



## 10. Cycle 2 cross-workstream continuation

The next balanced pass is recorded in:
- [Cycle 2 Energy and Cross-Route Comparison](BALANCED-CLOSURE-CYCLE-02-ENERGY-AND-ROUTE-COMPARISON.md): operation-level ATP/non-ATP energy status and route comparisons.
- [Cycle 2 M1 Source and Precursor Candidate Inventory](BALANCED-CLOSURE-CYCLE-02-M1-SOURCE-PRECURSOR-INVENTORY.md): source/precursor coverage across environmental acquisition, internal synthesis and hybrid routes.
- [Patch Phase-Volume Ownership Proposal](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-OWNERSHIP-PROPOSAL.md): pending decision on dynamic patch-owned occupancy state and atomic volume effects.

No new mechanism or recipe is selected. M1 viability remains unestablished; acceptance cases are specified, not executed.


## 11. BCC23 — integrated M1 essential-function closure matrix (2026-12-04)

**Purpose:** reconcile the seven approved M1 viability functions against the existing D1–D10 definitions, founder-seed permissions, post-T0 operating requirements, nine balanced workstreams, and the evidence needed for M1 acceptance. This is an integrated view of existing authoritative contracts, not a new biological specification or a parallel checklist. The Development Checklist remains the sole roadmap; this ledger remains the route-feasibility evidence register.

### 11.1 Essential-function closure matrix

| M1 essential function | Permitted founder T0 provision | Required post-T0 behavior | Existing definitions / interfaces | Current evidence state | Blocking closure evidence |
|---|---|---|---|---|---|
| Boundary and internal organization | Complete membrane, PG sacculus, internal aqueous organization, condition, composition and required machinery may be seeded | Preserve selective boundary and water balance; repair, renew, remodel or explicitly lose damaged structures | Passive water exchange; D7 target-specific assembly; D8 coordination; explicit repair/deconstruction/loss operation contracts | Aggregate structure and ownership abstractions specified; no post-T0 envelope renewal route closed | Compatible membrane and PG source-to-precursor routes; D6/D7 material and energy balances; water/volume/turgor mechanics; one feasible post-T0 repair/renewal sequence |
| Material acquisition and regulation | Functional transport realizers and finite initial usable pools may be seeded | Acquire finite local environmental sources through ordinary post-T0 operations; preserve locality and selectivity | D1 passive glucose transfer; D4 whole-source acquisition; D3 conditional product export | D1 transfer boundary selected; D4 whole-source ownership and D5-conditional rule specified; source directions and provisioning principle approved | Source-specific D4 compatibility/realizers, quantities and capacities; D3 disposition only if required; source sufficiency and local-access validation |
| Energy capture and utilization | Functional fermentation machinery and a finite positive ATP reserve may be seeded | Generate usable ATP and cover every required post-T0 operation without hidden energy | D1 direct ATP 0; D2 abstract +2 ATP per glucose-equivalent; water exchange direct ATP 0; other energy carriers kept distinct | D1/D2 abstract effects specified; candidate uptake routes compared but none selected; operation-level energy comparison exists | Exact D1/D2 boundary and co-inputs; initial ATP reserve/floor/capacity; D3–D8 ATP and non-ATP effects; energy feasibility for first operation and maintenance |
| Metabolic transformation | Functional metabolic machinery, cofactors and compatible intermediates may be seeded | Convert acquired materials into usable precursors and account for every product, coproduct, residual and unused fraction | D2 glucose fermentation; D5 conditional constituent processing; D6 target-specific synthesis | General accounting and D5/D6 handoffs specified; D2 aggregate equation established | Source-specific D5/D6 routes, complete constituent vectors, co-inputs, coproducts/residuals, energy/redox and finite capacity |
| Structural integrity | Complete functional membrane, PG and essential machinery may be seeded | Maintain and renew at least one essential machinery class and the required envelope structures after T0 | D6 functional-material synthesis; D7 assembly; D8 maintenance coordination; distinct repair/replacement/deconstruction/loss contracts | Aggregate membrane/PG representations and PG reference chemotype specified; no complete maintenance route | Target-specific D4/D5/D6/D7 chain, carrier/structure ownership, assembly interfaces, energy and damage/loss disposition; an executable maintenance trace |
| Information integrity and expression | Opaque heritable payload, carrier and minimum functioning expression machinery may be seeded | Retain valid information and use it to express/replace essential machinery through ordinary operations | R9 precursor → R10 carrier/material distinction; D6 synthesis; D7 incorporation; D8 coordination | Functional/opaque information abstraction and payload/carrier distinction specified | Minimum aggregate expression realizer and dependency order; R9 source-to-precursor supply; complete precursor/energy/assembly route for replacement. Information copying itself is not an M1 requirement |
| Damage control and renewal | Initial structures may be fully functional at T0; condition and capability state must be declared | Detect/represent condition changes and execute at least one feasible post-T0 repair or renewal action with explicit material/energy effects | D8 ProcessDefinition; D5/D6/D7 child operations; separate structural deconstruction/recovery and causal loss operations | Process/attempt/request/commit contracts and failure semantics specified abstractly; D8 owns no direct material or ATP effects | Concrete target and trigger; compatible inputs; child-operation sequence; complete energy/material balance; successful D8-coordinated commit and failure/retry tests |

**Interpretation:** T0 seeding is allowed to establish a complete founder, but cannot be used as evidence of self-maintenance. Every post-T0 state change must use ordinary operations. D8 coordinates; child transformations own all material, energy and structure effects. D9 reproduction is M2; D10 growth is optional for baseline M1 viability. Movement remains an MVS working-simulation requirement, not one of the seven viability-essential functions.

### 11.2 Nine-workstream integration status

| Workstream | Established foundation / decision | Remaining M1 closure gap | Next evidence needed |
|---|---|---|---|
| W1 Environment and world | Finite horizontal hex world, local patch ownership, uniform-depth single-layer M1; explicit environmental provisioning principle; phase-volume occupancy ownership approved | Complete finite configured source inventory, source forms/constituent vectors, initial patch placement and later atomic occupancy effects | Versioned profile/source manifest and source-locality/capacity cases; later AUD-089 phase-volume effect implementation |
| W2 Material and constituent economy | Material families, R1–R10, whole-source D4 inventory, conditional D5 processing, R2 handoff and aggregate R3 composition envelope | Final required source membership and amounts; usable precursor maps; PG-specific D-form and bridge obligations; shared finite competition/sufficiency | Source-to-function matrix with constituent balances, no duplicate pools, and explicit residuals |
| W3 Energy | D1 = 0 direct ATP; D2 = +2 abstract ATP/glucose-equivalent; passive water = 0 direct ATP; ATP distinct from PEP, PMF, UTP, NAD(P)H, acetyl-CoA and carriers | Initial reserve and capacity; selected uptake boundary; route-specific ATP and non-ATP energy costs/regeneration; energy budget for maintenance | One operation-level energy ledger spanning glucose, PG, membrane, R3 and D8 maintenance |
| W4 Structures and interfaces | Aggregate membrane and PG; approved reference PG chemotype; aggregate carrier states; structure/material ownership | Complete membrane and PG renewal/repair routes, mechanical envelope/water behavior and target-specific assembly | At least one complete structure renewal chain and one maintenance acceptance trace |
| W5 Information and genetics | Functional opaque R10 abstraction; payload distinct from carrier; configurable aggregate expression/production realizer is a candidate contract | Minimum realizer dependencies, R9 supply, post-T0 replacement feasibility and energy | Founder realizer manifest and one post-T0 essential machinery replacement trace |
| W6 Transformations and processes | D1–D10 definitions and hierarchy; abstract transaction, request, process and atomicity contracts; D5 conditional rule | D3 details; source/target-specific D4–D7 routes and balances; executable operation mapping | Per-route input/output/condition/energy/owner/acceptance matrix with unresolved effects preserved |
| W7 Evolution, lifecycle and reproduction | Founder T0 seed and post-T0 ordinary-operation rule; D8 lifecycle/process semantics; D9 M2 boundary; D10 optional | Actual maintenance route, damage/loss triggers, repair/replacement feasibility and recovery disposition | Successful D8-coordinated post-T0 action; reproduction remains deferred |
| W8 Spatial representation | Finite axial-hex topology, explicit footprints, local source access, twelve headings, uniform depth | MVS movement realizer/mechanics and exact local source access; vertical relations only for future multi-layer profiles | Single-layer local-access/occupancy cases; do not block M1 on vertical transport |
| W9 Executable architecture and validation | Step 0.1 world/material/configuration foundation; BCC21 abstract coordinator contract; BCC22 state-to-Rust source map | Organism/ATP/material/structure/information state, OperationRequest/evaluation/commit runtime, environmental/biological execution and integrated M1 tests | Dependency-ordered Step 0.2 implementation, passing CI with retrievable diagnostics, then executed finite-horizon M1 acceptance suite |

### 11.3 Minimum M1 proof chain and acceptance evidence

The minimum proof is not “all ten D-definitions implemented.” It is the following connected evidence chain:

1. **Declared founder:** a versioned T0 manifest with complete, finite, provenance-backed environmental and founder-owned inputs, structures, machinery, information and ATP.
2. **First-operation feasibility:** at least one enabled post-T0 operation has all inputs, capability/realizer, local access, capacity and energy available from the declared state.
3. **Material/energy conversion:** D1/D2 and the selected necessary D4/D5/D6 routes execute with complete material, constituent, coproduct, residual and energy accounting.
4. **Structure continuity:** a required structure or essential machinery class is renewed/repaired through D6/D7 child operations coordinated by D8; T0 seed is not credited as renewal.
5. **Atomic execution:** each operation commits all affected owners or none; stale state, duplicate request, failure, retry and indeterminate outcomes reconcile against authoritative history.
6. **Finite-horizon viability:** the seven essential functions remain within declared operating conditions over a declared finite horizon, with finite sources, no hidden material/energy, no unaccounted loss and reproducible acceptance results.

Movement acceptance remains separately required by the approved MVS working-simulation scope. D9 reproduction and D10 net growth are not baseline viability gates.

### 11.4 Balanced next work — no subsystem is declared complete by this matrix

Advance these together:

- Reconcile the exact finite source and founder manifest against the BCC8–20 R2/R3/R4/R5/R9 and PG obligations; keep source identity, direct compatibility, conditional D5 processing, usable fractions and quantities distinct.
- Close one representative source-to-functional-precursor path and the corresponding material/constituent/energy balance without assuming that a source name proves usability.
- Continue the D1/D2 glucose-energy boundary and D3 product/pH disposition in parallel with the PG and membrane route interfaces.
- Close the minimum aggregate expression/machinery dependency and one D8-coordinated post-T0 replacement route.
- Map all resulting effects to the BCC21/AUD-089 shared runtime contract and BCC22 Rust state ownership; do not implement pathway-specific effects before the common owner/commit boundary exists.
- Keep environment placement, spatial locality, phase-volume effects and acceptance cases attached to those same routes.

**Evidence status:** This matrix is reconciled from BCC1–BCC22 and the authoritative board records available on 2026-12-04. It adds no new source species, recipes, quantities, coefficients, kinetic laws, genes, or molecular runtime state. It closes an audit/crosswalk deliverable only. All acceptance cases remain specified rather than executed unless separately evidenced; no complete post-T0 maintenance route, runtime execution or M1 viability is claimed.


### 11.5 D1 glucose-entry candidate compatibility reconciliation

The current initial-MVS D1 definition is **selective passive whole-glucose transfer**: environmental glucose is debited and organism-owned R6 glucose-equivalent is credited without a chemical-state change; the selected D1 operation has exactly zero direct ATP effect. The exact physical realizer, glucose-activity gradient basis, capacity and kinetics remain open.

The candidate literature screen in §8.1 compares architectures but must not be read as making all of them realizers of the approved D1 definition:

| Candidate architecture | Compatibility with current D1 | Treatment in M1 matrix |
|---|---|---|
| Selective passive glucose permeation down a compatible glucose chemical-activity gradient | Conceptually compatible if the material identity is preserved and no coupled conversion is hidden | Candidate realizer class only; exact transporter, gradient law, selectivity and capacity remain open |
| PTS group translocation | Not a pure passive transfer: glucose chemical state changes during uptake and PEP is coupled | Not a current D1 realizer. Retain as a possible alternative profile architecture only if its coupled conversion and energy effects receive an explicit operation/composite mapping and approval |
| Proton-coupled GlcU uptake | Not passive in the complete energy accounting; transport is coupled to proton-motive force | Not a current D1 realizer. Retain as an alternative research comparator; PMF owner/coupling and operation boundary would need explicit approval |
| Permease plus ATP-dependent glucokinase | The transport step may preserve glucose identity, but phosphorylation is a separate chemical conversion and ATP investment | Do not collapse phosphorylation into D1. It may be considered only with an explicit operation boundary and reconciliation to the approved net D2 +2 ATP/glucose-equivalent result, preventing omission or double counting |

**Reconciled interpretation:** D1's passive-transfer strategy is selected at the functional level; its molecular/physical transporter is not. PTS and proton-coupled GlcU remain evidence-backed alternatives, not approved D1 implementations. The +2 ATP/glucose-equivalent D2 result remains the approved abstract net fermentation effect; it does not authorize adding or omitting a separate transport/phosphorylation energy effect without an explicit boundary. This clarification changes no route, coefficient or realizer selection.


### 11.6 BCC24 — source-to-function coverage reconciliation (2026-12-04)

This pass starts the next biological closure workload by mapping the already approved source directions and precursor obligations to the actual receiving functions. It reuses the BCC8–20 board decisions and existing D4/D5/D6/D7 contracts. It does not select new species, source quantities, recipes or pathways.

| Source / material family | Environmental or founder form | Acquisition / ownership boundary | Compatible downstream function | Current closure state and next requirement |
|---|---|---|---|---|
| Water (R1) | Finite local environmental water; initial internal R1 may be seeded | Passive membrane exchange transfers equal quantities between local patch and organism R1 | Internal aqueous organization, hydrolysis/processing support and envelope stability | Transfer contract and direct ATP 0 specified; water-potential/flux law, permeability, volume/turgor mechanics and horizon sufficiency remain open |
| Glucose / fermentable carbon (R6) | Existing finite local dissolved abiotic glucose direction | D1 transfers whole glucose to organism R6; no conversion or D4/D5 shortcut | D2 homolactic fermentation → lactate-equivalent +2 abstract ATP/glucose-equivalent; any additional biosynthetic carbon use requires explicit partition | D1 functional strategy and D2 aggregate net result specified; exact passive realizer, gradient/capacity, D2 co-inputs and carbon partition to membrane/precursors remain open |
| Proteinogenic amino-acid source set (R3 demand) | Finite abiotic source set; dissolved form is a candidate only for selected members | D4 transfers each complete source into acquired-material inventory. A compatible D6 R3 target may consume it directly; D5 only where a declared conversion is necessary. D4 never credits R2 | Aggregate R3 machinery synthesis; L-Ala and L-Lys contribute to translation only where the configured protein composition requires them; L-Lys is also an alternative-profile PG substrate | Handoff architecture specified; exact target composition, source membership, per-source D4 acceptance, direct D6 compatibility, amounts and D6 constituent/energy balance remain open. Do not assume all 20 external or use generic D5-N to relabel intact amino acids |
| Organic nitrogen candidates (glutamine / glutamate) | Candidate finite dissolved abiotic organic nutrient pools | Whole-source D4 acquisition; no automatic N-only or R2 credit | Nitrogen contribution to configured R3/R9 or other target only through explicit direct-consumer compatibility or source-specific D5 conversion | Source direction approved; exact D4 transport/acceptance, D5 or direct D6 handoff, carbon/co-constituent fate, energy and shared N allocation remain open |
| Alternative inorganic nitrogen (ammonium; nitrate in provisional environment) | Ammonium is an alternative source direction; nitrate presence is not assimilation | D4 acquisition plus a separately configured complete assimilation route if enabled | Usable N-bearing precursor supply | GS/GOGAT remains an evolvable alternative, not selected/closed; nitrate reduction is not assumed. No source-to-usable-N credit from presence alone |
| Phosphorus (orthophosphate) | Primary environmental P source direction as dissolved aqueous inorganic phosphate | D4 whole-source acquisition; D5 only if the configured consumer cannot accept acquired phosphate directly | P-bearing R9, ATP/energy currency and selected membrane phospholipid constituents | Source direction approved and form aligned; uptake/transport coupling, compatible receiving inputs, any required processing, shared P allocation and sufficiency remain open |
| Reduced sulfur (cysteine) | Primary reduced-S source direction; static dissolved pool not approved until persistence is supported in the oxygenated reference environment | D4 whole-source acquisition only if source identity and form persist and are accessible; cysteine is not cystine | Sulfur-bearing R3 amino-acid composition and any explicitly configured sulfur-bearing functional material | Source direction approved; environmental persistence, source form, D4 acceptance and any D5/direct-consumer mapping remain open. Methionine is separate; sulfate is optional only with a complete assimilation/reduction route |
| PG-specific precursors | First-profile obligations: L-Ala, D-Glu, mDAP and D-Ala-D-Ala; L-Lys remains an alternative-profile MurE branch, not the selected first-profile substrate. D-Asp is a separate D5 product, not the selected PG bridge | Finite environmental acquisition or explicit internal biosynthesis; first-profile mDAP uses the selected succinylase branch | D6-compatible PG precursor/carrier states, followed by PG-specific D7 incorporation; MurE requires complete UDP-MurNAc-tripeptide context and ATP/cation accounting | mDAP participant identities/balances are partially closed by BCC182; finite source, ATP/NADPH/succinyl-CoA, D-Ala-D-Ala, MurE and downstream assembly/repair remain open |
| Membrane lipid precursors (R4/R5) | Abiotic source inputs and/or internally synthesized aggregate precursors; exact source compounds and lipid chemistry not selected | D4 whole-source acquisition → D5 only where required → D6 aggregate lipid-functional material → D7 membrane incorporation | Membrane composition and selective-boundary renewal | Functional chain identified; acetyl-CoA/malonyl-CoA/ACP/NADPH and glycerol-3-phosphate dependencies, carbon competition with D2, lipid source/recipe, D6/D7 balances and energy remain open |
| Information-material precursors (R9) | No complete environmental or internal source-to-usable-precursor route identified; whether R9 is required for baseline M1 depends on the selected post-T0 carrier-maintenance/turnover contract | Must establish finite source → D4 acquired ownership → D5 or explicitly compatible direct consumer → R9 precursor; R9 is not the opaque R10 payload | Physical material/carrier synthesis for the heritable information state | Major uncovered supply route; source identity, constituent vector, D4/D5 compatibility, synthesis/energy and R9→R10 carrier mapping remain open. D6 R9→R10 does not supply R9 or copy information |
| T0 composite founder stock | Finite abiotic composite initialized inside the founder's acquired-material inventory; contains usable and non-usable fractions | Initial-state seeding only; not an environmental pool and not a D4 event | Supports early post-T0 transformations only where an explicit D5/D6 target accepts its represented composition | Seeding concept approved; exact composition/provenance/fractions/amounts and downstream compatible routes remain open. It cannot provide hidden replenishment or make a route feasible by assumption |

**Crosswalk findings:**

- Source presence, source composition, accessibility, acquisition, processing, target compatibility and usable output are separate gates. None may be inferred from the previous one.
- D4 transfers the whole represented source exactly once. It does not split N/P/S into side inventories or credit R-pools.
- D5 is conditional, not universal. Direct D6 consumption of intact amino-acid source material is permitted only where the configured target explicitly declares compatibility.
- R2, R3, PG, R4/R5 and R9 compete for shared finite constituents and energy. Each source constituent is allocated once; no independent sufficiency calculation may double-spend it.
- The R9 source-to-function seam remains unresolved, but whether it blocks baseline M1 depends on the post-T0 R10 carrier-maintenance requirement; information copying itself is M2. The largest compatibility-sensitive seam is the PG D-form/bridge path. The largest coupled energetic seam is membrane precursor synthesis competing with D2 carbon/energy generation.
- T0 composite material can help initialize a finite founder but cannot substitute for a demonstrated post-T0 environmental acquisition and renewal loop.

**Next balanced closure work:** (1) derive the minimum R3 amino-acid demand envelope without selecting an arbitrary proteome; (2) close the first-profile L-Asp/pyruvate/succinyl-CoA source and ATP/NADPH allocation for mDAP synthesis, while retaining L-Lys as an alternative profile branch; (3) identify a supportable R9 source-to-precursor candidate route; (4) advance membrane precursor carbon/redox and D2 energy partition together; and (5) resolve cysteine source persistence/form. Keep shared finite resources reconciled and preserve unresolved values until evidence supports closure.

**Evidence boundary:** BCC24 closes this source-to-function crosswalk only. No source species or quantity is newly approved; no D4/D5/D6/D7 route is declared chemically or energetically closed; no post-T0 maintenance execution or M1 viability is claimed.


### 11.7 BCC25 — aggregate amino-acid demand envelope (2026-12-04)

The new [BCC25 aggregate amino-acid demand envelope](BALANCED-CLOSURE-CYCLE-25-M1-AGGREGATE-AMINO-ACID-DEMAND-ENVELOPE.md) closes the accounting method for founder amino-acid demand without selecting a numerical recipe. It separates R3 proteinogenic L-amino-acid demand, derived symbolically from the selected aggregate machinery classes and their composition/renewal parameters, from PG-specific L/D precursor demand. Compatible L forms share one finite pool; D-Ala-D-Ala and D-Glu remain separately typed; mDAP is a separately identified PG diamino-acid precursor. D-Asp remains a separate D5 product and is not a first-profile PG bridge. A source-deficit identity accounts for compatible initial stock and only complete enabled internal synthesis before calculating required environmental supply.

**Reconciliation:** R3 composition is not inferred from an arbitrary proteome; the model may use aggregate class composition vectors. PG coefficients cannot be assigned until the target unit and bridge occupancy basis are defined. L-Ala/L-Lys/L-Asp/L-Glu are shared only where a configured operation consumes them; L forms never satisfy D-form obligations. T0 composite contributes only where an enabled route establishes a compatible released/converted fraction. D4 transfers whole source, D5 is conditional, and direct D6 acceptance requires explicit compatibility.

**Current disposition:** BCC25 closes the demand-accounting method only. The selected post-T0 machinery renewal target, aggregate composition values, PG target/bridge basis, source membership/quantities, stereochemical route chemistry and energy coefficients remain open. No biological route or M1 viability is claimed closed.

### CI follow-up — run #1339 (2026-12-04)

The push-triggered CI run #1339 for the BCC25 documentation commit 88643efd424dc87cc8387e4004b3e6ea8e9c3eb1 completed with failure. GitHub reports both the Rust engine and GUI typecheck/build jobs as failed; the job response contains no step records and no retrievable job-log URL. The cause and whether any individual format/lint/test/build command started remain unknown. This documentation-only commit does not modify Rust or GUI source, but its failed CI run still cannot be represented as a passing verification. Source-level biological runtime remains unimplemented; no test pass or M1 viability is claimed.


### CI follow-up — run #1346 (2026-12-04)

The subsequent push-triggered CI run #1346 for commit 566f00362251fb7f81acbbdfb383d2497dda5747 also completed with failure in both GUI typecheck/build and Rust engine jobs. GitHub again returned no job-step records or retrievable logs. The failure cause and whether any command began remain unknown. No code test/build result is inferred and no passing CI claim is made.


### 11.8 BCC26 — first machinery renewal comparison and PG target basis (2026-12-04)

The [BCC26 renewal-target and PG-demand-basis contract](BALANCED-CLOSURE-CYCLE-26-M1-RENEWAL-TARGET-AND-PG-DEMAND-BASIS.md) compares the existing FM aggregate classes as candidates for the first post-T0 essential-machinery renewal demonstration. FM-02 glucose acquisition, FM-03 homolactic metabolism, FM-05/06 source acquisition/processing, FM-08 PG renewal, FM-09 membrane renewal and FM-11 expression/renewal are compared by functional role, dependency/circularity and unresolved resource burden.

**Comparative result:** FM-03 is a strong candidate for the next detailed feasibility comparison because D1/D2 have the strongest existing abstract operation boundaries and D2 supports the ATP budget. It is not selected: no complete composition, energy, source or assembly comparison yet proves it is lower-burden than FM-02, and FM-11 remains a shared enabling dependency that must not be treated as free. FM-09 remains the selected membrane vertical slice; PG and membrane closure continue in parallel.

BCC26 also defines PG demand semantics: a configured target amount (q_{PG}) with a declared versioned basis, precursor coefficients ν_i per target unit, and a separately declared bridge-occupancy descriptor (b) with an explicit denominator. Bridge-dependent demand is conditional on a profile that selects a bridge architecture; the first mDAP profile does not inherit a D-Asp bridge ratio. No target-unit basis or sacculus replacement fraction is invented. Repair/partial renewal/full replacement must be distinguished.

**Still open:** FM-02/FM-03 common-basis comparison; selected aggregate composition and renewal unit; FM-11 enabling burden; PG target basis, chemotype, bridge denominator and coefficients; D-form generation/ligation; all material/ATP/cofactor balances; executable D8 maintenance. No route, implementation, test pass or M1 viability is claimed.


### 11.9 BCC27 — PG stereochemical precursor route contracts (2026-12-04)

The [BCC27 PG stereochemical precursor contract](BALANCED-CLOSURE-CYCLE-27-PG-STEREOCHEMICAL-PRECURSOR-ROUTES.md) remains an alternative L-Lys/D-Asp-bridge profile reference. BCC145 supersedes it for the first profile: mDAP is selected at MurE; D-Asp remains a separate D5 product and no AslA bridge is selected. D-Ala supply/D-Ala-D-Ala formation and D-Glu production remain separate precursor requirements.

**Evidence-backed distinctions:** characterized alanine racemases are PLP-dependent; MurI glutamate racemase is PLP-independent; Ddl uses ATP to form D-Ala-D-Ala with ADP and inorganic phosphate. RacD/AslA remain an alternative D-Asp-bridge route, not a first-profile dependency. BCC183 pins DapC's retained PLP(2-) cofactor identity; finite PLP pool/renewal remains open. BCC184 selects Zn2+ identity for DapE; occupancy/pool remains unresolved.

**Still open:** target basis and downstream cross-link architecture; finite mDAP source and succinyl-CoA route; PLP pool/renewal and DapE Zn2+ occupancy/pool; MurE/MurF chemistry; nucleotide precursor/carrier supply; PG assembly and cross-linking; shared finite amino-acid/energy budget; executable D8 maintenance. AslA is an alternative-profile dependency only. No M1 viability claim.


### 11.10 BCC28 — machinery and membrane/fermentation resource comparison (2026-12-04)

The [BCC28 comparison contract](BALANCED-CLOSURE-CYCLE-28-MACHINERY-AND-MEMBRANE-ENERGY-COMPARISON.md) compares FM-02/D1 and FM-03/D2 on the same qualitative dimensions. Result remains unranked: D1 has a narrower approved operation boundary but unresolved passive realizer, membrane integration, capacity and gradient; D2 has an approved abstract net +2 ATP/glucose-equivalent output but unresolved aggregate composition, cofactor/material support, coproduct disposition and renewal burden. FM-11 is a shared enabling dependency and must be counted once in the finite resource budget, not treated as free.

BCC28 also defines the shared carbon, ATP and redox accounting obligations for membrane synthesis against D2. The existing endogenous FASII plus glucose-derived G3P route remains a candidate proposal, not an adopted route. No carbon branch, flux fraction, NADPH regeneration, acetyl-CoA supply or ATP coefficient is selected. Cysteine remains the approved reduced-sulfur source direction; persistence, D4 acquisition and D6 use remain open.

**Still open:** common-basis target compositions and finite-horizon comparison; membrane route approval and full precursor/redox balance; PG assembly and mDAP precursor/assembly ledger; cysteine persistence/use; AUD-089 runtime implementation and D8 maintenance execution. AslA remains alternative-profile scope. No route, test pass or M1 viability claim.


### CI follow-up — run #1364 (2026-12-04)

The push-triggered CI run #1364 for the BCC27/BCC28 synchronization commit completed with failure in both the Rust engine and GUI typecheck/build jobs. GitHub returned empty job-step records and the job-log download endpoints returned BlobNotFound. The failing command and whether any build/test command began remain unknown. The synchronized work in this pass is documentation-only; no passing CI or test result is claimed.


### 11.11 BCC29 — PG assembly and machinery-renewal continuity (2026-12-04)

The [BCC29 PG assembly and machinery continuity contract](BALANCED-CLOSURE-CYCLE-29-PG-ASSEMBLY-AND-MACHINERY-CONTINUITY.md) closes the functional-stage map between stereochemical precursor supply and completed PG: nucleotide-linked precursor completion; lipid-carrier loading; disaccharide completion; membrane translocation; glycan incorporation; peptide cross-linking; carrier recovery; and repair/remodeling. These stages may share aggregate realizers, but typed precursor, carrier, structure, energy and ownership changes remain distinct wherever consequential.

**Compatibility safeguard (superseded for first profile by BCC145):** mDAP is the first profile's MurE diamino-acid substrate. L-Lys/D-Asp-bridge chemistry remains a valid alternative profile, but must not be mixed into the selected mDAP branch. D-Asp is not mDAP; downstream cross-link architecture remains open.

BCC29 also formalizes FM-11 bootstrap/continuity: T0 may seed a functioning minimum expression/production realizer, but post-T0 target renewal and the realizer's own repair/replacement require explicit dependencies, compatible inputs, finite energy and structure effects. A functioning producer must remain available through renewal or use a supported handoff. D8 coordinates; child operations commit independently and atomically under BCC21/AUD-089.

**Still open:** complete mDAP precursor/carrier/assembly route; finite source and energy allocation; DapD–DapF machinery/capability and MurE/MurF chemistry; carrier identity/recovery; membrane interface and cross-linking realizer; FM-11 composition and maintenance target; first post-T0 operation feasibility; finite-horizon source/energy sufficiency; executable runtime and tests. No M1 viability claim.


### 11.12 BCC30 — T0-to-first-operation feasibility (2026-12-04)

[BCC30](BALANCED-CLOSURE-CYCLE-30-T0-FIRST-OPERATION-FEASIBILITY.md) reconciles the first-operation question with the earlier BCC3 vertical-slice sequence. D1 remains the designated first-operation candidate under its already-approved boundary: selective passive whole-glucose transfer from the local patch to organism R6, equal compatible transfer, no conversion and direct ATP delta exactly zero. It is a candidate, not executable today.

BCC30 makes the gate explicit: fully declared finite T0/local source state; functional seeded D1 realizer; supported gradient/capacity basis; organism-owned R6 destination; read-only evaluation; revalidation; atomic multi-owner commit; no-effect rejection and idempotent retry. D2 is a separate downstream gate requiring acquired R6, functioning homolactic machinery, complete co-input/cofactor/product disposition and an authoritative finite ATP reserve/ledger. Lactate cannot be silently discarded.

**Remaining blockers:** actual profile-specific founder/environment manifest and quantities; D1 realizer/gradient/capacity/R6 runtime; D2 complete co-input and ATP reserve/ledger; lactate disposition; post-T0 maintenance route/FM-11 continuity; transaction runtime and executed tests. This is documentation closure only; no checklist item, route, quantity, implementation, test or M1 viability is marked complete.


### CI follow-up — BCC30 documentation commit (2026-12-04)

Push workflow run **47452358198** completed with both Rust engine and GUI typecheck/build jobs failed. Both jobs returned empty step records; log retrieval returned BlobNotFound. The failing command and whether either job began executing remain unknown. No test/build pass is claimed and no cause is inferred. BCC30 is documentation-only; the CI observability issue remains an independent blocker.


### 11.13 BCC31 — T0 founder manifest field-to-gate audit (2026-12-04)

[BCC31](BALANCED-CLOSURE-CYCLE-31-T0-FOUNDER-MANIFEST-FIELD-AUDIT.md) reconciles the existing BCC3 founder-manifest checklist with the actual Step 0.1 configuration foundation and BCC30's D1/D2 first-operation gates. The existing manifest is a requirements checklist, not a populated or executable founder record. Step 0.1 can represent/version the finite world, patch-local material entries, catalog/composition metadata primitives, environmental conditions/phase-volume metadata and selected placement/configuration provenance; complete profile-specific inventory/composition provenance and end-to-end placement materialization remain partial. It does not provide organism-owned R1–R10/acquired-material pools, ATP ledger, aggregate membrane/PG/machinery state, information payload/carrier or biological runtime.

**Gate consequence:** D1 still needs a seeded functional passive realizer, finite local glucose, supported gradient/capacity basis, organism-owned R6 and atomic patch-to-organism execution. D2 separately needs a functioning homolactic realizer, all co-inputs/cofactors, finite ATP reserve/ledger and explicit lactate disposition. A static manifest cannot substitute for post-T0 D8-coordinated maintenance. The audit separates immutable configuration declarations, founder-owned runtime state and ordinary post-T0 operations; it selects no values/routes and changes no checklist count.

### CI follow-up — BCC31 synchronization commit (2026-12-04)

Push run [47453009407](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47453009407) for the BCC31 synchronization commit `6604f53a921ec168a3f8a2776fac0278f89896ae` completed with failure in both Rust engine and GUI typecheck/build jobs. Both job-step queries returned empty arrays; log retrieval returned BlobNotFound. The failing command and whether any command began remain unknown. No passing build/test claim is made; CI observability remains an independent blocker.

### 11.14 BCC32 — minimum founder-state ownership and initialization (2026-12-04)

[BCC32](BALANCED-CLOSURE-CYCLE-32-MINIMUM-FOUNDER-STATE-OWNERSHIP-AND-INITIALIZATION.md) closes the conceptual ownership boundary needed after BCC31. One authoritative organism state root owns identity/provenance, spatial state, profile-required aggregate R1–R10 pools, separately typed acquired material only where distinct, one ATP reserve, aggregate structures, machinery/realizers, opaque information and biological condition. Environment continues to own patch inventories/conditions/boundaries and the occupancy projection; organism owns its authoritative spatial record. SimulationState aggregates both domains; the BCC21/AUD-089 coordinator alone commits cross-owner effects.

Initialization consumes existing run/environment configuration plus a profile-specific founder seed declaration, validates ownership/references/finite quantities/footprint and occupancy, stages all founders, and publishes all-or-none without hidden reactions, uptake, repair or ATP generation. D1 debits the exact local patch and credits R6 equally (ATP delta 0); no duplicate generic acquired-material credit. D2 separately requires its full co-input/cofactor/product and ATP ledger. Snapshot/restore must include organism roots and consistent occupancy with explicit schema evolution. BCC32 is a contract only: no runtime type, numeric founder value, biochemical route or checklist completion is added.

### CI follow-up — BCC32 documentation synchronization (2026-12-04)

Push run [47454323337](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47454323337) completed with failure in both GUI typecheck/build and Rust engine jobs. Both job records expose no step list or log URL. The failure cause and whether commands began remain unknown. This documentation-only BCC32 change does not establish a code failure or passing checks. CI remains unobservable/blocked.

### 11.15 BCC33 — source-level founder-state implementation map (2026-12-04)

[BCC33](BALANCED-CLOSURE-CYCLE-33-SOURCE-LEVEL-FOUNDER-STATE-IMPLEMENTATION-MAP.md) maps BCC32 to existing Rust primitives. Reuse typed OrganismId/GenomeId/StructureId/CapabilityId and run/profile pins; World/patch lookup; OrganismSpatialState; Environment-owned SpatialOccupancy; MaterialInventoryEntry; and MaterialQuantity/SI wrappers. Missing: organism state root, founder seed/initializer, organism collection, biological ledgers/structures/machinery/information/condition state and coordinator. Proposed minimum boundary is one organism module plus staged all-or-none initialization integrated with SimulationState; stage a temporary occupancy projection for multiple founders before publishing. No source changed. Important pre-implementation blocker: STATE_SCHEMA_VERSION is currently coupled to EnvironmentConfiguration/RunConfiguration schema; split persisted snapshot schema from environment schema before organism-state persistence, with explicit compatibility policy. No values, types or checklist completion added.

### CI follow-up — BCC33 documentation synchronization (2026-12-04)

Push run [47454646746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47454646746) completed with failure in both GUI typecheck/build and Rust engine jobs. Both job records have null step lists and no log URLs. The cause and whether any commands began remain unknown. No source code changed in BCC33; this documentation-only run does not establish a source regression or passing checks. CI observability remains blocked.

## BCC34 — Independent schema domains and founder manifest — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`.
Environment-configuration schema and simulation-snapshot schema are separate compatibility domains. EnvironmentConfigurationMetadata owns the former; SimulationSnapshot/SimulationState own the latter; RunConfiguration retains only the environment schema pin. SimulationConfig validates environment schema independently; restore validates snapshot schema independently and verifies RunConfiguration/environment pin agreement. No automatic migration or serialized backward-compatibility promise selected. Founder manifest reconciled to BCC31/BCC3: identity/provenance, spatial, R1–R10, separately acquired material only when operation-defined, one ATP reserve, aggregate structures, actual machinery/realizers, opaque information/payload-carrier distinction, condition/lifecycle and enabled-operation gates. R1 water and D1-to-R6 glucose mappings retained; exact remaining R-pool types/bases must be traced before coding. No Rust source changes, route closure, checklist completion or M1 viability claimed.


BCC34 SOURCE IMPLEMENTATION UPDATE — 2026-12-04
Canonical record: `docs/research/BALANCED-CLOSURE-CYCLE-34-INDEPENDENT-SCHEMA-DOMAINS-AND-FOUNDER-MANIFEST.md`. Initial Rust correction now separates `ENVIRONMENT_CONFIGURATION_SCHEMA_VERSION` from `SIMULATION_SNAPSHOT_SCHEMA_VERSION`; `SimulationConfig` validates the former, snapshot initialization/restore validate the latter, and `RunConfiguration::environment_schema_version()` retains only the environment pin. Restore now checks run/environment pin agreement without equating it to snapshot schema. Regression test explicitly retains a supported snapshot schema while testing a mismatched environment pin. CI push run #47456169145 was queued for commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`; outcome pending and no tests are claimed passed. Founder R1–R10 type/basis trace and biological state/initializer remain open. This supersedes any earlier BCC34 note saying no source changes; no checklist completion or M1 viability status changes.


CI VERIFICATION FOLLOW-UP — BCC34 SOURCE IMPLEMENTATION — 2026-12-04
Push run #47456169145 (code commit `6fd2f42ccc295ee17b8dfa741f6af9ee50986473`) and documentation sync run #47456246015 both completed with Rust engine and GUI typecheck/build jobs reporting failure. Both runs expose null step lists and null job-log URLs. The failing command, whether compilation/tests began, and the cause remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked; retrying without diagnostics would not resolve the cause. Source changes are on `implementation/step-0-foundation`; PR #3 remains open/unmerged and its head is separate. No checklist completion or M1 viability status changes.


BCC34 RESOURCE IDENTITY CROSSWALK CORRECTION — 2026-12-04
Direct read-back of the authoritative Materials — Resource Families & Accounting board card closes the R1–R10 functional identity mapping. R1 water; R2 amino-acid building blocks; R3 functional proteins; R4 lipid precursors; R5 functional lipids; R6 usable carbohydrates; R7 stored carbohydrates; R8 structural carbohydrates; R9 information-material precursors; R10 heritable information-bearing material/state. ATP remains separate. BCC25's proteinogenic L-amino-acid demand is input demand for R3 machinery and is supplied by R2; it does not redefine R3. R6 and R7 are distinct; R8 is not automatically PG; R9 precursors and R10 physical carrier remain distinct from opaque heritable information content. Functional identities are closed; exact profile-specific quantity bases, typed representations and present/absent/unresolved field semantics remain open. Canonical detail: BCC34 §4.1. This corrects earlier BCC34 synchronization notes that said the remaining pool identities still required source tracing.


CI LOG RETRIEVAL FOLLOW-UP — BCC34 — 2026-12-04: Direct job-log retrieval for both jobs in runs #47456169145 and #47456246015 returned HTTP 404 BlobNotFound for all four jobs. Step lists and job log URLs remain null. No failing command, test outcome or cause can be established; CI observability remains blocked.


## BCC35 — Founder resource quantities and ATP reserve — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-35-FOUNDER-RESOURCE-QUANTITIES-AND-ATP-RESERVE.md`. Resource category is a functional accounting class; each present pool holds catalog-pinned MaterialInventoryEntry values with the material's own MaterialQuantity basis (mol/kg/count). No category-wide unit is assumed and unlike bases are never added. Present, explicit absence, unresolved and present-zero semantics are distinct. ATP is one AtpReserve in mol ATP, separate from R1–R10 and joule accounting; zero is a valid present reserve, not a default. Added `crates/evosim-core/src/organism.rs` with InternalResourceType, ResourcePoolContents, ResourcePoolState and AtpReserve; exported from lib.rs. Tests authored for vocabulary, per-entry bases, presence states, duplicate/empty entries and ATP checked arithmetic; no tests claimed passed because CI diagnostics remain unavailable. Cross-category ownership/material compatibility validation, founder seed wrapper/root/initializer, profile quantities, transaction execution and M1 viability remain open. No checklist completion changes.


BCC35 CI FOLLOW-UP — 2026-12-04: Push run #47457271047, triggered by the new organism resource/ATP module and lib export, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began are unknown; no passing test/build or source defect is established. CI observability remains blocked. Canonical BCC35 record §9. No checklist completion or M1 viability status change.


## BCC36 — Organism resource aggregate and ownership validation — 2026-12-04
Canonical: `docs/research/BALANCED-CLOSURE-CYCLE-36-ORGANISM-RESOURCE-AGGREGATE-AND-OWNERSHIP.md`. Added `OrganismResourceState` with exactly ten `ResourcePoolState` records in canonical R1–R10 order and one required `AtpReserve`. Construction rejects incomplete/duplicate categories and duplicate material ID/version ownership across R-pools. This closes only internal pool-set completeness and cross-pool uniqueness. Material-to-category compatibility and uniqueness across structures/acquired material remain blocked until those state domains exist. Tests authored, not verified; CI logs unavailable. No complete organism root, founder initializer, checklist completion or M1 viability claim.


BCC36 CI FOLLOW-UP — 2026-12-04: Push run #47457612392, triggered by the OrganismResourceState aggregate/ownership implementation, completed with Rust engine and GUI typecheck/build jobs both failed. Both jobs expose null step lists and null log URLs. Failing command and whether compilation/tests began remain unknown; no passing test/build or source defect established. CI observability remains blocked. Canonical BCC36 §6. No checklist completion or M1 viability status change.


### 11.16 BCC55 — D1 passive-uptake evidence contract supersession note (2026-12-05)

This later decision supersedes the earlier open strategy language in §§8.1, 8.5 and 11.5 only as to the **functional transport strategy**: D1 is the approved selective passive/facilitated whole-glucose transfer down an inward free-glucose activity gradient, with no chemical-state change and exactly zero direct ATP effect. It does **not** select a molecular transporter or supply a numerical rate law/parameter.

The physical realizer and evidence remain unresolved. Before D1 can be evaluated as Eligible, the selected profile must provide catalog-pinned glucose identity, accessible source phase and external free-glucose activity/concentration, a distinct internal free-glucose state (not aggregate R6), compatible compartment/volume basis, membrane area/selectivity, functional FM-02 expression/abundance and source-backed affinity/turnover/response, comparable inward gradient, supported conditions and an explicit interval. A sourced passive law must derive uptake; source stock and destination headroom are accounting bounds, not an independently guessed capacity.

PTS group translocation and proton-coupled GlcU remain non-equivalent alternative architectures, not D1 realizers. They are not substituted for the approved passive strategy. The next runtime step is a read-only Eligible/Blocked/Unresolved evaluator pinned to one SimulationState revision; it must not mutate or commit. BCC53 remains accounting-only until that evaluator and free-glucose/phase-volume reconciliation are integrated with BCC51/BCC52 publication.

See [BCC55 — D1 Passive-Uptake Evidence Contract](BALANCED-CLOSURE-CYCLE-55-D1-PASSIVE-UPTAKE-EVIDENCE-CONTRACT.md). No D1 execution, checklist completion or M1 viability is claimed.


### 11.17 BCC56 — bacterial passive glucose-facilitator evidence screen (2026-12-05)

[BCC56](BALANCED-CLOSURE-CYCLE-56-BACTERIAL-PASSIVE-GLUCOSE-FACILITATOR-EVIDENCE-SCREEN.md) identifies *Zymomonas mobilis* Glf as an evidence-backed bacterial passive glucose-facilitator archetype. Native-organism and recombinant studies support facilitated diffusion and separation from glucokinase; substrate-selectivity findings differ across studies, and reported kinetic values are experimental-system-specific. This supports the physical plausibility of the approved D1 mechanism but does not select Glf, *Z. mobilis*, or any M1 parameter. Remaining gates are M1 profile strategy, selectivity/competition, expression/abundance, membrane area, free-glucose/phase basis, operating range and sourced rate law. D1 remains unenabled; no checklist or viability status changes.


### 11.18 BCC57 — M1 reference-profile and D1 realizer abstraction (2026-12-05)

[BCC57](BALANCED-CLOSURE-CYCLE-57-M1-REFERENCE-PROFILE-AND-D1-REALIZER-ABSTRACTION.md) resolves the profile identity against the Master Charter: M1 is a genome-configured heterotrophic-prokaryote reference profile, not a named species. The Glf evidence is a mechanistic/calibration precedent only. The D1 implementation should model generalized, genome-configured aggregate passive-facilitator traits rather than hard-code a species or transporter protein. Substrate selectivity/competition, expression/abundance, membrane area, sourced transport response, operating conditions and the free-glucose/phase basis remain evidence gates. No D1 execution or M1 viability is claimed.

### 11.19 BCC58 — D1 realizer-trait ownership source map (2026-12-05)

[BCC58](BALANCED-CLOSURE-CYCLE-58-D1-REALIZER-TRAIT-OWNERSHIP-SOURCE-MAP.md) confirms the code-level owner gap: FunctionalRealizerState currently records FM class, host structure, condition and dependencies only; generic configuration parameter provenance is environment/run scoped; opaque R10 information is not a typed genome-configured capability owner. The next implementation should add a reusable versioned capability/realizer-definition layer referenced by FM-02, while dynamic expression and internal free-glucose remain organism-owned and external activity/phase state remains patch-owned. No D1 execution, checklist completion or M1 viability is claimed.