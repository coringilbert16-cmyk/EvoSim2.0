# M1 current-state audit — 2026-12-11

**Audited branch:** `implementation/step-0-foundation`  
**Audited head:** `498ddc0b9142be17bd96419c8103887193206f78`  
**PR:** [#119](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/119), open and draft, targeting `main`  
**Status:** M1 NOT DEMONSTRATED.

## Executive finding

The branch contains substantial, tested engine infrastructure. It does not contain a successfully initialized production M1 founder, a resource-complete production habitat, executable self-maintaining metabolism, finite-resource repair, or a browser renderer connected to authoritative Rust state.

The key distinction is between:
- a typed contract or calculation existing;
- a synthetic fixture proving a narrow operation;
- a production-profile operation running with evidence-backed values and finite owners;
- the complete reproducible M1 demonstration.

Only the first two categories are currently achieved for several major workstreams. Do not describe the organism as nearly autonomous or M1 as nearly passed.

## Verified branch, PR and CI state

- Branch head: `498ddc0b9142be17bd96419c8103887193206f78`.
- PR #119 is open/draft, targets `main`, and currently changes 296 files (+94,710 / -54). This is a broad integration delta, not a narrowly scoped renderer/founder change. It needs deliberate review/merge strategy; the earlier PRs merged into the integration branch are not individually merged into `main`.
- PRs #95, #97, #100, #106, #107, #109, #117 and #118 are closed/merged into `implementation/step-0-foundation`.
- GitHub check-runs on the audited head report Rust engine and GUI typecheck/build success. The kinetic implementation record reports 626 workspace tests, formatting and Clippy passing.
- These checks prove code quality for the tested branch. They do not prove biological viability or M1 acceptance.

## What is implemented

### Founder and structural state
- A strict `initialize_m1_founder_t0` function exists. It assembles a seed from explicit caller-supplied materials, genome, machinery realizers, capability instances, living condition and provenance, checking exact profile/material catalog pins and required structure/machinery declarations.
- It is not a production founder factory: no canonical M1 profile/catalog factory supplies a complete set of all 12 required machinery classes and execution-ready capability definitions; no production T0 genome, ATP/acquired stock, full machinery and provenance manifest is supplied; no complete run/bootstrap path successfully publishes the founder into the production world.
- Structural builders encode membrane PE/PG/cardiolipin, PG repeat-unit, MreB and UndP/UndPP carrier allocations, plus the 2.0 × 0.8 µm capsule geometry.
- The membrane family tokens and PG repeat-unit token are deliberate coarse-grained identities, not fully resolved molecular species/topology. The PG carrier token combines UndP/UndPP states.
- MreB needs explicit reconciliation: the baseline code assigns 8,000 molecule-equivalents to the cortical assembly as a provisional model allocation, while PR #118 and Issue #96 correctly say published whole-cell abundance is not evidence of scaffold-incorporated fraction or a finite scaffold inventory. Do not present 8,000 as measured scaffold stock or use it to derive resistance without resolving this assumption.

### Environment
- The actual reference-world builder constructs 721 finite hex patches, 1.0 nL aqueous volume each, 20 °C, pH 7.2, 101.325 kPa, closed boundary.
- The only populated production environmental material field is finite L-aspartate: 663 patches at 2 nM and 58 patches at 15 nM; total approximately 2.196 × 10^-15 mol.
- The hotspot field is a synthetic scenario assumption. L-aspartate D4 uptake remains disabled because no compatible execution-ready transporter/response law is established at those concentrations and conditions.
- Glucose, glutamine/glutamate, orthophosphate and the other required D6 inputs are not populated finite production stocks. Catalog identity is not inventory.
- D1–D5 integration tests use synthetic fixtures; they do not establish a complete production nutrient habitat or calibrated founder uptake.

### Mechanical damage
- `mechanics.rs` implements deterministic transverse-bending events, structure-specific stress from explicit load share and section modulus, tension/compression-matched failure assessment, and proportional excess-stress-to-material-deficit calculation bounded by exact regional material availability.
- The profile has typed, evidence/provenance-bearing declarations for strengths, section geometry, load shares and damage yield.
- The localized PG adapter creates a typed regional transformation proposal with matching PG debit, equal aqueous waste credit and Damaged/Impaired transition.
- The existing runtime stages and atomically commits these effects through the ordinary transaction path. Synthetic end-to-end tests exercise bending through commit and verify material/condition/waste effects, stale-state/replay/overdraw rejection and repair-demand traceability.
- Production M1 strengths, section geometry, load shares and damage-yield values are not selected. Effective resistance is not yet derived from each structure's actual constituent properties, composition and metric organization.
- The adapter is PG-only. Internal-scaffold damage is not yet supported by a corresponding regional material allocation/operation.
- Therefore: the synthetic PG damage transaction works; production M1 damage of independently modelled wall and scaffold is not qualified.

### Repair and metabolism
- `RegionalRepairDemand::discover` extracts exact outstanding PG deficits from committed causal damage transactions.
- It does not synthesize precursors, assemble PG, insert material or coordinate D8 repair.
- D1–D8 coverage remains incomplete. The shared transaction/evaluation foundation is reusable, but D6 is not an executable closed route, D7 assembly is incomplete, and D8 process coordination/repair is not executable.
- The selected mDAP succinylase route has transformation identities and material handoffs. The 11 enzyme capabilities (GlmS, GlmM, GlmU, LysC, Asd, DapA, DapB, DapD, DapC, DapE, DapF) map to 12 PG precursor transformations, with exact profile/runtime capability checks.
- This is pathway-to-machinery identity and runtime gating, not enzyme flux. `EvidenceBoundExtent` still receives an externally supplied extent.
- `catalytic_kinetics.rs` now stores typed evidence for mechanism class, substrate identities/Km, turnover number and assay conditions. It is not an executable rate law.
- GlmM's phospho-state and GlcN-1,6-diphosphate activation cycle remain unmodelled; the in-vivo source of initial phosphorylation is unresolved. DapB can use NADH or NADPH in reported studies; the current NADPH route is retained but must not imply exclusivity. Active enzyme abundance is missing, and most available assay data are outside 20 °C/pH 7.2. Do not extrapolate without evidence.
- Only FM06's PG precursor enzymes are mapped; the complete 12-class founder machinery requirement is not satisfied.

### Renderer
- `renderer_projection.rs` is a read-only Rust DTO and serializes to JSON.
- Current projection fields are limited: patch coordinates/temperature/pH/pressure and material-inventory count; organism position/heading/footprint and a body-geometry-present flag; transaction IDs/definition IDs and counts/domains of state changes.
- It does not export actual per-patch material identities/quantities, body dimensions, structure compositions/architectures/conditions, regional allocations, compartments, owner balances, or full transaction before/after material deltas.
- No WASM wrapper, local API or other browser transport bridge exists.
- `web/src/App.tsx` still instantiates `PreviewClient`; frontend snapshot type is only schema version, engine version, run ID, seed and tick. It increments a tick, not a Rust simulation.
- Consequently the UI cannot currently show the actual 721-patch world with an actual engine-created founder. A rendered preview/mockup does not count.

## Documentation and checklist reconciliation

- `docs/DEVELOPMENT-ROADMAP.md` is the master checklist. It records the mechanical pipeline and synthetic commit proof, and still correctly marks production founder, production calibration, finite source/startup budget, D6–D8 repair and engine-backed renderer as incomplete.
- The roadmap's latest M1 checkpoint predates the typed catalytic kinetic-evidence contract and the final GlmM/DapB literature reconciliation. This audit must be appended as the newer status checkpoint.
- `docs/M1-PROFILE-CAPABILITY-AUDIT.md` contains accurate later follow-up sections describing 11 enzyme capabilities, 12 transformations and runtime enforcement, but its opening conclusion and final “Remaining boundary” still describe the pre-catalytic state (no capabilities and no reaction binding). Those passages are stale and must be read as superseded.
- `docs/research/M1-MECHANICAL-STRUCTURAL-RESPONSE-AND-DAMAGE-PLAN.md` has a stale early summary saying the adapter/commit connection is missing; later §§21–22 correctly record the adapter and synthetic commit as implemented. The later status supersedes the early summary.
- `docs/M1-FOUNDER-T0-STRUCTURAL-BASELINE.md` labels the numerical structural allocations provisional, but its MreB 8,000 allocation must be reconciled against the later explicit warning that total cellular abundance is not scaffold-incorporated stock.
- `docs/M1-CATALYTIC-KINETICS-EVIDENCE-AUDIT.md` accurately states that evidence records do not calculate flux and identifies the GlmM, DapB, abundance and operating-condition gaps.
- Issue #96's original body is stale in places; its latest comment updates correctly state that the synthetic bending-to-commit pipeline exists and production calibration/repair/renderer remain open. Issue #67 and #88 remain open and their acceptance requirements are still applicable.
- The tldraw board is authoritative. Board metadata reports last updated 20:03:51 UTC, but the live editor did not expose an open board to the inspection tool in this audit. Therefore I could not independently inspect its current shapes/comments or verify synchronization of the later kinetic-evidence and 20:43 damage/renderer audit updates. No board edit is claimed. The board synchronization gate remains open.

## Firm M1 status

| Gate | Status |
|---|---|
| 721-patch finite reference world | Implemented |
| Finite L-aspartate field | Implemented; uptake disabled |
| Founder structural baseline builders | Implemented with provisional coarse-grained allocations |
| Strict founder seed initializer | Implemented; no complete production inputs/profile factory |
| Canonical 12-class M1 profile/catalog | Not complete |
| D1–D5 production biological run | Not demonstrated; tests use synthetic fixtures |
| D6 finite-input and catalytic flux | Not executable |
| D7 PG assembly/incorporation | Not closed |
| D8 finite-resource repair | Not executable |
| Synthetic localized PG damage transaction | Implemented and tested |
| Production wall/scaffold mechanics | Not calibrated or qualified |
| Rust renderer DTO + JSON | Implemented, narrow payload |
| Browser bridge and live engine renderer | Not implemented |
| Reproducible visible founder run | Not achieved |
| M1 acceptance | **NOT DEMONSTRATED** |

## Correct remaining work, in dependency order

1. **Resolve founder/profile input closure.** Build the canonical profile/catalog factory only from complete, exact, evidence-backed definitions. Reconcile the MreB scaffold allocation. Supply a valid genome, all required machinery/capability instances, ATP/acquired stock and owner provenance. Make the strict initializer produce a valid run-level founder, not merely a locally valid seed.
2. **Expand and bridge the renderer now.** Extend the Rust DTO to expose authoritative world material inventories, body geometry, structure architectures/compositions/conditions/regional allocations, evidence status and transaction deltas. Implement the narrowest supported WASM or local API bridge, replace PreviewClient for engine-backed mode, and render the real world plus T0 founder. Keep unresolved fields explicitly unresolved.
3. **Close finite environmental and bootstrap resources.** Keep unsupported D4 uptake disabled. Select finite sources and budgets only with provenance and compatible transport/route evidence; close ATP, NADPH, cofactors, pyruvate, succinyl-CoA, glutamate and coproduct owners.
4. **Make the selected PG pathway produce real flux.** Represent required enzyme states/activators, establish active enzyme abundance with provenance, bind kinetic records to exact profile versions, and implement mechanism-specific rate laws with validated operating domains. Do not use uncorrected 37 °C values at 20 °C.
5. **Complete D6, D7 and D8.** Execute finite precursor synthesis, structural assembly/incorporation and repair coordination through existing transformation/transaction ownership. Demonstrate repair from the exact transaction-derived deficit.
6. **Qualify production mechanics.** Derive independent wall and scaffold load/resistance from evidence-backed constituent properties, actual metric geometry and organization. Define production disturbance and yield calibration; add scaffold regional damage only when its material ownership contract supports it.
7. **Run the acceptance demonstration.** Deterministically initialize, render and step the founder in the finite world; inspect real acquisition/metabolism, damage and repair; reconcile every displayed quantity with engine owners and committed transactions; verify rollback and replay.

## Immediate priority

Do not add more disconnected pathway abstractions. First get a valid engine-created founder and its real environment visible through the renderer. This is the fastest way to expose missing founder fields and to stop developing biological behavior that cannot yet be inspected. In parallel, retain the already-tested synthetic damage path and close its production profile inputs only when the founder structure is real.

**Acceptance rule:** M1 passes only when a reproducible Rust-engine run visibly renders the actual founder in the actual environment, and the displayed biological/material changes reconcile to authoritative engine state and transactions.
 
## Implementation progress after this audit — 2026-12-11

The approved next workstream has begun. Code changes are on the same implementation branch and remain part of draft PR #119.

### Canonical founder profile assembly

- Added `crates/evosim-core/src/m1_profile.rs` and exported it from the core crate.
- `build_m1_founder_profile_catalog` now assembles one exact-version M1 profile catalog entry.
- It declares the three required structure architectures and all twelve required M1 machinery classes.
- It composes the existing 11-enzyme/12-transformation PG precursor pathway for FM06.
- It requires caller-supplied, exact-profile, approved/derived non-FM06 transport capability definitions for each of the other eleven machinery classes.
- It fails closed if any non-FM06 class is missing, if an FM06 transport capability is supplied instead of the curated catalytic pathway, or if a supplied capability's substrate/response-law evidence is not execution-ready.
- Tests cover missing-class rejection and complete profile closure using explicitly test-only fixtures. Those fixtures are not production biological assignments.
- This is a profile assembly factory, not a production founder initializer. The eleven non-PG capabilities, genome, T0 material/ATP stocks, realizer instances and provenance still need actual inputs.

### Authoritative renderer projection v2

- Expanded `renderer_projection.rs` to schema version 2.
- Environmental patches now export exact material ID/version/quantity/basis and explicit phase allocations when represented.
- Organisms now export analytic body dimensions/status/derived volume and surface area; structure architecture, integrity, function, composition, material entries, surface conditions and regional allocations; PG carrier partitions; R1–R10 resource-pool knowledge states and present material entries; ATP; acquired/product/cytosolic owner inventories; machinery realizers and capability instances; genome identity/version/integrity/profile binding; lifecycle state.
- Material quantity values are encoded as decimal strings with an explicit basis to preserve integer counts without floating-point precision loss.
- Unknown, unresolved and aggregate-only resource states remain explicitly labelled; the projection does not turn them into fabricated empty or exact inventories.
- The projection remains read-only and derives directly from the authoritative snapshot.

### Verification and remaining boundary

- CI run #48874358912 passed for the canonical profile factory (Rust engine and GUI).
- CI run #48874533769 passed for the expanded renderer projection (Rust engine and GUI).
- No browser/WASM/API bridge has been added yet; the frontend still uses PreviewClient. No production founder has been initialized or rendered.
- The authoritative tldraw board could not be edited because its live view remained in loading state. Board synchronization remains outstanding.

The immediate next implementation target is now to populate the non-FM06 capability inputs from existing approved contracts and evidence, then supply the real founder T0 material/genome/ATP/provenance inputs. In parallel, build the narrowest browser bridge against renderer projection v2; do not create a second simulation engine.


### Profile factory input generalization — 2026-12-11

The first profile-factory draft required transport capability definitions for all eleven non-FM06 classes. That was too restrictive because some non-FM06 functions may be catalytic. The factory has been corrected: `M1FounderProfileInputs` accepts both transport and catalytic capability definitions, plus the exact transformation definitions and dependency handoffs required by any supplied catalytic capabilities. It verifies execution-ready evidence and requires every supplied non-FM06 transformation as part of the profile. FM06 remains owned by the curated PG precursor pathway. This avoids assuming that every non-FM06 machinery class is a transporter.
