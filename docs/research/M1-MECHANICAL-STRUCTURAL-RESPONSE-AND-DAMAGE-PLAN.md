# M1 — Mechanical structural response and damage plan

**Status:** User-approved architectural direction; physical calibration and implementation remain open.  
**Date:** 2026-12-11  
**Governing decisions:** `EVO-STRUCT-001`, `EVO-MAT-001`, `EVO-TRANS-001`, `EVO-EVOL-001`, `EVO-ENER-001`, `EVO-SPAT-001`.  
**Related work:** [Issue #94 — authoritative body/envelope geometry and localized wall state](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/94); [Issue #88 — finite M1 sources and D6 budget](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/88); [Issue #67 — engine-backed renderer](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/67); [PR #95 — regional PG material/condition effects](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/95).

This plan records the approved direction from the 2026-12-11 project conversation. The developmental board remains the scientific decision authority; its governing Structures card must receive the matching board update before this conversation-approved extension is treated as fully cross-artifact synchronized.

## 1. Approved design

The cell wall and the internal structural material are two distinct load-bearing structural systems. Each has its own:

- constituent materials and composition;
- supporting geometry and spatial organization;
- mechanical properties of its constituents;
- derived effective mechanical resistance;
- response to an applied mechanical disturbance;
- heritable construction/organization traits through which mutation can change its resulting mechanical behavior.

The two systems must not share one organism-wide resistance value. The same environmental disturbance may damage one system while leaving the other intact, or affect them to different degrees.

Mechanical resistance is derived from the actual constituent properties, composition, geometry and organization. It is not an independently maintained health or strength statistic. Existing integrity/function classifications may remain as categorical descriptions, but must not become contradictory independent sources of truth.

This is an extension of the existing Materials, Structures, Reactions, Energy and Information foundations. It is not a new physics engine, damage subsystem, chemistry subsystem or parallel accounting ledger.

## 2. What the code currently provides

Audited against the current M1 integration work through PR #115 and the reusable engine foundation. The following distinguishes implemented primitives from an end-to-end M1 demonstration.

- **Mechanical calculation (mechanics.rs):** a discrete TransverseBendingEvent; structure/region-specific stress from applied bending moment, explicit load share and section modulus; tension/compression-aware failure assessment against a matching material failure mode; and a proportional excess-stress-to-material-deficit proposal using a profile evidence/calibration pair. The requested deficit is bounded by the available exact material quantity. This module computes a proposal and does not mutate or publish organism state.
- **Profile inputs (profile.rs):** versioned declarations exist for constituent failure-strength selection, bending section geometry, per-structure load share and proportional damage yield. They require provenance, physical context, derivation and assumptions. No production M1 numerical strength, section modulus, load share or damage-yield calibration has been approved.
- **Structure ownership (organism.rs):** StructureState owns composition and condition. PG-only StructureRegionMaterialAllocation partitions incorporated PG material across declared surface regions and validates exact conservation against parent composition. apply_regional_material_change returns a validated replacement structure and updates regional and parent composition together. It is not a second inventory.
- **Typed operation effects (transformation.rs):** TransformationRegionalStructureEffect expresses the exact structure/region/material/version/quantity, insert/remove direction and expected/next integrity/function. It is attached to the ordinary TransformationProposal; corresponding material ports must identify the same assembled-structure owner and quantity.
- **Runtime staging (runtime/transformation_effects.rs):** the generic transformation staging path verifies regional effects against their consumed/inserted assembled-structure ports, groups effects by structure/region, applies material changes and one condition transition to an isolated candidate, and rejects inconsistent or mixed effects.
- **Atomic publication (lib.rs, runtime.rs, transaction.rs):** SimulationState::commit_transformation validates the exact run-pinned profile/material definitions, proposal and execution context, commit scopes and state-change evidence, then calls the existing candidate/AUD-089 publication path. Regional structure effects are retained in transaction evidence and checked against the proposal. This is reusable for damage and repair; no parallel transaction engine is needed.
- **Repair-demand discovery (regional_repair.rs):** RegionalRepairDemand::discover scans committed regional transaction effects and returns exact material ID/version/quantity deficits attributed to causal damage operations since the latest repair. It is demand discovery only: no precursor synthesis, PG assembly, incorporation, or D8 scheduling occurs here.
- **Geometry and architecture:** OrganismBodyGeometry owns profile-version-pinned capsule geometry and named surface regions; the 2D footprint is a separate environmental projection. StructureArchitecture and profile structure declarations identify coarse architecture families. They do not yet supply metric PG wall geometry or metric internal scaffold placement/topology.
- **MReB profile evidence:** the exact-profile binding and slow-growth total-pool reference are evidence/identity inputs. The scaffold-incorporated fraction and metric filament geometry remain unresolved; total cellular abundance is not a scaffold inventory.
- **Still missing:** a production M1 founder initializer; an adapter/orchestrator that turns the mechanical deficit proposal into the ordinary typed transformation proposal and committed operation; evidence-backed production values and independently derived effective resistance for PG and scaffold; executable D6/D7/D8 repair; and an engine-backed renderer/snapshot/event bridge.

**Reuse rule:** extend these contracts and their ordinary transaction path. Do not add a second geometry model, structural inventory, damage ledger, regional material ledger, commit coordinator or repair-demand store.
## 3. Physical model boundary

### 3.1 Separate material properties from structure resistance

A constituent material definition may provide intrinsic mechanical properties with exact units, conditions, provenance and version. The structural instance combines those properties with its actual composition, geometry and organization to derive an effective resistance.

The first executable M1 damage mode should use one explicitly selected stress/failure mode. Load and resistance must be expressed in compatible units (for example, Pa for a declared tensile or shear mode). Do not compare unlike modes or silently convert between them.

For the minimum threshold model:

`overload = max(0, applied_stress - effective_failure_stress)`

The previously approved proportional-overload principle remains the conceptual damage relation. Its coefficient and conversion into a physical material deficit require a declared dimensional basis and calibration. The overload value is not itself a material quantity and must never be debited directly as mass, amount or count.

Elastic modulus, failure strain, fracture toughness, viscoelasticity and full stress tensors are not automatic requirements. Add one only if the selected M1 disturbance or response law cannot be represented correctly without it. A simple, justified aggregate model is preferred over molecular simulation or finite-element analysis.

### 3.2 Structural inputs

For each of the two structural systems, identify only the inputs required by the selected failure mode:

1. exact constituent material IDs/versions and incorporated quantities or composition fractions;
2. constituent mechanical strength data appropriate to the selected load mode;
3. load-bearing geometry (such as effective thickness/cross-section or an equivalent supported geometric representation);
4. spatial arrangement, orientation, connectivity/continuity and load path at a coarse aggregate level;
5. profile/environment conditions needed to interpret the mechanical data.

Do not assume that averaging constituent strengths is valid. The effective calculation must account for whether constituents act in series, in parallel, as a connected composite, or through another evidence-supported coarse organization.

For the wall, use the existing capsule and bounded PG surface regions as the spatial reference. The founder's initial PG structural specification and derived resistance are uniform across its declared PG regions; no regional specialization is introduced for M1. Damage may subsequently create localized regional differences. Wall thickness, coverage/areal density, cross-link organization and PG material strength remain unresolved. Body surface area alone does not determine any of them.

For the internal structural system, first establish whether the existing `InternalAssembly` is the intended M1 representation and what it physically supports. Define only the geometry and organization needed for that function and the selected disturbance. Do not assume a bacterial cytoskeleton, specific protein network or named organism mechanism without profile evidence.

### 3.3 Internal scaffold and renderer contract

The approved M1 internal structural function is a **coarse intracellular structural scaffold** that supports internal organization and distributes mechanical loads. This names its mechanical job, not its molecular identity. Do not assume a particular cytoskeleton, protein network, filament composition or topology without evidence and a matching material-catalog/profile contract.

The scaffold must be represented as physical, spatially located structure in the organism model, not merely as a scalar strength value or an unlocated material inventory. Its minimum representation must eventually identify:

1. its spatial extent/location within the cell interior, bounded by the existing cell-body geometry;
2. its coarse load-bearing geometry/topology and connectivity sufficient to support the selected mechanical load path;
3. the constituent materials and their organization;
4. the relationship between that organization and the independently derived scaffold resistance.

Do not prematurely select a mesh, filament network, rods, shell or other specific geometry. Choose the coarsest evidence-supported representation that can express internal support and load distribution for the selected M1 failure mode. The internal scaffold is distinct from the cytoplasmic membrane and external PG sacculus; it must not silently become a second wall or an unowned generic cytoplasm material pool.

**Renderer coupling is a first-class contract, not a renderer-owned simulation model.** The engine/profile must own the scaffold's spatial geometry, structure identity, constituents/organization, derived resistance inputs/results and committed damage/condition state. The renderer consumes those authoritative values to depict the internal structure in the cell's physical space and show its shape/organization and any committed changes. It must not invent scaffold geometry, infer mechanical strength from pixels, or maintain an independent structural state. The same principle applies to the wall: wall geometry and localized state must be engine-backed, with the renderer displaying committed state.

This is compatible with the existing 3D organism body geometry and 2D environmental patch projection. The scaffold's physical location is internal organism geometry; it does not create 3D patch occupancy, footprint collision, aqueous displacement or a general 3D environmental mechanics model. A 2D cutaway or other renderer view may be used to expose the interior, but the view is a projection of the same authoritative structure rather than a separate model.

The renderer should be developed against the structure contract early enough to expose missing geometry/organization fields, not deferred until after the mechanics model is complete. Its acceptance tests must verify that rendered geometry, structure identity, localized condition and resistance readouts reconcile with committed engine state and survive clone/snapshot/restore and deterministic replay.

### 3.4 Mutation boundary

The two derived resistance values must be independently changeable through heritable structural traits. Candidate trait classes include constituent selection/relative production, geometry, arrangement, connectivity and assembly behavior.

Material catalog definitions remain exact-versioned physical data; do not mutate catalog records in place. A mutation changes genome/profile-governed traits and the resulting expressed structure. If a later design allows heritable changes to intrinsic constituent material properties, that requires an explicit versioned trait/variant contract.

M1 does not require mutation or reproduction execution. It requires the two structural systems to be represented in a way that does not prevent future independent mutation. D9 and evolutionary execution remain later lifecycle work.

## 4. Mechanical disturbance and damage contract

An environmental disturbance supplies a declared mechanical load; the organism's two structural systems independently supply their derived resistance.

The first M1 event should be a controlled, discrete and deterministic disturbance, with only the fields needed by the selected model: load magnitude/mode, affected spatial region, and duration or direction only if the chosen response law requires them. Do not add fluid dynamics, turbulence simulation, general collision detection, contact physics or continuous environmental stress fields.

For each affected structural system:

1. resolve the structure and affected region against authoritative organism state;
2. derive its current effective resistance from its committed constituent/geometry/organization state;
3. compare compatible load and resistance values;
4. produce no structural effect when load does not exceed resistance;
5. when it does, derive a bounded damage effect using the approved overload relationship and calibrated mapping;
6. translate that effect into an exact, finite, structure-owned constituent-material deficit;
7. commit the material removal and resulting structural condition through the existing atomic transformation/transaction boundary.

The regional PG allocation remains authoritative for PG material. Transaction records are evidence of committed effects, not a second material ledger. Do not add a parallel damage or integrity ledger.

Integrity/function categories must be derived or validated against the underlying material and organization state. A region may lose function without losing all its material; material loss and functional impairment must not be equated automatically.

## 5. Repair and D6–D8 integration

The first repair demonstration remains one localized region of the founder's mDAP-containing PG sacculus.

- The repair trigger remains the existing condition contract: the target region is both `Damaged` and `Impaired`.
- Repair demand comes from the exact material deficit recorded by the causally committed damage operation.
- D8 coordinates the repair process; D6 supplies required precursors and D7 performs structural incorporation.
- Existing child transformations remain independently atomic. Earlier committed child operations remain committed if a later child defers or fails.
- Repair consumes finite, owned materials and any supported energy/cofactor inputs. No free healing, reset-to-intact, hidden replenishment or parallel repair inventory.
- Internal structural repair is required in M1 only if the approved founder function/viability contract makes it necessary. Do not invent an additional repair pathway merely to mirror PG repair.

The mechanical work is therefore dependent on, and must not bypass, the D6 finite-input closure (Issue #88), D7 structure assembly and D8 maintenance coordination.

## 6. Explicit implementation sequence

### Gate 0 — Reconcile existing work before adding mechanics

- [x] PR #95 regional PG effects and transaction-derived demand discovery reconciled against integration and merged on 2026-12-11 as `03513340bef35efaaf83a7f02b1c06b1130f63eb`; post-merge CI run #48793605805 is running.
- [ ] Complete the remaining Issue #94 geometry/aggregate/snapshot acceptance. Do not reimplement the existing capsule geometry or 2D footprint projection.
- [ ] Audit the actual M1 founder profile/initializer to determine whether an `InternalAssembly` is instantiated, its intended function, constituents and owner. Record absence or unresolved state honestly.

### Gate 1 — Close the structural specification

- [ ] Define the wall and internal structural system separately, including exact constituent identities and composition status.
- [ ] Identify the minimum geometry and organization needed for each structure's selected load-bearing function.
- [ ] Select one M1 mechanical load/failure mode and matching stress/resistance units.
- [ ] Identify evidence and provenance for constituent strength properties and environmental/profile conditions.
- [ ] Define the coarse composite-strength calculation and its assumptions/limits.
- [ ] Record wall thickness/coverage, internal-structure geometry and any other unsupported values as unresolved until evidence and explicit approval exist. Do not substitute fixtures or comparator estimates as biology.

### Gate 2 — Implement derived resistance

- [ ] Add the minimum versioned physical-property representation to existing material/structure contracts; avoid duplicate ownership.
- [ ] Derive wall and internal-structure resistance independently from their constituent and geometry/organization state.
- [ ] Validate units, positivity/physical validity, exact material versions, profile pins and provenance.
- [ ] Ensure changes to either structure's composition/geometry/organization change only its own derived resistance unless an explicit shared dependency exists.
- [ ] Test that no independent mutable resistance/health number can drift away from its underlying state.

### Gate 3 — Implement one controlled disturbance

- [ ] Add a narrow environmental mechanical-event representation for the selected load mode.
- [ ] Evaluate wall and internal structure independently against the same event.
- [ ] Test below-threshold no-op, threshold boundary, above-threshold response, unaffected structure, spatial localization and repeatability.
- [ ] Convert overload into a calibrated, bounded constituent-material deficit; do not infer a quantity from stress without an approved mapping.
- [ ] Commit regional PG material removal and condition transition atomically through existing transformation/transaction infrastructure.
- [ ] Reject stale state, wrong structure/region/material version, invalid quantity and late failure without partial mutation.

### Gate 4 — Connect existing repair

- [ ] Verify the committed PG damage transaction is discovered as repair demand, while later repair insertions are not misclassified as damage.
- [ ] Derive exact repair demand from the recorded deficit and run the existing D6→D7 child operations through D8.
- [ ] Test sufficient finite resources, insufficient resources, deferred child operation, later-child failure, stale state and conservation.
- [ ] Confirm repair restores the target region's required material and function through committed operations, not a categorical reset.

### Gate 5 — M1 qualification and renderer proof

- [ ] Founder initializes both structural systems with independently derivable resistance and explicit profile provenance.
- [ ] The internal scaffold has engine-owned spatial geometry/organization; the renderer visibly depicts that same structure and its committed state without frontend-invented geometry.
- [ ] A controlled disturbance demonstrates different responses from the two systems; at least one test damages a localized PG region to exercise the first repair path.
- [ ] The internal structure's response is tested independently (it may remain intact under the PG-damaging event).
- [ ] The PG damage is quantitatively accounted and repaired from finite resources.
- [ ] The founder remains viable over the required finite horizon with sustained essential-function maintenance.
- [ ] The engine-backed renderer (Issue #67) displays committed geometry, affected structure/region, damage and repair state from Rust state/events only.
- [ ] Snapshot/restore and deterministic replay preserve both structural systems, derived resistance inputs, localized state and transaction evidence.

## 7. M1 qualification boundary

Mechanical structure representation becomes an M1 qualification requirement: both the cell wall and internal structural material must have distinct, independently derived mechanical resistance based on their own constituents and supporting geometry/organization. The controlled M1 disturbance must demonstrate a differential response and a localized PG damage-and-repair cycle.

M1 does **not** require:
- mutation or reproduction execution;
- population-scale evolution or adaptive resistance;
- multiple environmental damage mechanisms;
- general fluid/solid mechanics, finite-element analysis or molecular-level structural simulation;
- wall turnover or component replacement beyond the selected repair demonstration;
- internal-structure repair unless the founder's approved essential-function contract requires it.

M1 remains **NOT DEMONSTRATED** until all existing biological, finite-resource, renderer and finite-horizon viability gates pass. Passing the mechanical-damage test alone is not M1 completion.

## 8. Non-negotiable scope and accounting constraints

- Reuse the existing Transformation Engine, AUD-089 atomic commit, organism structure ownership, versioned material catalog, profile-pinned geometry, and regional PG allocation.
- Do not create a generic health score, duplicate material ledger, standalone damage engine, or separate mechanics simulator.
- Do not infer wall thickness, density, areal mass, cross-link density, internal geometry, strength, damage coefficient, material-loss conversion, maintenance interval or repair quantity from body geometry or generic bacterial averages.
- Do not treat a mechanical event as a chemical circumstance or assign materials intrinsic labels such as beneficial/harmful.
- Preserve the 721-patch, one-layer M1 world, 100 µm depth and 1.0 nL per-patch aqueous volume; no aqueous displacement calculation and no footprint collision rule.
- Renderer remains a consumer of committed Rust state, never an independent source of structural behavior.
- Any expansion beyond the minimum selected M1 failure mode requires a demonstrated M1 dependency and explicit scope approval.


## 9. Gate 0 audit checkpoint — 2026-12-11

**Integration baseline:** `implementation/step-0-foundation` at `74c0f6569b1cd283b7154d8dba73b679e8ae334b`.

### Founder/internal-structure finding

The current code does **not** instantiate a defined `InternalAssembly` in an M1 founder:

- `StructureKind::InternalAssembly` exists only as a generic structure-kind option. It does not define an internal material, a physical structure, a function, geometry, organization or mechanical properties.
- `M1BaselineRequirements::REQUIRED_STRUCTURES` in `crates/evosim-core/src/founder.rs` requires exactly one `CytoplasmicMembrane` and one `PeptidoglycanSacculus`. It does not require `InternalAssembly`.
- The M1 founder gate checks the presence/condition of those two structures and the PG carrier; it has no internal-assembly requirement or validation.
- `ProfileDefinition` in `crates/evosim-core/src/profile.rs` declares capabilities, machinery, transformations, aggregate effects and target-demand routes. It has no structural-assembly declaration for the founder.
- `founder.rs` defines a seed envelope and non-publishing assessment/validation path. The inspected M1 code does not provide a production founder initializer that constructs a profile-defined internal assembly. Test-only partial-founder fixtures are not production profile evidence.
- `StructureState` can hold generic composition and categorical condition, but its contract explicitly omits geometry and mechanical calibration. Its regional material allocation is PG-specific.

**Conclusion:** The internal structural system is an approved architectural requirement but is currently absent as a defined M1 founder structure. Its function, constituent identities/quantities, ownership, geometry and organization are not established by the current production profile contract. Do not add a generic `InternalAssembly` instance with invented composition or assign it a biological role by default.

### PR and geometry reconciliation

- Integration head is `74c0f6569b1cd283b7154d8dba73b679e8ae334b`; it is eight commits ahead of the common base `c35e2134500aa2cf4b300a5b50794369113bdddc`. Those six integration-only changes are documentation updates, not changes to the PG transaction code.
- PR #95 was subsequently refreshed against integration and merged as `03513340bef35efaaf83a7f02b1c06b1130f63eb` after exact-diff review and successful pre-merge CI.
- PR #93 remains open/draft/unmerged. After the PR #95 merge, its branch is 5 commits ahead and 14 behind integration; its four changed paths are documentation only, so it remains a separate documentation integration task. No source/profile or founder implementation is introduced by that PR.
- Issue #94 remains open for its remaining acceptance work. Existing profile-pinned capsule geometry and 2D footprint projection are present; neither establishes wall geometry or internal structural geometry.

### Gate 0 disposition

- [x] Audit current M1 founder requirements and the generic structure model.
- [x] Determine whether M1 currently instantiates `InternalAssembly`: **no**.
- [x] Establish whether a production founder initializer/profile declares its function and constituents: **no such declaration/initializer is present in the inspected M1 code**.
- [x] Reconcile and review PR #95 against integration; merged after exact-diff review and passing pre-merge CI (2026-12-11).
- [ ] Complete remaining Issue #94 acceptance.
- [ ] Obtain an explicit, evidence-supported definition of the internal structure's essential function before choosing its constituents, geometry or failure mode.

### Next decision gate

Before Gate 1 can close, the internal structure must have a defined *job*. The minimum useful question is whether it is intended to provide (a) internal support/shape stabilization, (b) mechanical load distribution or coupling to the wall, or (c) another explicitly named essential function. Do not conflate this with the cytoplasmic membrane, the PG sacculus, generic cytoplasm, or R8 structural-carbohydrate resource accounting. Once the function is selected, audit evidence and existing material identities for the narrowest defensible coarse representation. No numeric resistance or material property is approved by this checkpoint.


## 10. Approved internal scaffold function and renderer coupling — 2026-12-11

**User-approved function:** the M1 internal structural system is a coarse intracellular structural scaffold that supports internal organization and distributes mechanical loads. This approves its functional role only; it does not approve specific constituents, a named cytoskeleton, a particular mesh/filament topology, dimensions or mechanical values.

**Renderer decision:** physical structure and renderer representation must be designed together. The engine/profile owns the internal scaffold's spatial geometry, organization, constituent composition, resistance derivation and committed state. The renderer consumes and depicts that state; it may provide an interior/cutaway view but may not invent geometry or become a second structural simulation. The same engine-to-renderer ownership rule applies to the PG wall and its localized state.

The internal scaffold is located in the organism's physical interior, not in environmental patch space. This does not change the 2D patch projection, permit new collision rules, add aqueous displacement or require a general 3D mechanics engine. The minimum spatial representation should be selected only after identifying the coarse load path needed by the chosen M1 failure mode. Renderer contract tests should reconcile displayed geometry/state with committed engine data and verify clone/snapshot/restore and deterministic replay.

**Implementation consequence:** bring the renderer contract forward into the structure-specification and derived-resistance work. Do not postpone visualization until the end; use renderer requirements to expose missing physical geometry/organization fields early.

## 11. PR #95 integration checkpoint — 2026-12-11

PR #95 was refreshed against the current integration branch, exact changed-file scope reviewed, and merged by squash as `03513340bef35efaaf83a7f02b1c06b1130f63eb`.

- Scope merged: typed regional structure material/condition effects, transaction-boundary matching, preservation of authoritative regional material allocations, aggregate geometry preservation on structure rebuild, and transaction-derived regional PG repair-demand discovery.
- No mechanical resistance model, internal scaffold mechanics, disturbance operation, D6/D7 repair orchestration or production damage quantity was added.
- The refreshed branch was 0 commits behind integration and changed only the nine intended Rust source/test paths.
- CI on refreshed PR head `669926d2a3bf81694b9d9703b6eaab3520b43226` passed (run #48793412306: Rust engine and GUI typecheck/build).
- Post-merge CI on integration commit `03513340bef35efaaf83a7f02b1c06b1130f63eb` was triggered as run #48793605805; its final result is tracked separately.

PR #93 remains separate. Its five ahead commits affect documentation only, and it is now 14 commits behind integration following the PR #95 merge. Refresh/review it separately; do not mix source-profile documentation into the regional PG transaction implementation.


## 12. PR #93 integration checkpoint — 2026-12-11

PR #93 was refreshed against integration and merged separately as `552ebbbbf2c110dc3ff0ef59108cf77d16d00bb4`. Its four intended documentation paths were reviewed: the decision register, development roadmap, BCC205 finite-input checkpoint, and M1 synthetic-lake T0 environmental profile. The profile document was updated to reflect PR #95's completed regional transaction foundation and the approved internal-scaffold/renderer contract. No production environmental field, concentration, founder pool, reaction yield or D6 execution was introduced.

Refreshed PR CI passed (run #48794488434, Rust engine and GUI typecheck/build). Post-merge integration CI passed (run #48794653886). PR #93 and PR #95 are both closed/merged. M1 remains NOT DEMONSTRATED.


## 13. Gate 1 renderer/material/structure audit — 2026-12-11

The current integration code establishes useful foundations, but it does not yet provide the physical mechanical or renderer contracts required by this plan.

### Existing material catalog

`crates/evosim-core/src/material.rs` already has:
- immutable, exact-versioned `MaterialDefinition` records;
- chemical composition metadata, including optional heterogeneous composition;
- a separate exact-versioned `MaterialDensityProperty` with density basis, phase, reference temperature/pressure, source and uncertainty;
- catalog validation that density properties and heterogeneous constituents resolve to exact material ID/version pairs.

It does **not** currently define constituent elastic modulus, failure stress/strength, failure strain, toughness, anisotropy, or any other mechanical property. Do not overload density or chemical composition as mechanical strength. The existing density-property model is a useful precedent for versioned sourced physical properties, not a strength model to copy without selecting the required mechanics.

### Existing structure/profile contracts

- `StructureKind` includes `InternalAssembly`, but `StructureState` still owns only composition, aggregate integrity/function, surface-region conditions and (for PG) regional material allocations. It has no spatial geometry, topology/connectivity, mechanical property or derived resistance.
- `OrganismBodyGeometry` is a profile-versioned analytic capsule with normalized surface-region coordinates. It describes the organism body, not wall thickness/coverage or interior scaffold geometry.
- `ProfileDefinition` currently declares capabilities, machinery classes, transformations/dependencies, aggregate effects and target-demand routes/seed-stock bindings. It does not declare physical structural assemblies, constituent organization, structure geometry or mechanical traits.
- `FounderProfile` validates exact profile/capability/machinery/material references, but does not validate the presence or physical definition of an internal scaffold.
- PR #95 now provides atomic regional PG material/condition transactions and causal repair-demand discovery; it does not supply wall thickness, spatial damage geometry or mechanical calibration.

### Actual renderer status

The biological renderer is not implemented yet. `web/src/App.tsx` labels itself an engine skeleton, displays an empty-world placeholder and uses `PreviewClient`; `web/src/simulation/types.ts` exposes only schema version, engine version, run ID, seed and tick. The preview adapter advances a synthetic tick and is explicitly not a Rust engine bridge. `control-center/renderer.js` is a local development/control-center process UI, not the organism renderer.

Therefore the physical depiction is visually tractable, but not currently a small isolated renderer task. The substantial dependency is the authoritative engine-side physical representation and a versioned Rust-to-renderer snapshot/event bridge. Build the two together: engine data defines structure identity, spatial extent, geometry/topology, composition/organization, derived resistance and committed condition/damage; the renderer displays those fields without inventing biological state.

### Gate 1 consequences

1. Extend the existing organism-owned structure/profile contract rather than creating a parallel renderer-only or generic physics object.
2. Keep body geometry, external PG wall geometry, and internal scaffold geometry as distinct but explicitly related physical representations.
3. Choose the coarsest spatial representation that can express the selected M1 load path and show visible changes. Do not commit to a mesh or filament topology before the load-bearing function and evidence require it.
4. Extend the renderer-facing snapshot/event schema only after the engine structure schema is agreed; preserve versioning, deterministic replay and snapshot/restore.
5. Add renderer contract acceptance now, but do not pretend the current preview is an M1 visualization.

No mechanical material values, wall thickness, scaffold dimensions or numerical geometry have been selected by this audit.


## 14. Evidence review — internal scaffold candidate (2026-12-11)

The strongest directly relevant candidate found so far for a rod-shaped prokaryotic founder is an **MreB-like actin-homolog cortical filament system**. This remains a candidate for owner approval, not an approved constituent identity or a claim that the M1 organism has already been assigned a particular species/protein.

### Supporting evidence

- Wang et al. (2010, PNAS; DOI: 10.1073/pnas.0911517107) used optical trapping on live *E. coli* and found that disrupting MreB reduced cell bending stiffness by about 30% on average; their model attributes a substantial fraction of whole-cell bending rigidity to MreB mechanically coupled to the PG wall. This is direct evidence that an intracellular bacterial filament system can contribute independently to cell mechanical integrity. [PubMed](https://pubmed.ncbi.nlm.nih.gov/20439764/) · [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC2889055/).
- Esue et al. (2006, Journal of Bacteriology; DOI: 10.1128/JB.188.3.968-976.2006) measured MreB filament networks in vitro and found stiff, bundled/gel-like assemblies with mechanical properties capable of contributing to bacterial mechanics. Their paper explicitly notes that the exact in-vivo mechanism of direct versus PG-mediated support was then unresolved. [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC1347329/).
- Jiang et al. (2011, Biophysical Journal; DOI: 10.1016/j.bpj.2011.06.005) model MreB as a dynamic helical bundle beneath the inner membrane, mechanically coupled to and reinforcing the PG wall. This supports a coarse coupled-composite interpretation, but its estimated geometric/mechanical parameters are model-specific and must not be copied as M1 values. [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC3136767/).
- The PG sacculus is itself a flexible, load-bearing network rather than a perfectly rigid shell; it withstands turgor while allowing reversible expansion. [Doyle & Marquis, 1994](https://pubmed.ncbi.nlm.nih.gov/8162443/) · [Höltje et al., 2008 review](https://academic.oup.com/femsre/article/32/2/149/2683904).

### What this supports—and what it does not

This evidence supports a distinct internal cortical filament system that contributes to whole-cell stiffness and is mechanically coupled to the PG wall. It also supports keeping wall and scaffold as two independently represented structures whose mechanical contributions can be evaluated separately and then coupled through an explicit load path.

It does **not** yet supply a transferable M1 failure stress, ultimate strength, fracture threshold, modulus for the expressed network, filament count, bundle diameter, exact helical pitch, protein concentration, or a validated stress-to-material-deficit mapping. The 30% whole-cell bending-stiffness change is not a failure-stress value and must not be converted into one.

### Leading renderer geometry candidate

For a rod/capsule-shaped founder, the renderer candidate is a membrane-proximal, discontinuous cortical network of short filament segments or patches, generally biased toward circumferential orientation, distinct from the external PG sacculus. Do not depict a continuous cell-spanning helix as established fact: early long-helix observations were challenged by later cryo-electron tomography and functional-label studies, while filament length and arrangement still vary across species and conditions. Show only topology actually represented in engine state. Do not fill the cytoplasm with decorative filaments or a dense molecular mesh. Segment count, lengths, angular distribution, end-cap coverage and dimensions remain unresolved.

### Alternatives and scope

- Crescentin-like intermediate filaments are specialized for curved/helical morphologies such as *Caulobacter crescentus*; they are not the leading candidate for the approved straight capsule geometry.
- FtsZ is primarily a division-ring system and would introduce a division-specific structure outside the current non-dividing M1 maintenance target.
- A generic MreB-like coarse scaffold is therefore the leading candidate for the approved function, but its exact inclusion and expressed structure remain subject to user approval and profile-specific evidence.

**Next decision:** whether to use an MreB-like cortical filament scaffold as the M1 implementation candidate, while retaining the generic scaffold abstraction in the engine architecture so future organisms can express different internal structures. No numerical mechanical parameters are approved by this evidence review.


## 15. MreB-like architecture approval and first engine implementation — 2026-12-11

The owner approved the MreB-like cortical filament network as the concrete M1 internal-scaffold implementation candidate, while retaining the generic `InternalAssembly` structure kind for future organisms.

The first implementation adds:
- `StructureArchitecture` to the engine-owned organism model, with compatible coarse forms for the cytoplasmic membrane bilayer, PG sacculus shell, and MreB-like cortical filament network.
- A separate optional architecture field on `StructureState`; material composition remains a distinct owner/accounting concern.
- Exact-profile-version `ProfileStructureDeclaration` records and validation against the founder's actual structure instances.
- M1 founder requirements for exactly one membrane, PG sacculus and internal assembly, with the expected architecture for each. The MreB-like internal assembly must have resolved, positive composition before the M1 structural readiness gate can pass.
- Tests for compatible/incompatible architecture assignment and duplicate/incompatible profile declarations.

The MreB-like architecture is a coarse spatial/topological contract: membrane-proximal cortical filament network. It is not a species-specific MreB protein assertion and does not set filament count, pitch, diameter, concentration, mass, or mechanical properties. The internal assembly's composition remains unresolved until a profile-specific constituent material identity/version and quantity are established. This is intentional; no placeholder protein material or invented amount is introduced.

The architecture values are now owned by Rust structure state and profile declarations, so a future renderer can display the same engine-selected form. The renderer bridge and actual biological visualization are not implemented by this change. It must consume committed engine state and derive its drawing from the declared architecture plus profile-pinned body geometry; it must not invent biological geometry or state.

### Remaining gates

1. Add the approved M1 architecture declarations to the actual M1 profile/founder construction path when that production initializer exists. The audit found no production M1 founder initializer to modify yet.
2. Resolve the actual MreB-like constituent material identity/version and its finite T0 quantity from profile evidence.
3. Specify any metric filament geometry needed by the selected M1 load mode; do not infer pitch/count/diameter from the architecture label.
4. Define sourced mechanical properties for PG constituents and scaffold constituents, select one shared stress/failure mode, and derive independent structure resistance from composition, geometry and organization.
5. Implement the controlled mechanical event, calibrated damage-to-material deficit, regional PG commit and D6/D7/D8 repair.
6. Extend the engine snapshot/event boundary and biological renderer to display the wall and internal scaffold from committed Rust state.

M1 remains **NOT DEMONSTRATED**. This implementation establishes architecture identity and profile binding, not physical mechanical resistance or a production founder.


## 16. MreB topology and mechanics evidence refinement — 2026-12-11

A second literature pass refines the renderer geometry and mechanical calibration boundary.

### In-vivo topology: do not assume a continuous helix

The older MreB literature often described long cell-spanning helices. Subsequent work challenged that depiction:
- A 2011 cryo-electron tomography study reported no long (>80 nm) helical filaments encircling the examined rod-shaped bacteria and argued that fluorescently observed helices could reflect bundles/artifacts. https://pmc.ncbi.nlm.nih.gov/articles/PMC3093302/
- A 2015 review summarizes evidence for short, disconnected, membrane-associated filaments, often moving circumferentially; filament lengths and whether structures appear as patches or longer filaments remain variable/controversial. https://pmc.ncbi.nlm.nih.gov/articles/PMC4498058/
- A 2013 super-resolution study reported variable-length MreB filaments beneath the membrane, with structures up to 3.4 µm in *B. subtilis* and at least 1.4 µm in *E. coli*, moving on tracks with variable angles. Those values are species- and method-specific and are not M1 geometry. https://pmc.ncbi.nlm.nih.gov/articles/PMC3727927/

**Renderer consequence:** keep the approved MreB-like architecture as a discontinuous membrane-proximal cortical filament network. Do not encode a mandatory continuous helix, fixed pitch, uniform circumferential ring, or fixed filament length. The existing enum deliberately names only the architectural family; later geometry must be explicit engine/profile data.

### Mechanical evidence and limits

- Esue et al. (2006) measured *Thermotoga maritima* MreB filament arrays in vitro. At 24 µM protein, the reported elastic storage modulus was about 22–24 dyn/cm² (about 2.2–2.4 Pa); networks softened around 2–3% shear strain. Assembly experiments used high temperature and nucleotide-rich buffer. This is useful evidence that MreB assembly/organization affects network mechanics, but it is not an in-vivo failure stress or transferable M1 strength value. https://pmc.ncbi.nlm.nih.gov/articles/PMC1347329/
- Wang et al. (2010) measured live *E. coli* whole-cell bending rigidity and found MreB contributes nearly as much to cell stiffness as PG, with rigid coupling to the wall. This supports separate-but-coupled structural contributions, not a standalone MreB failure threshold. https://pmc.ncbi.nlm.nih.gov/articles/PMC2889055/
- Deng et al. (2011) reported *E. coli* cell-wall elastic moduli of 23±8 MPa axial and 49±20 MPa circumferential in intact cells, plus turgor pressure of 29±3 kPa. These are elastic moduli and turgor measurements, not PG ultimate strength. https://pubmed.ncbi.nlm.nih.gov/22107320/
- Bacterial-thread measurements on *B. subtilis* reported wet PG tensile strength around 3 MPa and dry strength around 300 MPa, demonstrating strong hydration dependence. The setup, organism and material state differ from the M1 founder; these values are not adopted. https://pubmed.ncbi.nlm.nih.gov/2518734/
- For *E. coli*, the outer membrane has also been shown to make a major contribution to envelope stiffness/strength. Whole-cell values from that organism cannot be assigned to PG and MreB alone. https://www.nature.com/articles/s41586-018-0344-3

### Current decision status

The MreB-like cortical network remains the approved architecture family. The evidence does not justify a numerical failure stress for it or a shared wall/scaffold failure criterion yet. In particular, elastic modulus, bending rigidity, and shear-softening strain are not interchangeable with ultimate strength. Do not derive a failure stress from these values without a supported constitutive model and matching physical conditions.

Next physical-specification work should select a disturbance/load mode first, then determine whether the same stress component is meaningfully borne by both the PG shell and cortical network. If no shared mode is supported, represent the applied event once but derive distinct local load components for each structure; do not compare unlike stresses.


## 17. Transverse-bending disturbance and evidence-backed failure-strength contract — 2026-12-11

The owner approved transverse bending as the first controlled M1 mechanical disturbance and explicitly approved estimated and inferred evidence as admissible inputs when assigning failure strengths. This changes the evidence policy: a failure strength need not be a directly measured value for the exact M1 constituent, but every estimate must remain traceable, uncertainty-bounded where evidence permits, and clearly distinguished from direct measurement.

### Disturbance definition

The first event is a controlled transverse bend of the capsule-shaped organism. It is one externally applied event, not a fluid-dynamics or collision simulation. The event must carry a bounded, deterministic bend intensity and affected span/region, with direction only where it changes the load path. Do not add continuous environmental abrasion or stochastic background damage.

Use the same imposed bend for the PG sacculus and MreB-like cortical network, but calculate their local mechanical response independently. The two structures are coupled in the organism; they are not interchangeable materials and must not be assigned one shared resistance scalar.

### Failure measure

Use local bending-induced normal stress (tensile/compressive, in Pa) as the candidate common comparison measure. For each structure, derive local stress from the event and its own represented geometry, organization and elastic response. Compare that stress only with a failure strength defined for the same loading mode and physical context. If a structure's evidence supports a different failure mode, do not compare unlike measures; document the mismatch and revise the minimal event contract rather than forcing a shared scalar.

A simple beam/shell approximation may be used only if its assumptions match the represented geometry and load path. It must not be treated as a universal cell mechanics solver. The analytic body capsule is not a substitute for PG wall thickness or cortical network geometry. Those supporting dimensions must be profile-pinned before a production stress calculation can run.

### Admissible strength evidence and provenance

A versioned constituent/structure failure-strength value may be supported by:

1. **Direct:** failure stress measured for the same material/assembly and relevant hydration, temperature, orientation and loading mode.
2. **Inferred:** a strength estimated from a related experiment or organism using an explicit, reviewable transfer model and stated adjustment assumptions.
3. **Estimated:** a physically reasoned estimate based on multiple relevant measurements, bounded analogues or a simple constitutive model, with the derivation and uncertainty recorded.

Each production value must retain: target material/assembly and version; failure mode; numerical estimate and units; uncertainty interval or an explicit reason one cannot be established; evidence class; source citation(s); organism/material state and test conditions; transfer/derivation method; assumptions and known confounders; and profile/version that selected the value. A bare point estimate or citation without a transfer rationale is insufficient. Estimated/inferred values are allowed, but must never be labelled as directly measured.

When evidence supplies a range, preserve it rather than collapsing it silently. Where an operational point estimate is required, record the selected point and its selection rule alongside the interval. The first production calibration should include sensitivity checks across the supported interval so M1 viability is not an artifact of one arbitrary midpoint. No universal conservative-endpoint rule is selected here; that choice must match the intended scenario question and be explicit in the profile.

### Evidence that is not itself failure strength

Do not relabel elastic modulus, storage modulus, bending rigidity, turgor pressure, yield/softening strain, or whole-cell stiffness as ultimate failure stress. Such values may support an inferred strength only when an explicit mechanical model connects them to a failure criterion and the model's assumptions are stated. In particular, the published MreB contribution to whole-cell bending stiffness is evidence of load sharing, not a standalone MreB failure threshold. Likewise, PG values from dry threads, another species, or a different envelope composition require hydration/species/context transfer rather than direct adoption.

### Damage boundary

A structure fails locally only when its derived local bending stress exceeds its matching failure strength. The already-approved excess relation remains conceptually:

\[D = k \cdot \max(0, L-R)\]

Here, \(L\) and \(R\) must be the same stress measure and units. This expression is not yet a calibrated conversion to missing material. Do not debit PG mass or constituent quantity directly from stress excess. A separate dimensionally valid, evidence-backed mapping must connect overload to a finite localized material deficit before the existing atomic regional PG transaction can commit damage.

### Implementation sequence

1. Add a version-pinned, provenance-bearing mechanical failure-strength property contract that distinguishes direct, inferred and estimated evidence and preserves uncertainty.
2. Define the minimal profile-pinned load-bearing geometry needed for bending stress in the PG shell and cortical network; do not invent wall thickness, filament count, pitch or scaffold dimensions.
3. Define a deterministic transverse-bend event and derive each structure's local stress independently from the same event.
4. Add boundary/underload/overload tests, evidence-range sensitivity tests, differential structural response tests, and deterministic replay tests.
5. Only then select the damage-to-material-deficit mapping and connect overload to the existing regional PG transaction.

No numeric production failure strength, wall thickness, internal geometry, bend magnitude, or overload-to-material coefficient is selected by this checkpoint. M1 remains **NOT DEMONSTRATED**.


## 18. Executable failure-strength property contract — 2026-12-11

The first executable portion of the approved transverse-bending mechanics plan is implemented on PR #99.

The material domain now provides a distinct SI `StressPascal` quantity (not interchangeable in the type system with pressure), tensile/compressive failure modes, and Direct/Inferred/Estimated evidence classes. Each version-pinned property retains source references, physical context, derivation method, assumptions, and either a numeric uncertainty range containing the operational estimate or an explicit rationale when an interval cannot be established.

Properties are attached to the immutable material catalog and resolve only by exact material ID, material version, and failure mode. Catalog attachment rejects references to absent material versions and duplicate entries for the same exact material/mode pair. Tests cover provenance retention, exact-version resolution, orphan/duplicate rejection, and uncertainty validation.

This contract does not assign any production strength values. Profile-level selection/pinning, load-bearing geometry, bend event, local stress derivation, damage mapping, and regional damage commit remain unimplemented. M1 remains **NOT DEMONSTRATED**.


## 19. Mechanical implementation progress — 2026-12-11

The mechanical work is now split into reviewable, dependency-ordered contracts:

- PR #99: material-catalog failure strengths, evidence provenance and uncertainty.
- PR #100: exact profile selection and founder validation of the selected strength.
- PR #101: profile-pinned section modulus per structure/material/body region, with evidence and uncertainty.
- PR #102: deterministic structure-local stress calculation from applied moment, explicit load share and section modulus.
- PR #103: evidence-backed regional load shares, constrained to sum to one and validated against the profile geometry.
- PR #104: discrete event identity, tick, affected region, moment magnitude and tensile/compressive side.
- PR #105: compare local stress only with the matching failure mode; retain excess stress in Pa.
- PR #106: evidence-backed proportional mapping from excess stress to typed material deficit, bounded by available material.

PRs #97–#106 have now been merged into `implementation/step-0-foundation` in dependency order. Exact-head CI passed for each PR before integration. No production failure strengths, section moduli, load shares, event moments or damage-yield calibrations have been assigned.

The runtime transformation staging path now applies a regional material delta and its before/after condition transition to the same candidate structure. Matching regional material input/output effects are excluded from the generic inventory pass, preventing double application. The existing transaction record must exactly match the proposal's regional effects before the candidate can be committed. The regional PG allocation remains authoritative; no second wall ledger is introduced.

Tests now cover localized material removal, repeated damage while retaining Damaged/Impaired condition, and multiple material deficits in one region with only one condition transition. A runtime integration test commits the regional removals and condition change through VersionedState, checks exact transaction evidence, confirms shed material is phase-accounted as aqueous waste, and discovers the typed repair deficits from committed transaction history.

RegionalRepairDemand now retains every damage operation since the most recent committed regional repair. It preserves each typed deficit separately (no lossy aggregation), clears the outstanding episode when a qualifying repair transaction commits, and permits a later damage episode to start independently.

### Remaining mechanical gates

1. Create the production M1 founder initializer and bind its profile-declared membrane, PG sacculus and MreB-like internal scaffold to real finite constituent allocations.
2. Establish evidence-backed production geometry and failure-strength selections for the wall and scaffold; retain uncertainty and do not invent damage calibration values.
3. Connect committed deficits to executable D6 → D7 → D8 repair and demonstrate repair under finite resources.
4. Connect the committed structure/condition state to the biological renderer through the versioned engine snapshot/event boundary.

The mechanical pipeline now reaches committed, transaction-recorded regional damage, supports multiple material deficits and successive damage events, and derives repair demand only for the current unrepaired episode. The next work is connecting the causal deficit to executable repair, not more general physics.


## 20. Integration checkpoint — 2026-12-11

PRs #97–#106 are merged into the integration branch. The mechanical pipeline now provides a committed, transaction-recorded regional damage event and typed repair demand, but it does not yet establish production founder structure, production calibration, or completed biological repair. PR #107's mDAP/NADPH definitions are also merged, but remain non-executable pathway definitions.

ATP/ADP ownership was separately audited and corrected in PR #108: ATP is now a chemical participant backed by the single organism ATP reserve, not a second cytosolic material stock. PR #108 is merged.

M1 remains **NOT DEMONSTRATED**.


## 21. Mechanical-deficit proposal adapter — 2026-12-11

PR #117 adds `build_regional_mechanical_damage_proposal` in `mechanics.rs`. It adapts one bounded localized PG deficit into the ordinary transformation proposal representation already consumed by the shared runtime:

- The input effect identifies the exact assembled structure/region owner, material ID/version and bounded quantity.
- The output effect identifies the aqueous patch owner and carries the same material ID/version and quantity as waste.
- The regional structure effect records material removal and the explicit before/after condition transition.
- A zero bounded deficit produces no proposal.
- Internal assemblies are rejected until their regional material allocation is authoritative and supported by the existing staging path.
- Prior states other than Intact/Functional or Damaged/Impaired are rejected, preventing a new damage event from silently resetting Degraded/Nonfunctional state.

Focused tests cover exact material/waste equality, regional identity and condition transition, zero-deficit no-op, and fail-closed structure/condition guards. The adapter is proposal construction only; it does not commit state.

### Acceptance checkpoint

The adapter now resolves exactly one required consumed AssembledStructure input and one required aqueous Waste output from the supplied definition, matching material ID/version and quantity basis. Missing or ambiguous ports are rejected.

A synthetic end-to-end test now drives a transverse-bending event through local stress derivation, failure assessment, bounded regional deficit, proposal adaptation, and the run-pinned `SimulationState::commit_transformation` wrapper. It verifies the committed regional material reduction, Damaged/Impaired condition, aqueous waste credit, and transaction publication. The test uses an explicitly synthetic profile-pinned definition and synthetic strengths/yield calibration; these are test fixtures, not production M1 parameters.

The transfer is classified as identity-preserving structural shedding: the assembled-structure input is consumed and the same material/version/quantity is emitted as aqueous Waste. It does not require a chemical constituent-conversion ledger because the material identity and represented quantity do not change.

Exact-head CI passed on commit `a674ad0bece268d59f1fc66ff3c3e1e3419600c4`: Rust formatting, Clippy with warnings denied, all workspace tests, and GUI typecheck/build.

### Remaining mechanical gates

1. Add the production M1 profile-owned regional-damage definition; the current run-pinned definition is synthetic test evidence only.
2. Create the production M1 founder initializer and bind its profile-declared membrane, PG sacculus and MreB-like internal scaffold to real finite constituent allocations.
3. Establish evidence-backed production geometry and failure-strength selections for the wall and scaffold; retain uncertainty and do not invent damage calibration values.
4. Connect committed deficits to executable D6 → D7 → D8 repair and demonstrate repair under finite resources.
5. Connect committed structure/condition state to the biological renderer through the versioned engine snapshot/event boundary.

The bounded synthetic damage-to-commit integration gate is now passed. This is not production damage calibration, repair completion, or an M1 demonstration. M1 remains **NOT DEMONSTRATED**.


## 22. Founder/integration consolidation — 2026-12-11

The following integration work is now merged into `implementation/step-0-foundation`:

- **PR #109:** aggregate-level exact profile/version geometry binding, membrane/PG region cross-validation, and snapshot round-trip coverage for body geometry, explicit footprint and localized PG state. This verifies persistence and aggregate consistency; it does not instantiate a production founder.
- **PR #117:** adapter from the bounded localized mechanical deficit to the existing typed regional transformation proposal. It debits exact PG region material, credits equal material identity/quantity to aqueous waste, applies the regional condition transition and commits through the run-pinned `SimulationState::commit_transformation` wrapper. The end-to-end test uses synthetic profile, strength and yield fixtures.
- **PR #118:** founder structural-bundle readiness and profile-scoped E. coli K-12 MreB reference evidence. The 347-aa / 36,958-Da protein identity and approximate 17,000-molecule slow-growth total-cell pool are reference inputs only. The scaffold-incorporated fraction, finite founder allocation and metric filament organization remain unresolved.

### Updated next implementation gates

1. Create the production M1 founder initializer using the exact profile-declared membrane, PG sacculus and MreB-like internal scaffold, with finite material allocations and conservation across structure ownership.
2. Establish PG wall coverage and a defensible material-density/thickness basis. The approved 2.0 × 0.8 µm capsule gives body geometry, not wall mass.
3. Resolve the scaffold-incorporated MReB fraction and minimum metric filament organization; do not treat the total cellular pool as the assembled scaffold.
4. Select production profile-owned strength, section geometry, load share and damage-yield inputs for the actual founder. Preserve source class and uncertainty; the synthetic PR #117 calibration is not a production value.
5. Add the production M1 profile-owned regional-damage transformation definition.
6. Connect transaction-derived regional repair demand to finite D6 synthesis, D7 precursor/PG assembly and incorporation, and D8 coordination.
7. Connect committed geometry, regional wall state and transactions to the engine-backed renderer and qualify a deterministic finite-resource M1 run.

The adapter/transaction connection is now implemented and tested with synthetic run-pinned inputs. The remaining task is productionization: populate the actual founder and replace synthetic fixtures with evidence-backed profile data, then close finite-resource repair and renderer acceptance. No parallel damage, inventory or transaction system is required.

M1 remains **NOT DEMONSTRATED**.


## 23. Comprehensive implementation reconciliation — 2026-12-11

See [M1 current-state audit](M1-CURRENT-STATE-AUDIT-2026-12-11.md) for the full code/document/checklist/board audit.

This supersedes the early §2 statement that the mechanical adapter and commit path are missing. The later §§21–22 correctly record that the localized PG damage adapter and synthetic bending-to-atomic-commit test are implemented. The production M1 profile-owned damage definition and calibrated wall/scaffold properties remain open; the adapter is PG-only and does not yet damage the internal scaffold.

The same audit confirms that repair-demand discovery is implemented but D6/D7/D8 biological repair is not; the renderer projection is a narrow serialized DTO but the browser bridge and actual founder view are absent; and the strict founder seed initializer is not a successful production M1 run. Preserve these distinctions in subsequent updates.
