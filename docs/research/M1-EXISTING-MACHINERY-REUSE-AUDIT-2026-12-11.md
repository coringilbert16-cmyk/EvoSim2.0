# M1 Existing Machinery and Pathway Reuse Audit — 2026-12-11

**Audited branch:** `implementation/step-0-foundation`  
**Audited commit:** `3b83afaf484d6a82b77f610a93a153dfdeb640bd` (PR #119 head at audit start)  
**Scope:** existing Rust implementation, M1 profile/catalog/initializer, prior balanced-closure decisions, and the latest M1 capability/kinetics audits.  
**Conclusion:** substantial work is already reusable. The main gap is not eleven entirely missing systems; it is production-profile assembly, selected realizer evidence, founder instances/stock, and closing incomplete routes. Existing test fixtures must not be mistaken for production biology.

## 1. Executive findings

1. **FM06 is materially further along than the earlier matrix suggested.** Production code already defines eleven catalytic capability identities (GlmS, GlmM, bifunctional GlmU, LysC, Asd, DapA, DapB, DapD, DapC, DapE and DapF), binds them reciprocally to twelve exact PG precursor transformations, and composes the selected Glm + mDAP precursor chain. This is profile-scoped catalytic identity and transformation closure, not measured flux or full PG synthesis.
2. **The shared transaction engine and several vertical slices already work.** D1→D2 glucose uptake/fermentation and D4→D5 glutamate processing have end-to-end public SimulationState integration regressions. D4 glutamine acquisition also has a public integration regression. Their quantities, response laws, transporter/host values and ATP coefficients are synthetic test fixtures, not approved production M1 parameters.
3. **The material chemistry catalog is broader than the runnable pathway.** It already contains Glm, glucokinase, oxPPP, DAP common-spine/succinylase chemistry and Mg/PLP/Zn cofactor candidates, alongside coarse-grained founder structural materials. Catalog membership does not create inventory or executable capability.
4. **The founder structure and initialization infrastructure exists.** Capsule geometry, finite membrane/PG/MreB-like structural allocations, PG carrier, exact owner accounting, genome/profile binding, capability instances, provenance and strict profile validation are already represented. The production founder inputs and an accepted complete profile have not been supplied.
5. **The recent canonical profile factory has a specific integration defect:** it declares an MreB-like internal structure but does not attach the required exact-version `MrebProfileBinding`. `validate_founder_profile` rejects any profile declaring that architecture without the binding. The factory therefore cannot currently produce a profile that passes the existing founder validator without additional external assembly.
6. **The new profile factory is not a production capability catalog.** Its test demonstrates schema closure using test-only fabricated transport definitions for the eleven non-FM06 classes. No production `CapabilityRealizerDefinition` instances for those classes were found in the audited core source. The eleven PG catalytic definitions are real production code, but the other required classes still need evidence-backed definitions and founder instances.
7. **The existing M1 capability audit contains stale statements.** Its early pathway-disconnect and coverage table predate the eleven enzyme bindings. Its later superseding sections are more accurate, but the document needs an explicit correction so readers do not mistake the old matrix for current status.

## 2. Reusable implementation inventory

| Existing component | Established and reusable | Boundary that remains |
|---|---|---|
| `pg_pathway.rs` | Eleven catalytic capability definitions; twelve exact Glm/mDAP transformations; reciprocal capability-to-reaction bindings; exact material handoffs and pathway dependencies. | No active enzyme abundance, executable rate evaluator, measured flux, or full UDP-MurNAc-pentapeptide/lipid-carrier/sacculus route. |
| `capability.rs`, `profile.rs`, `founder_profile.rs` | Separate typed transport and catalytic definitions; exact profile/version binding; required capability closure; runtime instance/expression/host checks; reaction references checked against profile transformations and material catalog. | Production non-PG capability definitions and founder instances; complete physical operating domains; full pathway closure. |
| `catalytic_kinetics.rs` | Mechanism-aware evidence records for kcat, substrate Km, assay conditions, enzyme variant and exact capability/transformation versions. | Evidence contract only: no mechanism-specific rate/flux evaluator, no validated abundance, and no safe extrapolation to M1 conditions without evidence. |
| `pg_chemistry.rs`, `m1_catalog.rs` | Material identities for Glm, glucokinase, oxPPP, DAP common spine, meso-DAP, succinylase route and Mg/PLP/Zn candidates; coarse founder membrane/PG/carrier and MreB identities. | Complete D6 material set and exact species/recipes; source accessibility; finite owner inventories; cofactor regeneration. |
| `glucose_oxppp_nadph_transformations` | Four-step glucokinase → oxidative PPP reaction definitions, including NADPH production and exact intermediate handoffs. | Not a glucose transporter, not the homolactic D2 route, and not yet linked to production enzyme capabilities/kinetics or finite glucose/NADP(H) stocks. The current canonical M1 profile factory does not compose this helper. |
| D1 / `d1_integration_tests.rs` | Public atomic glucose transfer into R6 with exact environmental debit, organism credit and unchanged ATP; sequential D1→D2 regression. | The realizer, extent and quantities in the integration regression are synthetic; no production M1 passive-glucose transporter or calibrated flux law. |
| D2 / transformation runtime | Shared atomic material/product/ATP conversion and an integrated D1→D2 test using the approved abstract +2 ATP/glucose-equivalent boundary. | The test D2 definition is fixture-scoped. No production homolactic machinery/catalytic capability, complete co-input and product/pH disposition, rate law or capacity. |
| D3 | Generic organism-product-to-environment transaction primitives and conservation checks. | No selected lactate retention/export route, production transporter, destination chemistry or energetic coupling. |
| D4 / D5 | Generic source-to-acquired-material transfer; BCC137 glutamate→D-glutamate processing and BCC138 glutamine acquisition integration tests. GlnPQ-like Fm05 capability is exercised in fixtures. | Synthetic material/speciation, stock, ATP coefficients and response laws. No production source-specific M1 capability/catalog/finite environment closure. Orthophosphate and sulfur routes remain open; cysteine is deliberately not assumed. |
| Founder structural baseline | 2.0 × 0.8 µm capsule; PE/PG/CL coarse lipid-family counts; PG repeat-unit count; PG carrier pool; MreB reference identity and structural owner; PG regional material allocation. | MreB 8,000 scaffold allocation remains provisional; whole-cell abundance is not scaffold incorporation. Membrane/PG molecular detail remains coarse-grained. |
| Founder initializer | Strict typed T0 assembly from caller-supplied material/resource state, genome, realizer states, capability instances, condition and provenance; exact catalog/profile validation. | No production T0 input bundle or successful world-published founder. |
| Environment | 721-patch finite reference world and finite L-aspartate field at 2 nM background / 15 nM synthetic hotspots. | No compatible aspartate transporter. Glucose, glutamine/glutamate, phosphate and other needed stocks are not a complete production habitat. |
| Damage/repair | Mechanical bending assessment, PG regional material change, synthetic damage transaction, causal repair-demand discovery. | Production calibration and actual D6/D7/D8 repair path. |
| Transaction architecture | AUD-089 atomic commit/replay protection and shared transformation staging. | D8 is not the transaction engine. A biological D8 process coordinator and complete child-operation graph are still absent. |

## 3. Twelve-class M1 reuse map

The twelve classes are FM01–FM11 plus FM13. FM12 exists in the broader enum but is intentionally not part of `M1BaselineRequirements`.

| Required class | What is already established | Actual remaining gap |
|---|---|---|
| **FM01 — Boundary/passive exchange** | Membrane structure and material owner; passive water-exchange contract; D1 transfer boundary and transport type. | A production, profile-scoped passive glucose realizer with supported operating domain, permeability/capacity and founder instance. Water exchange does not prove glucose transport. |
| **FM02 — Glucose acquisition** | Glucose material identity, glucokinase chemistry, D1 atomic transfer and D1→D2 integration regression. | Production passive transporter, finite local glucose stock, physical gradient/extent law and M1 capability-to-D1 binding. |
| **FM03 — Homolactic carbon/ATP** | D2 shared conversion/ATP accounting and tested +2 abstract ATP/glucose-equivalent boundary. OxPPP chemistry supplies a separate NADPH route. | Production homolactic pathway/capability, full co-input and coproduct boundary, product handling, operating envelope and execution-ready machinery instance. OxPPP is not homolactic fermentation. |
| **FM04 — Lactate disposition** | Product inventory, generic export transaction primitives and D3 architecture. | Explicit retention or export decision, functional realizer, pH/product tolerance, destination chemistry and energetic coupling. |
| **FM05 — Defined-source acquisition** | Approved source strategy; D4 generic transaction; GlnPQ-like glutamine/glutamate fixture integrations. | Exact production source material IDs/speciation, stock, realizer/response law and ATP-per-extent evidence. Orthophosphate remains open; sulfur/cysteine route remains intentionally blocked. |
| **FM06 — Constituent processing** | Strongest coverage: 11 production catalytic capability definitions and 12 exact PG precursor transformations. Material identities and reciprocal runtime gates exist. | Kinetic evaluator/abundance and cofactor activation; additional D5 source processing; the precursor route still stops before complete UDP-MurNAc-pentapeptide and sacculus assembly. |
| **FM07 — Amino-acid supply** | Glutamine/glutamate source strategy and D4/D5 fixture path; PG pathway uses glutamine/glutamate/aspartate chemistry. Demand and ownership abstractions exist. | Demand-derived amino-acid set, exact finite source mix, internal biosynthesis closure, D/L stereochemistry coverage, ATP/cofactor and runtime capability binding. |
| **FM08 — PG lifecycle** | Membrane-associated PG structure owner; coarse repeat-unit and carrier state; Glm and mDAP precursor chemistry; regional PG material accounting and damage. | MurA/B/C/D/E/F, UDP-MurNAc-pentapeptide completion, lipid I/II, carrier loading/translocation/recycling, polymerization, crosslinking, hydrolase/remodeling, D7/D8 repair. |
| **FM09 — Membrane lipid renewal** | Coarse PE/PG/cardiolipin membrane composition and owner model. | Lipid precursor sourcing/synthesis, fatty-acid/headgroup route, insertion/assembly, turnover and post-T0 repair. |
| **FM10 — Nucleotide/cofactor supply** | ATP owner/reserve; NADPH and cofactor identities; Mg, PLP and Zn candidates; oxPPP reaction definitions. | Finite typed cofactor pools and regeneration/salvage routes; UTP/GTP/CTP, NAD(P)(H), acetyl-CoA, PEP, ACP and UndP/UndPP route-specific accounting. |
| **FM11 — Information expression/machinery renewal** | Genome/information aggregate, profile binding, capability expression state and host checks. | Aggregate transcription/RNA/translation/aminoacylation/maturation capability, expression-to-realizer mapping and at least one executable machinery-renewal route. |
| **FM13 — Maintenance coordination** | Mechanical damage proposal, committed PG damage fixture, repair-demand discovery, generic process/transaction foundations. | A real D8 ProcessDefinition/coordinator with target selection, child-operation graph, resource feasibility, recovery/repair and committed post-T0 state change. AUD-089 alone does not satisfy FM13. |

## 4. Specific defects and misleading interpretations to correct

### 4.1 MReB binding is missing from the new canonical profile factory

- `m1_profile.rs` declares `InternalAssembly / MreBLikeCorticalFilamentNetwork`.
- `founder_profile.rs::validate_founder_profile` requires `profile.mreb_profile_binding()` whenever that architecture is declared and rejects its absence.
- `m1_profile.rs::build_m1_founder_profile_catalog` does not call `with_mreb_profile_binding` and its input type has no binding field.
- Therefore the factory's current successful profile-assembly unit test does not prove the profile passes strict founder validation.
- Add the exact `MrebProfileBinding` as a required factory input and add a regression that runs `validate_founder_profile` / `initialize_m1_founder_t0` through this gate.
- This binding can carry unresolved scaffold-incorporation/filament geometry as evidence state; it must not be used to bless the provisional 8,000 molecule structural allocation or mechanical resistance.

### 4.2 The prior capability audit table is partly stale

The opening statement that there are no production catalytic capability definitions is wrong after the PG pathway implementation. Correct distinction:
- There are production **catalytic** capability definitions for the eleven FM06 enzyme activities.
- There are no production **transport** `CapabilityRealizerDefinition` values in the audited core source for the remaining M1 classes; those examples are test fixtures.
- The previous FM06 row saying enzyme definitions are missing is superseded.
- The FM02/FM03/FM05 and FM08–FM13 gaps remain materially accurate, with the additional D1/D2/D4/D5 fixture integrations noted above.

### 4.3 Do not confuse chemistry catalog coverage with pathway closure

The M1 material catalog includes glucose/Glm/oxPPP/DAP and candidate cofactors. That does not mean:
- a finite source stock exists in the environment or founder;
- a transporter or enzyme instance exists;
- a reaction has a calibrated rate or flux;
- a material is processable under the selected route;
- coproducts, cofactors and ATP are regenerated;
- a completed PG sacculus or membrane can be renewed.

### 4.4 Do not turn test fixtures into production M1 values

BCC123, BCC137 and BCC138 establish reusable transaction paths with synthetic source amounts, ATP coefficients, transporter response-law references and capability instances. Keep these regressions. Replace their fixture parameters only when evidence and the approved M1 environment support them. They are not production-profile capability catalogs.

## 5. Canonical profile factory review

The current `M1FounderProfileInputs` correctly accepts both transport and catalytic definitions rather than assuming all non-FM06 machinery is transport. It also accepts caller-supplied exact transformations and dependency handoffs.

However:
- It currently supplies the PG precursor pathway only. It does not compose the existing glucokinase/oxPPP NADPH route.
- The existing glucokinase/oxPPP definitions are not yet linked to production catalytic capability definitions, and the route is not the homolactic D2 pathway.
- It does not create production capability definitions for FM01–FM05 or FM07–FM13.
- It does not attach the required MReB profile binding.
- Its tests use test-only placeholder transport definitions for every non-FM06 class. They validate closure mechanics, not the biological correctness of those assignments.
- The factory's requirement that each non-FM06 class has at least one capability definition is only a schema gate; the factory cannot decide whether the selected mechanism is a valid realizer for that class.

Keep the factory fail-closed, but correct its MReB integration and make its test explicitly validate the resulting profile through the founder-profile validator. Do not add placeholder production capability values.

## 6. Recommended next steps — reuse before new implementation

1. **Repair the profile-factory integration first.** Add exact MReB binding input; test the canonical catalog against `validate_founder_profile` and the strict initializer's profile gate. Keep scaffold geometry/fraction unresolved and block mechanical readiness until evidence resolves it.
2. **Build a source-backed capability/realizer manifest.** For each of the twelve required classes, record the exact existing definition, transformation IDs, test fixture vs production status, owner, source evidence, unresolved inputs and required founder instance. Do not create a new subsystem.
3. **Reuse the existing vertical slices.** Retain D1→D2, D4 glutamate→D5 and D4 glutamine tests as transaction regressions. Move only evidence-backed definitions and material/energy inputs into the production profile; do not copy their synthetic values.
4. **Close the shortest existing chemistry route.** Reconcile GlmM activation, DapB cofactor choice, active enzyme abundance and assay-condition mismatch before adding rate evaluation. Add the oxPPP enzyme mappings only if the NADPH branch is explicitly selected and fully evidenced.
5. **Close source and stock against the already-approved source strategy.** Start with exact glutamine/glutamate and orthophosphate identities/uptake evidence; keep cysteine blocked until its route is supported. Derive other amino-acid sources from actual demand, not a hardcoded list.
6. **Finish PG route using existing chemistry/material owners.** Add only missing Mur precursor, lipid-carrier and assembly transitions, reusing current PG material ownership, regional allocation, transformation staging and transaction engine.
7. **Then close membrane renewal, expression renewal and D8.** These are genuine biological route gaps, not renderer or catalog naming tasks.
8. **Only then instantiate the complete T0 founder and run it in the finite world.** Use the existing initializer and publish through the actual world/runtime; renderer projection v2 should display the same authoritative snapshot.

## 7. Acceptance boundary

This audit does not claim a production M1 founder, calibrated metabolic flux, complete nutrient environment, sustained viability, or a visible engine-backed run. The key distinction is:

- **Already implemented:** substantial typed architecture, structural baseline, PG catalytic identity/precursor route, material identities, generic atomic transaction execution, and synthetic vertical-slice regressions.
- **Still missing:** selected production realizer definitions/instances and finite inputs for most machinery classes; full PG/membrane/expression maintenance routes; production founder bootstrap and renderer bridge.

**M1 remains NOT DEMONSTRATED.**


## 8. Follow-up correction — MReB factory binding implemented

Commit `82867d3ca16d95dfda5ced428007b46a52f359a8` updates `m1_profile.rs`:

- `M1FounderProfileInputs` now carries an optional exact `MrebProfileBinding`; the factory returns `MissingMrebProfileBinding` when absent.
- The factory attaches the supplied binding through `with_mreb_profile_binding`, which checks exact profile ID/version.
- The assembly test supplies the existing slow-growth E. coli K-12 reference and asserts the total-pool reference remains separate from unresolved scaffold fraction and filament geometry.
- No structural molecule count, scaffold fraction, filament geometry, or mechanical resistance is inferred by this change.

This closes the missing-binding defect in the factory. It does **not** yet prove a complete founder passes `validate_founder_profile` or `initialize_m1_founder_t0`; that requires a real genome, structures, capability instances/realizers and material catalog. CI status for this commit is pending/unreported at the time of this note.
