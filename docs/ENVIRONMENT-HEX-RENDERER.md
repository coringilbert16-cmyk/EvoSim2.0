# Environment Hex Renderer

## Purpose

The GUI renders a finite environment as a collection of pointy-top axial hexagonal patches. It is a read-only presentation of an environment view model. It does not calculate environmental chemistry, redistribute materials, or advance simulation state.

## Spatial contract

- Patch identity is stable and distinct from its axial coordinate.
- Coordinates are integer axial `(q, r)` values.
- The world is a finite explicit patch set. Missing coordinates are not implicit patches.
- Horizontal adjacency follows the six axial neighbours; there is no wraparound.
- A rendered hexagon corresponds to exactly one patch in the supplied view model.

## Patch data

Each patch may expose:
- Environmental conditions such as temperature, pH and pressure, with explicit units and evidence status.
- Material entries identified by material ID and version.
- Typed quantities with their declared unit and quantity basis.
- Phase allocations across aqueous, mineral-solid, organic-particle and other occupied phases.
- Optional explicit patch phase-volume accounting, including a separately represented unoccupied/non-liquid component when supplied.

The phase allocations are a partition of the patch-local material total. The renderer validates that the allocations reconcile to the aggregate quantity within a small floating-point tolerance. It does not infer a phase allocation from an aggregate total.

## Evidence and display rules

- A known value must have a finite numeric value.
- Explicitly absent and unresolved values carry no numeric value.
- A missing value is never displayed as zero.
- Colour encodes only the selected displayed variable. It is not a general measure of patch quality, habitability or resource availability.
- Material phase membership does not establish free/unbound fraction, chemical activity, accessibility or transportability.
- Quantities are never converted between mass, amount, count or other bases by the renderer.

## Current implementation boundary

`web/src/environment/types.ts` defines the view-model contract.
`validation.ts` checks patch identity, coordinate uniqueness, condition evidence and phase-partition consistency.
`EnvironmentHexMap.tsx` draws and inspects the patch collection.
`rendererFixture.ts` supplies explicitly synthetic values for exercising the renderer only. The fixture is not a selected environment recipe, initialized simulation world or scientific result.

The renderer can inspect an explicitly supplied patch phase-volume ledger without deriving it from material quantities. Material-layer selection is keyed by the exact material ID/version pair, so distinct catalog versions are not collapsed into one display option.

The Rust kernel now exposes a read-only projection in `crates/evosim-core/src/environment_view.rs`. `EnvironmentViewSnapshot::from_world` projects a world and its exact `SnapshotId`; `SimulationState::environment_view_snapshot` obtains both from the same authoritative runtime state. The projection preserves geometry, patch IDs and axial coordinates, canonical condition units, pressure absence, typed amount/mass/count quantities, optional phase ledgers, and exact material ID/version resolution. An unresolved material name remains absent rather than falling back to a different catalog version.

This is a kernel-side projection boundary, not yet a browser transport. The repository currently has no serialization/WASM bridge for this DTO, so the web preview remains on its clearly labelled renderer fixture. A subsequent integration must define and test the transport encoding and a TypeScript adapter before the UI can claim to show live simulation state.
