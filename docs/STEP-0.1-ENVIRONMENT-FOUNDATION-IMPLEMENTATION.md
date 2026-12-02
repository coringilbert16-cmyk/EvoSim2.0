# Step 0.1 — Environment and Spatial Foundation Implementation

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Status clarification:** Geometry/topology facts are established. The record's older “not implemented” list is historical; later spatial implementation and reconciliation records supersede it for continuous position, footprint and occupancy. This file does not approve transport or movement algorithms.


**Status:** Initial finite axial-hex geometry and patch-state contracts implemented; center mapping and executable API corrected on 2026-12-01. The latest interim full CI run [46781684746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46781684746) passed formatting, Clippy, all 106 workspace Rust tests, and the GUI build on code commit `d2150a17790563724b047b3e0afeb1881953fa48`. This is not the final Step 0.1 closing run.
**Authority:** Approved developmental specification, including Spatial Contracts 01–04 (hex topology, physical scale, finite-world extent, and continuous organism position). **Decision IDs:** [EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001, EVO-ENV-001]. The live board's Spatial Contract 04 card was corrected to APPROVED [EVO-SPAT-001], its patch-center formula was corrected to use centre-to-centre spacing `d`, and the corrected status/formula were verified by read-back under AUD-010. The board, decision register, executable contract and tested `WorldGeometry::patch_center` formula now agree.

## Implemented

`SpatialOccupancy` is authoritative only for Environment-owned patch-occupancy membership. It stores the latest validated spatial projection (position, heading and explicit footprint) supplied by the organism owner for collision checking; it is not the organism's authoritative biological/location record. In the integrated architecture, organism-owned state and the Environment occupancy index must be updated through the approved atomic cross-owner commit boundary.


- Pointy-top regular hexagonal patches indexed by integer axial coordinates `(q, r)`.
- The six canonical axial neighbor offsets are implemented in a fixed order. Neighbor lookup returns only patches that exist in the finite world.
- Cube coordinates `(q, -q-r, r)` and hex distance are derived from axial coordinates.
- Patch coordinates are not identities; every patch retains a separate stable `PatchId`.
- A world is an explicit finite patch set. Irregular outlines, holes, and disconnected components are representable. Missing coordinates are absent, never inferred from a bounding rectangle.
- Duplicate patch IDs and duplicate axial coordinates are rejected. Empty worlds and non-finite/unusable physical geometry are rejected.
- Pointy-top physical mapping uses the configured centre-to-centre distance `d` and effective depth `h`; derived side length, diameters, patch area and patch volume are exposed as typed SI quantities (`LengthMetre`, `AreaSquareMetre`, `VolumeCubicMetre`); patch-center mapping returns `WorldPosition`; origin is explicit:
  - side length `d / √3`
  - flat-to-flat diameter `d`
  - point-to-point diameter `2d / √3`
  - patch area `(√3 / 2) d²`
  - effective volume `area × h`
  - centre mapping `X = X₀ + d(q + r/2)`, `Y = Y₀ + (√3/2)dr`; each of the six axial neighbors is exactly distance `d` from its patch center
- Twelve distinct organism headings at 30° intervals are represented independently of the six patch-neighbor directions.
- Existing patch-local material inventory identity and quantity-basis rules remain in place.
- `PatchPhaseVolumes` represents per-patch aqueous, mineral-solid, organic-particle, other occupied, and optional explicitly represented unoccupied/non-liquid volumes. `World::new` validates that all represented categories fit within the patch's derived geometric capacity. A missing ledger remains distinct from an explicit zero-valued ledger; general world construction does not require every profile to provide one.
- This is phase-volume accounting only. It does not derive volume from material mass, define density/composition properties, set aqueous fractions, or establish material/energy conservation ledgers.
- Existing closed/open/reservoir boundary definitions remain explicit. Missing neighbors are world edges; topology does not wrap.

## Provisional and undecided mechanics

- **ESTABLISHED:** finite axial-hex topology, six edge-sharing neighbors, no wraparound, and twelve distinct headings independent of patch adjacency.
- **UNDECIDED:** transport laws/rates, movement execution/interpolation, position-to-footprint mapping, swept-volume collision tolerance, detailed boundary/barrier interactions and material/energy ledgers.

## Historical implementation exclusions and current boundary

The following exclusions describe the earlier geometry-only implementation stage and are superseded for the spatial-state items explicitly listed under **Implemented** above:

- Continuous Cartesian organism positions, explicit footprints, occupancy registration/removal, collision checks, and atomic validation/commit of caller-supplied footprint path samples are now implemented in `environment.rs`.
- The current movement API validates and commits supplied spatial/footprint samples; it does **not** calculate biological movement, infer intermediate positions, interpolate a trajectory, map a continuous position to a footprint, or define movement speed/cost/capability.

Still outside this foundation slice:
- Environmental redistribution, transport laws/rates, boundary exchange execution, and material/energy ledgers.
- Environmental condition dynamics, concentration-to-inventory coupling, aqueous-volume calibration/allocation, replenishment, and material usability. The optional resolved phase-volume data structure and its per-patch/per-category status/provenance sidecar are implemented. Initial-MVS configuration requiredness and numerical values remain open; no phase volumes are inferred from mass or density.
- World-shape presets or an implicit default radius; a configured world is the actual explicit patch set.
- Durable serialization or checkpointing.

## Tests added or migrated

- Exact six-neighbor axial offsets, symmetric adjacency, and hex distance.
- Finite irregular world neighbor lookup; absent coordinates do not create patches or wrap.
- Explicit holes/disconnected components.
- Duplicate IDs/coordinates and empty-world rejection.
- Pointy-top physical dimensions and axial-to-world coordinate mapping using `X = X₀ + d(q + r/2)`, `Y = Y₀ + (√3/2)dr`; this agrees with the implemented `WorldGeometry::patch_center` and the approved definition of d as centre-to-centre spacing (`pointy_top_physical_geometry_uses_one_independent_scale`, `geometry_outputs_preserve_dimensional_quantity_types`, `axial_physical_mapping_obeys_origin_and_pointy_top_orientation`, `all_six_axial_neighbors_are_exactly_one_center_spacing_apart`).
- Twelve-heading enumeration independent of patch topology.
- Nonpositive/non-finite geometry rejection and integer coordinate-edge handling.
- Patch-local material identity and duplicate-inventory validation.
- Phase-volume ledger category retention, explicit optional unoccupied-space accounting, arithmetic overflow rejection, per-world geometric-capacity validation, and preservation of the missing-ledger state.

## Verification

The phase-volume ledger representation passed the repository CI workflow on its earlier implementation commit `0b2b974f9581ba748d515eef712a7d19592fb015`: [run 46777418924](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46777418924). The subsequent status/provenance sidecar, absent-versus-zero validation and six new configuration tests passed the full workflow on code commit `d2150a17790563724b047b3e0afeb1881953fa48`: [run 46781684746](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/46781684746), including formatting, Clippy, all 106 Rust tests and GUI build.

## Remaining implementation work

- Complete the Step 0.1 adversarial audit of the existing position, footprint, occupancy and path-sample APIs, including all public error paths and index invariants.
- Keep physical movement execution, trajectory interpolation, position-to-footprint mapping, speed/cost/capability rules and detailed barrier interactions deferred until their approved contracts are ready.
- Keep environmental redistribution, transport equations/rates, boundary exchange execution and material/energy ledgers in Step 0.3.

The existing spatial-state foundation is not a movement algorithm and does not settle any of those deferred scientific or mechanical questions. The remaining Step 0.1 verification work is the adversarial public-API correctness audit listed in the [Development Roadmap](DEVELOPMENT-ROADMAP.md). The project-wide cross-artifact synchronization audit is tracked separately and is not a Step 0.1 exit gate.
