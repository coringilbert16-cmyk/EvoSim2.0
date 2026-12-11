# M1 browser-to-Rust WebAssembly bridge — 2026-12-11

## Result

The web frontend now initializes and reads the existing Rust simulation engine through a small WebAssembly C-ABI bridge. The previous counter-only `PreviewClient` has been removed from the frontend.

The browser path uses existing engine components; it does not contain a second world model:

1. `build_m1_reference_material_catalog` builds the exact-version material catalog.
2. `build_m1_reference_environment_configuration` constructs the finite M1 reference environment using the existing 721-patch world builder.
3. `SimulationConfig` pins the catalog and environment.
4. `SimulationState::initialize` creates the authoritative Rust state.
5. `renderer_projection::project_snapshot` exports schema-v3 JSON from an immutable snapshot.
6. The browser reads that JSON from WebAssembly memory and renders the hexagonal patch field.

The bridge is compiled only for `wasm32`; native engine builds do not include it. Its exported functions initialize the environment, advance the Rust foundation clock, and expose the latest projection/error buffers. The bridge contains no unsafe pointer dereferences or unsafe blocks. A narrow lint allowance is scoped to the module because exported C symbols use Rust's unsafe symbol-export attribute.

## Browser behavior

- The page loads `evosim_core.wasm` and initializes the real finite M1 reference environment.
- The map displays the 721 patch coordinates and relative L-aspartate stock from the Rust projection.
- Reset reinitializes the Rust state; Step and Run advance the Rust clock.
- The inspector displays engine version, world ID, snapshot revision, projection schema, transaction count and organism count.
- The old preview adapter and its counter-only state are no longer used.
- Generated WebAssembly is built into `web/public` and ignored by Git; it is not a hand-maintained binary.

## Runtime smoke test

`web/scripts/smoke-wasm.mjs` instantiates the compiled WebAssembly module in Node and exercises the actual Rust bridge. It asserts:

- the exported bridge contract exists;
- initialization returns renderer projection schema v3;
- the projected world ID is the M1 reference world;
- all 721 finite patches are present;
- every patch contains its exact-version L-aspartate inventory entry;
- the configured field retains exactly two stock levels, allocated across 663 background patches and 58 hotspot patches;
- no founder is fabricated during environment-only initialization;
- one bridge step advances the authoritative Rust tick from 0 to 1 without changing patch count.

## Verification

CI run [#48883822962](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48883822962) passed:

- Rust engine formatting, Clippy and tests;
- WebAssembly release compilation for `wasm32-unknown-unknown`;
- Node WebAssembly runtime smoke test;
- TypeScript typecheck and Vite production build.

The smoke test initially caught a renderer identity issue: world IDs were emitted using Rust debug formatting rather than the stable opaque ID value. The projection now exports the exact `WorldId` and `SnapshotId` strings.

## Real-browser verification

The GUI CI now installs Chromium and runs `web/scripts/browser-smoke.mjs` against the built Vite production preview. The test confirms the browser itself renders exactly 721 SVG patch circles from the WASM projection, shows 721 world patches and zero founder cells, advances the visible tick from 0 to 1 using the Step button, and emits no uncaught page errors. It captures `m1-reference-world.png` as a CI artifact.

CI run [#48884443986](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48884443986) passed native Rust checks, wasm32 compilation, Node WASM smoke, TypeScript/Vite production build, and Chromium browser smoke. The screenshot artifact is [available from the run](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48884443986/artifacts/16574180622).

## Limits — do not overstate this milestone

This proves that the real Rust M1 environment initializes in WebAssembly, the React frontend consumes its authoritative projection, and Chromium renders the 721-patch environment. It does not yet demonstrate M1.

There is still no initialized or published founder in this browser run; the verified screenshot correctly shows zero founder cells. The projection therefore correctly reports zero organisms. The bridge does not execute biological or environmental processes: Step advances only the foundation clock. The M1 founder remains blocked on explicit T0 materials, genome, machinery/capability instances, ATP and provenance, followed by strict validation and publication into the world.

## Next implementation gate

1. Run the web app in a real browser and inspect the 721-patch field, confirming the React view consumes the WASM projection rather than a mock.
2. Add the first strict, fully evidenced founder T0 input bundle using existing initializer and profile machinery; do not invent unresolved values to make the constructor pass.
3. Publish the validated founder into the authoritative finite world and verify occupancy/footprint constraints.
4. Confirm the same snapshot renders the founder's body geometry, structures and resource ownership in the browser.
5. Only then assess the visible M1 demonstration against the acceptance checklist.


## Follow-up browser verification — 2026-12-11

Added Playwright Chromium coverage and CI screenshot artifact. The browser test verifies the rendered patch count and live tick control, not merely WASM compilation or Node-side JSON. This closes the first visual-environment gate. The founder publication/rendering gate remains open.
