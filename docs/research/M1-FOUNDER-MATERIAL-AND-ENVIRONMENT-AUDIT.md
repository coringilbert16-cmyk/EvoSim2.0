# M1 founder-material and environment audit

**Date:** 2026-12-11  
**Branch reviewed:** `implementation/step-0-foundation`  
**Status:** Audit completed; production founder and renderer demonstration remain blocked.

## Acceptance principle

M1 is not demonstrated by a founder data structure, unit tests, a preview animation, or an unrendered engine run. The acceptance evidence must be one reproducible run in which the finite environment and the founder are both initialized by the Rust engine, the founder is visibly rendered from that same authoritative state, and its resource transfers, reactions, damage and repair (as included in the M1 scope) are inspectable and reconcile to engine transactions.

The renderer is a required observability boundary, not an optional illustration. It must not invent or independently simulate biological state.

## 1. Founder material audit

| Founder component / pool | What exists in code or evidence | What is still missing for production T0 |
|---|---|---|
| Cell body geometry | Exact-profile-bound capsule geometry is supported; the accepted baseline is 2.0 µm total length × 0.8 µm diameter. Geometry derives an analytic volume and surface area. | Geometry alone does not specify membrane or wall material quantity. |
| Cytoplasmic membrane | A typed membrane structure and profile architecture declaration exist. Generic membrane-composition material identity is used in fixtures. | Production lipid/constituent identities, exact versions, finite T0 quantities, composition ratios, and a defensible surface-area-to-mass/thickness basis. |
| Peptidoglycan sacculus | Typed PG structure, surface regions, regional material allocations and damage transactions exist. | Production PG constituent identity/quantity, coverage, thickness or areal density, and regional allocation. Synthetic test masses are not biological calibration. |
| MreB-like scaffold | Profile-scoped E. coli K-12 MreB identity exists (347 aa; 36,958 Da). A slow-growth total-cell abundance reference of approximately 17,000 molecules/cell is recorded. | The scaffold-incorporated fraction and metric filament organization are explicitly unresolved. The total-cell pool cannot be treated as scaffold stock. No finite scaffold mass or mechanical resistance can be assigned yet. |
| Peptidoglycan carrier | The aggregate supports carrier state and the chemistry catalog has some candidate route identities. | Exact carrier identity/version, finite T0 quantity, lipid-linked intermediate ownership and recycling budget. |
| Cytosolic metabolites / ATP | Typed intracellular resource pools and one authoritative ATP reserve exist. | Production T0 amounts, finite startup ATP and redox/cofactor budgets are not selected. Test fixtures with zero ATP or explicitly absent pools are not production founder state. |
| Heritable information / machinery | Profile binding, capability definitions/instances, machinery hosting and readiness checks exist. | Production founder initializer must instantiate the exact selected profile/version, genome/material, required capability machinery and finite constituent allocations. |
| Provenance and publication | Founder seed envelope, provenance records and non-publishing readiness checks exist. | The envelope wraps an already-constructed aggregate; it is not a production constructor. Acquired-material provenance, profile requiredness and bootstrap feasibility are not yet fully closed. |

### Founder conclusion

There is no production M1 founder initializer today. The existing code is useful infrastructure: it validates profile compatibility, structure architecture, capability expression, material references and readiness. It must be wired into a constructor that creates one coherent organism aggregate using exact profile/catalog versions and finite material owners.

The initializer must fail closed on unresolved mandatory quantities. It must not fill gaps with test fixture values, the total MreB pool, or implicit/unlimited seed stock.

## 2. Environment audit

### What is actually materialized

The production M1 world builder creates a deterministic, closed, one-layer world with 721 patches on a radius-15 axial grid. Each patch has a 1.0 nL aqueous phase allocation. The initial conditions are 20 °C, pH 7.2 and 101.325 kPa.

The only populated environmental material field is L-aspartate:
- 663 patches at 2 nM background;
- 58 patches at 15 nM synthetic hotspots in three clusters;
- total finite inventory: approximately 2.196 × 10^-15 mol.

The 2 nM background has Lake Zurich evidence context; hotspot concentration, count and cluster placement are explicit synthetic scenario choices. The finite quantity is calculated from concentration × the explicit 1.0 nL patch volume.

The approved initial-state policy omits suspended mineral solids. The full patch capacity is therefore assigned to the aqueous phase; no aqueous displacement calculation is needed or authorized for M1's current initial state.

### What exists only as identity or research evidence

The versioned material catalog includes identities for glucose, L-glutamine, L-glutamate, orthophosphate, ATP, ADP, NADPH, pyruvate, succinyl-CoA, Mg2+, PLP(2−), Zn2+ and selected DAP-pathway intermediates. Catalog membership is not stock.

Research provides candidate context for some environmental analytes, but no approved finite production fields or patch distributions have been selected for glucose, glutamine/glutamate or orthophosphate. The evidence does not justify converting total dissolved free amino acids into a glutamate amount, treating SRP as free orthophosphate, or treating total hexoses as glucose.

### Access is a separate gate from presence

- Environmental L-aspartate is present, but D4 uptake remains disabled: no profile-compatible execution-ready transporter/response law is established at the approved 2–15 nM range and 20 °C/pH 7.2 context.
- Glucose, glutamine/glutamate and orthophosphate do not yet have production finite source fields. Their uptake routes and energetic costs must be independently supported and profile-bound.
- The world is closed and finite. No hidden replenishment or implicit resource supply is permitted.

### Environment conclusion

The world geometry and physical conditions are instantiated, and one environmental chemical field is genuinely finite and materialized. It is not yet a resource-complete habitat for the selected founder. The source manifest and uptake/accessibility contracts must be closed before the organism can demonstrate sustained resource acquisition and metabolism.

## 3. Renderer audit

The current `web/src/App.tsx` explicitly instantiates `PreviewClient`. That adapter only increments a tick and stores a seed/run ID. The UI displays an empty-world placeholder and says biological systems are not implemented. It has no Rust/WASM or local engine bridge and no authoritative organism/environment snapshot.

Therefore no current UI display can count as the founder existing in its environment. The renderer must consume versioned snapshots/events from the same committed Rust state used by simulation and tests. It must show:
- the 721-patch environment and its finite per-patch material inventories;
- the founder's body, membrane, PG wall, internal scaffold and compartments, with wall geometry/condition changes driven by engine state;
- material transfers and pathway products with source debit and destination credit;
- exact amounts, units, owners, revisions, transaction/provenance IDs and unresolved values;
- committed, rejected and rolled-back operations;
- deterministic run playback and before/after inspection.

The existing issue #67 acceptance criteria correctly describe this requirement. It is a core M1 gate.

## 4. Critical blockers and order of work

1. **Founder T0 manifest:** settle evidence-backed finite membrane composition, PG quantity/coverage, MreB scaffold fraction/organization, carrier and startup intracellular pools. Keep unknowns explicitly unresolved.
2. **Environmental source manifest:** retain the approved L-aspartate field; select and materialize only defensible finite source fields for glucose, glutamine/glutamate, orthophosphate and any other required inputs. Pin exact material/catalog versions, per-patch quantity, provenance and configuration/run.
3. **Transport and metabolic closure:** connect only profile-compatible, evidence-complete uptake and pathway realizers. Reconcile ATP, NADPH, cofactors, coproducts and finite horizon. D6/PG chemistry catalog is not yet complete.
4. **Production founder constructor:** construct the exact profile-bound aggregate from the T0 manifest and run-pinned catalogs; reject incomplete budgets.
5. **Engine-backed renderer:** define the versioned snapshot/event boundary from authoritative Rust state, implement the narrow engine bridge, and render the same founder/environment state. Do not build a second frontend simulation.
6. **Visible M1 acceptance run:** initialize, render, step and inspect a deterministic finite-resource run; demonstrate acquisition/metabolism and the approved mechanical damage/repair loop as required by M1; reconcile every displayed quantity to transactions and show rollback integrity.

## 5. Non-negotiable acceptance rule

**If the founder cannot be seen in the actual environment, driven by the authoritative engine state, M1 has not passed.** A static mockup, preview adapter, test fixture, or screenshot without a reproducible engine-backed run is not sufficient.

## Source files and governing issues

- `crates/evosim-core/src/founder.rs`
- `crates/evosim-core/src/founder_profile.rs`
- `crates/evosim-core/src/m1_catalog.rs`
- `crates/evosim-core/src/m1_catalog/mreb_reference.rs`
- `crates/evosim-core/src/m1_initial_field.rs`
- `crates/evosim-core/src/m1_world.rs`
- `crates/evosim-core/src/m1_configuration.rs`
- `web/src/App.tsx`, `web/src/simulation/previewClient.ts`
- GitHub Issues #96 (founder/structure), #88 (finite environment and D6 inputs), #67 (engine-backed renderer).


## 2026-12-11 follow-up — corrected implementation status

This audit predates several implementation increments. The following statements above are now stale and must not be used as the current status:

- **Founder initializer:** a strict `initialize_m1_founder_t0` constructor now exists in `crates/evosim-core/src/m1_founder_initializer.rs`. It reuses the current organism/material/structure owners, builds the finite structural baseline and PG carrier, binds geometry and genome to the exact profile version, checks exact catalogs/provenance, and validates the founder profile. It is not yet possible to supply a complete production input bundle because the eleven non-FM06 capability definitions, positive startup ATP, positive finite acquired-material stock, exact R10/genome-carrier identity, and complete source/bootstrap evidence are not closed.
- **Environment renderer:** the former `PreviewClient` and empty-world placeholder have been removed. The React app now loads the Rust engine compiled to WebAssembly and consumes schema-v3 projection JSON from the authoritative `SimulationState`. Playwright Chromium CI verifies all 721 SVG patches, the visible L-aspartate field, the Step control advancing the Rust tick, and zero fabricated founders. See `docs/research/M1-BROWSER-RUST-WASM-BRIDGE-2026-12-11.md` and the screenshot artifact in CI run #48884443986.
- **Current founder visibility:** the environment is now genuinely visible in the browser, but the organism count remains zero. The React view does not yet render an organism footprint/body overlay.

The strict constructor is not equivalent to a publishable founder. The existing `assess_founder_batch_integrated` remains read-only preflight and currently retains unresolved source-provenance/profile-compatibility and profile-requiredness/bootstrap-feasibility domains. No founder has been published into the world.

The current exact blocker inventory and work order are recorded in `docs/research/M1-FOUNDER-T0-READINESS-AUDIT-2026-12-11.md`. The next work is to close the actual profile/T0 inputs and publication gates without promoting test-only capability fixtures or inventing ATP/acquired-stock quantities.


## 2026-12-12 status correction

This document is a historical audit snapshot. The following statements above are superseded:
- A strict T0 constructor now exists in `m1_founder_initializer.rs`; the current blocker is the absence of a complete production input bundle, not absence of an initializer.
- The browser now uses the Rust/WASM bridge and renders the actual 721-patch M1 reference environment. The old preview-only client description is obsolete.
- The browser still reports zero founder organisms; no founder has been published or visibly rendered.

See [M1 founder T0 readiness audit](M1-FOUNDER-T0-READINESS-AUDIT-2026-12-11.md), [M1 browser Rust/WASM bridge](M1-BROWSER-RUST-WASM-BRIDGE-2026-12-11.md), and [2026-12-12 project-intent cross-artifact audit](M1-PROJECT-INTENT-CROSS-ARTIFACT-AUDIT-2026-12-12.md).

The 8,000-MReB scaffold allocation described in this historical document must not be treated as resolved: BCC206 explicitly leaves scaffold incorporation unresolved. D1 remains the approved passive/facilitated whole-glucose route, not E. coli PTS.
