# BCC194 — Materialize the approved M1 aspartate field into a finite World

**Date:** 2026-12-10  
**Status:** M1 world constructor applies approved initial-MVS conditions; PR #81 merged and exact-head CI passed. Production catalog admission remains an external prerequisite.  
**Scope:** Convert the approved BCC192 synthetic concentration assignments and BCC193 geometry into a validated engine `World` with finite patch-local inventories and explicit aqueous phase allocations.

## Approved inputs retained

- Radius-15 axial hex disk: 721 horizontal patches, one layer at T0.
- Regular pointy-top hex geometry: 100 µm depth, 10,000 µm² area, 1.0 nL geometric capacity per patch, 107.4569931823542 µm centre spacing.
- T0 phase convention: 1.0 nL aqueous volume per patch; zero mineral-solid, organic-particle, other-occupied, and unoccupied-non-liquid volume.
- BCC192 synthetic L-aspartate field: 663 patches at 2 nM background and 58 patches at 15 nM across three deterministic clusters. The 15 nM value and cluster arrangement remain modeling assumptions, not measured patch-scale lake observations.

## New engine API

`crates/evosim-core/src/m1_world.rs` adds `build_m1_reference_world`. It constructs an actual `environment::World` using the existing engine types:

- One `Patch` for each of the 721 approved axial coordinates.
- Stable patch IDs derived from the axial coordinate.
- One exact-version L-aspartate aggregate inventory entry per patch, stored as an absolute molar amount.
- One aqueous `PhaseMaterialInventoryEntry` per patch, exactly reconciled with its aggregate inventory.
- One resolved `PatchPhaseVolumes` ledger per patch, with the full geometry capacity assigned to aqueous phase and all other T0 categories explicitly zero.
- Existing `World::new` validation checks patch identity/coordinate uniqueness, coordinate geometry, and phase-volume capacity.

The per-patch molar inventory is calculated from the field concentration and the geometry's own `patch_volume()`; the implementation does not hard-code a second volume value. At BCC193 geometry this yields 2.0e-18 mol per 2 nM background patch and 1.5e-17 mol per 15 nM hotspot patch. World total is 2.196e-15 mol.

## Explicit catalog and environmental gates

The constructor requires the caller to supply world identity, origin, boundary condition, material catalog, material ID, and material version. The approved initial-MVS environmental conditions are applied uniformly to all 721 patches: 20 °C (293.15 K), pH 7.2, and 101.325 kPa (101325 Pa). The M1 constructor applies `BoundaryCondition::Closed` directly; no catalog or material-version default is selected.

The exact material definition must resolve in the supplied immutable catalog at the supplied version and carry chemically defined identity `CHEBI:29991`. No latest-version fallback is allowed. The ChEBI identity is a chemical identity gate; it does not imply uptake capability or biochemical usability.

The current test catalog is an in-memory fixture used only to validate constructor behavior. This implementation does **not** claim that a production material catalog already contains this definition/version, nor does it establish a run's catalog pin.

## Validation added

Unit tests cover:
1. Exact 721-patch world construction, BCC193 area/volume, and per-patch T0 phase volumes.
2. Exact 663/58 finite inventory allocation and 2.196e-15 mol total.
3. Exact material-version resolution with no latest-version fallback.
4. Rejection of a chemically mismatched catalog definition.
5. Rejection of material version zero.
6. Absolute molar stock accounting.

## Deliberate scope boundary

This creates the finite environmental `World`, not a complete configured simulation run. Still open:
- Admission of the exact L-aspartate definition/version into the actual pinned production material catalog.
- Construction of the versioned `EnvironmentConfiguration` with complete per-patch provenance/status metadata and validation against the run-pinned catalog.
- Map and patch-by-patch export.
- Other finite D6 inputs and exact transformation/coproduct ownership; no D6 reaction execution is enabled.
- D7 assembly, D8 maintenance, renderer integration, and finite-horizon viability.

The constructor's explicit inputs make these unresolved decisions visible instead of silently choosing defaults.


## Chemical identity reference

The exact ChEBI accession used by the constructor is CHEBI:29991, whose ChEBI record names the entity L-aspartate(1−), the conjugate base of L-aspartic acid: https://www.ebi.ac.uk/chebi/searchId.do?chebiId=CHEBI:29991. This is an identity pin, not a claim that the model resolves all pH-dependent acid/base speciation. The constructor intentionally requires the catalog's chemically defined identity field to contain this exact accession.


## Approved initial-MVS environmental conditions

The M1 reference-world builder now applies the already-approved initial-MVS overlay uniformly to every patch: 20 °C, pH 7.2, and 101.325 kPa. This is a profile-scoped application of the existing approval, not a claim that these values are universal lake-water measurements. The world is initialized with a closed finite-world boundary.

## Merge and CI status

PR #80 merged into `implementation/step-0-foundation` at `dbd988f4b01982581372e7c0d5e572186fb24619`. Exact-head CI run [48591338549](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48591338549) passed Rust formatting, Clippy, all workspace tests, and GUI typecheck/build. A separate post-merge push run had not appeared at the time of this update.


## BCC195 implementation and merge

PR #81 merged into `implementation/step-0-foundation` at `9cb7438108a65ce6db83998488fc25b9eb7c6b5e`. Exact-head CI run [48595135746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48595135746) passed Rust formatting, Clippy, all workspace tests, and GUI typecheck/build. A separate post-merge push run had not appeared at the time of this update. The production material catalog/version and fully validated `EnvironmentConfiguration`/run pin remain open.


**Closed-boundary enforcement follow-up:** the M1 constructor now applies the approved `Closed` boundary internally rather than requiring a caller to supply it. A regression test asserts the resulting `World` boundary. This closes the last user-approved initial-MVS environment selection at the World layer; it does not close the production catalog or full configuration/run gates.
