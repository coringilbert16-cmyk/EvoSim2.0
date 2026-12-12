# M1 founder T0 readiness audit — 2026-12-11

## Executive result

The real 721-patch M1 environment is now browser-rendered from the Rust engine and passes Node/WASM and Chromium smoke tests. The founder is still absent.

A strict T0 constructor already exists in `m1_founder_initializer.rs`. The older `M1-FOUNDER-MATERIAL-AND-ENVIRONMENT-AUDIT.md` statement that no initializer exists is stale. The constructor is real and reuses the current organism/material/structure owners, but there is not yet a production-ready input bundle that can pass it.

This audit identifies the blockers from the actual constructor and profile factory. It does not invent startup ATP, acquired stock, genome-carrier identity, or unsupported machinery evidence.

## 1. What the existing constructor really does

`initialize_m1_founder_t0` accepts one explicit `M1FounderT0Inputs` bundle and:

- requires exact run, profile, profile-version and organism IDs;
- consumes the caller's complete `OrganismSpatialState` and `OrganismMaterialState`;
- requires positive ATP reserve and positive finite acquired-material stock;
- requires intact heritable-information state and a Living condition;
- requires exact pinned profile and material catalogs;
- checks the profile declares the three required structures and architectures;
- checks all twelve M1 machinery classes are required and have a corresponding profile capability definition;
- builds the approved capsule geometry, finite membrane and PG structures, MreB-like internal assembly, and 150,000-equivalent PG carrier pool using the existing baseline builder;
- creates the machinery and information aggregates, binds the genome to the profile, creates the founder envelope, checks provenance against material ownership/catalog, and validates the exact founder profile.

The six coarse-grained structural quantities in `M1-FOUNDER-T0-STRUCTURAL-BASELINE.md` are already represented in `m1_founder_baseline.rs`: PE 12,566,370; membrane PG 3,351,032; cardiolipin 837,758; PG repeat units 2,010,619; MreB model allocation 8,000; and PG carrier 150,000. These are the accepted working baseline, with the documented limits. They are not the present blocker.

## 2. Blocking inputs not yet established

### A. Eleven non-FM06 profile capability definitions

`M1BaselineRequirements` requires twelve classes:

- FM01 boundary/passive exchange
- FM02 glucose acquisition
- FM03 homolactic carbon/ATP
- FM04 lactate disposition
- FM05 defined-source acquisition
- FM06 constituent processing
- FM07 amino-acid supply
- FM08 peptidoglycan lifecycle
- FM09 membrane-lipid renewal
- FM10 nucleotide/cofactor supply
- FM11 information-expression/machinery renewal
- FM13 maintenance coordination

FM06 is composed from the existing production PG precursor pathway (11 catalytic capabilities and 12 transformations). The canonical profile factory requires the caller to supply execution-ready transport and/or catalytic definitions for every other class. It rejects missing classes and unresolved evidence.

The only all-class non-FM06 helper currently shown in `m1_profile.rs` is inside tests and explicitly labels its evidence as “test fixture only”. It cannot be promoted into a production founder profile.

**Disposition:** this is a real profile-closure blocker. The next work must map each class to an existing production definition/operation where one exists, then implement only the missing evidence-backed definitions. Do not manufacture generic placeholder capabilities merely to satisfy the constructor.

### B. Positive startup ATP reserve

The strict initializer rejects zero or negative ATP. The M1 structural baseline deliberately does not set an ATP amount, concentration, reserve floor or bootstrap budget.

The reserve must be finite, have an exact quantity basis, be owned once by the organism ATP ledger, and be sufficient for the selected first enabled operations. No production T0 value or profile-specific bootstrap budget is currently pinned by the initializer inputs.

**Disposition:** open. Derive it from the selected first-operation chain and evidence-backed intracellular ATP concentration/reserve assumptions. Do not use an arbitrary epsilon just to pass the positivity check.

### C. Positive finite acquired-material stock

The strict initializer rejects an absent, unresolved or zero acquired-material inventory. BCC38 establishes the distinct owner and the T0 composite-stock concept. BCC109/BCC112 provide profile-time constituent seed-stock allocation contracts and sufficiency checks.

However, the canonical M1 profile factory currently does not supply a complete production target-demand declaration, and no selected exact acquired-stock material identity, composition, finite amount or source evidence has been assembled into a founder input bundle.

The acquired inventory must remain separate from R1–R10, structure-owned membrane/PG material, the PG carrier, and environmental patch stock. Its provenance must be `AbioticCompositeStock`; preassembled membrane, PG, MreB and PG carrier must be `BiologicalFounderSeed`.

**Disposition:** open. Select only the minimum composite stock required by declared founder targets and enabled bootstrap operations, then derive finite quantities and verify all constituent/route constraints. Do not use an untyped “biomass” bucket or duplicate structural material.

### D. Heritable-information carrier and genome reference

`HeritableInformationState` requires a nonempty set of exact material references. `OrganismInformationState` validates that those references resolve to positive R10-owned material. The current M1 catalog has the protein, PG, lipid-family, carrier and metabolic identities, but no explicit canonical nucleic-acid/R10 carrier material definition in the M1 catalog factory.

The current genome state is an opaque genome ID/version plus integrity and carrier references; it is not a sequence-level genome object. That abstraction can be sufficient only if the selected genome reference and carrier material are explicitly pinned and documented.

**Disposition:** open. Select the reference genome/version and define the exact R10 carrier material identity/quantity/provenance. Do not reuse the UndP PG carrier: it is a separate owner and performs a different function.

### E. Exact realizer and capability-instance set

A profile definition alone does not create organism machinery. The caller must supply the matching `FunctionalRealizerState` values and exact `CapabilityInstanceState` values, hosted on the actual structures, with conditions/dependencies consistent with the selected profile definitions.

**Disposition:** open after A. Reuse existing capability/realizer contracts; no parallel machinery registry.

### F. Publication/readiness and rendering

The initializer returns a `FounderSeedEnvelope`; it does not publish it. `assess_founder_batch_integrated` is a read-only preflight. It validates spatial occupancy and exact profile compatibility, but currently leaves founder source-provenance/profile compatibility and profile-requiredness/bootstrap feasibility domains unresolved. There is no demonstrated production path that turns a validated seed into an organism registered in the active world.

The browser currently renders the 721-patch environment and reports organism count, but does not yet draw organism footprint/body geometry/structures when an organism appears.

**Disposition:** open. Close the run-level evidence/readiness gates, publish through the existing authoritative runtime/occupancy owner, then extend the renderer to display the exact organism footprint and body/structure projection. Do not create a second frontend organism model.

## 3. Work order

1. **Capability reuse audit:** enumerate production definitions and existing operation contracts for FM01–FM05 and FM07–FM11/FM13. Separate “class exists” from “profile-ready definition”, “organism instance”, and “executable operation”.
2. **T0 carrier/genome identity:** select and pin a reference genome/version and its distinct R10 carrier material; add exact catalog identity only after the source/evidence is established.
3. **First-operation bootstrap derivation:** choose the minimal enabled first-operation chain, derive finite ATP reserve and acquired-stock targets from that chain and source evidence, and populate BCC109/BCC112 bindings.
4. **Strict input-bundle regression:** construct the first complete `M1FounderT0Inputs` from those exact definitions/values and test that it passes without test-only capabilities or synthetic arbitrary stock.
5. **Run-level assessment and publication:** close unresolved source/provenance/bootstrap gates and register the seed in the existing world/occupancy state.
6. **Renderer organism overlay:** render the published footprint/body geometry/structures from the same schema-v3 projection; add a Chromium assertion that one founder is visibly drawn.
7. **Acceptance run:** only then claim the visible founder milestone. M1 additionally requires the agreed resource acquisition, metabolism, damage and repair behaviors to run and reconcile.

## 4. Non-claims

- No founder has been initialized or published in the browser world.
- The opaque genome reference is not a sequence-level genome.
- The six structural baseline quantities do not close all intracellular resource pools.
- Positive ATP/acquired stock is a constructor prerequisite, not evidence of sufficient bootstrap energy or viable resource supply.
- A profile class definition is not proof that its machinery is expressed, functional or executable.
- The environment screenshot is not an M1 pass.

## 5. Code and evidence anchors

- `crates/evosim-core/src/m1_founder_initializer.rs`
- `crates/evosim-core/src/m1_founder_baseline.rs`
- `crates/evosim-core/src/m1_profile.rs`
- `crates/evosim-core/src/founder.rs`
- `crates/evosim-core/src/founder_profile.rs`
- `crates/evosim-core/src/m1_catalog.rs`
- `docs/M1-FOUNDER-T0-STRUCTURAL-BASELINE.md`
- `docs/research/BALANCED-CLOSURE-CYCLE-38-ACQUIRED-MATERIAL-INVENTORY-AND-FOUNDER-OWNERSHIP.md`
- `docs/research/BALANCED-CLOSURE-CYCLE-109-T0-SEED-STOCK-TARGET-ALLOCATIONS.md`
- `docs/research/BALANCED-CLOSURE-CYCLE-112-PROFILE-SEED-STOCK-QUANTITY-SUFFICIENCY.md`
- `docs/research/M1-BROWSER-RUST-WASM-BRIDGE-2026-12-11.md`


## 2026-12-12 correction — structural baseline conflict

The earlier statement that the 8,000 MReB allocation is an accepted working baseline is superseded. BCC206 explicitly approves only the approximately 17,000-molecule total cellular reference pool and leaves scaffold incorporation unresolved. The current `m1_founder_baseline.rs` nevertheless seeds 8,000 molecules into the MReB-like cortical structure. This is a code-level conflict that must be corrected before production founder initialization; do not derive scaffold mass or resistance from the 8,000 value.

The approved coarse MReB-like architecture remains part of the profile. The unresolved question is its positive scaffold material allocation and mechanical geometry. See the 2026-12-12 [project-intent cross-artifact audit](M1-PROJECT-INTENT-CROSS-ARTIFACT-AUDIT-2026-12-12.md).
