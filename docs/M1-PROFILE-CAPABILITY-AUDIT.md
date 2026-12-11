# M1 Profile and Capability Coverage Audit

**Audit date:** 2026-12-11  
**Audited branch:** `implementation/step-0-foundation`  
**Purpose:** Determine whether the current engine can define a canonical, execution-ready M1 founder profile without inventing machinery or misusing existing abstractions.

## Result

**The canonical M1 profile cannot yet be constructed honestly.** The blocker is not simply that a profile factory is missing. The production code currently has no canonical M1 capability definitions, and the capability-definition type is transport-specific: it records accepted substrate identities plus a versioned transport response-law reference. That is not an adequate representation of enzyme catalysis, biosynthesis, energy metabolism, information expression, repair, or maintenance coordination.

There is a second, independent gap: the existing peptidoglycan and energy pathway transformations are not bound to exact capability definitions. Their transformation constructors currently pass an empty required-capability list. The pathway chemistry therefore exists as balanced, profile-scoped transformation definitions, but it is not yet executable through machinery-backed capability requirements.

Do not add twelve placeholder capability records, reuse transport-law references for enzymes, or mark the profile complete based only on the presence of twelve machinery-class labels.

## What the code already provides

| Existing component | What it genuinely provides | What it does not establish |
|---|---|---|
| `ProfileDefinition` / `ProfileCatalog` (`profile.rs`) | Versioned profiles; exact capability and transformation resolution; required capability and machinery-class declarations; transformation-to-capability closure validation | A production M1 profile, real capability implementations, or biological readiness |
| `CapabilityRealizerDefinition` (`capability.rs`) | Profile-scoped machinery class, accepted-substrate evidence, and a versioned transport response-law reference | A general enzyme/reaction/repair/information-processing model |
| `TransformationDefinition` (`transformation.rs`) | Exact input/output ports, accounting locations, ATP specification, kinetics category, and required capability references | A physical enzyme or machinery realization unless exact capability requirements are attached |
| `pg_pathway.rs` | Profile-scoped Glm, DAP common-spine, Dap succinylase, glucokinase and oxPPP transformation definitions; selected intermediate dependencies | Enzyme abundance, capability instances, calibrated kinetics, stock availability, or actual flux |
| `m1_catalog.rs` | A caller-versioned material identity catalog composed from existing chemistry plus explicitly coarse-grained founder materials | A canonical profile or finite material stock |
| `M1BaselineRequirements` (`founder.rs`) | The twelve coarse M1 machinery classes that founder readiness expects | The twelve machinery implementations themselves |

## The twelve required M1 machinery classes

The exact readiness list in `M1BaselineRequirements::REQUIRED_MACHINERY` is:

1. FM01 — Boundary passive exchange
2. FM02 — Glucose acquisition
3. FM03 — Homolactic carbon / ATP
4. FM04 — Lactate disposition
5. FM05 — Defined-source acquisition
6. FM06 — Constituent processing
7. FM07 — Amino-acid supply
8. FM08 — Peptidoglycan lifecycle
9. FM09 — Membrane-lipid renewal
10. FM10 — Nucleotide / cofactor supply
11. FM11 — Information-expression machinery renewal
12. FM13 — Maintenance coordination

FM12 ion/pH/osmotic homeostasis exists in the broader machinery enum but is not in this particular twelve-class M1 founder readiness list. Do not silently substitute it for one of the required classes.

At present, there are **no production-created `CapabilityRealizerDefinition` values** in the audited core source. The constructor occurrences are in test fixtures. The sole concrete example, `capability:d1-passive-glucose` / `capability:d1-glucose-acquisition`, is test scaffolding, not a production M1 capability catalog.

## Existing pathway-to-machinery disconnect

The helper `pg_pathway.rs::definition` calls `TransformationDefinition::new(..., Vec::new(), ...)`, so the four Glm reactions, the DAP common-spine reactions, the Dap succinylase reactions, and the shared helper-built pathway reactions currently carry no required capability IDs.

The pathway definitions include, among others:

- `mvs.pg.glms_udp_glcnac_precursor`
- `mvs.pg.glmm_glucosamine_phosphate_mutase`
- `mvs.pg.glmu_acetyltransferase`
- `mvs.pg.glmu_uridyltransferase`
- `mvs.pg.dapd_succinyl_transfer`
- `mvs.pg.dapc_succinyl_dap_aminotransfer`
- `mvs.pg.dape_n-succinyl-dap_desuccinylase`
- `mvs.pg.dapf_ll_to_meso_dap_epimerization`
- `mvs.pg.asd_aspartate_semialdehyde_dehydrogenase`
- `mvs.pg.dapa_dipicolinate_synthase`
- `mvs.pg.dapb_htpa_reductase`

The profile catalog already has the right closure mechanism: a required transformation may name exact capability ID/version pairs, and catalog validation checks that each is both defined and required by the profile. The missing work is to create biologically meaningful capability definitions and attach those exact references to the relevant transformations.

The glucose/oxPPP builder also contains explicit reaction definitions, but it does not by itself create an uptake transporter or prove finite glucose/NADP(H) availability. The code comments already distinguish these concerns.

## Machinery coverage disposition

This is a source-level coverage assessment, not a claim that every named class has zero related code. Some underlying chemistry or state domains exist, but none currently closes the full path from a typed machinery definition, through a functional founder realizer, to a transformation/runtime effect.

| Required class | Existing relevant foundation | Remaining closure |
|---|---|---|
| FM01 Boundary passive exchange | Transport-oriented capability data model; test-only passive-glucose example | Production transport capability, realizer, substrate/domain evidence and execution path |
| FM02 Glucose acquisition | Glucokinase and oxPPP chemistry; material identity | Uptake mechanism, finite source stock, capability-to-transformation binding and runtime execution |
| FM03 Homolactic carbon / ATP | ATP reserve and transformation accounting foundations | Actual fermentation route, machinery definition, balanced pathway and executable capability binding |
| FM04 Lactate disposition | Material/transaction abstractions | Lactate production/disposition route and machinery-backed execution |
| FM05 Defined-source acquisition | M1 world has an L-aspartate field | Profile-compatible uptake mechanism and response law valid for the M1 environmental domain; uptake is not enabled |
| FM06 Constituent processing | DAP common-spine and succinylase transformation chemistry | Enzyme capability definitions for each required step and exact transformation bindings |
| FM07 Amino-acid supply | GlmS consumes glutamine; DapC consumes glutamate; material identities exist | Amino-acid acquisition/supply machinery, finite stocks, and capability/runtime bindings |
| FM08 Peptidoglycan lifecycle | PG precursor chemistry, structural PG owner and coarse carrier pool | Mur pathway completion, lipid I/II/carrier cycle, polymerization/incorporation, turnover and repair |
| FM09 Membrane-lipid renewal | Coarse PE/PG/cardiolipin structural allocations | Lipid synthesis/acquisition pathway, membrane insertion/renewal and executable machinery |
| FM10 Nucleotide / cofactor supply | ATP/NADPH accounting and selected cofactor identities; oxPPP chemistry | Full nucleotide/cofactor regeneration/supply routes and machinery-linked execution |
| FM11 Information-expression machinery renewal | Genome/information state and profile binding | Transcription/translation, expression-to-realizer construction, protein turnover and renewal |
| FM13 Maintenance coordination | Founder condition and structural damage state foundations | A real coordination/control mechanism linking damage, repair, resource demand and functional recovery |

## Correct next engineering sequence

1. **Generalize the capability contract.** Separate generic machinery identity/realizer requirements from mechanism-specific execution contracts. Transport response laws should remain appropriate for transport; enzyme catalysis and other machinery must use their own typed, versioned mechanism definitions.
2. **Define the minimum execution-ready capability model for M1.** It must bind a capability to the correct machinery class, exact host structure, mechanism, required material identities/cofactors, evidence/provenance, and an executable response/operation contract. Avoid adding unused abstractions.
3. **Bind transformations to exact capabilities.** Replace empty required-capability lists only when the matching capability definitions exist. Preserve exact ID/version closure already enforced by `ProfileCatalog`.
4. **Compose a canonical M1 profile factory** from verified capabilities, transformations, dependencies, structure declarations, MreB binding, and material catalog version. The factory must fail closed if any required class or route is incomplete.
5. **Construct real founder instances** with the exact capability instances and physical realizers, then validate substrate/cofactor availability and provenance.
6. **Run the founder in the approved M1 environment** and connect the same authoritative engine state to the renderer.

## Acceptance guardrails

- A machinery-class declaration is not an implementation.
- A balanced transformation is not proof of an enzyme, flux, or available substrate.
- A material catalog entry is not finite stock.
- A test fixture is not a production capability.
- A transport response-law reference must not be used to disguise a missing enzyme or repair model.
- No capability should be called execution-ready until its exact mechanism, accepted inputs, operating domain, evidence, and runtime effect are defined and validated.
- The strict founder initializer should continue to reject incomplete profiles rather than silently supplying defaults.

## Follow-up implementation: typed catalytic capability foundation

After the audit, the first mechanism-specific capability type has been added without changing or weakening the existing transport contract.

- `CatalyticCapabilityDefinition` is a separate profile-scoped type from `CapabilityRealizerDefinition`.
- It carries exact capability ID/version, machinery class, and evidence-backed references to one or more exact transformation ID/versions.
- Empty resolved reaction sets, duplicate references, zero versions, and profile-scope mismatches are rejected.
- `ProfileDefinition` can register and resolve catalytic capabilities independently of transport capabilities.
- The existing required-capability catalog closure now recognizes either kind and still checks the exact machinery class is declared.
- A catalytic capability reference must resolve to an exact profile transformation, and that transformation must reciprocally require the same capability ID/version. This prevents a decorative, disconnected enzyme label from passing profile validation.
- Founder profile validation recognizes catalytic capability definitions, checks their exact transformation references, and verifies every reaction input/output material identity exists in the run-pinned material catalog.

Tests cover exact catalytic reaction references, empty-set rejection, and profile machinery-class closure. CI passed on commit `fd501012fefb00326a385fed12232edf67a8573b`: Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

## Follow-up implementation: Glm and mDAP enzyme bindings

The existing selected peptidoglycan precursor pathways are now connected to named catalytic capability definitions.

- Added eleven profile-scoped enzyme capabilities: GlmS, GlmM, bifunctional GlmU, LysC, Asd, DapA, DapB, DapD, DapC, DapE and DapF.
- The twelve corresponding transformation definitions now require their exact capability ID/version.
- The GlmU capability references both its acetyltransferase and uridyltransferase reactions.
- Added `with_m1_pg_precursor_pathways`, which composes the four Glm reactions and eight-step mDAP precursor chain, all eleven catalytic capabilities, twelve exact transformation requirements, and twelve material handoffs.
- The smaller Glm, DAP succinylase, and full mDAP precursor profile builders also attach the corresponding enzyme capabilities.
- Profile closure checks are reciprocal: each catalytic capability must reference an exact transformation, and that transformation must require that exact capability ID/version. The profile catalog repeats this check at its final acceptance boundary.
- Founder material-reference validation checks every input and output material used by a catalytic capability's referenced reactions against the run-pinned material catalog.

Tests now assert the Glm, DAP succinylase, and complete twelve-reaction profile closures. CI passed on commit `205269ea156f6ab8e9657d7e0184d1e0a4e02c30`: Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

The enzyme assignment provenance distinguishes explicit Rhea-linked reactions from curated pathway assignments. This is a traceable pathway mapping, not independent experimental evidence for enzyme abundance or catalytic rates.

## Follow-up implementation: live engine and founder integration

The catalytic capability path is now connected beyond profile metadata:

- Added `CapabilityInstanceState::new_catalytic` so the founder can hold an organism-owned expression/host instance for a catalytic profile definition.
- The M1 strict initializer now counts both transport and catalytic definitions when checking whether every required machinery class has an exact capability definition.
- The shared transformation evaluator now resolves either capability type. For a catalytic definition it requires approved/derived exact reaction references and verifies that the current transformation ID/version is one of the reactions assigned to that capability.
- The evaluator then applies the same live-state gates used for transport capabilities: exact organism profile binding, capability instance, matching machinery class and host structure, positive expression, functional realizer, and intact/functional host structure.
- A dedicated integration test proves that a catalytic transformation is blocked as `RequiredCapabilityNotInstantiated` when its organism-owned capability instance is absent, and proceeds past that gate when the instance is present.

CI passed on commit `8523dd05c4337466ef4e15f510f7986c5a6f0840`: Rust formatting, Clippy, workspace tests, and GUI typecheck/build. The subsequent test-fixture host-selection cleanup is running separately.

### Remaining boundary

This is a typed reaction-to-machinery contract, **not yet an enzyme kinetic model or proof of runtime catalysis**. It does not assign catalytic rates, abundance, active-site occupancy, operating-domain calibration, or demonstrate flux. Existing Glm/DAP transformations still need their required capability IDs populated and real profile-scoped catalytic definitions attached. The canonical M1 profile and all twelve required machinery classes remain incomplete.

**Revised next step:** bind the existing Glm and DAP reaction definitions to exact named enzyme capability IDs, add provenance for those mappings, and validate the complete pathway/profile closure. Do not call the pathway execution-ready until runtime execution and evidence-bounded kinetics are also addressed.

**Audit conclusion:** The next implementation task is a small, explicit generalization of the capability contract, followed by the first real mechanism-specific capability and its transformation binding. Building a canonical profile before that would only package the current gaps.


## Superseding implementation status — 2026-12-11

The opening audit result above describes the pre-catalytic implementation state and is superseded by the follow-up implementation sections below and by [the comprehensive current-state audit](research/M1-CURRENT-STATE-AUDIT-2026-12-11.md).

Current verified status: eleven enzyme catalytic capabilities (GlmS, GlmM, GlmU, LysC, Asd, DapA, DapB, DapD, DapC, DapE, DapF) are mapped to twelve PG precursor transformations. Profile/catalog validation checks reciprocal exact ID/version bindings; the runtime checks organism-owned catalytic capability instance, expression, host and functional structure. The strict M1 seed initializer recognizes catalytic definitions. A typed kinetic-evidence contract is also implemented and CI-verified.

This does **not** complete the canonical M1 profile or the twelve required machinery classes. The enzyme map covers FM06 precursor processing, not every founder machinery class. Kinetic evidence remains metadata, not a rate evaluator; no catalytic flux is calculated. GlmM activation state, active enzyme abundance, evidence at the M1 operating conditions and the finite source/energy/cofactor budget remain open. M1 is not demonstrated.



## Canonical M1 profile assembly implementation — 2026-12-11

The former conclusion that a canonical profile factory should wait until catalytic capability support existed is superseded. That support is now implemented, and a fail-closed assembly factory has been added.

`crates/evosim-core/src/m1_profile.rs` exports `build_m1_founder_profile_catalog`. It composes:
- the three M1 founder structure declarations (membrane bilayer, PG sacculus shell, MreB-like cortical network);
- all twelve classes in `M1BaselineRequirements`;
- the curated FM06 PG precursor pathway (eleven enzyme capabilities and twelve transformations);
- caller-supplied exact-profile transport capability definitions for the other eleven machinery classes.

The factory requires approved/derived substrate and response-law evidence on every supplied non-FM06 capability and fails closed on missing classes. It does not invent transport laws, substrate identities or realizer definitions. Tests prove the missing-class failure and complete profile assembly using explicitly test-only fixtures.

**Remaining production work:** provide evidence-backed definitions for those eleven non-FM06 classes; instantiate all capability/realizer machinery on the founder; supply genome, finite T0 resources, ATP and provenance; and pass the run-level bootstrap assessment. This factory assembles the profile contract only. It does not demonstrate an initialized or viable founder.


### Capability-type correction

The profile factory input contract has been generalized to accept either transport or catalytic capability definitions for non-FM06 machinery classes, with exact caller-supplied transformation definitions and dependency handoffs for catalytic capabilities. This avoids the unsupported assumption that every non-FM06 class is a transport function. All supplied capability evidence must be execution-ready; the factory does not invent missing definitions or chemistry.



## Explicit correction after reuse audit — 2026-12-11

The original sections “Existing pathway-to-machinery disconnect” and “Machinery coverage disposition” above contain pre-implementation findings and must not be read as the current source state. The eleven FM06 catalytic definitions and twelve reciprocal Glm/mDAP precursor transformation bindings are now production code in `pg_pathway.rs`. The correct current distinction is:
- production catalytic capability definitions exist for the eleven FM06 enzyme activities;
- no production transport `CapabilityRealizerDefinition` values were found for the remaining required M1 classes; transport examples outside the PG catalytic factory are test fixtures;
- the D1→D2, D4 glutamate→D5 and D4 glutamine vertical slices are integration regressions using synthetic parameters, not production M1 realizer definitions or calibrated biological routes;
- FM06 precursor chemistry is not complete PG synthesis/assembly, and the kinetic evidence contract does not calculate flux.

The canonical profile factory added later still has an integration defect: it declares an MreB-like internal structure but omits the exact `MrebProfileBinding` required by `validate_founder_profile`. Its unit test proves profile schema assembly only; it does not yet prove strict founder validation. See [M1 existing machinery and pathway reuse audit](research/M1-EXISTING-MACHINERY-REUSE-AUDIT-2026-12-11.md) for the complete corrected class-by-class matrix and evidence boundaries.
