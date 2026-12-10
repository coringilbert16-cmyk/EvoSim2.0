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


**Closed-boundary enforcement follow-up (PR #82):** the M1 constructor now applies the approved `Closed` boundary internally rather than requiring a caller to supply it. A regression test asserts the resulting `World` boundary. PR #82 merged at `9867d18d7642977e8fcfc2d1870efb1d7f4171f1`; exact-head CI #48595623818 and post-merge CI #48596036994 passed. This closes the last user-approved initial-MVS environment selection at the World layer; it does not close the production catalog or full configuration/run gates.


## BCC197 — Versioned M1 environment configuration

PR #83 adds `m1_configuration.rs` and `build_m1_reference_environment_configuration`. The builder accepts caller-supplied world/configuration/model/profile IDs, exact L-aspartate material ID/version, and immutable `MaterialCatalog`; it does not create or select a production material entry. It constructs the approved 721-patch world and attaches complete required metadata: 2,163 patch-condition records (3 per patch), 3,605 phase-volume records (5 per patch), and 721 present L-aspartate inventory records. It pins the environment metadata to the supplied catalog version, validates the configuration for run readiness, and validates material references against that exact catalog. Tests also exercise exact `RunConfiguration` pins and catalog-version mismatch rejection. PR #83 merged at `fe80ac1b9bced86c0f4bf1c88808685185c62417`; exact-head CI run #48596543296 passed. The builder accepts only caller-supplied exact catalog/material pins.


## BCC198 — Canonical M1 reference material catalog

PR #84 adds `m1_catalog::build_m1_reference_material_catalog`. It assembles the existing production ChEBI definitions for L-aspartate (CHEBI:29991), ATP (CHEBI:30616), 4-phospho-L-aspartate (CHEBI:57535), and ADP (CHEBI:456216), each at the already-registered material-definition version 1. The catalog revision remains an explicit caller input; no production catalog revision is silently invented. Catalog membership is identity/definition only and does not imply that ATP, ADP, or 4-phospho-L-aspartate are present in the initial environment.

An end-to-end regression builds the 721-patch M1 `EnvironmentConfiguration` using this catalog, validates the configuration against the exact catalog, and verifies that `RunConfiguration` pins the same catalog revision. This closes the code-level production species-definition gap for the M1 aspartate field, subject to the caller selecting and persisting the catalog revision. It does not enable LysC reaction execution or resolve ATP bootstrap, uptake authorization, or remaining D6 dependencies. PR #84 CI is pending at time of documentation update.


**BCC199 — Enriched chemical identity validation:** the first end-to-end integration test exposed that the canonical L-aspartate definition stores the exact ChEBI accession together with formula and charge descriptors. `m1_world` now accepts the exact accession as a delimited identity token, preserving the richer definition instead of requiring the whole identity string to equal the accession. PR #84 CI rerun is pending.


## BCC198–200 — Configuration, catalog, and D4 evidence status

PR #83 (versioned M1 environment configuration) and PR #84 (canonical M1 material catalog) are merged; exact-head and post-merge CI passed. The catalog contains existing production ChEBI species definitions at material version 1 and requires an explicit caller-supplied catalog revision. The 721-patch M1 EnvironmentConfiguration and RunConfiguration catalog pin are covered by an end-to-end test.

BCC200 audits the next physical gate: L-aspartate uptake. AcaP is a candidate in *Lactococcus lactis*, but its published uptake assay is at 2.2 μM, roughly 147× above the approved hotspot and 1,100× above background. The evidence does not support an execution-ready response law at M1 concentrations. D4 remains blocked; the approved field is unchanged. See `docs/research/BALANCED-CLOSURE-CYCLE-200-M1-ASPARTATE-D4-UPTAKE-EVIDENCE-GATE.md`.