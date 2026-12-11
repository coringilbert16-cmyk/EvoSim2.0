# BCC209 — Reuse-first M1 integration audit

**Date:** 2026-12-11  
**Status:** Repository reuse audit completed; roadmap and mechanical plan corrected. No new runtime subsystem or biological parameter added.  
**Audited integration baseline:** `implementation/step-0-foundation`, plus open M1 PRs #110–#115.  
**Purpose:** Identify which approved M1 damage, repair, structure and renderer requirements can use existing engine machinery, and isolate the minimum missing connections.

## Executive finding

The project already contains substantial mechanical-response, structural-material accounting, transformation staging, transaction publication and repair-demand discovery machinery. The next work must connect these parts. Replacing them with parallel systems would duplicate authoritative state and increase the risk of inconsistent accounting.

The implemented pieces are not yet an end-to-end M1 demonstration. In particular, the mechanical module produces a bounded damage proposal; a caller must still construct the ordinary typed transformation proposal and commit it. Repair-demand discovery reports causal deficits but does not synthesize precursors, assemble PG or schedule D8.

## Reuse map

| Requirement | Existing owner/API | What is already implemented | Remaining connection |
|---|---|---|---|
| Body geometry and named regions | `body_geometry.rs` — `OrganismBodyGeometry` | Profile/version-pinned capsule geometry and surface regions | Use existing regions as mechanical event targets; do not create another body geometry model |
| Structure composition and condition | `organism.rs` — `StructureState` | Versioned structure identity, composition, architecture, integrity/function and local surface condition | Production founder must instantiate the approved structures with finite material |
| Authoritative PG regional material | `StructureRegionMaterialAllocation` | PG-only regional partition; validates exact sum against parent composition | Seed actual founder allocations; do not add another wall inventory |
| Regional PG changes | `StructureState::apply_regional_material_change` | Returns a validated replacement and updates region and parent composition together | Invoke only through ordinary candidate staging/atomic publication |
| Transverse bending | `mechanics.rs` — `TransverseBendingEvent` | Discrete deterministic event with explicit region, applied moment and tension/compression side | Bind event to actual founder structures and selected profile inputs |
| Local stress | `derive_event_structure_response` | Uses each structure's explicit load share and section modulus; no equal-load assumption | Supply production, evidence-backed geometry/load-share values |
| Failure comparison | `assess_mechanical_failure` | Requires matching tensile/compressive failure mode and reports excess stress | Supply profile-selected failure properties for both structures |
| Material deficit proposal | `derive_localized_mechanical_damage_deficit` | Scales a reference deficit proportionally to excess stress and caps it at available exact material | Call for actual M1 state and translate result into a typed transformation proposal |
| Mechanical profile inputs | `profile.rs` — strength, section geometry, load share and damage-yield declarations | Versioned, provenance-bearing declarations and founder-profile validation | Select production values; independently derive effective structural resistance rather than treating a raw property as the complete structure resistance |
| Regional operation representation | `transformation.rs` — `TransformationRegionalStructureEffect` | Typed material insert/remove plus expected/next local integrity/function | Build the damage/repair proposal with matching assembled-structure material ports and explicit waste disposition |
| Candidate staging | `runtime/transformation_effects.rs` | Verifies regional effects match the corresponding typed ports; applies grouped material and condition changes to an isolated candidate | Connect the mechanical proposal adapter to this existing staging path |
| Atomic publication | `SimulationState::commit_transformation`, runtime candidate commit and AUD-089 transaction registry | Validates exact run-pinned definitions, execution context, commit scope and state-change evidence; publishes candidate and records transaction | Provide the exact damage operation request, execution and transaction record; test late failure and replay |
| Repair demand | `regional_repair.rs` — `RegionalRepairDemand::discover` | Reconstructs outstanding region/material/version/quantity deficits from committed damage transactions since the latest repair | Feed exact demand into D6/D7/D8; do not create a second demand ledger |
| Chemical synthesis | Shared transformation engine and profile-pinned D6 route definitions | Typed mDAP route definitions and generic proposal/commit machinery | Finite inputs, enzyme/catalytic capability, executable flux and energy/cofactor closure |
| Renderer | Existing web preview/control-center scaffolding | No authoritative biological organism renderer or Rust snapshot/event bridge | Consume committed engine-owned geometry, structure and damage/repair state |

## Important implementation boundaries

### Mechanical calculation is not a committed damage operation

The mechanical module is a deterministic calculation layer. It does not mutate organism state. It yields a `LocalizedMechanicalDamageDeficit` containing structure kind, material reference, region, excess stress, requested deficit and bounded deficit.

The ordinary transformation/transaction machinery is already proven with a synthetic damage fixture in PR #106. That test manually constructs the typed proposal and verifies multiple regional PG material removals, matching waste outputs to the aqueous environment, one local condition transition, transaction evidence matching, stale-snapshot and overdraw rejection, successful atomic publication, and replay protection. It exercises the VersionedState candidate/AUD-089 commit boundary; it does not exercise the full SimulationState run-pinned profile/material validation wrapper. Therefore the regional candidate/transaction mechanism does not need to be rebuilt or re-proven. What is not yet demonstrated is the automatic connection from the real mechanics calculation result to that proposal and the full run-level commit wrapper.

The remaining code is a narrow adapter/orchestrator that:

1. resolves the actual founder structure, region, local available material and exact profile declarations;
2. evaluates the transverse-bending event for each declared load-bearing structure independently;
3. produces a damage proposal only when the matching failure mode is exceeded;
4. creates ordinary consumed assembled-structure material input effects and matching regional remove/condition effects;
5. accounts for shed material through an explicit supported waste destination (or rejects until that destination is defined);
6. constructs the normal operation request, execution evidence and AUD-089 transaction;
7. calls the existing `SimulationState::commit_transformation` path; and
8. adds an integration test proving the actual mechanical result drives the already-tested proposal/commit path, then exercises the full run-pinned SimulationState commit wrapper without duplicating or changing the accounting rules.

No new damage ledger, state owner or commit coordinator is warranted.

### Structural resistance is not yet derived from the structure

The current profile declarations provide a selected constituent failure-strength property, section modulus, load share and excess-stress-to-material-deficit calibration. These are useful inputs, but they do not constitute a general derivation of effective resistance from a structure's full composition and spatial organization.

The next mechanics work must first establish whether the current declared constituent represents the entire coarse structure for this initial profile or whether an evidence-supported composite derivation is required. Do not invent constituent strength values, scaffold mass, section modulus, load share or yield coefficients. Unknown inputs remain explicitly unresolved and block production readiness.

### Regional structure support is PG-specific

The existing authoritative regional material partition and update operation explicitly support the PG sacculus. The MReB-like internal assembly has a coarse architecture declaration but no equivalent metric spatial/constituent allocation. Do not generalize PG regional accounting prematurely or duplicate it for the scaffold. First establish the minimum internal structure state actually needed for the selected M1 load path.

### Repair is demand discovery, not yet a repair workflow

The repair-demand finder uses committed transaction records and local condition transitions. It preserves exact material identity/version and quantity basis and closes an earlier damage episode when a qualifying repair transaction is observed.

It does not execute D6 synthesis, D7 assembly/incorporation or D8 scheduling. The correct next step is to pass its result to the existing typed chemistry/assembly operation path, retaining independent atomic child operations and exact causal linkage.

## Founder and renderer gaps

- The repository has founder seed-envelope construction and profile validation, but no production M1 founder initializer that assembles the approved membrane, PG sacculus and MReB-like scaffold with finite T0 inventories and region allocations.
- The 2.0 µm by 0.8 µm capsule and 2D footprint projection already exist. Do not create another geometry system.
- The MReB reference binding is profile-scoped evidence. The ~17,000 molecule slow-growth estimate is the total cellular pool, not the scaffold-incorporated fraction or a finite structural allocation.
- Metric scaffold fraction, filament geometry and mechanical resistance remain unresolved. Existing MReB wrappers should be retained only as provenance/validation gates; further evidence abstraction is not the next priority.
- The renderer remains an empty-world/preview skeleton. It must consume engine-owned geometry, structure and transaction state; it must not invent its own wall/scaffold state.

## PR dependency reconciliation

PR #110 (founder structural readiness) and PR #111 (MReB material identity) originally targeted the same integration branch independently. PR #111 has now been retargeted to use PR #110's branch as its base; it is open, unmerged, and GitHub reports it mergeable after recalculation. PRs #112–#115 remain a stacked MReB sequence based on the preceding MReB branch heads. This is an intermediate dependency correction, not a merge or a completed ancestry rewrite. Before merging the stack, verify each downstream head includes the integrated #110/#111 state and resolve any overlapping founder-profile edits. No PR has been merged as part of this audit.

## Board synchronization

The authoritative tldraw planning board was located, but its editor was not available for a reliable page/card inspection or edit in this audit session. The repository documentation is corrected here; the board remains an explicit synchronization task and must not be marked updated.

## Next implementation order

1. Complete the branch/PR ancestry reconciliation without merging without owner approval.
2. Add the narrow mechanical-proposal-to-ordinary-transformation adapter and tests using synthetic fixtures only.
3. Add the missing mechanics-to-proposal adapter and one integration test that feeds its output into the already-tested synthetic AUD-089 regional-damage path.
4. Retain the existing PR #106 tests as the transaction acceptance baseline; do not duplicate them in a new subsystem.
5. Wire that operation to a real production M1 founder only after the founder initializer and evidence-backed inputs exist.
6. Connect transaction-derived repair demand to finite D6/D7 operations and D8 coordination.
7. Implement the renderer snapshot/event bridge against the same engine-owned state.
8. Qualify finite-resource viability and renderer reconciliation.

**M1 remains NOT DEMONSTRATED.** No new biological quantities, mechanical constants or production inventories were selected in this audit.
