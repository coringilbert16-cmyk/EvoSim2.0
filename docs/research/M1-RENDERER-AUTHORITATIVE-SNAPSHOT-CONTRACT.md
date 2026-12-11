# M1 renderer: authoritative snapshot and first visible organism contract

**Date:** 2026-12-11  
**Status:** interface design contract; engine bridge not yet implemented.

## 1. Non-negotiable rule

The renderer is a view of the Rust simulation, not another simulation. A visible organism counts only when its geometry, materials, compartments, environment, state changes and transaction history come from the same committed engine state used by Rust tests and runtime. The renderer must never fill missing biology with fabricated defaults.

## 2. Verified current frontend

- `web/src/App.tsx` instantiates `PreviewClient`.
- `PreviewClient` changes only tick, seed and run ID.
- `SimulationSnapshot` currently contains only schema version, engine version, run ID, seed and tick.
- The Cargo workspace contains only `evosim-core`; there is no WASM bridge crate or local simulation API in the current workspace.
- The frontend has React/Vite but no Rust/WASM dependency or engine transport.

Therefore the current UI cannot render a real founder. Do not relabel the preview as M1 or add mock organism data to it.

## 3. First engine-backed slice

The first slice should be deliberately narrow: initialize the approved M1 reference world plus one profile-bound founder aggregate, then render the cell in the world at T0. It does not need to wait for all D6-D8 chemistry to become executable.

The core already has a useful source object: `SimulationState::snapshot()` returns a `SimulationSnapshot` containing the pinned run/environment configuration, optional pinned profile and material catalogs, runtime state, world/organism aggregates, tick and process-execution history. The runtime state is held in `VersionedState`, which also retains the authoritative in-memory `TransactionRegistry`. This should be projected from—not reconstructed independently by—the renderer export layer.

The slice must include:

1. Run identity: run ID, deterministic seed, exact profile ID/version, world ID, material-catalog revision, snapshot schema version, engine build/version.
2. World: 721 patch coordinates, geometry, boundary condition, temperature, pH, pressure, phase volumes and exact finite per-patch material inventories.
3. Founder: organism ID, position, heading, footprint, exact body geometry and geometry approval status.
4. Structures: membrane, PG sacculus and internal scaffold as separate profile-owned structures; composition, architecture, condition and unresolved/estimated/approved status.
5. Materials: exact material ID/version, quantity basis, value or interval, owner/compartment, provenance and evidence status.
6. Transactions/events: state revision, transaction ID, before/after owner balances, committed/rejected/rolled-back result, and the reason for any rejection.
7. Renderer integrity: every displayed quantity must be traceable to snapshot state or a transaction; unavailable values remain visibly unavailable.

## 4. Versioned boundary

**Serialization gap:** the existing `SimulationSnapshot` is a typed Rust clone/restore value, not a wire format. The current core has no serde/JSON serialization layer, and the workspace has no WASM crate or local HTTP/API service. A narrow Rust-owned renderer projection is therefore needed before transport: map the authoritative snapshot and transaction registry into a versioned DTO, serialize that DTO, and expose it through the chosen bridge. Do not attempt to serialize every internal domain type or duplicate Rust domain types by independently defining new biology in TypeScript.

The preferred first implementation should evaluate a small WASM wrapper around `evosim-core` (same browser process, no separate simulation server) against a local process/API bridge. Choose only after checking target compatibility and build complexity; the wrapper should expose initialization, one step, snapshot and restore, and return the Rust-owned versioned renderer DTO.

The boundary should be versioned and typed, with:
- an initialization request pinned to exact run/profile/catalog/world configuration;
- an authoritative snapshot response;
- ordered state-change events carrying before/after revisions;
- explicit error/rejection responses;
- deterministic step and snapshot/restore operations.

The frontend should adapt these boundary messages into presentation-only view models. View models may format units, colors, layer offsets and labels; they may not derive material quantities, biochemical state or mechanical outcomes.

## 5. First visible screen

At T0, the first useful screen is a spatial world view with:
- the 721-patch environment as the background;
- the founder capsule drawn at its authoritative position and heading;
- visible membrane and PG layers (no invented thickness; unresolved geometry labelled);
- a separate internal scaffold layer;
- a selectable organism inspector showing geometry, structures, finite material inventories and evidence status;
- a world-resource inspector showing exact patch-level L-aspartate and explicit absence/unavailability for unpopulated sources.

The first screen must say “engine-backed T0 state” only after it receives an authoritative engine snapshot. Until then, it must remain clearly labelled preview.

## 6. Test and acceptance sequence

1. Rust test builds the reference world and a valid profile-bound founder fixture using explicit, finite, evidence-labelled inputs.
2. Rust emits a versioned snapshot through the selected bridge.
3. Frontend contract test validates schema version and rejects unknown/incompatible versions.
4. UI test renders the founder and world from the snapshot; no frontend biological defaults are allowed.
5. A deterministic replay produces the same rendered state for the same run/seed and event sequence.
6. Transaction event test updates the inspector from authoritative before/after balances.
7. Rejected/rolled-back event test proves displayed owner balances remain unchanged.
8. Screenshot evidence is captured from the actual engine-backed run.

The T0 rendering slice is a prerequisite for, not a substitute for, the complete M1 demonstration. Full M1 still requires finite resource acquisition/metabolism, mechanical damage/repair, viability and deterministic replay.

## 7. Immediate engineering order

1. Close the T0 founder and environmental manifests with explicit unresolved gates.
2. Select and implement the narrow Rust snapshot/export contract, reusing existing snapshot/runtime state.
3. Add the smallest bridge (WASM or local process/API) supported by the existing Rust dependency/serialization architecture.
4. Replace PreviewClient for engine-backed mode; retain preview only if clearly separated and labelled.
5. Render the actual world and founder at T0 before broadening into full pathway playback.
6. Extend the same snapshot/event stream for resource flows, damage, repair and transaction inspection.

## 8. Out of scope

- A TypeScript simulation engine.
- Hard-coded founder, world or material quantities.
- Fake wall thickness, membrane composition or scaffold geometry.
- A static image or mockup presented as a real simulation.
- Broad UI polish before the engine-backed T0 state is visible.



## 9. Renderer projection v2 implementation — 2026-12-11

The native Rust projection has been expanded in `crates/evosim-core/src/renderer_projection.rs` and its schema version is now 2.

The DTO now exposes:
- exact patch material ID/version/quantity/basis and explicit phase allocations when present;
- profile-bound body geometry (shape, dimensions, approval status, derived volume and surface area);
- each organism-owned structure's kind, architecture, condition, composition status, exact materials, surface regions and regional allocations;
- PG carrier available/engaged/recovery partitions;
- R1–R10 pool knowledge states and present exact material entries, ATP reserve, acquired material, product inventory and cytosolic solutes;
- functional machinery realizers, typed capability instances, opaque genome identity/version/integrity/profile binding and lifecycle state;
- existing committed transaction summaries.

Material quantity values are decimal strings paired with explicit units/bases so large integer molecule counts are not rounded by a JavaScript number conversion. Missing phase partitions and unresolved/aggregate-only owner states remain explicitly distinct from empty inventories.

CI run #48874533769 passed both Rust engine and GUI checks. The projection is still a read-only native Rust DTO. There is no WASM/browser or local API bridge, and the UI still uses PreviewClient. The next renderer task is to transport this exact DTO to the browser and render the actual world/founder; do not duplicate simulation state in TypeScript.
