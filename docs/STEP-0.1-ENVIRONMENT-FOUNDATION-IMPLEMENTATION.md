# Step 0.1 — Environment and Spatial Foundation Implementation

**Status:** Initial environment-owned geometry and patch-state contracts implemented; the formatting, Clippy, Rust test, and GUI build checks passed for the formatted implementation commit.
**Authority:** Board pages 05 (Environment), 12 (Software Architecture), 13 (Minimum Viable Simulation), and 14 (Canonical Data Contracts).

## Implemented contracts

- `WorldGeometry` represents a finite rectangular grid with positive column/row counts and positive SI patch width, height, and effective accounting depth.
- `PatchCoordinate` is a coordinate, not an identity. Every patch also has a stable typed `PatchId`.
- `World` validates a complete rectangular patch set: exact patch count, unique patch IDs, unique in-bounds coordinates, and therefore exactly one patch per coordinate.
- Neighborhood topology is explicit (four- or eight-directional). Neighbor lookup is deterministic and clips at finite edges; it never wraps around.
- Boundary behavior is explicit: closed, open, or reservoir with a typed boundary-definition reference.
- Each patch retains its own material inventory entries. Inventory identity, definition version and quantity basis are preserved; only one inventory entry per material identity is permitted within a patch, preventing competing quantity bases or definition versions in the same local inventory.
- A distinct typed `BoundaryDefinitionId` prevents a reservoir definition from being confused with other entity identities.

## Traceability to the approved board

- The reference 40 × 40 world, 0.5 μm × 0.5 μm patch footprint, and 5 μm effective accounting depth are representable as profile data, not universal engine limits.
- Eight-directional neighborhoods are supported as an explicit topology.
- The world is finite; edge adjacency does not wrap.
- Local inventories remain attached to patches. This layer does not pool or redistribute them.
- Closed/open/reservoir are distinct boundary semantics. Actual exchanges must be explicit engine processes and recorded transactions.
- Material identities and quantity bases remain intact.

## Deliberately not implemented or inferred

- No default aqueous volume or water fraction per patch.
- No environmental concentration, nutrient quantity, mineral loading, dissolved species or PHREEQC output.
- No energy-source amount, energy potential, or ATP-like environmental currency.
- No condition dynamics, transport/redistribution process, boundary exchange execution or material ledger.
- No organism occupancy, multi-patch footprint, movement, barriers or path validation yet.
- No silent replenishment, automatic pooling, or implicit boundary transfer.

These are separate contracts and require their approved board inputs. In particular, the approved nominal geometry is not a declaration that every patch is entirely aqueous.

## Tests included

- Reject zero grid dimensions and nonpositive physical dimensions.
- Construct a complete finite world.
- Reject incomplete patch sets, duplicate patch IDs, duplicate coordinates and out-of-bounds coordinates.
- Verify finite edge adjacency and absence of wraparound.
- Verify patch-local material identity/version/quantity-basis preservation.
- Reject duplicate material inventory entries.
- Confirm the reference 40 × 40 geometry is representable without making it a hard engine ceiling.

## Next Step 0.1 contract gate

Proceed to immutable, versioned run/environment configuration and provenance. It must preserve parameter status (approved, derived, provisional, unresolved), exact schema/model/catalog references, and fail closed when required unresolved inputs are absent. It must not silently supply initial quantities or environmental conditions.
