# M1 project-intent and cross-artifact audit — 2026-12-12

**Status:** Audit findings; no biological design decision or implementation change made.
**Branch inspected:** `implementation/step-0-foundation`
**Audited head:** `d77dd5de80625272af78787106a8e23f057e362a`
**Scope:** Governing charter, decision register, roadmap/checklist, M1/BCC decision records, current founder and environment code, all 53 Rust core source modules, and the five `web/src` files. The live tldraw board was located and open requests were issued, but the editor did not connect; its contents could not be read or verified in this session. Therefore this report is not board-synchronized and does not claim that every historical document in the 221-file docs tree was individually reread.

## 1. Executive correction

The M1 target is **not an E. coli K-12 reconstruction**.

The approved M1 starting direction is a synthetic, monoderm, lactic-acid-bacterium-like heterotroph with a glucose/homolactic baseline and an extensible heritable metabolic/regulatory repertoire (AUD-117). The selected envelope reference is one bacterial-type cytoplasmic membrane, an external peptidoglycan sacculus and predominantly cytosolic organization (AUD-119). No exact species or strain is adopted. Natural organisms are mechanism/evidence references for individual traits, not whole-organism templates.

The governing design direction is coarse-grained quantitative biology: use biologically meaningful mechanisms, conservation and evidence-bounded equations; do not simulate every molecule or invent arbitrary quantities, costs, yields, rates or capacities (BCC59). The general biological kernel must not make the M1 prokaryotic configuration a universal organism invariant (BCC117).

**Correction to the previous D1 recommendation:** substituting the E. coli PTS system is contrary to the already approved M1 model. D1 remains selective passive/facilitated whole-glucose transfer, down an inward free-glucose activity gradient, with no chemical conversion and exactly zero direct ATP effect (BCC57, BCC55, BCC76). PTS, proton-coupled uptake or gradient-building transport must not be substituted without an explicit user-approved design change. D2 remains a separate abstract homolactic operation.

## 2. Governing project intent and milestone boundaries

### M1/M2/M3

- **M1:** initialize and demonstrate a viable, self-maintaining founder under finite, causally constrained conditions.
- **M2:** demonstrate reproduction, correct material/information allocation, offspring establishment and viable descendants.
- **M3:** enable and validate evolutionary dynamics only after M2 passes.

The combined pre-evolution organism proof requires M1 and M2. M1 must not be silently expanded to include all reproductive mechanics (BCC59).

### Shared architecture

- Five integrated foundations: Materials, Reactions, Structures, Energy and Information.
- Seven functional transformation categories share one Transformation Engine.
- D1–D7 are fundamental transformation definitions; D8–D10 are coordinating process definitions. They are not separate engines.
- The Simulation Engine coordinates time, scheduling, conflict resolution and atomic cross-owner commits.
- Organism and world state have distinct authoritative ownership; the GUI is read-only presentation.
- R1–R10 are functional internal resource classes; ATP is the single abstract spendable intracellular energy currency.
- Finite material inventories, explicit energy accounting, no hidden replenishment and no spontaneous matter/energy are mandatory.
- The model must not prescribe preferred pathways, substrates, products or evolutionary outcomes.

## 3. Approved M1 biological abstraction

| Area | Approved direction | What is not selected |
|---|---|---|
| Organism | Synthetic monoderm lactic-acid-bacterium-like heterotroph | Exact species/strain, complete natural proteome or genome |
| Envelope | One bacterial-type cytoplasmic membrane and external PG sacculus; predominantly cytosolic | Diderm outer membrane, LPS, periplasm, organelles or a complete natural envelope recipe |
| Carbon/energy baseline | Glucose-based homolactic baseline | A particular species' complete glycolytic network or all molecular intermediates |
| D1 | Selective passive/facilitated whole-glucose uptake; inward free-glucose gradient; ATP delta 0 | PTS, proton symport, active transport or glucose phosphorylation during D1 |
| D2 | Aggregate homolactic relationship: glucose-equivalent to two lactate-equivalents and +2 abstract ATP-equivalents | Atomistic glycolysis, calibrated kinetic constants, or a specific enzyme abundance set |
| D3 | Conditional lactate disposition/export; ATP coupling remains unresolved | A selected exporter, stoichiometry or driving force |
| Structural scaffold | MreB-like discontinuous membrane-proximal cortical network as a coarse architecture | Exact filament topology, fraction, count, load share or resistance |
| Generalization | Profile-specific organism structures/capabilities over an architecture-neutral kernel | Future eukaryotic, multicellular or organelle biology as M1 requirements |

## 4. Specific evidence references are not whole-organism adoption

- BCC56 identifies *Zymomonas mobilis* Glf as a mechanistic precedent for facilitated glucose diffusion. It does not select that species or transporter.
- BCC57 explicitly resolves M1 as an abstract genome-configured reference profile and preserves the passive/facilitated D1 route.
- BCC117 requires a general biological simulation foundation. Prokaryotic biology is the first organism configuration, not the universal kernel.
- BCC206 separately approves an E. coli K-12 MreB identity/abundance reference for the current profile: 347 aa, 36,958 Da, approximately 17,000 total molecules/cell under slow-growth reference conditions. This is a narrow evidence reference, not an E. coli whole-organism selection.
- BCC206 explicitly leaves scaffold-incorporated fraction and filament organization unresolved. Total cellular MreB must not be treated as scaffold inventory.

## 5. Material conflicts found between approved records and current source

### 5.1 MReB scaffold inventory — direct contradiction

The current code in `m1_founder_baseline.rs` assigns `M1_FOUNDER_MREB_MOLECULE_COUNT = 8_000` to the MReB-like cortical assembly and creates a positive material inventory from it. Tests assert that inventory. The structural baseline document describes the same 8,000 as a provisional allocation.

This conflicts with BCC206, which explicitly states that:
- the ~17,000 value is total cellular MreB, not scaffold MreB;
- no defensible scaffold-incorporated fraction is established;
- no scaffold amount or mechanical contribution may be inferred;
- unresolved scaffold input must block calculations requiring scaffold mass/resistance.

The current T0 readiness report also describes the 8,000 scaffold allocation as an accepted baseline. That statement must not override the later, more specific BCC206 decision. **The 8,000 positive scaffold inventory is not currently justified by the governing evidence.**

This is a code-level conflict, not merely stale prose: the strict founder initializer calls the baseline builder that creates this inventory. The M1 structure readiness requirement for positive internal-assembly composition also appears to force a value that BCC206 says must remain unresolved. These two contracts need reconciliation before a founder can be truthfully initialized.

### 5.2 Membrane composition — reference mismatch requiring review

The current T0 baseline hardcodes PE/PG/cardiolipin at 75/20/5 using an E. coli reference composition. The approved M1 direction is lactic-acid-bacterium-like, and BCC7's membrane research discusses Lactococcus-like lipid families and different composition evidence. The baseline is coarse-grained and useful as a working estimate, but its applicability to the approved synthetic profile must be explicitly justified or revised. It must not be described as an established M1-specific measured composition.

### 5.3 PG carrier pool — evidence transfer must remain visible

The baseline hardcodes 150,000 UndP/UndPP carrier equivalents from E. coli literature. This is a useful reference estimate for a shared bacterial carrier role, but it is not automatically a measured quantity for the synthetic founder. Preserve its reference provenance and model-assumption status; do not treat it as a universal bacterial constant.

### 5.4 Geometry and PG material

The capsule geometry (2.0 µm × 0.8 µm), analytic surface/volume and geometry-scaled PG repeat-unit equivalents are explicit coarse-grained model values. They are not a species identification. The PG count does not resolve crosslink topology, stem chemistry, wall thickness or failure strength.

## 6. D1/D2 contract versus implementation

BCC57 approves D1 as a whole-glucose identity-preserving transfer into R6 with no chemical conversion and zero direct ATP effect. BCC123's sequential D1→D2 regression uses the same authoritative `SimulationState` and checks environmental debit, R6 credit, cytosolic free-glucose decrement, lactate product credit, ATP credit and ordered child transactions.

That regression uses synthetic quantities, a fixture response law and test-scoped capability instances. It verifies the integration/accounting boundary, not production kinetics, a real founder or M1 viability.

The production D1 commit boundary in `lib.rs` validates exact run-pinned profile/capability/material/response-law references and the canonical transformation ID. It does not itself derive a biologically calibrated flux. The approved mechanism remains facilitated passive uptake; its profile-specific realizer traits, free-substrate activity basis, source concentration, effective exchange area, abundance/condition and response law remain evidence gates.

The environment currently materializes one finite environmental field: L-aspartate. The 721-patch world has 2 nM background and 15 nM synthetic hotspots in 58 patches, with the approved patch aqueous volume and environmental conditions. It does not yet contain the finite glucose source needed for D1. Material catalog membership for glucose is not environmental stock.

## 7. Founder readiness: what exists and what is missing

### Exists in production code

- Exact-version material and profile catalogs and validation.
- A strict `initialize_m1_founder_t0` constructor.
- Founder aggregate/state ownership, spatial occupancy and provenance contracts.
- Coarse membrane, PG and internal-assembly structure construction.
- Exact profile-scoped capability and machinery validation.
- An M1 profile factory that composes FM06 PG precursor definitions and requires caller-supplied definitions for the other eleven machinery classes.
- Shared transformation proposal validation, candidate staging and AUD-089 atomic publication machinery.
- A read-only renderer projection and Rust/WASM browser bridge.

### Does not yet exist as a complete production founder

- A complete evidence-backed production profile/capability set for all required machinery classes.
- A coherent finite T0 ATP and composite-stock budget derived from the first enabled operation chain.
- A selected and catalog-pinned R10 carrier material/quantity and exact reference genome binding.
- A complete realizer/capability-instance set with provenance.
- Resolved MReB scaffold material allocation/geometry consistent with BCC206.
- Complete PG lifecycle route, membrane renewal, information/machinery renewal and D8 maintenance closure.
- A production D1 source field and execution-ready passive transport response law.
- A founder publication flow into the 721-patch world with a visible body/structure overlay.

The M1 profile factory's all-class test fixture is test-only and must not be promoted into production. FM06's 11 catalytic capabilities and 12 precursor transformations are real profile definitions, but do not amount to complete PG synthesis, assembly, remodeling or repair.

## 8. What the 53 Rust core modules actually provide

The code inventory confirms a coherent shared foundation, not 53 independent biological subsystems:

- **Identity/configuration/material/quantity:** versioned identities, provenance/status, SI quantities, chemical material catalog and finite inventory entries.
- **Environment/spatial geometry:** finite hex world, patch-local material/phase state, physical conditions, organism spatial state, occupancy, capsule geometry and footprint projection.
- **Organism/founder/profile/capability:** R1–R10 and ATP owners, structures and condition, genome/information, machinery and realizer state, profile declarations, founder validation and strict T0 initialization.
- **Transformation/runtime/transactions:** shared transformation contract and validation, request/execution/transaction histories, versioned candidate state, material and ATP effect staging, atomic commit and selected specialized D1/D3/D4/aggregate paths.
- **M1-specific chemistry and structures:** orthophosphate speciation, Glm/DAP/PG chemical identities and precursor transformations, MreB evidence reference, structural baseline, regional damage and repair-demand discovery.
- **Mechanical/renderer/browser:** profile-bounded transverse-bending stress and failure proposals; read-only projection; Rust WASM bridge; React browser client.

Important limits:
- `SimulationState::step` advances the clock; it does not yet automatically schedule or execute biological/environmental processes.
- D1 and D2 integration exists as an authored regression over the public state boundary, not a production founder run.
- Mechanical damage calculation creates a proposal; production orchestration through typed transformation and committed damage/repair is not complete.
- Regional repair demand discovery does not synthesize PG precursors or perform repair.
- The browser renders the actual 721-patch Rust environment and can step the Rust tick. It currently reports zero founders and does not render an organism body because no founder is published.
- A successful Rust/WASM/browser test is evidence of the bridge and environment rendering, not biological execution or M1 acceptance.

## 9. Documentation and checklist drift

The following documents are not mutually consistent and need reconciliation against the decisions above:

1. `M1-FOUNDER-MATERIAL-AND-ENVIRONMENT-AUDIT.md` is an earlier snapshot. It says there is no production initializer and describes the old preview-only renderer; both claims are superseded by the strict initializer and Rust/WASM/browser bridge.
2. `M1-FOUNDER-T0-STRUCTURAL-BASELINE.md` and `M1-FOUNDER-T0-READINESS-AUDIT-2026-12-11.md` present the 8,000 MReB scaffold allocation as a working/accepted quantity; this conflicts with BCC206's unresolved scaffold fraction.
3. `M1-FOUNDER-PRODUCTION-CAPABILITY-REUSE-AUDIT-2026-12-11.md` acquired an incorrect PTS recommendation in its 2026-12-12 addendum. This audit supersedes it: D1 stays passive/facilitated.
4. The source-to-capability manifest correctly separates production definitions, transaction machinery, test fixtures and missing evidence, but should be updated to include the strict constructor and current browser bridge.
5. The Development Roadmap remains the sole implementation checklist. Its historical notes contain superseded snapshots; current status should be read from the latest dated corrections and exact source/CI evidence, not from the oldest paragraph.
6. The Decision Status Register contains the controlling AUD/BCC records. The key approved M1 profile decisions are AUD-117 and AUD-119; BCC57 controls D1; BCC59 controls coarse-grained biology and milestone boundaries; BCC117 controls general-kernel scope; BCC206 controls the MReB reference/scaffold distinction.

## 10. Board audit limitation

The authoritative board is `EvoSim2.0`, board ID `DZn8hRKOr8bCzbSmYsRoW`. It was found in the account and two open requests were issued. The tldraw view did not appear in the open-board list and the editor returned “board is not open” for read attempts. Consequently:
- no current board shapes/cards/comments were read;
- no board decision was independently verified in this session;
- no board edits were made;
- this audit is **not synchronized to the live board**.

Repository records cite the canonical board card IDs and prior board read-backs, but they are not a substitute for a current live-board inspection. The board must be read before any board/checklist crosswalk is declared synchronized.

## 11. Correct next work — no biological redesign

1. Reconcile the 8,000 MReB scaffold inventory with BCC206. Do not seed it or derive resistance from it while scaffold incorporation remains unresolved.
2. Reassess the 75/20/5 membrane lipid-family starting composition against the approved lactic-acid-bacterium-like profile and BCC7 evidence. Keep the value provisional until applicability is demonstrated.
3. Preserve the approved D1 passive/facilitated whole-glucose route. Close its profile-specific evidence and finite source field; do not substitute PTS.
4. Close D2's production route/kinetics and energy accounting while preserving the approved aggregate net relationship.
5. Reconcile stale M1 audit documents and update the sole roadmap checklist with exact source/CI evidence, without changing scientific status or marking M1 complete.
6. Retry live-board read and crosswalk synchronization before declaring the documentation/board/checklist fully reconciled.

No source-code changes, biological parameter changes, checklist completion changes or board edits were made by this audit.


## 2026-12-12 implementation follow-through — structural inventory fail-closed correction

The code-level structural inventory conflicts identified above are being corrected in two focused changes. PR #120 removes the unsupported 8,000-molecule MReB scaffold inventory and retains unresolved scaffold composition. The follow-on structural inventory correction removes the 75/20/5 membrane allocations, the geometry-scaled 2,010,619 PG repeat-unit allocation and the 150,000-equivalent PG carrier default. The architecture-only builder now preserves the approved membrane, PG and MReB structures with unresolved compositions and an unresolved carrier; the strict builder requires explicit positive profile-owned compositions, an exact PG regional partition and a positive carrier pool. These are implementation corrections, not new biological quantity decisions. CI is pending, and M1 remains NOT DEMONSTRATED.


## 2026-12-12 trait-specific reference evidence follow-up

A separate literature pass identifies *Lactiplantibacillus plantarum* as a potentially better structural comparator than *Lactococcus lactis* for the approved mDAP/rod-shaped envelope traits, while *L. lactis* remains useful for the homolactic and FASII metabolic evidence. This is a trait-specific evidence recommendation only; no species is selected as the synthetic founder and no lipid ratio, PG thickness/quantity, carrier quantity or MReB scaffold parameter is approved. See `M1-TRAIT-SPECIFIC-STRUCTURAL-REFERENCE-EVIDENCE-AUDIT-2026-12-12.md`.


## 2026-12-12 cross-artifact correction — superseded PG demand

The trait-specific reference review found that the older BCC6 founder-demand matrix, BCC44 route-interface crosswalk and BCC4 source-to-function comparison still listed L-Lys³ plus an L-Asp→D-Asp/AslA bridge as first-profile PG demand. That conflicts with the later, user-approved BCC145 mDAP-at-MurE decision and the BCC182 succinylase-route identity closure. AUD-126 already labels the old chemotype record superseded; BCC182 explicitly states that D-Asp is not mDAP and the old bridge is superseded.

The three historical documents have now been annotated and their live PG rows corrected. The first M1 profile selects mDAP at MurE, with the DapD→DapC→DapE→DapF succinylase route defined at the identity/balance level. It does not select a D-Asp bridge, L-Lys stem position, D-Lac terminal residue, mDAP amidation, O-acetylation or crosslink architecture. Exact full PG chemistry and finite source/assembly execution remain open. This correction changes documentation alignment only; it does not add material quantities or biological routes.

The structural evidence review also found no direct *L. plantarum* failure-stress measurement for the selected M1 PG configuration, no M1-compatible membrane areal-mass measurement, and no direct *L. plantarum* total carrier pool. These remain unresolved rather than being filled with comparator values. The approximately 100,000 free Und-P literature figure is not a substitute for a total UndP/UndPP carrier allocation.
