# Step 0.1 — Environment and Spatial Foundation Implementation

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Status clarification:** Geometry/topology facts are established. The record's older “not implemented” list is historical; later spatial implementation and reconciliation records supersede it for continuous position, footprint and occupancy. This file does not approve transport or movement algorithms.


**Status:** Initial finite axial-hex geometry and patch-state contracts implemented; center mapping and executable API corrected on 2026-12-01. Rust workspace formatting has been applied. GitHub Actions run 46703688843 passed formatting, Clippy, all 46 Rust unit tests, and the GUI build for source commit `4d4bc0e34ae41a1300d09060a1de6eabea270abe`.
**Authority:** Approved developmental specification, including Spatial Contracts 01–04 (hex topology, physical scale, finite-world extent, and continuous organism position). **Decision IDs:** [EVO-WORLD-001, EVO-MOVE-001, EVO-SPAT-001, EVO-ENV-001].

## Implemented

- Pointy-top regular hexagonal patches indexed by integer axial coordinates `(q, r)`.
- The six canonical axial neighbor offsets are implemented in a fixed order. Neighbor lookup returns only patches that exist in the finite world.
- Cube coordinates `(q, -q-r, r)` and hex distance are derived from axial coordinates.
- Patch coordinates are not identities; every patch retains a separate stable `PatchId`.
- A world is an explicit finite patch set. Irregular outlines, holes, and disconnected components are representable. Missing coordinates are absent, never inferred from a bounding rectangle.
- Duplicate patch IDs and duplicate axial coordinates are rejected. Empty worlds and non-finite/unusable physical geometry are rejected.
- Pointy-top physical mapping uses the configured centre-to-centre distance `d` and effective depth `h`; origin is explicit:
  - side length `d / √3`
  - flat-to-flat diameter `d`
  - point-to-point diameter `2d / √3`
  - patch area `(√3 / 2) d²`
  - effective volume `area × h`
  - centre mapping `X = X₀ + d(q + r/2)`, `Y = Y₀ + (√3/2)dr`; each of the six axial neighbors is exactly distance `d` from its patch center
- Twelve distinct organism headings at 30° intervals are represented independently of the six patch-neighbor directions.
- Existing patch-local material inventory identity and quantity-basis rules remain in place.
- Existing closed/open/reservoir boundary definitions remain explicit. Missing neighbors are world edges; topology does not wrap.

## Provisional and undecided mechanics

- **ESTABLISHED:** finite axial-hex topology, six edge-sharing neighbors, no wraparound, and twelve distinct headings independent of patch adjacency.
- **UNDECIDED:** transport laws/rates, movement execution/interpolation, position-to-footprint mapping, swept-volume collision tolerance, detailed boundary/barrier interactions and material/energy ledgers.

## Historical implementation exclusions (superseded where later records say otherwise)

- Continuous organism positions, organism footprints, occupancy, collision/contact tolerance, and movement execution. Spatial Contract 04 governs their design; those belong to the organism/spatial ownership implementation.
- Environmental transport, redistribution, boundary exchange execution, or material/energy ledgers.
- Environmental condition dynamics or implicit concentrations, aqueous volumes, replenishment, or material usability.
- World-shape presets or an implicit default radius. A configured world is the actual explicit patch set.
- Durable serialization or checkpointing.

## Tests added or migrated

- Exact six-neighbor axial offsets, symmetric adjacency, and hex distance.
- Finite irregular world neighbor lookup; absent coordinates do not create patches or wrap.
- Explicit holes/disconnected components.
- Duplicate IDs/coordinates and empty-world rejection.
- Pointy-top physical dimensions and axial-to-world coordinate mapping.
- Twelve-heading enumeration independent of patch topology.
- Nonpositive/non-finite geometry rejection and integer coordinate-edge handling.
- Patch-local material identity and duplicate-inventory validation.

## Next implementation work

Complete continuous organism position/footprint ownership under Spatial Contract 04, then integrate it with explicit finite-world boundary and collision rules. Continue the Step 0.1 acceptance path only after each domain layer is tested against the approved scientific specification.
