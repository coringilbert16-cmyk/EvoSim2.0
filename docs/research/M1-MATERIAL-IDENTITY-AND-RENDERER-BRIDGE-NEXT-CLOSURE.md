# M1 material identity and renderer bridge — follow-up audit

**Date:** 2026-12-11  
**Branch:** `implementation/step-0-foundation`  
**Status:** source audit complete; implementation gates recorded; no production material quantities or renderer bridge added by this audit.

## 1. Membrane material identity: do not promote class labels into inventory

The active M1 material catalog is assembled from exact, versioned chemical definitions in `crates/evosim-core/src/m1_catalog.rs` and `pg_chemistry.rs`. The catalog deliberately treats membership as identity only; it does not imply stock, availability, synthesis, or use.

The general material model in `material.rs` can retain a chemically-defined identity string and optional elemental stoichiometry, or a heterogeneous composition whose constituents are exact material references. It does not provide a separate class-level ontology that can be mistaken for a countable molecule or a complete chemical recipe.

The membrane evidence currently supports a broad glycerophospholipid reference class and a candidate surface-density range, not an exact T0 molecular inventory for this M1 profile. In particular, the current evidence does not fix the exact PE/PG/cardiolipin molecular species and acyl-chain distributions at the selected conditions. Adding generic “PE”, “PG”, or “cardiolipin” entries as if they were exact stock would make downstream mass/constituent accounting appear more resolved than it is.

**Decision for this pass:** do not add class-only lipid definitions to the production material catalog and do not convert the estimated 14.4–20.1 million lipid molecules / 18.3–25.6 fg membrane estimate into founder stock. Keep it as a candidate geometric estimate only. The next valid step is to choose an explicitly coarse-grained membrane constituent representation with a declared composition/uncertainty contract, or resolve exact species and composition evidence first. That choice must reuse existing material and target-demand/constituent machinery, not create a parallel lipid inventory.

## 2. Peptidoglycan: distinguish polymer identity from precursor chemistry

The active catalog contains exact small-molecule identities for parts of the DAP/Glm route and the selected mDAP candidate, but the catalog factory explicitly does not claim a complete PG polymer, UDP-MurNAc-pentapeptide, lipid I/II, carrier, or envelope-assembly catalog. The PG chemistry module contains exact precursor species, not a complete sacculus repeat-unit/crosslink distribution.

The prior surface-density calculation (~2.01 million DAP-bearing repeat units for the 2.0 × 0.8 µm capsule) is a candidate estimate derived from a reference area per disaccharide unit. It is not yet a validated total PG material mass or a complete chemical composition. The full muropeptide/crosslink chemistry, chain-end distribution, and carrier accounting are not resolved by that number.

**Decision for this pass:** do not synthesize a fictitious polymer formula or mass from the repeat-unit count. Reuse the existing structure-owned regional PG material allocations and D6 precursor accounting. Before a production PG material definition or T0 quantity is added, specify the chosen coarse-grained repeat-unit/material boundary and how its represented constituent atoms and carrier/crosslink fractions are accounted.

## 3. MreB: total cellular protein is not scaffold stock

The catalog's MreB entry is explicitly a profile-scoped protein identity (347 aa, 36,958 Da). Its comment correctly says this is not a claim that all cellular MreB is polymerized or incorporated into a scaffold. The published approximate total-cell pool (~17,000 molecules/cell) therefore cannot be entered as scaffold material or as an intact structural load-bearing quantity without an evidenced incorporation fraction and organization model.

**Decision for this pass:** retain MreB as an identity reference only. Do not assign scaffold mass, filament count, spatial arrangement, or mechanical resistance from total-cell abundance.

## 4. Renderer: authoritative projection boundary confirmed

The Rust core already has the correct authoritative sources:

- `SimulationState::snapshot()` creates a typed `SimulationSnapshot<P>`.
- `SimulationSnapshot` exposes schema version, engine version, tick, world, runtime state, and state revision.
- `SimulationRuntimeState` owns the world, organism aggregates, and spatial occupancy.
- `VersionedState` owns the same runtime value and the in-memory `TransactionRegistry`; the registry exposes committed transactions.
- Organism aggregates own spatial state, optional body geometry, materials, structures, machinery, information, condition, cytosol, and compartment topology.

This is a strong internal source contract, but it is not a browser wire format. The snapshot and domain types do not derive serde serialization in the inspected source; the workspace has only `evosim-core`; no WASM wrapper or local API crate is present. The current frontend DTO is only a preview envelope and does not contain world or organism state.

**Implementation direction:** add a narrow, versioned renderer projection owned by Rust and derived directly from `SimulationSnapshot` plus the existing transaction registry. It should include only what the renderer needs: world geometry and patch coordinates/conditions/material inventories; organism identity, position/heading/footprint, approved body geometry, structure and regional surface state, material allocations and condition; plus transaction/revision identifiers and inspectable effects. Preserve unknown/unresolved fields as explicit status, not fabricated values.

Expose that projection through the smallest compatible bridge. Evaluate a WASM wrapper first because the frontend is browser-based, but verify target compatibility and build/test ergonomics before committing to it. A narrow local API is an alternative only if the core or required dependencies make WASM impractical. Do not add serde to every core domain type merely to serialize the whole engine object graph; serialize the renderer-specific projection.

## 5. Acceptance slice and explicit non-claims

The first visible slice must show the actual 721-patch M1 world and an exact-profile founder at T0, using values projected from the same authoritative Rust state. It must show the founder's approved capsule geometry and distinguish known membrane/wall structure from unresolved thickness or composition. It should allow inspection of local material inventory/provenance and committed transaction history. The browser must not independently invent world, founder, geometry, material amounts, or transaction records.

This pass did **not** implement the founder initializer, production membrane/PG stock, the renderer projection, serialization, a WASM bridge, or a local API. No build, test, or CI result is claimed from source inspection alone. M1 remains NOT DEMONSTRATED until the visible engine-backed founder is running in the rendered environment and the post-T0 maintenance/viability acceptance gate is passed.


## 6. Follow-up implementation boundary check — browser integration

A second source pass inspected the current frontend and the exact public accessors:

- `web/src/App.tsx` constructs `PreviewClient`, initializes a preview-only `SimulationSnapshot`, and labels the UI `ENGINE SKELETON`. The world panel explicitly says it is an empty world; save/load serializes only the preview DTO.
- `web/package.json` has React/Vite dependencies only. There is no Rust/WASM package, generated binding, local API client, or engine transport dependency.
- The Cargo workspace contains only `evosim-core`; the core crate has no dependencies. CI currently checks Rust formatting/clippy/tests and the GUI TypeScript/Vite build, but no WASM target or integration test.
- The Rust projection can read patch coordinates, inventories and environmental conditions through public `World`/`Patch` accessors; organisms expose spatial state, optional body geometry, materials, structures, machinery, information, condition, cytosol and compartment topology through aggregate accessors.
- The snapshot exposes world/runtime/revision/tick. The transaction registry is owned by `VersionedState`, but `SimulationSnapshot` does not currently expose it through a public accessor. The smallest safe API change is a read-only snapshot accessor for committed transactions (or a projection method inside the owning crate), not a second history store.

**Bridge sequencing decision:** do not add a WASM dependency or change the workspace based only on assumptions. First define and test a pure Rust renderer projection using existing public domain accessors, with a read-only path to committed transaction records. Then add the thinnest WASM wrapper and verify `wasm32-unknown-unknown` compilation, generated bindings, browser initialization and the ordinary native CI checks. If target compilation proves incompatible, evaluate a local API as a documented alternative. This order isolates projection correctness from transport failures.

**No implementation claim:** this follow-up remains source inspection and planning. It has not changed `App.tsx`, `PreviewClient`, Cargo dependencies, Rust modules, or CI. The next code change should be the tested Rust projection and snapshot transaction accessor, not a visual mock or premature WASM shell.


## 7. First implementation slice opened — renderer projection

**2026-12-11, PR #119 (draft):** added `crates/evosim-core/src/renderer_projection.rs` and exposed it as `renderer_projection`. Added read-only `SimulationSnapshot::engine_version()` and `SimulationSnapshot::committed_transactions()` accessors; the latter reads directly from the existing `VersionedState` registry.

The projection currently includes:
- snapshot/projection schema versions, engine version, tick and state revision;
- every authoritative world patch's ID, axial coordinate, temperature, pH, optional pressure and material-inventory entry count;
- each runtime organism's ID, continuous position, heading, explicit footprint and whether profile-bound body geometry is attached;
- committed transaction identity, request/definition identity, state-change count and state-change domains.

The projection intentionally does not invent material quantities, body thickness, wall composition or a founder. It is a native Rust read-only DTO, not yet serialized and not yet connected to the browser. Transaction identifiers are currently retained as debug-formatted opaque values; the wire contract should use stable explicit identifier formatting before serialization.

**Validation:** GitHub Actions run `48852932541` was started for commit `c9353f672965415382be8cc32421efbaa5080a5a`. GUI build completed successfully; Rust checks were still running at the time this note was written. Do not treat the projection as validated until the Rust job completes and the diff is reviewed. PR #119 remains draft.
