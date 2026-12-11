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

Audited against integration branch `implementation/step-0-foundation` at `48e26061e1bf979e7ea9aabb00504ffe75496bd9`, and the regional-structure implementation on PR #95 at `6c33e5f8195c43ead936b0541cf7a33a5457fbfe`.

- `StructureKind` includes `PeptidoglycanSacculus` and generic `InternalAssembly`.
- `StructureState` owns versioned structure identity, composition, aggregate integrity/function and optional surface-region condition.
- Regional material allocation is currently implemented specifically for the PG sacculus, not generically for every structure.
- PR #95 adds typed regional material/condition effects, transaction evidence, commit-boundary matching and repair-demand discovery from committed regional removals. It remains open/unmerged; its latest known CI passed.
- `OrganismBodyGeometry` provides profile-version-pinned analytic capsule geometry and normalized axial/circumferential surface regions. The approved M1 capsule is 2.0 µm total length by 0.8 µm diameter; its derived volume and surface area are body geometry, not wall geometry.
- The body footprint is a separate 2D projection onto the finite hex world. Organism footprints may overlap; this work must not add footprint collision or aqueous-displacement rules.
- The current `StructureState` contract explicitly excludes geometry, permeability, mechanical calibration and numeric capacity. No derived mechanical resistance or mechanical-disturbance operation exists in the audited integration code.
- `InternalAssembly` being an available enum variant does not prove that the M1 founder profile instantiates an internal structure with defined constituents, geometry or mechanical function.
- The current profile target-demand declarations cover PG constituents/route/cofactors, not a complete mechanical-property model for both structural systems.

These are implementation observations, not new scientific approvals.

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

### 3.3 Mutation boundary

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

- [ ] Confirm PR #95's regional PG effects and transaction-derived demand discovery against the current integration head; merge only through the project's normal explicit approval.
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
