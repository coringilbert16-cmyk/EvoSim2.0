# M1 founder production capability reuse audit — 2026-12-11

## Scope and decision

This audit follows the strict founder initializer and canonical profile factory at PR #119 head `c9bd7bb1ea537c37ff67b079d1146cd81ede7778`.

The correct next step is to reuse the existing runtime and transaction machinery, but not to mistake test fixtures, material identities, source-matching helpers, or metadata contracts for production biological capabilities.

**Result:** the repository has useful reusable execution infrastructure and several domain-specific contracts. It does not yet contain a production-ready set of non-FM06 M1 capability definitions that can close the founder profile. No placeholder capabilities should be added just to satisfy the profile factory.

## Evidence classification

| Existing component | What is genuinely present | What it does not establish |
|---|---|---|
| D1 glucose acquisition in `lib.rs` runtime API | A specialized acquisition commit path validates the run-pinned profile, capability, material and transformation definitions, then stages and atomically commits the shared transformation. | A production M1 glucose capability definition, accepted response law, production transformation definition, transporter instance or calibrated uptake rate. |
| `d1_integration_tests.rs` | End-to-end public `SimulationState` tests compose constructors and exercise the real atomic commit boundary. | Production biological evidence: fixture provenance explicitly identifies the examples as test-only. |
| Shared transformation/transaction engine | Reusable owner-aware material transfer, evaluation, candidate staging and atomic commit infrastructure. | Any particular biological route, enzyme abundance, kinetic law, or source stock. |
| `d4_source.rs` | Exact-material aqueous source matching, finite-stock cap and acquisition authorization. Concentration-to-moles conversion is explicit and requires supplied concentration and phase volume. | Uptake capability, free fraction/activity, transporter compatibility, energy coupling, or an inventory debit/credit by itself. |
| `d3.rs` | A fail-closed proton-coupled lactate-export contract and snapshot-bound gradient/reserve accounting. | A selected transporter identity, proton:lactate ratio, gradient value, response law or actual D3 flux unless the profile supplies execution-ready evidence. |
| `m1_catalog.rs` | Exact material identities for glucose, ATP, amino-acid/PG precursor chemistry, cofactors and several coarse-grained structural tokens. | Finite stock, accessibility, transporter capability, route activity, or a complete PG lifecycle catalog. |
| `pg_pathway.rs` / FM06 | Eleven catalytic capability identities and twelve balanced precursor transformations assembled into the profile. | Full UDP-MurNAc-pentapeptide production, lipid I/II, polymerization, crosslinking, remodeling, calibrated flux or repair. |
| `catalytic_kinetics.rs` | Evidence structures for turnover, substrate affinity, mechanism and assay conditions. | An executable mechanism-specific rate evaluator; the module explicitly says it does not calculate flux. |
| `execution.rs` | Process and attempt lifecycle records, including D8 maintenance modes. | Scheduling, state mutation, biological process plans or successful operation commits. |

## Machinery-class disposition

The canonical profile requires FM01–FM11 and FM13. FM06 is supplied by the curated PG precursor pathway. The remaining classes must be supplied as execution-ready transport and/or catalytic definitions.

| Class | Reusable code/evidence found | Production closure status | Exact remaining gap |
|---|---|---|---|
| FM01 Boundary/passive exchange | Shared transfer/transaction machinery; D1 acquisition adapter | **Open** | Profile-pinned membrane permeability/selectivity response law and accepted substrate set; no complete M1 FM01 definition. |
| FM02 Glucose acquisition | D1 specialized atomic acquisition path; D1 test exercises it | **Partial infrastructure only** | Production capability definition, response-law evidence, transformation in the pinned profile, realizer and instance. The integration test's definition/provenance is not production evidence. |
| FM03 Homolactic carbon/ATP | Glucose material identity, glucokinase chemistry and shared transformation evaluator | **Open** | A complete homolactic route with balanced pyruvate-to-lactate chemistry, ATP yield, cofactors, transformations, capability definitions and evidence-backed kinetics. Existing oxPPP is not this ATP-generating route. |
| FM04 Lactate disposition | D3 proton-coupled export contract and gradient-energy reserve | **Open** | Exact transporter, proton:lactate stoichiometry, favourable gradient evidence, response law, compatible materials and an executable/committed export path. |
| FM05 Defined-source acquisition | D4 finite aqueous source matching and existing acquisition/transaction contracts; D4/D5 integration coverage | **Partial infrastructure only** | Production source-specific transporter definitions and profile-pinned capability/response laws, with finite source inventory and atomic acquisition bindings. Test fixtures do not close it. |
| FM06 Constituent processing | Curated PG precursor pathway | **Partial production definition** | The precursor portion exists; complete cell-wall synthesis/lifecycle and calibrated runtime flux remain absent. |
| FM07 Amino-acid supply | DAP/common-spine chemistry and source identities; D4 source matching | **Open** | A complete production route from defined sources to required amino-acid pools, with source/transport, catalytic definitions, cofactors, kinetics and instances. |
| FM08 PG lifecycle | PG precursor transformations, structural PG inventory and regional repair machinery | **Open** | Full precursor-to-polymer route, lipid carrier cycle, polymerization/crosslinking, remodeling, damage recognition and executable repair closure. |
| FM09 Membrane-lipid renewal | PE/PG/cardiolipin family identities and finite membrane structural baseline | **Open** | Production synthesis/acquisition and turnover route definitions, capability instances, precursor/cofactor requirements and flux evidence. |
| FM10 Nucleotide/cofactor supply | ATP/ADP, NAD(P), phosphate and cofactor material identities | **Open** | Production source and synthesis/recycling pathways, transport, catalytic capabilities, pool targets and executable bindings. |
| FM11 Information expression/machinery renewal | Genome/profile identity binding and process-execution metadata | **Open** | Actual information-expression machinery, transcription/translation and component renewal routes, capability instances, material/cofactor demands and execution. |
| FM13 Maintenance coordination | D8 maintenance mode and process/attempt metadata | **Open** | A genome/profile-derived maintenance plan and executable coordination/trigger logic that commits real material/energy/structure changes. |

## What should be built next

### 1. Close the D1/FM02 vertical slice using production evidence

This is the best first implementation target because the runtime already has a specialized D1 commit boundary. The next code change should not recreate acquisition or transaction logic. It should add the exact M1 production capability and transformation definitions only after their substrate and response-law evidence is pinned, then construct a realizer/instance and test a finite environmental glucose debit against organism R6 credit through the existing atomic path.

The existing D1 integration fixture is a regression template for the runtime boundary, not a source of production parameter values.

### 2. Treat D2/FM03 as a separate biochemical decision

Do not relabel the existing glucokinase or oxPPP chemistry as homolactic fermentation. The M1 ATP-producing route must be explicitly balanced and must identify its ATP/ADP, phosphate, redox/cofactor and product accounting. Its reaction extent must be bounded by finite substrate, enzyme evidence and the applicable energy/material owners.

### 3. Reuse D4/D5 for FM05/FM07

Keep the current aqueous stock matching and atomic transfer owners. Add source-specific production definitions and finite stock evidence. The D4 helper is a read-only match/authorization gate; it must be followed by the existing atomic debit/credit transaction. Do not create a second source inventory.

### 4. Keep D3 closed until its evidence is real

The proton-coupled export contract correctly refuses to infer transporter identity, stoichiometry, gradient or kinetics. Do not fill these fields with generic values to make lactate disappear. D3 needs an exact selected route and profile/snapshot-scoped evidence.

## Founder blockers unchanged

This capability audit does not resolve:
- positive, evidence-derived startup ATP and a viable first-operation energy budget;
- exact finite acquired-stock identity/composition/amount and source provenance;
- a reference genome/version and distinct R10 nucleic-acid carrier material;
- exact realizer and capability-instance set for the selected profile;
- source-provenance/bootstrap assessment and publication into the active world;
- rendering the published founder footprint/body/structures from the authoritative projection.

The structural baseline is not the present blocker. The profile/capability closure and T0 resource/information inputs are.

## Guardrails

- A material catalog entry is an identity, not stock or a pathway.
- A class declaration is not an execution-ready capability.
- A capability definition is not an expressed/functional organism instance.
- A transformation definition is not proof of available substrate, rate, flux or successful commit.
- A test fixture is not production biological evidence.
- A successful clock step is not a biological process.
- M1 remains **NOT DEMONSTRATED** until the founder is initialized, published, visible in the renderer, and the agreed biological operations execute and reconcile.


## D1 implementation trace — follow-up audit

The D1 path was traced directly through `SimulationState::commit_d1_acquisition` in `crates/evosim-core/src/lib.rs` and the public regression fixture in `d1_integration_tests.rs`.

### What the production runtime already guarantees

The commit method is not a generic inventory shortcut. Before it publishes a change, it checks:

1. The proposal profile matches the active run profile and exact profile version is retained.
2. The capability definition is present in that profile at the requested version.
3. The proposed material is present in the run's exact material catalog/version.
4. The capability is evidence-complete, belongs to FM02, explicitly accepts the proposed substrate, and its response-law ID/version matches the proposal.
5. The operation uses the canonical transformation `mvs.glucose.selective_passive_uptake@v1`.
6. That transformation is retained in the profile and requires the exact capability instance/definition binding.
7. The evaluated proposal and resulting transaction pass the shared staging and atomic commit coordinator.

The commit path also explicitly rejects unapproved phase-volume effects instead of silently inferring a volume change from molar uptake.

### What the regression test does—and does not—prove

The integration fixture enters the public `SimulationState` boundary and therefore gives valuable coverage of real owner accounting and atomic publication. However, its capability provenance is labelled `BCC74 integration fixture`, and the test's accepted substrate, response law, and transformation are fixture constructions. They are not an approved production FM02 parameter set.

### Revised implementation decision

**Do not write a new D1 engine.** The next implementation should be a narrowly scoped production profile/catalog composition and validation test around the existing D1 commit path. It can only be enabled after the following are pinned with evidence:

- The actual M1 glucose-acquisition mechanism represented by the canonical *selective passive uptake* transformation (including which membrane boundary/porin step is abstracted and what is not represented).
- The accepted glucose material identity/version and its extracellular phase/accessibility assumptions.
- A profile-scoped, execution-ready response law and its supported domain. No numerical uptake rate or permeability is to be inferred from the test fixture.
- The production transformation definition and capability-to-realizer/instance bindings.
- A finite, provenance-backed glucose stock in the environment, followed by a debit/credit conservation test against the founder.

The current code path's name and transaction success must not be interpreted as proof that the chosen biological transport mechanism or rate is experimentally established. Until those evidence items are supplied, D1 is **runtime-supported but not production-configured**.

### Immediate next work item

Resolve the biological meaning and evidence basis of `mvs.glucose.selective_passive_uptake@v1` before filling its production response law. In particular, determine whether the intended abstraction is outer-membrane porin passage plus inner-membrane facilitated transport, passive permeability, or a deliberately coarse-grained combined boundary. These are materially different models and should not be conflated.


## Biological mechanism check — glucose entry in E. coli K-12

A literature check resolves the main modeling ambiguity in the immediate D1 work item:

- Glucose crosses the Gram-negative outer membrane through porins into the periplasm by passive diffusion.
- Cytoplasmic entry is a separate inner-membrane process. Under ordinary glucose-using E. coli conditions, the major route is the PEP-dependent phosphotransferase system (PTS), especially PtsG; glucose is phosphorylated during import to glucose-6-phosphate.
- The PTS phosphorelay transfers phosphate from PEP through EI, HPr and EII components; PEP is converted to pyruvate. Therefore, cytoplasmic glucose acquisition is energy-coupled group translocation, not selective passive diffusion across the complete cell envelope.
- Alternative routes (including Mgl ABC transport and GalP) exist under particular conditions and deliver unphosphorylated glucose, which then requires glucokinase and ATP. They must not be silently substituted for the primary PTS route.

Evidence reviewed:
- Deutscher et al., *Improvement of Escherichia coli production strains by modification of the phosphoenolpyruvate:sugar phosphotransferase system* (review; PMC1156936): https://pmc.ncbi.nlm.nih.gov/articles/PMC1156936/
- *Glucose Transport in Escherichia coli: From Basics to Transport Engineering* (2023 review; PMC10305011): https://pmc.ncbi.nlm.nih.gov/articles/PMC10305011/
- *Glucose Transport in Escherichia coli Mutant Strains with Defects in Sugar Transport Systems* (primary study; PMC3486086): https://pmc.ncbi.nlm.nih.gov/articles/PMC3486086/

### Modeling consequence

The current canonical D1 name `mvs.glucose.selective_passive_uptake@v1` is not an adequate representation of complete extracellular-to-cytosolic glucose uptake for the E. coli K-12 founder. It may be retained only as a separately scoped outer-membrane/periplasmic porin step if the state model explicitly represents that compartment and the step's material ownership. It must not credit cytosolic glucose by itself.

For the primary K-12 route, D1 must be split or replaced by an explicit, balanced PTS group-translocation operation:
- extracellular glucose → periplasmic glucose (porin diffusion; only if periplasm is modeled);
- periplasmic glucose + PEP → cytosolic glucose-6-phosphate + pyruvate, with the EI/HPr/EII phosphotransfer machinery represented as the required capability/realizer set.

This also changes the D2 starting substrate: the main route supplies glucose-6-phosphate, not free cytosolic glucose. The model must therefore not bolt a glucose-to-ATP glycolysis route onto an incorrect D1 output.

No numerical uptake kinetics, PTS protein abundances, or founder pool sizes are adopted from review-level values in this audit. Those require exact strain/condition evidence and model-scope decisions.

**Decision:** pause production D1 parameterization. First resolve the founder's intended strain/condition and whether the periplasm is an explicit compartment. Then model the PTS route through existing transformation and atomic commit machinery. This is a correction to the earlier proposed “passive glucose uptake” vertical slice, not a reason to build a second transaction engine.


## Compartment support check

The current compartment model is topology-only. `CompartmentState` can describe nested regions separated by a referenced structure, but its module documentation explicitly states that it does not create material inventories, transport permissions, or energetic effects. Organism free-substrate state currently exposes an internal-cytosol substrate compartment; there is no production periplasmic inventory/phase owner or periplasm-to-cytosol transport accounting in this path.

Therefore the immediate D1 design should not assume that merely adding a periplasm node makes the porin/PTS route executable. There are two valid modeling scopes to choose between:

1. **Coarse-grained envelope boundary:** represent outer-membrane porin passage as an explicitly documented boundary abstraction and model the PTS operation as the actual environmental-to-cytosolic group-translocation transaction, with PEP consumption and glucose-6-phosphate/pyruvate outputs. The abstraction must clearly state that the periplasm is not separately inventoried.
2. **Explicit periplasm:** extend the existing ownership/inventory/transaction model so periplasmic glucose is a real owner/location, then model passive porin entry and PTS inner-membrane group translocation as separate operations. This is more detailed and requires a deliberate extension of material ownership and rendering, not just topology metadata.

The current architecture supports representing compartment relationships but does not yet implement option 2's material accounting. No periplasm inventory or new compartment transaction layer has been added.


## 2026-12-12 correction — D1 mechanism

**Supersedes the preceding “Biological mechanism check — glucose entry in E. coli K-12” recommendation.** That section incorrectly treated E. coli K-12 as the M1 organism blueprint and recommended PTS. This conflicts with the approved M1 reference profile and D1 contract.

The approved M1 organism is a synthetic monoderm, lactic-acid-bacterium-like heterotroph, not an E. coli reconstruction (AUD-117/AUD-119). D1 remains selective passive/facilitated whole-glucose transfer down an inward free-glucose activity gradient, with no conversion and zero direct ATP effect (BCC55/BCC57/BCC76). PTS, proton-coupled uptake or gradient-building transport are not approved substitutes.

Glf from *Zymomonas mobilis* is a mechanism/calibration precedent only (BCC56), not an adopted transporter or organism. The exact M1 passive realizer traits and response law remain unresolved. D2 remains a separate aggregate homolactic transformation. Do not alter either approved boundary without explicit user approval.

The audit's earlier finding that the current D1 commit path requires run-pinned definitions and that its fixture parameters are not production values remains valid.
