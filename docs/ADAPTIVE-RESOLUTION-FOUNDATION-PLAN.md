# Adaptive-Resolution Foundation — M1 Implementation Plan

**Status (superseding checkpoint, 2026-12-10):** Foundation is sufficient to proceed with M1. ARF-1 is sufficient for current APIs; ARF-2 and ARF-3 remain partial with explicitly deferred limits. M1 D1–D5 integration is merged and CI-verified. D6–D8 and M1 viability remain open.  
**Active branch:** `implementation/step-0-foundation` (integration head `fd5215199a754d0e3b393464d68f7ed210299c0f`, 2026-12-10)  
**Authority:** EvoSim2.0 tldraw planning board; this document is the durable engineering plan and acceptance checklist. **Execution checklist:** [GitHub Issue #14](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/14).  
**Scope:** General biological simulation foundation. Prokaryotic biology remains the first organism configuration, not the universal model of life.

## 1. Decision and sequencing

EvoSim2.0 will use **adaptive, multi-resolution biological representation**. The simulation must not require every organism or process to instantiate dozens or hundreds of detailed chemical species. Resolution is selected according to the question, available evidence, and biological consequences that must be preserved.

The implementation sequence is:

1. Pause expansion of detailed biochemical inventories and pathways except where needed to test the abstraction boundary.
2. Establish a resolution model and compatibility/refinement rules over the current material, pool, composition, transformation and transaction foundations.
3. Prove the model against existing R1–R10 resource pathways and the Glm/UDP-GlcNAc detailed pathway as a stress-test.
4. Migrate D1–D8 incrementally, preserving working resource pathways and transaction semantics.
5. Resume biochemical pathway closure only after aggregate/detailed interoperability and conservation are demonstrated.

This is a staged refactor, **not** a wholesale rewrite and **not** a requirement to finish the old M1 representation first.

## 2. Non-negotiable representation rules

### 2.1 Resolution is contextual, not organism identity

- Resolution belongs to simulation/experiment configuration and individual state or process representation, not permanently to an organism type.
- A single simulation may contain cells at different resolutions.
- One cell may use aggregate pools for ordinary metabolism and finer detail for a selected pathway.
- Resolution may be refined or coarsened during a run only through explicit, validated state transformations.
- The prokaryotic M1 profile is one configuration of a general biological engine.

### 2.2 Quantities and composition

A resource representation must distinguish:
- **Absolute quantity** in a canonical, dimensioned unit (the conserved accounting basis).
- **Normalized composition fractions** when composition is known or bounded.
- **Concentration/activity** only when compatible volume, phase and evidence support it.
- **Functional availability/accessibility** as a distinct property from total inventory.
- **Capacity/occupancy** where a finite pool or structure has a real capacity.
- **Uncertainty / information loss** when the aggregate does not identify exact constituents.

Percentages are useful composition descriptors, but never replace absolute quantities. Fractions must be normalized and tied to a declared composition basis. Unknown species must not be fabricated by splitting an aggregate into guessed percentages.

### 2.3 R1–R10 remain universal functional accounting categories

R1–R10 describe biological function, not a universal list of chemical identities. Keep the ten categories stable. Their pool contents may be represented by:
- aggregate functional pool;
- functional sub-pools;
- identified material/compound inventories;
- selected detailed chemical species.

Do not force metabolites, cofactors, protons, water, or coproducts into R1–R10 merely to simplify bookkeeping. Preserve separate material/energy accounting where the current contracts require it.

### 2.4 Safe aggregate transformations

An aggregate is not chemically interchangeable with every possible constituent. A transformation may execute at aggregate resolution only if its required behavior and all declared conservation constraints are valid at that resolution.

If a transformation requires a distinction hidden by the current aggregate, it must:
1. request/require refinement with explicit evidence and a defined mapping, or
2. return blocked/unresolved without changing state.

Never silently assume a substrate identity, composition, stoichiometry, energy yield, or reaction direction.

### 2.5 Conservation and transaction guarantees

- Preserve the existing read-only evaluation and atomic commit boundary.
- Refinement/coarsening must conserve every represented constituent and quantity, with explicit residuals and uncertainty.
- A failed refinement, transformation, or multi-owner commit has no partial effects.
- Aggregate and detailed ledgers must reconcile to the same canonical accounting boundary.
- Energy/ATP remains explicit; material abundance or percentages must not imply free energy.
- Material identity/version and provenance remain pinned where exact identity is required.

## 3. Existing foundations to reuse (verify before extending)

Repository inspection identified these existing concepts:
- `InternalResourceType`: R1–R10 functional categories.
- `ResourcePoolState`: functional pool abstraction.
- `MaterialDefinition`: material identity, with chemical identity optional.
- `HeterogeneousComposition`: fractional constituent composition.
- `MaterialQuantity`: dimensioned quantity support (moles, mass, counts).
- `MaterialInventoryEntry`: exact material identity/version and quantity.
- `MaterialCatalog`: immutable, exact-version material resolution and composition validation.
- `TransformationDefinition`: shared typed input/output ports and accounting.
- `SimulationRuntimeState`: explicit owner resolution and isolated atomic effect staging/commit.
- Existing capability/profile and D1–D8 contracts.

These are reuse candidates, not proof that adaptive resolution is implemented. The first code increment must inspect actual APIs and tests on the active branch before choosing fields or introducing new types. Prefer extending the narrowest correct abstraction over duplicating catalogs, quantity types, owner references, or transaction machinery.

## 4. Foundation work packages and acceptance checklist

### ARF-1 — Contract and state model
- [ ] Map current material, pool, composition, quantity, inventory, transformation and runtime types to this contract.
- [ ] Define explicit resolution levels as a versioned, extensible model (names/levels must not hard-code only three levels if later evidence needs more).
- [ ] Define where resolution policy is owned: run/experiment defaults plus per-state/process overrides.
- [ ] Define aggregate, functional-subpool, identified-material and detailed-species representation semantics.
- [ ] Define absolute quantity, composition basis/fractions, optional concentration, availability, capacity and uncertainty semantics.
- [ ] Define legal and illegal resolution transitions and exact provenance requirements.
- [ ] Record unresolved scientific parameters as unresolved; do not invent values.

**Gate:** API/schema review demonstrates mixed-resolution state is expressible without organism-type coupling or duplicate material identity.

### ARF-2 — Aggregate composition and refinement/coarsening
- [ ] Validate fractions, units, non-negativity, completeness/partial-composition semantics and rounding tolerance.
- [ ] Define refinement from an aggregate only when evidence or constraints determine a valid allocation.
- [ ] Define coarsening as a conservative aggregation that retains the information needed by downstream transformations.
- [ ] Track unresolved composition and information loss explicitly.
- [ ] Reject impossible, ambiguous or non-conservative conversions without state mutation.
- [ ] Add property-based and edge-case tests for zero, tiny, large, partial and fully specified inventories.

**Gate:** round-trip tests reconcile all represented conserved quantities; unknown composition never becomes invented exact chemistry.

### ARF-3 — Transformation compatibility
- [ ] Declare the minimum resolution required by each transformation input/output and constraint.
- [ ] Allow aggregate-level execution only where the transformation is valid at aggregate resolution.
- [ ] Require refinement or fail closed when a hidden distinction affects substrate identity, stoichiometry, direction, energy or products.
- [ ] Preserve independent coproduct/output ports and exact material versions.
- [ ] Reconcile aggregate and detailed input/output effects through one transaction contract.
- [ ] Test mixed-resolution transformations and rejection/rollback paths.

**Gate:** same valid operation conserves material/energy across supported resolutions; unsupported aggregation is rejected explicitly.

### ARF-4 — R1–R10 and D1–D8 integration
- [ ] Map R1–R10 pools to adaptive representations without changing their functional meaning.
- [ ] Verify environment → acquisition → acquired material → internal pools → transformations → products/structures → release/recycling pathways.
- [ ] Migrate D1–D8 incrementally; do not replace working resource pathways with disconnected abstractions.
- [ ] Keep process coordination separate from individual atomic transactions.
- [ ] Ensure source inventories, accessibility, phase, quantities and ownership remain explicit.
- [ ] Verify each D pathway has end-to-end material effects, not just a definition/catalog entry.

**Gate:** an end-to-end resource can flow through the relevant D1–D8 operations with reconciled ledgers and rollback tests.

### ARF-5 — Detailed pathway stress test
- [ ] Retain the existing 12-species Glm catalog as a detailed test fixture, not the default resolution for all cells.
- [ ] Verify aggregate R-pool representation can coexist with selected exact Glm species.
- [ ] Define the evidence-backed refinement boundary for the Glm steps and coproducts.
- [ ] Ensure ATP, proton, CoA, diphosphate and other non-R resource accounting is not hidden inside R1–R10.
- [ ] Do not claim pathway flux or viability from catalog/definition presence alone.

**Gate:** a mixed-resolution Glm pathway test passes composition, stoichiometry, quantity and transaction invariants.

### ARF-6 — Performance and population scaling
- [ ] Avoid per-cell instantiation of inactive detailed species/pathways.
- [ ] Share immutable versioned definitions/catalogs across cells and runs where valid.
- [ ] Batch homogeneous aggregate operations where deterministic semantics permit.
- [ ] Benchmark representative workloads at hundreds and thousands of cells.
- [ ] Measure memory, update cost and refinement overhead against a documented baseline.
- [ ] Ensure adaptive resolution does not change deterministic outcomes except where an explicitly selected model approximation does so.

**Gate:** measured scaling supports population simulation; no unsubstantiated performance claim.

### ARF-7 — Documentation, traceability and release readiness
- [ ] Keep this plan, the tldraw board, roadmap/checklist and code status synchronized.
- [ ] Link each completed checklist item to implementation paths, tests and CI evidence.
- [ ] Update the Decision Status Register only for actual approved decisions; do not promote implementation assumptions into scientific decisions.
- [ ] Update the Cross-Artifact Audit when inconsistencies are found and resolved.
- [ ] Preserve the general-biology requirement and prokaryotic-first configuration boundary.
- [ ] Mark each gate PASS/BLOCKED/NOT STARTED with evidence.

**Gate:** board, repository plan/checklist, roadmap, source and tests agree; no claimed completion without evidence.

## 5. First implementation target

The first implementation target is **ARF-1 plus the smallest ARF-2 vertical slice**, using existing resource-pool and heterogeneous-composition APIs. Do not start by adding more chemical species or implementing the remaining Glm reactions. The vertical slice must prove:
- an aggregate pool with absolute quantity;
- optional known/partial fractional composition;
- explicit unknown/uncertainty;
- a safe refinement when evidence is sufficient;
- rejection when evidence is insufficient;
- conservation and atomic rollback.

Then connect this slice to one existing resource pathway before broad migration.

## 6. Explicitly deferred

Until the foundation gates are met:
- expanding the universal chemical species inventory;
- requiring molecule-by-molecule resolution for all cells;
- detailed ODE/kinetic modeling for every reaction;
- wholesale migration or replacement of M1;
- claiming M1 viability, sustained flux or complete D1–D8 execution from catalog/definition infrastructure alone.

## 7. Handoff / resume instructions

At the start of a future session:
1. Read this file first.
2. Read the linked tldraw board and verify its latest state.
3. Read the active branch head and current roadmap/checklist status.
4. Inspect the source paths listed in Section 3; confirm they still exist and have not changed.
5. Continue at the first unchecked item whose prerequisites are satisfied.
6. Run focused tests, then workspace/GUI CI as applicable.
7. Update this file and the board/checklist with evidence, not recollection.

**Current status at plan creation:** Decision and sequence approved; existing primitives identified; adaptive-resolution runtime contract, tests and migration are not yet implemented or verified.


## Implementation log — first vertical slice (2026-12-08)

**Branch:** `feature/adaptive-resolution-foundation`

Implemented in `crates/evosim-core/src/resolution.rs` and registered from `lib.rs`:
- Versioned `AdaptiveResolutionPolicy` with default/maximum resolution bounds and explicit refinement/coarsening switches.
- Ordered levels: aggregate pool, functional subpool, identified material, detailed chemical species.
- `AdaptiveMaterialPool` stores an absolute `MaterialQuantity`; evidence-backed composition is separate.
- `CompositionEvidence` requires a source reference and context.
- Pure mass-basis refinement proposal resolves exact material ID/version against the pinned `MaterialCatalog`.
- Partial composition retains an explicit unresolved mass remainder. Complete composition reconciles the entire mass total.
- Molar/count pools cannot silently use mass fractions. Unknown material versions and missing composition evidence fail closed.
- Refinement is a proposal only; this module does not mutate runtime state or bypass atomic commit.

**Initial tests added:** complete mass allocation; partial composition remainder; missing evidence rejection; unknown exact material rejection; policy disable/bounds; incompatible quantity basis rejection; invalid policy bounds.

**Status correction:** this is an initial ARF-1/ARF-2 vertical slice, not completion of ARF-1 or ARF-2. Functional availability, concentration/volume semantics, policy inheritance/overrides, coarsening, generic amount/count composition bases, transaction integration, D1–D8 migration and population benchmarks remain open. CI must pass before this slice is treated as verified.


**Verification update:** PR #15 CI run [48088586075](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48088586075) passed on head commit `63790731d7d7aa7f231eb4ab634614f44c5743c0` (Rust engine and GUI jobs). An earlier run on the preceding commit failed on const comparisons in the transition predicates; those predicates were corrected and the latest head passed. The vertical slice is now CI-verified, but runtime integration and the broader ARF gates remain open.


## Runtime integration increment — 2026-12-08

**PR:** [#16 — integrate adaptive pools with organism runtime](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/16)

Implemented on `feature/adaptive-resolution-runtime-integration`:
- `ResourcePoolContents::Adaptive` is now an explicit R1–R10 owner state, distinct from Present, ExplicitlyAbsent and Unresolved.
- Known constituents in an adaptive pool participate in organism-wide material ownership uniqueness checks alongside acquired, product, cytosolic, resource and structure owners.
- Candidate runtime refinement selects an organism and functional resource category, resolves exact material ID/version against the supplied run catalog, and rebuilds the organism aggregate before candidate replacement.
- Complete compositions can replace the aggregate with identified inventory entries while preserving absolute mass.
- Partial compositions are not committed into a lossy owner representation: the candidate is rejected and the aggregate remains unchanged.
- A revision-bound `VersionedState<SimulationRuntimeState>` candidate builder checks the exact basis and leaves authoritative state untouched. Publication remains through the existing `VersionedState::commit` API with normal request/execution/transaction metadata.
- Material-specific runtime effects reject adaptive owners until refinement; they cannot mistake an aggregate for zero or absent stock.

**Tests added:** complete pool refinement and quantity conservation; partial composition rejection with exact state rollback; stale revision rejection and non-mutating candidate preparation.

**Completed in this increment:** CI verification for PR #16; transaction-record integration test proving publication through `VersionedState::commit`.

**Still open:** representation of mixed identified-plus-unresolved remainder in a single R-pool; coarsening; availability/activity/capacity/uncertainty qualifiers; transformation resolution contracts; D1–D8 migration.


**Merge and verification:** PR #16 merged as `9ca555dae57c9eeaa79086734d25576b049bbe1e`. PR CI passed on `65bcaf5c9739add81f5975932ee72f52cf457f9e` ([run 48092081112](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48092081112), Rust + GUI). Post-merge CI is running as [48092214165](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48092214165).


## Mixed-resolution ownership and coarsening increment — 2026-12-08

**Implementation under review:** [PR #17 — mixed-resolution resource pools and coarsening](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/17).

- `MixedResolutionPool` stores identified material entries alongside an explicit absolute-mass unresolved remainder and retains composition evidence plus partial/complete characterization.
- Partial aggregate refinement now yields a mixed owner rather than rejecting the entire refinement or discarding the unknown remainder.
- Exact identified entries in mixed owners participate in global material ownership uniqueness checks. Unknown remainder remains unassigned to any material identity.
- Material-specific inventory effects and D1 acquisition preserve the remainder and composition characterization while adjusting only identified entries. Material conversion still fails closed when the current mass-only mixed representation cannot support the requested molar operation.
- Coarsening from mixed owners reconstructs aggregate composition while preserving exact material IDs/versions, known absolute mass, unknown remainder and evidence.
- Fully identified mass inventories can also be coarsened, but require caller-supplied `CompositionEvidence`; no provenance is fabricated.
- Coarsening/refinement candidates are prepared against cloned organism/runtime state and version-bound through `VersionedState` candidate builders. Existing transaction commit remains the publication boundary.
- Tests cover partial refine→coarsen→refine round trip, complete coarsening, absolute mass conservation, exact identity/version retention, duplicate rejection, mixed quantity-basis rejection for mass coarsening, and stale revision/non-mutating candidate staging.

**Scope boundary:** mixed pool currently supports identified entries of multiple quantity bases, but its unresolved remainder is mass-based because current heterogeneous composition fractions are mass fractions. Mass coarsening rejects non-mass identified entries. This increment does not yet define concentration, activity, availability, capacity or uncertainty intervals, nor generic amount/count composition conversions.

**Merge and verification:** PR #17 merged as `a40d7e641a42b0ec18b38a53ccac0f3be7ea7325`. PR CI [48094737202](https://github.com/${repo}/actions/runs/48094737202) passed Rust and GUI; post-merge CI [48095003622](https://github.com/${repo}/actions/runs/48095003622) also passed. This completes this bidirectional mass-basis vertical slice, but ARF-2 remains open for richer uncertainty/information-loss semantics, concentration/activity/availability/capacity qualifiers, general composition bases and further property/edge-case validation.



**Post-merge confirmation:** `implementation/step-0-foundation` is green on merge commit `a40d7e641a42b0ec18b38a53ccac0f3be7ea7325` ([CI 48095003622](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48095003622), Rust engine + GUI).


## Transformation minimum-resolution contract — ARF-3 first slice (2026-12-08)

**Implementation:** [PR #18](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/18), pending CI.

- Every material-specific input port now declares a `TransformationResolutionRequirement`: minimum resolution level plus behavior when the state is too coarse. Existing constructors conservatively default to `IdentifiedMaterial` with `RequireRefinement`.
- The shared transformation evaluator checks the exact input material ID/version against the organism's authoritative R-pool state. An identified entry in a mixed pool is usable while the unknown remainder remains untouched. An aggregate with a known constituent defers and requests refinement; an unknown constituent defers without guessing; an explicitly absent substrate is infeasible.
- Detailed-chemical requirements defer because this implementation does not yet expose a validated detailed-species inventory/ledger contract.
- Runtime staging independently enforces the same input resolution requirement before applying effects, so direct staging cannot bypass the evaluator. Rejected staging leaves candidate state unchanged.
- Current port effects remain material-specific. This increment does **not** claim aggregate-native transformation execution; that requires a distinct aggregate effect/ledger representation and proven conservation semantics.

**Remaining ARF-3:** aggregate-native effect/ledger contract for operations proven safe at aggregate resolution; output-side resolution requirements; process-level resolution declarations across all D1–D8 routes; transaction tests across mixed and aggregate owners. Do not label ARF-3 complete until those behaviors are implemented and verified.


## Output-side resolution contract — ARF-3 second slice (2026-12-08)

**Implementation:** PR #19, pending CI.

- Material-specific output ports now declare the same minimum-resolution requirement contract as inputs.
- An identified or mixed destination can receive a specific material while preserving any unknown remainder. An explicitly absent destination can be initialized with an identified entry.
- An adaptive aggregate destination defers and requests refinement before a material-specific credit; unresolved destination state defers. Detailed-chemical output requirements remain deferred until a validated detailed-species ledger exists.
- Runtime staging independently checks output resolution before candidate mutation, including direct staging paths.
- This is still material-specific execution only. Aggregate-native effects/ledgers remain an explicit future contract, not an inferred behavior.


## ARF-4 — first end-to-end mixed-resolution pathway: D1 (2026-12-08)

**Merged:** [PR #20](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/20), merge commit `d730cd1638c7ef35c8a58cdcb1feb16565bdd165`.

- The public `SimulationState::commit_d1_acquisition` path now has an integration regression with R6 represented as a mixed pool: exact glucose inventory plus a separate unknown mass remainder.
- D1 debits the environmental glucose inventory and credits the exact identified glucose entry in mixed R6 by equal amounts. The unknown remainder, partial characterization and composition evidence are preserved.
- Cytosolic free-substrate validation now reconciles against the identified entries of mixed R6. It does not treat the unknown remainder as substrate; unresolved or aggregate-only R6 still cannot back an identified cytosolic substrate.
- This proves one real D1 route through evaluator, runtime staging, cytosol backing and the existing atomic transaction boundary. It does not establish that D2–D8 can execute on unknown aggregate material; chemical conversions continue to require identified substrates.

**PR CI:** [48099036304](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099036304) passed Rust and GUI. Post-merge CI pending.

**Next:** apply the same evidence-backed mixed-resolution integration method to D2–D8, respecting each operation's exact substrate/constituent requirements; do not infer aggregate-safe chemistry.


## ARF-4 — D1→D2 mixed-resolution chain (2026-12-08)

**Merged:** [PR #21](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/21), merge commit `6eedd807b0f70a01360823e643f8411377a5f7cc`.

- Extends the D1 mixed-R6 integration proof through the public run-pinned D2 fermentation conversion and ATP commit.
- D2 consumes 0.25 mol of exact identified glucose from the mixed R6 owner, credits 0.5 mol lactate and 0.5 mol ATP, and leaves the 1 kg unresolved mass remainder, partial characterization and source evidence unchanged.
- Cytosolic free glucose is reconciled to the remaining 0.375 mol identified R6 glucose. The unknown remainder is not treated as substrate.
- This demonstrates a connected D1→D2 pathway operating on identified constituents inside a mixed-resolution pool. It does not permit fermentation of unidentified aggregate material.

**PR CI:** [48099664649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099664649) passed Rust and GUI. Post-merge CI pending.

**Next:** extend the same end-to-end method to D3–D8 owners/flows where representation and conservation permit; identify which processes genuinely need exact material identity versus a future aggregate-native contract.


## Tracking reconciliation — PR #21 and current gates (2026-12-08)

**Verified repository update:** the durable implementation history now includes PR #21, merged as `6eedd807b0f70a01360823e643f8411377a5f7cc`. This extends the real mixed-resolution pathway from D1 acquisition through D2 fermentation.

- D1 acquires exact identified glucose from the environment into mixed R6 while preserving the unresolved 1 kg mass remainder, partial composition characterization and evidence.
- D2 consumes only identified glucose from that mixed owner, credits lactate and ATP, updates cytosolic free-glucose backing, and preserves the unknown remainder/evidence.
- PR CI run [48099664649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099664649) passed Rust and GUI. Post-merge CI was reported as running in the issue record; do not call it passed until independently confirmed.

### Current acceptance status (do not collapse partial progress into a completed gate)

| Work package | Current state | Evidence / remaining work |
|---|---|---|
| ARF-1 Contract/state model | **Partially implemented** | Versioned contextual policy, four ordered levels, adaptive and mixed R-pool states exist. Policy ownership/inheritance, semantic qualifiers and complete transition/provenance semantics remain. |
| ARF-2 Composition/refinement/coarsening | **Mass-basis vertical slice implemented; gate open** | Evidence-backed partial/complete refinement, unresolved mass remainder, conservative coarsening and round-trip tests exist. Broader quantity bases, uncertainty/information-loss, concentration/activity/availability/capacity and property coverage remain. |
| ARF-3 Transformation compatibility | **Input/output resolution guards implemented; gate open** | Material-specific input and output minimum-resolution contracts are enforced. Aggregate-native effects/ledger and broad D1–D8/process declarations remain. |
| ARF-4 R1–R10 and D1–D8 integration | **D1→D2→D3 connected pathway proven; gate open** | Public D1 acquisition → mixed R6 → D2 fermentation → D3 proton-coupled lactate export is integrated in one SimulationState history. D4–D8 and complete resource-flow/ledger coverage remain. |
| ARF-5 Glm stress test | **Not started** | Prove mixed aggregate/detail coexistence and exact stoichiometry, coproduct and energy accounting. |
| ARF-6 Population scaling | **Not started** | Benchmark hundreds/thousands of cells, memory, update and refinement costs. |
| ARF-7 Traceability/release readiness | **In progress** | Plan and issue are being reconciled; board synchronization and evidence-backed gate closure remain. |

### Next implementation sequence

1. Continue with D4 as the next end-to-end pathway increment, using the connected D1→D2→D3 regression as the pattern. Inspect D4's actual contracts and tests first; do not assume its inputs/outputs or aggregate safety.
2. Continue D4–D8 incrementally, preserving exact identities where required and documenting which operations could legitimately support aggregate-native effects.
3. In parallel, specify aggregate-native transformation semantics only from a real operation with defensible conservation/accounting rules; do not create a generic aggregate chemistry loophole.
4. After the resource pathways are connected, run the mixed-resolution Glm stress test, then population benchmarks.

**Tracking rule:** PR merge, PR CI, and post-merge CI are separate facts. A gate remains open until all of its acceptance conditions have implementation and test evidence. The tldraw board, this plan, and Issue #14 must use the same gate states and next action.


**Post-merge verification correction (2026-12-08):** the push-triggered CI run for PR #21 merge commit `6eedd807b0f70a01360823e643f8411377a5f7cc` is [48099875929](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48099875929), completed with conclusion **success**. Both PR CI (48099664649) and post-merge CI are now confirmed green for the D1→D2 increment.


## D1→D2→D3 integration increment — PR #23 (2026-12-08)

**Merged implementation PR:** [#23 — Connect D1-D2-D3 through mixed-resolution resource state](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/23), squash merge `e6851f5b8d8b9be2dc2084a6954f4c55a35c06f5`.

This increment extends the existing public D1→D2 regression into one connected D1→D2→D3 simulation history:
- D1 acquires identified glucose into mixed R6.
- D2 consumes only the identified glucose, credits lactate and ATP, and preserves the unresolved 1 kg remainder and its evidence.
- D3 exports the exact lactate produced by D2 together with the profile-configured proton, debiting finite gradient work.
- The final assertions check the mixed R6 remainder/evidence, cytosolic glucose backing, ATP, environmental lactate/proton inventories, energy reserve and transaction/revision progression.

**D3 reserve semantic correction:** the electrochemical gradient remains an approved, snapshot-bound observation and is re-evidenced at the D2 result revision. The finite gradient-energy reserve is persistent organism-owned state, not a measurement. Its balance survives unrelated committed transactions; the enclosing versioned simulation state protects concurrency. Its stored snapshot records the last reserve initialization/debit revision. Cross-organism, profile and proton identity checks remain mandatory. This distinction was necessary to make D1/D2 commits interoperable with D3 without replenishing or silently invalidating stored energy.

**Validation state:** PR CI and branch push CI both passed Rust and GUI. Post-merge CI is running; record its final result separately before calling the increment fully verified.

**Next after PR #23 passes:** proceed to D4, then D5–D8 with connected mixed-resolution resource-path tests. Aggregate-native transformation semantics, Glm stress testing and population scaling remain separate open gates.


**Post-merge record for PR #23:** squash merge `e6851f5b8d8b9be2dc2084a6954f4c55a35c06f5`. PR CI run [48103848797](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48103848797) and branch push CI run [48103828701](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48103828701) both completed successfully (Rust + GUI). Post-merge push CI run [48104090833](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48104090833) was queued at documentation update time.


**Post-merge CI verification for PR #23:** push-triggered run [48104090833](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48104090833) completed successfully. Rust engine and GUI typecheck/build both passed after merge. D1→D2→D3 connected-path increment is now merged and green across PR, branch-push and post-merge CI.


**Current next action:** D4 integration. The connected D1→D2→D3 slice is merged and all three CI stages (PR, branch push, post-merge) are green. D4–D8 remain open; ARF-4 is not complete.


## D4/D5 source-path status correction and next M1 gate — 2026-12-08

A source audit of the current implementation branch found that D4 and D5 were already implemented beyond the prior adaptive-resolution handoff's stated next action:

- `d4_source.rs` provides demand-bound exact material/version matching against finite aqueous phase stock, retaining unmet demand explicitly and authorizing only amounts within the matched deficit.
- `SimulationState::commit_d4_aqueous_acquisition` validates the exact aqueous source → acquired-material identity transfer, run-pinned transformation/capability, exact accepted substrate, ATP effect and shared atomic commit.
- Public integration test `public_d4_glutamate_acquisition_flows_into_d5_mur_i_processing_in_one_run` commits D4 finite L-glutamate uptake with ATP debit, then consumes that exact acquired material through D5 MurI to produce D-glutamate, with material/ATP assertions.
- Public test `public_d4_glnpq_glutamine_acquisition_debits_source_and_atp_atomically` proves a second D4 source/material path and ATP debit.
- D5 L-glutamate→D-glutamate and L-aspartate→D-aspartate conversions have separate public atomic tests.

**Important boundary:** These D4/D5 proofs are ordinary exact-material transaction paths. They do not yet prove D4/D5 interoperability with mixed-resolution R1–R10 pools. D1→D2→D3 remains the only connected mixed-R6 end-to-end proof. Do not count the D4/D5 tests as completion of the adaptive-resolution D1–D8 migration.

### Correct next M1 work

The next biological-pathway gate is **D6 Gate 1: profile-owned target choice and exact material-identity closure**, not another generic transaction scaffold and not a speculative MurC–MurF implementation.

BCC141 and `M1-D6-PEPTIDOGLYCAN-PRECURSOR-IMPLEMENTATION-BOUNDARY.md` explicitly block executable D6 chemistry until the selected profile's exact species, ionic/protonation convention, PG chemotype (mDAP vs L-lysine or other evidenced branch), complete precursor/cofactor identities, and route dependencies are closed. Existing Glm species/catalog and four Glm reaction declarations are useful partial assets, but the D1 test catalog's glutamate/glutamine/aspartate entries remain test-only and cannot be promoted to production identities.

D7 structure incorporation and D8 maintenance remain downstream of a complete, owned D6 precursor and its membrane/carrier/translocation route. D8's process-operation traceability primitive is not a biological maintenance cycle.

**Adaptive-resolution status:** D1→D2→D3 is proven through mixed R6. D4/D5 have exact-material atomic pathways but no mixed-resolution R1–R10 migration proof. D6/D7/D8 adaptive migration remains open. Aggregate-native effects/ledgers, Glm mixed-resolution stress testing and population scaling remain open.

**Next action:** close the profile decision/evidence boundary for the first D6 target and exact source/material manifest. Do not create executable chemistry, seed hidden UDP-MurNAc, infer ATP costs or choose mDAP/lysine without explicit profile evidence. Once Gate 1 closes, implement the first fully balanced D6 reaction as a connected transaction and migrate it into adaptive-resolution contracts.
\n\n## BCC145 — approved mDAP first-profile decision (2026-12-08)\n\nThe user approved **meso-diaminopimelate (mDAP)-based peptidoglycan** as the first M1 prokaryotic profile's MurE chemotype. This is profile-owned, not a universal engine rule; alternative stem chemotypes and organisms without peptidoglycan remain supported by the general architecture. See [BCC145](research/BALANCED-CLOSURE-CYCLE-145-APPROVED-MDAP-PROKARYOTIC-PROFILE-DECISION.md).\n\nThe next work is no longer to ask for the chemotype choice. It is to close the exact mDAP ionic species/material ID and finite source-or-synthesis dependency manifest, then implement the earliest fully balanced D6 transaction that can be connected to finite inputs. D-aspartate is not mDAP. Do not jump directly to MurE while UDP-MurNAc-tripeptide, mDAP supply, exact ionic convention, ATP→ADP+Pi, metal dependency or upstream routes remain unresolved.\n\n**Current gate:** profile branch selected; runtime species/speciation, mDAP supply route, complete precursor, executable D6 chemistry, D6 adaptive-resolution migration, D7/D8 and Glm stress testing remain open. The selected chemotype does not select a named bacterial species or imply a Gram-class-wide envelope architecture.\n\n**Tracking correction:** the prior “Next action: close the profile decision” handoff is superseded by BCC145. The active next action is the profile-owned mDAP identity and source/synthesis closure.\n

## BCC147 — sequencing correction: adaptive/general foundation precedes M1 completion (2026-12-08)

**Authoritative execution order, reaffirmed:**

1. Generalize the simulation architecture so organism-specific biology is supplied by profiles rather than hardcoded into core engine behavior.
2. Complete adaptive resolution across aggregate pools, functional subpools, identified materials and detailed molecular species, including refinement/coarsening, mixed-resolution accounting and uncertainty/information-loss semantics.
3. Generalize transaction execution and ledgers across D1–D8: resolution-aware inputs/outputs, conservation, energy/cofactor accounting, atomic commit, stale-state rejection and rollback.
4. Stress-test the generalized foundation using Glm and connected mixed-resolution resource flows, including aggregate-native effects and finite energy/coproduct accounting.
5. Resume M1 biological pathway completion (including the approved mDAP profile, D6, D7 and D8) on top of that foundation.
6. Scale to populations of hundreds/thousands of cells and validate performance/correctness.

**Scope correction:** mDAP approval (BCC145) is a preserved profile decision for the later M1 pathway phase. mDAP supply-route research (BCC146) is background/dependency knowledge, not authorization to divert the current implementation sprint into completing M1 biology. Do not implement additional organism-specific pathway chemistry now unless it directly closes a prerequisite for the general adaptive-resolution foundation or a deliberately chosen foundation stress test.

**Immediate work priority:** resume the adaptive-resolution/generalization backlog. In particular close generic amount/count and concentration/activity semantics, availability/capacity and uncertainty/information-loss semantics; aggregate-native transformation effects and ledgers; migrate D4/D5 and then D6–D8 as resolution-aware transaction proofs; complete Glm stress test; then population scaling. Preserve all existing exact-material pathways as test fixtures while avoiding organism-specific expansion.

This sequencing supersedes any BCC145/BCC146 wording that could be read as making mDAP biosynthesis the next implementation priority. The tldraw planning board, issue #14 checklist and GitHub roadmap must all reflect this same order.


## BCC148 — synchronized baseline and adaptive-resolution handoff (2026-12-08)

This entry supersedes earlier status snapshots and any older “next action” text that directs work straight into D6/mDAP chemistry or treats D1→D2 as the latest mixed-resolution proof. Historical records remain intact.

### Project interpretation
M1 has substantial reusable foundations and biological transaction work. Adaptive resolution is a generalization/migration of that work, not a restart and not a reason to discard exact-material pathways. Preserve existing M1 code and tests as reference implementations and fixtures; migrate the relevant operations through the generalized contracts incrementally.

### Verified current adaptive baseline
- PRs #15–#19: policy/representation, runtime ownership and candidate staging, mixed identified-plus-unresolved pool ownership, conservative mass-basis coarsening/refinement, and material-specific input/output minimum-resolution guards are merged.
- PR #20: D1 acquisition into mixed R6 is merged.
- PR #21: D1→D2 mixed-resolution chain is merged.
- PR #23: D1→D2→D3 connected mixed-resolution chain is merged. PR CI #48103848797, branch push CI #48103828701, and post-merge CI #48104090833 passed Rust + GUI.
- D4/D5 already have exact-material public atomic pathways (including glutamate acquisition→MurI processing and glutamine acquisition), but these are not yet mixed-resolution R1–R10 migration proofs.
- Existing Glm identities/reaction-balance and catalog work are useful detailed fixtures, not proof of an executable mixed-resolution pathway.

### Current gates
- ARF-1: PARTIAL — contextual versioned policy and four representation levels exist; policy inheritance/overrides and complete semantic qualifiers remain.
- ARF-2: PARTIAL — evidence-backed mass-basis refinement/coarsening and explicit unresolved remainder exist; generic amount/count composition, concentration/activity, availability/capacity and uncertainty/information-loss semantics remain.
- ARF-3: PARTIAL — material-specific input/output resolution guards exist; aggregate-native effects/ledgers and complete process-level contracts remain.
- ARF-4: PARTIAL — D1→D2→D3 is proven through mixed R6; migrate existing D4/D5 and then D6–D8 where dependencies and exact constituent requirements permit. Do not infer aggregate-safe chemistry.
- ARF-5: NOT STARTED — mixed aggregate/detailed Glm pathway stress test with finite substrates, coproducts and energy.
- ARF-6: NOT STARTED — population-scale correctness/performance benchmarks.
- ARF-7: IN PROGRESS — keep board, plan, roadmap, issue, source/tests and exact-commit CI synchronized.

### Immediate execution sequence
1. Close the next generic adaptive-resolution semantic gap (prioritize quantity/unit dimensional semantics and uncertainty/information-loss without assuming mass fractions generalize to counts or moles).
2. Generalize transaction effects/ledgers only where a concrete operation supplies a defensible conservation contract; preserve fail-closed behavior otherwise.
3. Migrate the existing D4/D5 real pathways into mixed-resolution ownership as the next integration proof; then continue D6–D8 only as dependencies become evidence-complete.
4. Use Glm as the detailed-pathway stress test after the generic contracts support it.
5. Resume remaining M1 biological pathway closure on the generalized foundation; then benchmark population scaling.

The approved mDAP choice (BCC145) remains a profile-owned decision for the later M1 pathway phase. BCC146 is dependency research, not the current implementation target. No M1 viability claim is made.

## Implementation log — generic quantity semantics increment (2026-12-08)

**Status:** implemented on `implementation/step-0-foundation`; validation/CI pending.

Added to `crates/evosim-core/src/quantity.rs`:
- `MaterialQuantity::checked_scale_fraction` scales a dimensionless fraction while preserving the original amount, mass, or count basis.
- Discrete counts are accepted only when the allocated result is exactly integral; fractional entity counts fail closed rather than being rounded.
- Invalid, non-finite, and out-of-range fractions are rejected; floating-point overflow is reported.
- `MaterialQuantityInterval` represents explicit closed lower/upper bounds for an absolute quantity and rejects inverted bounds or mixed quantity bases.
- Unit tests cover amount/mass/count allocation, fractional-count rejection, invalid fractions, ordered intervals and basis mismatch.

**Boundary:** this increment establishes reusable generic quantity and uncertainty primitives. It does not yet generalize heterogeneous composition fractions, which remain mass-basis; it does not yet connect interval propagation to adaptive refinement/coarsening or transaction ledgers. Those remain the next work. No concentration/activity inference or mass↔mole conversion is introduced.



## BCC150 — bounded quantity propagation primitives (2026-12-08)

Implemented on `implementation/step-0-foundation`:
- `MaterialQuantityInterval::checked_scale_fraction_interval` propagates a nonnegative absolute-quantity interval through a bounded dimensionless allocation interval, preserving amount/mass/count basis.
- `MaterialQuantityInterval::checked_add` computes an enclosing sum interval by adding lower endpoints and upper endpoints, and rejects incompatible bases.
- Count interval scaling fails closed if either endpoint would imply a fractional entity count.
- Tests cover bounded mass and count allocation, invalid/inverted fraction bounds, fractional count rejection, interval addition and basis mismatch.

**Interpretation:** these are deterministic enclosing bounds, not probability distributions or confidence intervals. The implementation does not infer correlations, normalize constituent fraction intervals, or claim each constituent's independent extrema can all occur simultaneously. Composition-level joint constraints and unresolved-remainder propagation remain required before using intervals to refine an adaptive pool. No adaptive-pool or transaction behavior has been changed in this increment.


## BCC151 — joint bounded-composition refinement proposal (2026-12-08)

Implemented a separate uncertainty-aware refinement proposal path:
- Bounded constituent mass-fraction intervals are validated as a jointly feasible composition simplex. Complete compositions must admit a sum of exactly one; partial compositions must admit characterized fractions no greater than one.
- Duplicate material ID/version pairs and invalid bounds are rejected.
- The unidentified remainder fraction is derived jointly as [max(0, 1 − sum(upper bounds)), 1 − sum(lower bounds)] for partial compositions; complete compositions have exactly zero remainder.
- Exact catalog ID/version resolution is required for every identified constituent.
- A bounded refinement proposal carries source-total, constituent-allocation and unresolved-remainder quantity intervals plus provenance. It is pure and does not mutate inventory state.

**Constraint:** constituent intervals are correlated by the shared composition simplex. Their individual maxima must not be added and treated as a realizable simultaneous allocation. This increment does not yet add interval-valued inventory storage, interval-aware transaction ledgers, or a commit path. Existing point-valued M1 pathways are unchanged.


## BCC152 — persistent bounded mixed-resolution pool (2026-12-08)

Implemented `BoundedMixedResolutionPool` as an interval-valued representation that can be retained as simulation-state data rather than remaining only a transient proposal. It stores the shared source-total interval, identified constituent allocation intervals, unresolved-remainder interval, complete/partial characterization, and evidence. Construction currently accepts only mass-basis proposals and rejects empty or malformed complete-remainder states.

Added `coarsen_to_aggregate`, which preserves the total interval, unresolved remainder, characterization, evidence, and count of identified constituents without selecting point estimates or discarding uncertainty. Round-trip and basis-rejection tests cover this representation.

**Execution boundary:** this is a persistent state value suitable for the existing generic versioned-state owner, but it is not yet wired into `SimulationRuntimeState` resource inventories or a quantitative transaction ledger. Existing transaction records currently carry references, not bounded material-effect equations. Do not claim interval-aware atomic resource commits until those ledger and conservation contracts exist.


### BCC153 — preserve the joint feasible set (2026-12-08)

A follow-up correctness audit found that BCC152 retained each constituent's quantity interval but not the original fraction-simplex constraints themselves. That made the prior claim that the persistent pool retained joint coupling too strong. Corrected the representation: `BoundedMassRefinementProposal`, `BoundedMixedResolutionPool`, and `BoundedAggregatePool` now carry the original `BoundedComposition` as well as derived quantity bounds. The joint feasible set therefore survives refinement, persistence, and coarsening; consumers can inspect the exact versioned constituent fraction bounds rather than reconstructing or assuming independence. Round-trip coverage now asserts equality of the retained joint composition.

## BCC154 — bounded inventory runtime integration contract

The runtime audit establishes the next safe integration boundary. `ResourcePoolContents` currently owns `Present`, `Adaptive`, and exact/mixed identified inventories; it does not yet own `BoundedMixedResolutionPool`. The runtime's ordinary material-effect path deliberately rejects `Adaptive` pools, while `stage_transformation_effects` stages changes on a cloned `SimulationRuntimeState`. `VersionedState::commit` separately checks the expected snapshot and atomically publishes the candidate plus request, execution and transaction history.

**Required implementation sequence:**

1. Integrate `BoundedMixedResolutionPool` as an explicit R-pool-owned state variant (not a detached runtime sidecar), preserving its source-total interval, exact material ID/version allocations, unresolved remainder, evidence, characterization and original `BoundedComposition` feasible set.
2. Add a bounded-pool state transition API that stages on the existing candidate runtime clone and reconstructs the owning `OrganismStateAggregate` through its validated constructors. No direct mutation of authoritative state.
3. First executable bounded transaction is a whole-pool owner transfer. It moves the entire bounded representation from one supported owner to another without changing the pool, its total interval, constituent bounds, unresolved remainder, or joint composition. It must not split a marginal interval or treat any constituent maximum as independently spendable.
4. Record the transfer in the existing transaction state-change and conservation references, and publish only through the existing `VersionedState::commit` path. Stale snapshot rejection and transaction-history atomicity remain delegated to that single coordinator.
5. Keep ordinary exact-material debit/credit and transformation effects fail-closed against bounded pools until a later contract proves availability and conservation over the complete joint feasible set. Do not infer stoichiometry or independent constituent availability from marginal intervals.

**Acceptance tests:** owner/identity preservation; exact source/destination pool equality after transfer; joint-composition and unresolved-remainder preservation; refusal of partial constituent withdrawal; unsupported owner and basis rejection; candidate unchanged on any staging failure; stale revision rejection; transaction registry/request/execution unchanged on failed commit; one successful commit publishes exactly one owner transfer and one transaction record.

**Scope:** this is the ARF-3/ARF-4 bridge. It does not claim interval-valued chemical conversion, probabilistic uncertainty, or a completed D1–D8 pathway. The existing D1→D2→D3 mixed-R6 proof remains the reference integration regression. D4/D5 migration follows only after the bounded owner/transaction contract is established.

### BCC154 implementation — bounded R-pool ownership and indivisible transfer

PR #24 implements the first runtime-owned bounded-pool slice:
- `ResourcePoolContents::Bounded` stores `BoundedMixedResolutionPool` directly in R1–R10 state.
- Organism-wide material ownership validation includes every exact ID/version in the bounded pool's retained joint composition, preventing duplicate ownership across R-pools, acquired inventory, products, cytosol and structures.
- Runtime refinement derives the bounded proposal from the selected aggregate pool, caller-supplied bounded composition/evidence and run-pinned material catalog, then publishes only into a validated candidate organism.
- Whole-pool transfer moves the complete bounded representation between two R-pool categories within one organism. It rejects same-owner transfer and occupied destinations. Source total, constituent allocation bounds, unresolved remainder, evidence, characterization and joint composition are preserved.
- Ordinary material-specific runtime effects and transformation input/output resolution guards fail closed for bounded pools. The bounded representation is not interpreted as independently spendable constituents.
- `VersionedState` exposes revision-pinned candidate builders for bounded refinement and whole-pool transfer. Authoritative publication remains through the existing commit coordinator.

**Validation correction:** the first CI run exposed three exhaustive-match sites outside the runtime module (founder provenance and transformation input/output resolution). They were updated explicitly: founder provenance accepts only complete bounded composition; partial bounded composition remains unresolved. Transformation input/output contracts defer bounded state rather than treating its marginal intervals as exact inventory. PR #24 merged as `f3f31f453944473c1bc253213e754bd4d5581d89`. PR-head CI on `140c3577bc8782462c7a32e523c5240d85ec0aa9` passed Rust + GUI (run `48116575702`); post-merge CI on the merge commit also passed Rust + GUI (run `48116700506`). The verified Rust checks include `cargo fmt`, `cargo clippy`, and all 411 workspace tests.

**Scope limit:** this is a bounded state-ownership and whole-pool R-category transfer proof. It is not yet a dedicated bounded-transfer transaction ledger record, cross-organism ownership transfer, or interval-valued chemical conversion. The next increment must bind this candidate operation to a typed transfer transaction record and commit it with stale-state rejection and all-or-none request/execution/history publication. Do not loosen material-specific transformation guards.



## BCC155 — bounded transfer transaction audit (2026-12-08)

The source audit distinguishes candidate staging from transaction-complete publication:

- `SimulationRuntimeState::stage_bounded_resource_pool_transfer` moves the complete bounded pool on a clone and preserves total/allocation intervals, unresolved remainder, evidence, characterization and joint composition.
- The revision-pinned candidate builder rejects a stale basis before staging.
- The existing `VersionedState::commit` is the single atomic coordinator for candidate state, request outcome, execution event and transaction registry. It stages fallible updates before publication.
- The missing link is a typed bounded-transfer payload in `Transaction`. Current state-change and conservation references are generic strings and are not independently tied to the actual source/destination pool operation. Therefore generic atomic commit alone does not prove that a bounded transfer was recorded accurately.

**Status correction:** bounded R-pool ownership and candidate transfer are implemented; typed bounded-transfer transaction and specialized commit validation remain open. Do not mark BCC154's transaction acceptance criteria complete.

**BCC155 implementation requirements:** embed an immutable typed record in `Transaction`; preserve exact floating-point values as bit patterns; retain source/destination owner categories, source-total interval, exact constituent IDs/versions and quantity intervals, fraction bounds and joint composition, unresolved remainder, characterization and evidence. Validate its binding to commit scope, state-change/conservation references, basis and result. Add a specialized `SimulationState` entry point that stages the revision-pinned candidate and delegates publication exclusively to `VersionedState::commit`. Test stale/duplicate/wrong-owner/occupied-destination/missing-reference failures and all-or-none history publication, plus exactly one successful record with exact joint-state preservation.

D4/D5 mixed-resolution migration remains downstream of this transaction proof. Do not expand organism-specific chemistry in this phase.


### BCC155 implementation checkpoint — draft PR #25, validation pending

The current implementation is submitted in [PR #25](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/25) on `implementation/bcc155-typed-bounded-transfer`.

Implemented:
- `Transaction` can carry an immutable `BoundedPoolTransferRecord`. Quantity and fraction bounds are captured as exact IEEE-754 bit patterns; the record retains material ID/version pairs, source-total interval, constituent quantity intervals, unresolved remainder, characterization, joint composition, evidence, owner references, and state-change/conservation references.
- `VersionedState<SimulationRuntimeState>` has a specialized transfer commit path. It builds the revision-pinned candidate, reconstructs the expected typed record from the actual moved pool, checks exact equality, validates organism scope and state-change/conservation links, then uses the shared atomic coordinator.
- Generic `VersionedState::commit` rejects transactions carrying this typed payload. The specialized validator uses a crate-private guarded coordinator entry point, preventing callers from bypassing domain validation while preserving one publication mechanism.
- `SimulationState` exposes the specialized commit entry point.
- A regression test covers missing-record rollback, generic-commit bypass rejection, and exactly-one successful transfer record.

Still open:
- Additional negative-path tests for wrong source/destination, occupied destination, missing scope/state/conservation links, stale basis, duplicate request/transaction and complete request/execution rollback.
- Exact-head `cargo fmt`, `cargo clippy`, full Rust suite and GUI CI.

No CI runs/status checks are currently reported for the PR head. PR #25 remains draft and unmerged. This checkpoint is implementation progress, not BCC155 completion. Do not start D4/D5 mixed-resolution migration until the remaining tests and exact-head validation pass.


### BCC155 — typed bounded-transfer commit: implementation and validation checkpoint

**Implementation is complete for the current same-organism whole-pool transfer scope.** PR #25 is open and ready for review: https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/25

The typed `BoundedPoolTransferRecord` is embedded in `Transaction` and retains exact float bit patterns for quantity/fraction bounds, exact material IDs/versions, source-total interval, constituent quantity intervals, unresolved remainder, characterization, joint composition and evidence. The specialized revision-pinned path stages the actual transfer, reconstructs and compares the full typed record, validates the single-organism scope plus ownership-change and conservation references, and delegates publication to the existing atomic coordinator. Generic commit rejects a transaction carrying this payload; only the crate-private guarded coordinator entry point used by the specialized validator can publish it.

**Verified regression coverage:** missing typed payload; generic-commit bypass; wrong source and destination; occupied destination; wrong organism scope; wrong ownership state-change reference; wrong conservation reference; stale basis; no request/execution history mutation on validation failures; and exactly one successful typed transaction registration with the complete bounded pool transferred. Existing transaction-registry uniqueness checks cover duplicate request registration. Durable/global idempotency remains outside this in-memory registry's scope.

**Exact-head validation:** commit `36c55ed6e5c24065cff1616fbb2eb1cd87300308`, CI run `48122930102` (#3138) completed successfully. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, all 412 Rust tests, and GUI typecheck/build passed. This validates the exact PR head before the documentation synchronization commit.

**Next:** merge PR #25 after required PR checks are green; then proceed to D4/D5 mixed-resolution migration. Keep D6–D8 and Glm chemistry evidence-gated; do not resume organism-specific M1 chemistry ahead of the adaptive foundation sequence.


## BCC156 — native-basis mixed-pool remainder and D4/D5 R2 migration (2026-12-08)

**Implementation checkpoint:** exact source commit `7e52ac10ecf1fc0c1fe4f78b4f12551a7a376c3b` passed CI run `48125896072` (#3168): `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, all 414 Rust tests, and GUI typecheck/build.

### Generalized mixed-resolution pool representation
- `MixedResolutionPool` now stores its unresolved remainder as a dimensioned `MaterialQuantity`, not only `MassKg`.
- Existing mass constructors remain as backwards-compatible wrappers; new constructors accept amount, mass, or count remainder explicitly.
- Identified constituents and unresolved remainder may use different bases when the unresolved material identity cannot be established. No mass↔mole or other conversion is inferred. `total_quantity()` returns an incompatible-basis error when a single total cannot be expressed; exact identified constituents remain independently addressable.
- Basis-independent zero/positive checks support the generalized representation.
- Mass-fraction coarsening remains explicitly mass-only. Molar/count mixed pools are not converted to mass-fraction compositions without molecular-weight or other evidence.

### D4/D5 migration to mixed R2
- D4 aqueous L-glutamate and L-glutamine acquisition now credits the R2 amino-acid building-block pool, preserving its identified constituents, evidence and unresolved molar remainder. The specialized D4 commit validates the profile-declared destination as either acquired inventory (legacy supported route) or the explicit R2 owner; the migrated profile definitions use R2.
- D5 glutamate racemization and the profile-scoped L-aspartate→D-aspartate fixture now consume/produce exact identified constituents within R2. Both retain the mixed owner and unrelated identified constituents and preserve the unresolved remainder exactly.
- The D4→D5 glutamate integration now proves the connected path: finite aqueous source debit + ATP debit → mixed R2 credit → identified L-glutamate consumption and D-glutamate credit in the same mixed R2 owner.
- The aspartate fixture remains only an aspartate racemization proof; D-aspartate is not reclassified as meso-DAP or as a universal PG precursor.

### Scope and next gate
- This closes the native-basis mixed-remainder blocker for amount-based D4/D5 pathways and demonstrates mixed R2 transaction effects.
- Bounded pools remain fail-closed for material-specific chemistry; this change does not turn bounded intervals into spendable point quantities.
- No molecular-weight conversion, inferred species identity, or D6 MurC–MurF chemistry is added.
- Next: merge BCC156 after PR checks pass, then assess D6 precursor and D7 carrier/translocation dependencies using the established mixed-resolution and transaction boundaries. Keep the selected profile/evidence boundary explicit.


## BCC157 — concentration/activity intervals and availability-capacity semantics (2026-12-08)

**Implementation checkpoint:** exact code commit `f429a48ce6d10c124b496701f8fe4a7576f8601d` passed CI run `48128111796` (#3186): `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, all 420 Rust tests, and GUI typecheck/build.

### Concentration and activity
- Added closed molar-concentration intervals derived monotonically from amount and strictly-positive volume bounds: lower concentration = minimum amount / maximum volume; upper = maximum amount / minimum volume. Non-molar amount bases, nonpositive volume and inverted bounds fail closed.
- Added positive dimensionless chemical-activity values and intervals. Activity is explicitly distinct from concentration; no concentration-to-activity conversion is performed without a profile-owned activity model.
- Added interval gradient direction classification: definitely inward, definitely outward, exact no-gradient, or indeterminate when intervals overlap.
- D1 evaluation accepts profile/material/version-pinned interval activity evidence. Only a definitely inward gradient is eligible; outward/no-gradient is blocked; overlapping bounds remain unresolved. Point activity evidence remains supported, and simultaneous point + interval evidence is rejected to prevent contradictory representations.
- Compartment free-substrate state now exposes a point concentration interval derived from its exact amount/volume. General interval propagation is available for uncertain amount/volume bounds; those uncertain observations are not yet substituted for the legacy point-valued compartment state.

### Availability and capacity
- Added a generic dimensioned interval assessment for available quantity against capacity, distinguishing guaranteed fit from possible-but-not-guaranteed fit and rejecting impossible or incompatible bounds.
- Integrated the assessment into profile-pinned product inventory capacity validation. Existing exact stock checks retain their behavior; interval callers can distinguish uncertainty rather than collapsing it to a midpoint.

### Remaining ARF-2/3 work
- This is a partial closure of generic concentration/activity and availability/capacity semantics, not completion of all uncertainty/information-loss semantics.
- Next: carry interval-valued concentration/free availability through source and compartment snapshots where evidence supports it; then implement explicit uncertainty/information-loss and aggregate-native transaction effect/ledger semantics. Do not infer free fraction from total stock or activity from concentration.
- Glm remains the connected mixed-resolution stress test after those generic gates; organism-specific D6/D7/D8 chemistry remains deferred until then.


## BCC158 — uncertain free-substrate bounds through compartment snapshots (2026-12-08)

**Merged:** PR #28, merge commit `79c6a524d41253491ca0c79231d22bb2bb832f38`. Exact merged PR head `8ad4011cfb54141dd2e07923482189f1cf7ab143` passed CI runs #3213 and #3214 (Rust engine and GUI typecheck/build).

### Implemented
- Added strictly-positive `VolumeInterval` bounds. A compartment volume interval cannot include zero or be inverted.
- Added `CompartmentFreeSubstrateIntervalState`, retaining exact material identity/version, profile-scoped amount provenance, molar amount bounds and positive volume bounds. Concentration is derived monotonically as `[amount_min / volume_max, amount_max / volume_min]`.
- Added `PatchBoundExternalFreeSubstrateInterval`, binding uncertain external free-substrate observations to an exact patch snapshot, aqueous-phase material identity/version and aqueous stock. The maximum free amount cannot exceed finite aqueous stock; represented volume cannot exceed the patch aqueous phase volume.
- Added `CytosolicFreeSubstrateBoundsEntry` and `OrganismCytosolState::new_with_interval_bounds`. Uncertain internal free-amount and volume bounds persist in organism snapshots while legacy point-valued state remains explicitly unresolved. They are not silently collapsed to midpoints or treated as executable point quantities.
- Organism aggregate attachment validates every interval free-substrate upper bound against the same exact material identity/version in R6. Missing, unresolved, incompatible-basis or insufficient R6 backing fails closed; interval free amount cannot exceed the authoritative resource pool.
- Added `free_substrate_interval_state` and `SnapshotBoundInternalFreeSubstrateInterval` to retrieve exact-version interval observations pinned to a runtime revision. Exact legacy observations can be represented as degenerate intervals.
- Added concentration-interval gradient classification: definitely inward, definitely outward, exact no-gradient or indeterminate. This is descriptive only; it does not authorize D1. D1 continues to require its profile-owned activity and response-law evidence.
- Tests cover finite-stock bounding, interval concentration propagation, cytosol persistence, snapshot binding and overlapping-gradient indeterminacy.

### Remaining ARF-2/3 work
- External interval binding currently uses exact patch phase volume as an upper envelope; uncertain phase-volume source ledgers still need an end-to-end representation.
- Interval observations are retained and queryable but do not authorize partial uptake or material transformation. Execution remains fail-closed unless an operation has a proven conservative allocation/availability contract.
- Explicit uncertainty/information-loss semantics at refinement/coarsening and aggregate-native transaction effects/ledgers remain open. Glm remains the connected mixed-resolution stress test after those generic gates; D6/D7/D8 organism-specific chemistry remains deferred.


### BCC158 merged

PR #28 was squash-merged as `79c6a524d41253491ca0c79231d22bb2bb832f38`. Exact PR-head CI #3214 passed, and post-merge CI #3215 passed on the foundation branch (Rust engine and GUI typecheck/build). BCC158 closes the first end-to-end slice of uncertain free-substrate amount/volume bounds through patch-bound external and organism cytosol snapshots, while keeping interval evidence non-executable and enforcing exact-version R6 backing.

**Next:** close uncertain environmental phase-volume/source ledgers and explicit uncertainty/information-loss semantics at refinement/coarsening. Then complete aggregate-native transaction effects and conservation ledgers before the connected Glm stress test.


## BCC159 — uncertain environmental phase-volume source ledgers (2026-12-08)

**Implementation checkpoint:** exact PR-head commit `71ea58600ef8b014de2ba3722de4cb0d15eae8cb` passed PR CI #3229; post-merge CI #3231 passed (Rust engine and GUI typecheck/build).

### Implemented
- Added nonnegative volume intervals for physical phases; zero-volume phases remain representable, unlike concentration denominators which require strictly positive volume.
- Added `PatchPhaseVolumeBounds` for aqueous, mineral-solid, organic-particle, other-occupied and optional unoccupied-non-liquid categories. No phase is inferred from another.
- Required `PatchPhaseVolumeEvidence` with a nonempty source reference and context. Patch snapshots retain this source ledger and preserve it across inventory replacement.
- Added enclosing total-volume interval arithmetic and capacity classification: guaranteed within capacity, potentially exceeds capacity, or definitely exceeds capacity.
- `World::new` rejects only definitely over-capacity uncertain ledgers; possible-but-not-guaranteed capacity is retained explicitly rather than silently accepted as exact or rounded to a point. Exact phase-volume behavior is unchanged.
- Extended external free-substrate interval binding to use either exact aqueous phase volume (the observation interval must enclose that exact value) or an uncertain aqueous phase-volume interval (the intervals must overlap). Disjoint source/observation bounds fail closed; uncertain overlap is marked `PotentiallyCompatibleWithUncertainPhaseVolume` and does not authorize uptake.
- Tests cover zero-volume phases, mandatory source provenance, capacity uncertainty and definite over-capacity rejection, exact-volume enclosure, uncertain aqueous-volume overlap and disjoint rejection.

### Remaining ARF-2/3 work
- This adds environmental source-volume uncertainty but does not infer correlations between phase categories or convert a potentially compatible interval into an executable point volume.
- Explicit uncertainty/information-loss semantics at refinement/coarsening and aggregate-native transaction effects/ledgers remain open. Glm remains the connected mixed-resolution stress test after those generic gates; organism-specific D6/D7/D8 chemistry remains deferred.


### BCC159 merged

PR #29 was squash-merged as `c0a00e72dcd9c061f3305b558dd04c15fc89f4ee`. Exact PR-head CI #3229 and post-merge CI #3231 passed (Rust engine and GUI typecheck/build). BCC159 closes the source-ledger slice for uncertain patch phase volumes and binds external free-substrate interval observations to exact or uncertain aqueous phase-volume evidence without promoting possible compatibility to execution readiness.

**Next:** make uncertainty/information loss explicit at refinement/coarsening boundaries while preserving joint feasible sets and provenance; then complete aggregate-native transaction effects and conservation ledgers before the connected Glm stress test.


## BCC160 — explicit resolution information retention and loss semantics (2026-12-08)

**Implementation checkpoint:** exact PR-head commit `a87215afea8a588d391417170ccceb8f689ded85` passed PR CI #3261; post-merge CI #3262 passed (Rust engine and GUI typecheck/build).

### Implemented
- Added `ResolutionInformationRecord` with source/target resolution, identified-constituent count, dimensioned unresolved-remainder interval, composition characterization, identity availability, information effect, evidence and an explicit previous-transition chain.
- Added identity states: `IdentifiedConstituentsAddressable` (still subject to operation-specific ownership/eligibility/conservation checks), `JointlyBoundedConstituentsNonOperational` (marginal maxima are not independently spendable), and `AggregateCompositionOnly` (identity survives descriptively, not as transaction inputs).
- Exact refinement proposals record identified material addressability and explicitly quantified unresolved remainder. Persistent mixed pools created from these proposals retain the transition record.
- Exact coarsening proposals and resulting adaptive aggregate pools record suppression of operational material identity while retaining evidenced aggregate composition and the unresolved remainder.
- Bounded refinement proposals and persistent bounded mixed pools record joint composition constraints and non-operational constituent bounds. Bounded coarsening records that operational identity is suppressed while joint feasible composition constraints, total bounds, remainder and evidence are retained.
- Successive refinement/coarsening records chain prior information records. Aggregate-pool construction validates that the record's target resolution and remainder quantity basis match the stored pool.
- Added `MixedResolutionPool::with_identified_entries` so runtime substrate debits/credits and R-pool transfers update the identified count while preserving the prior transition chain and unresolved remainder. An empty identified set with a positive unresolved remainder remains a valid mixed pool, not an absent inventory.
- Runtime exact refinement now builds partial mixed pools from the actual proposal record. Transformation effects, D1 R6 transfer and R6 conversion preserve mixed-pool information records through entry changes.
- Tests cover exact/bounded refinement and coarsening semantics, previous-record chaining, basis/target validation, runtime persistence, and removal of all identified entries without discarding unresolved remainder.

### Scope and remaining limits
- Complete exact refinement may become a fully identified `Present` inventory; its no-loss transition record remains in the returned proposal rather than a separate persistent metadata wrapper on that inventory. Complete identified inventory still has exact identities and quantities, so no uncertainty is discarded by that representation choice.
- Imported/manually constructed mixed pools begin with an explicit same-level baseline record; provenance before that import is not fabricated.
- This records information semantics; it does not authorize any transaction. Existing operation-specific resolution, ownership, evidence and conservation guards remain mandatory.
- Aggregate-native transaction effects/ledgers remain open. Glm remains the connected mixed-resolution stress test after that ARF-3 gate; D6/D7/D8 organism-specific chemistry remains deferred.


### BCC160 merged

PR #30 was squash-merged as `8f11b6e3c04b26a991add4a222aef08d0fe1f557`. Exact PR-head CI #3261 and post-merge CI #3262 passed (Rust engine and GUI typecheck/build). BCC160 now makes the information state of exact and bounded resolution transitions explicit, preserves previous-transition lineage, and keeps runtime mixed-pool mutations from discarding unresolved remainder or transition semantics.

**Next:** implement aggregate-native transaction effects and conservation ledgers with typed ownership/effect proofs. Once that ARF-3 gate is closed, run Glm as the connected mixed-resolution stress test; then resume D6–D8 organism-specific pathway completion.



## BCC161 — aggregate-native transformation effects and conservation ledger contract (OPEN)

Tracking issue: [#31 — BCC161](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/31).

### Verified starting boundary

- `SimulationRuntimeState::stage_transformation_effects` resolves definition-owned ports, validates input/output resolution requirements, stages exact material effects against an isolated clone, and applies explicitly owned ATP and phase-volume effects before replacing the candidate state.
- Mixed pools permit operations against identified entries when the material/version is exact. The unresolved remainder is not a named substrate and is not available to an identity-dependent transformation.
- `BoundedPoolTransferRecord` already covers typed whole-pool transfer evidence, including quantity bounds, identified allocations, unresolved remainder, joint composition, ownership/state-change and conservation references. BCC161 must reuse it rather than duplicate whole-pool transfer.
- BCC160's `ResolutionInformationRecord` records resolution transition effects and lineage and is preserved through relevant mixed-pool runtime mutations.
- The remaining gap is a general aggregate-native transformation effect and conservation-ledger contract, not another pool representation or a general relaxation of resolution guards.

### Scope

1. Define a typed, definition/profile-owned aggregate-effect contract with quantity basis, source/destination owners, composition evidence, supported resolution states and a defined effect over the complete represented joint feasible composition.
2. Execute only when the operation is valid for every feasible represented composition, or when resulting joint bounds/correlations can be conservatively retained. Defer or reject when hidden identity affects validity or the result cannot be represented conservatively.
3. Account explicitly for consumed inputs, products, coproducts, recoverable outputs and residual/waste, plus separately owned energy/cofactor effects. Preserve dimensional bases; do not use midpoint estimates or infer conversions.
4. Bind the candidate/transaction to exact definition version, source-state revision, owners, state changes, conservation evidence and material/energy ledger entries.
5. Commit all affected owners and ledgers atomically through the existing coordinator. Stale revisions, invalid accounting or failed validation leave state, registry and operation history unchanged.
6. Preserve `ResolutionInformationRecord`, unresolved remainders and joint composition constraints through successful effects.
7. Prove one small generic aggregate-native vertical slice and test identity-dependent rejection, infeasible/ambiguous bounds, missing coproduct/residual accounting, incompatible bases, stale revisions and rollback.

### Acceptance gate

- Aggregate-native execution is possible without materializing constituent identities, but only under an explicit operation-specific proof.
- Material and energy/cofactor accounting reconcile across all affected owners; no input disappears and no output is fabricated.
- Joint constraints remain joint; marginal maxima are never independently spendable.
- The typed transaction and its effect/ledger evidence publish exactly once, or nothing publishes.
- Existing exact-material pathways, BCC155 whole-pool transfer, BCC160 information records and current resolution guards remain compatible.
- Exact PR-head and post-merge CI pass: formatting, Clippy with warnings denied, full Rust tests, and GUI typecheck/build.

### Exclusions and order

Glm's connected mixed-resolution stress test follows this gate. D6–D8 organism-specific chemistry, mDAP pathway work and population scaling remain deferred. Do not guess missing species, stoichiometry, phase allocation, conversion factors or reaction outcomes. Do not partially spend unresolved remainder without a separately proven conservative allocation contract.

First audit the current evaluator/runtime/transaction boundary; then implement the smallest reusable contract and generic vertical slice.

## BCC161 implementation increment — definition-bound partition evidence (2026-12-08)

PR #34 adds a definition/profile-bound aggregate partition proposal and a typed transaction evidence record. The proposal carries one shared lineage object across its two outputs, preserves the source joint composition/evidence/information history, and requires three explicit distinct owner references. A proposal can be converted into transaction evidence only when it carries a versioned transformation definition and profile scope.

The transaction record captures definition ID/version, profile ID, all three owner references, exact bit-pattern snapshots of source and destination total intervals, source and destination unresolved-remainder intervals, and exact IEEE-754 partition fraction bit patterns. Its constructor independently checks that the complementary fractions reproduce both total and unresolved-remainder intervals conservatively. Generic `VersionedState::commit` deliberately rejects a transaction carrying this record with `SpecializedCommitRequired`; the specialized commit must not be enabled until a runtime coordinator validates all three owner references against one revision-pinned candidate.

Exact-head GitHub Actions run 48147986326 passed on `07e163f3ccd0c3cb594a366e05673db04b266f9f` (Rust engine and GUI typecheck/build).

**Remaining before BCC161 closure:** materialize two destination bounded pools with retained joint lineage; stage source debit and both destination credits on one isolated runtime candidate; validate profile/definition/owner pins against actual state; add typed material/energy/cofactor disposition ledgers; implement the specialized atomic commit; test stale revision, infeasible composition, identity-dependent rejection and full rollback. Keep the generic commit gate closed and Glm blocked until all acceptance criteria pass.


### Follow-on: persistent bounded-pool partition materialization

The implementation now also includes `BoundedMixedResolutionPool::partition`. It scales every constituent interval, source total and unresolved remainder by the same exact fraction/complement, preserves the joint composition/evidence/characterization and resolution-information chain, and gives both destination pools one shared Arc-backed `BoundedPoolPartitionLineage`. Coarsening retains that lineage. Tests cover both outputs, shared lineage, interval conservation, and invalid partition IDs/fractions. This is still pool materialization only: runtime source removal, two destination owner credits, ownership-invariant integration, and specialized atomic commit are not yet implemented.

Exact PR-head CI run 48148597080 passed on `84287ecbe0bb4f59f98c96c07a9afa6905cbe950` (Rust engine and GUI typecheck/build).


### Follow-on: revision-pinned three-owner staging and specialized commit (2026-12-08)

The runtime now exposes a candidate builder that stages one bounded source R-pool debit and two correlated destination R-pool credits on a cloned `SimulationRuntimeState`, requiring the exact source snapshot revision. The destination pools retain complementary sides of one shared partition lineage; organism ownership validation permits exactly that correlated pair while continuing to reject other duplicate material ownership.

A specialized `VersionedState<SimulationRuntimeState>` commit validator now checks the typed partition record against the candidate's actual source/destination R-pool contents, owner references, shared lineage, source/destination totals and unresolved remainders, complementary fractions, definition/version and profile pin. It also requires one organism commit scope, the exact three ownership-allocation references, the aggregate-partition conservation reference, and matching request inputs/targets. The generic commit path remains fail-closed. A `SimulationState` wrapper resolves the transformation definition from the run's retained profile catalog and verifies the run profile/version before allowing the specialized path.

A runtime test exercises successful atomic publication of the three owner changes and exactly-once transaction/request/execution history. Exact-head GitHub Actions run 48150697599 passed on `b24105717322ed6828f332f07db686f8a3eb5038` (Rust engine and GUI typecheck/build).

**Remaining:** add negative atomicity tests for wrong profile/definition, mismatched owners/lineage, stale revision, wrong state-change/conservation references and rollback; prove operation-specific feasibility over the complete joint composition set; add explicit material/energy/cofactor disposition ledgers; then run the Glm mixed-resolution gate. BCC161 remains open until these pass.


## BCC161 — profile-authorized atomic partition publication (2026-12-08)

The next critical transaction boundary is now implemented on `implementation/bcc161-aggregate-partition-v1`:

- `ProfileDefinition` retains versioned `AggregatePartitionDefinition` records separately from chemistry transformations. This is intentional: the operation partitions aggregate ownership and does not claim a chemical conversion.
- `ProfileCatalog` resolves the exact catalog version and profile version supplied by the run configuration; the specialized commit requires the exact aggregate-partition definition ID/version/profile tuple to be present.
- The specialized commit reconstructs the candidate from the authoritative versioned state and the record's partition ID/fraction, then compares the reconstructed state with the submitted candidate. This rejects overwritten destinations, a different source, or unrelated owner mutations smuggled into the same transaction.
- The typed transaction record retains source and both destination total/remainder snapshots. Its explicit side-effect ledger records exactly zero energy delta and no cofactor effects. Phase-volume effects are rejected for this ownership-only operation.
- Negative-path runtime tests cover stale basis, wrong catalog version, absent profile version, and a forged candidate using a different partition fraction. Rejected attempts leave authoritative revision, transaction index, request outcome history and execution history unchanged.
- The underlying atomic commit path stages transaction-index registration, request outcome, and execution event on clones before publishing the candidate and new revision; no fallible step remains after publication starts.

Exact-head GitHub Actions run `48153143196` passed on `7f96f1b9f4b16810d14566b02d5661417413e301`: Rust engine checks/tests and GUI typecheck/build succeeded.

**Still required before BCC161 closure:** exercise failure during the final atomic-commit staging itself (e.g. transaction-index/request/execution rejection) with explicit rollback assertions; ensure the profile's organism binding is checked where the run model requires it; add a positive end-to-end coordinator test through `SimulationState` using a retained profile catalog; complete the independent feasibility/identity-dependence rejection matrix for all aggregate effect kinds. The current vertical slice authorizes only uniform, composition-preserving, mass-basis aggregate partitioning and remains energy-neutral/cofactor-free. Glm interoperability stress testing remains gated until these checks and exact-head CI pass.


## BCC161 — final coordinator and atomic-staging proof increment (2026-12-08)

The final critical commit-path checks have been extended:

- A test-only seeded duplicate transaction registry forces failure inside the final commit staging sequence after the specialized runtime validator has accepted the candidate. The test verifies no candidate state/revision publication, no additional transaction registration, and no request or execution history mutation.
- A positive `SimulationState` coordinator integration test now constructs a run with an explicit profile version and retained `ProfileCatalog`, resolves the profile-owned aggregate partition definition, stages a three-owner candidate, and commits it through the public run-level coordinator. It verifies the resulting revision, transaction history, request/execution outcome, source debit and both bounded destination credits.
- The specialized runtime validator now also rejects a candidate whose organism carries a conflicting genome/profile binding; an unresolved binding remains distinct from a conflicting one and does not cause an inferred profile identity.

Exact-head GitHub Actions run `48155178744` passed on `233b38651da3eb2f3f9e76db7092db8e9fd47c39`: Rust engine checks/tests and GUI typecheck/build both succeeded.

**Remaining before BCC161 can be declared closed:** complete the acceptance review against the full BCC161 contract and confirm whether any additional aggregate effect kinds are in scope beyond the uniform composition-preserving mass partition. The current implementation does not generalize this authorization to identity-dependent chemistry, count pools, energy effects, cofactors, or phase-volume changes. Glm mixed-resolution stress testing remains gated on the BCC161 acceptance review and the eventual merge/post-merge CI.


## BCC161 partition slice accepted and merged — 2026-12-08

PR #36 was accepted as the first narrow aggregate-native effect kind and squash-merged into `implementation/step-0-foundation` as `9113c4cd854d4d21a353a6a38c916661a6c20cbb`. It implements profile-pinned, revision-checked, atomic partition of a bounded mass-basis aggregate into two correlated destinations. The operation applies one common complementary fraction to total and unresolved-remainder intervals, preserves joint composition and shared lineage, and records the exact neutral energy/cofactor/phase-volume side effects. Exact-head CI run 48155341680 passed before merge.

This is accepted only as an ownership-redistribution effect. It is not chemical conversion and does not satisfy the full aggregate-native transformation/ledger contract in Issue #31. Identity-dependent chemistry, products/coproducts/residuals, non-neutral energy or cofactor effects, phase-volume changes, and general operation-specific feasible-set proofs remain open. Issue #31 remains OPEN; Glm and M1 remain gated.

Post-merge CI run 48158654609 was started on merge commit `9113c4cd854d4d21a353a6a38c916661a6c20cbb` and was still in progress at this update. Do not record post-merge validation as passed until the run completes successfully.

**Next:** continue Issue #31 by specifying and implementing the reusable aggregate transformation contract beyond partitioning. Keep operation kinds separate where their accounting or proof obligations differ. Then complete the remaining ARF-2/3 gaps, run Glm only after those gates close, and proceed to the remaining pathway and scaling work in dependency order.


### BCC161 post-merge validation — passed

Post-merge GitHub Actions run [48158654609](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48158654609) completed successfully on merge commit `9113c4cd854d4d21a353a6a38c916661a6c20cbb`. The accepted partition slice is merged and validated on the foundation branch. This does not close the broader Issue #31 contract or unblock Glm/M1.

### Aggregate-effect source audit — next design boundary

The existing exact-material transformation engine already has profile-scoped definitions, typed input/output ports, independent output kinds (including product, intermediate, coproduct, residual and waste), constituent-balance validation, ATP effects, phase-volume effects, resolution requirements, isolated candidate staging, and a shared atomic transaction coordinator. These mechanisms should be reused rather than duplicated.

The gap is at the aggregate boundary: current transformation proposals carry exact `MaterialQuantity` effects and material references; default input/output resolution requirements demand identified material; the constituent-balanced validator requires a retained material catalog and validates identified constituent ledgers. Runtime staging applies exact material debits/credits and ATP/phase-volume effects on a clone. Transaction records have typed payloads for bounded whole-pool transfer, aggregate partition and phase-volume effects, but no general typed aggregate chemical disposition ledger binding aggregate input/output intervals, unresolved remainders, correlated composition, coproduct/residual outputs and energy/cofactor side effects to one operation-specific proof.

**Design decision for the next increment:** preserve the current exact-material pathway and commit path. Add a separate, profile-owned aggregate-effect contract/ledger only for operations whose effect can be proven across the complete represented feasible set. It must specify supported quantity basis, source/destination owners, composition evidence, joint-bound transformation, explicit material dispositions, separate energy/cofactor effects, phase-volume disposition, and fail-closed behavior. It must not infer constituent identity or turn marginal maxima into independently spendable quantities. The first chemistry-capable aggregate effect should be a simple, fully specified operation selected from existing profile chemistry only after its stoichiometry and all outputs are evidenced; do not guess a pathway.


## BCC162 implementation checkpoint — 2026-12-08

The BCC162 design contract was approved and documentation-only PR #37 merged as `494f264d4b9b303bc0851d62fdf4f020fbd53d4b`. The implementation branch `implementation/bcc162-aggregate-chemical-effects` adds the first typed aggregate chemical-effect record layer in `crates/evosim-core/src/aggregate_chemistry.rs`.

This increment defines profile/version-scoped operation identity; explicit input and output material dispositions with owner, port, material version and interval quantity; a separate energy ledger; separate cofactor effects; explicit phase-volume effect records; and provenance pointers for the future feasible-set verifier. Per-port quantity bases are retained independently; no implicit mass/amount/count conversion is introduced. Structural checks reject missing/duplicate port IDs, invalid references/quantities, and unresolved phase-volume effects.

**Important boundary:** these records are not an executable transformation. The feasible-set evidence is provenance only, not a proof token. `is_runtime_executable()` intentionally returns false. There is no aggregate inventory staging, conservation proof, runtime coordinator adapter, profile catalog registration, or positive chemistry operation in this increment. Those are subsequent gates; no reaction or stoichiometry has been invented. CI run 48161081565 passed formatting, Clippy, workspace tests, and GUI checks for commit `4c1568126f0f318a67f2c132ea2a2de3fa8b336a`.

**Next:** design and implement the actual complete-feasible-set verifier and typed constituent/material conservation proof, then bind verified records to the transaction model and atomic runtime coordinator. Do not enable execution until both proof and accounting are enforceable by code.


Exact PR-head validation for [PR #38](https://github.com/coringilbert16-cmyk/EvoSim2.0/pull/38) passed in CI run [48161234656](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48161234656) on commit `06eaac42a189629313e77058aac50620b61d0e25`: formatting, Clippy, workspace tests, and GUI typecheck/build all passed. The earlier pre-plan-update run 48161081565 also passed.


## BCC162 complete-feasible-set verifier checkpoint — 2026-12-08

Implementation in `crates/evosim-core/src/aggregate_feasible_set.rs` now provides a pure, non-executable verifier for aggregate material conversions.

- Optimizes each input/output material's quantity bounds over the **joint bounded composition simplex**, not by treating marginal constituent intervals as independently spendable. The simplex LP uses the bounded-box-plus-sum constraint and an explicit slack variable for a partial composition's unknown remainder.
- Requires one explicit, version-pinned transformation rule for every identified source constituent. Per-source output mass yields must account for the full source mass.
- Verifies elemental mass conservation for each source constituent using directly characterized elemental mass composition, or recursively expanded **complete** heterogeneous material composition from the pinned material catalog. Missing or partial composition evidence fails closed. No molecular weights or stoichiometric-to-mass conversions are inferred.
- Pins the resulting proof record to the material catalog version, retains the source joint composition and mapping, and preserves the unknown remainder unchanged without assigning it a material identity.
- Quantity basis is mass-only in this increment. Output intervals are projections over the retained joint proof and are not independent spendable allocations.

Exact-head CI [run 48164766360](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48164766360) passed Rust formatting, Clippy, all workspace tests, and GUI typecheck/build on `9f5ec6f3f1327a989acc8610863349a5123c495f`.

**Still not executable:** the proof is not yet attached to `AggregateChemicalEffectProposal`, reconciled against its declared port ledgers, authorized against the run-pinned profile/catalog, or staged/published through the atomic transaction coordinator. Energy/cofactor/phase-volume proof integration and stale-state/rollback tests remain next. No reaction or stoichiometry was selected. Glm and M1 remain gated.


## BCC162 proof-to-proposal binding checkpoint — 2026-12-08

The aggregate chemistry proposal can now be bound to a verifier-created `AggregateFeasibleSetProof` via `bind_feasible_set_proof`. Binding requires exact source snapshot and proof-method references, one-to-one equality between all nonzero source material ports and proof input bounds, consumed input dispositions, and one-to-one equality between output material/disposition ports and proof output bounds. Missing, extra, duplicated, or quantity-mismatched ports are rejected. Zero-quantity projections are omitted from the required port set.

The result is a `VerifiedAggregateChemicalEffect` wrapper retaining both proposal and proof. It remains explicitly non-executable. This does not yet validate energy/cofactor/phase-volume effects against the selected operation, authorize the proof against the run-pinned profile/catalog, resolve authoritative owners, stage candidate state, or publish an atomic transaction.

Exact-head CI [run 48166132154](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48166132154) passed formatting, Clippy, all workspace tests, and GUI checks on the code checkpoint before the documentation-only clarification commit. PR #38 remains draft and unmerged.


## Runtime representation gate identified — BCC162 audit, 2026-12-08

The current `ResourcePoolContents` supports exact, adaptive, mixed and bounded pools. `BoundedComposition` stores constituent marginal intervals coupled by the composition simplex. A general aggregate conversion is a linear mapping of the source feasible set; its image can contain additional correlations that are not necessarily expressible by the current bounded-simplex representation.

Rebuilding each output from marginal intervals alone would create an outer approximation and discard the exact shared transformation lineage. That may be conservative for some future operations, but it is not an acceptable silent substitution for the approved correlated-feasible-set contract. The runtime adapter must either:

1. introduce a proof-carrying derived aggregate representation that retains the shared source proof/mapping across sibling outputs; or
2. explicitly constrain the first executable operation class to mappings proven exactly representable by the current bounded-simplex pool.

No runtime mutation or transaction integration has been implemented. The design choice is open; do not commit aggregate chemistry until this representation boundary is resolved.


## BCC162 typed owner-location checkpoint — 2026-12-08

The BCC162 material ports now carry an optional typed `TransformationAccountingLocation` in addition to the opaque owner reference. Proof binding fails closed with `MissingAccountingLocation` unless every nonzero input and output port declares its inventory domain. This prevents a proof-bound proposal from reaching a later runtime stage with an owner string but no authoritative owner class/location contract.

Tests cover the successful typed-location binding path and rejection when any port omits its accounting location. Exact commit `a5eb4dd3c06eb37ffee2118a7da03d9df1da7501` passed both push and pull-request CI: Rust engine and GUI typecheck/build (runs [48167802211](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48167802211) and [48167818176](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48167818176)).

**Still not executable:** typed locations are not yet resolved against a candidate runtime, and no aggregate material/cofactor/energy/phase-volume effects are staged. Run-pinned profile/catalog authorization, exact derived-joint-feasible-set representation, complete side-effect validation, atomic publication, stale-state rejection and rollback remain open. The runtime representation gate remains hard: do not reconstruct outputs from independent marginal intervals.


## BCC162 candidate-runtime owner-resolution checkpoint — 2026-12-08

A read-only resolver now accepts only a proof-bound `VerifiedAggregateChemicalEffect` and resolves every input/output owner through its typed `TransformationAccountingLocation` against the candidate `SimulationRuntimeState`. It returns the port-to-owner mapping without mutating inventory. Missing locations fail closed; a patch reference declared as an organism inventory is rejected as an owner-location mismatch. Tests cover successful environmental owner resolution and wrong-owner-class rejection.

Exact commit `62ed47db4981614fdb88b51aab24f7170a95a6e3` passed push CI run [48168755254](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48168755254): Rust engine and GUI typecheck/build both succeeded.

**Boundary remains non-executable:** owner resolution does not yet verify exact material stock/quantity against each inventory, authorize the definition against the run-pinned profile/catalog, validate energy/cofactor/phase-volume ledgers, stage aggregate inventory mutations, or atomically publish them. Exact derived joint-feasible-set representation remains unresolved; independent marginal reconstruction is prohibited.


## BCC162 exact derived-composition checkpoint — 2026-12-08

The feasible-set proof now exposes `derive_exact_output_composition`, which returns a proof-carrying derived composition only for a bijective mapping with exactly one output per identified source constituent, exact unit mass yield, and unique output material identities. It relabels the source constituent fractions without changing any bounds, so the same composition simplex and all shared correlations are preserved exactly; the partial unknown remainder remains unchanged. Non-bijective, split-output, non-unit-yield, or output-collision mappings fail with `NotExactlyRepresentable` rather than being rebuilt from marginal intervals.

Tests prove the exact one-to-one case preserves source fractions, characterization, unresolved remainder and proof lineage, and that two source constituents coalescing into one output are rejected by this narrow representation path. Exact commit `64b6bd841fb48f98accfc6b167b7085997f8a68d` passed both push and pull-request CI: [48169309031](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48169309031) and [48169324335](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48169324335); Rust engine and GUI typecheck/build succeeded.

**Limit:** this establishes an exact representability class, not runtime pool materialization or a general derived-polytope representation. It does not authorize operations or stage effects. The runtime adapter must consume this proof-carrying representation directly; it must not discard lineage.


## BCC162 exact output-pool materialization checkpoint — 2026-12-08

A proof-derived exact composition can now be materialized as a persistent `BoundedMixedResolutionPool` through `BoundedMixedResolutionPool::from_exact_derived_composition`. The API accepts only `ExactDerivedAggregateComposition`, which itself can only be produced by the verifier's narrow bijective one-to-one, exact unit-mass-yield mapping. Materialization preserves the source total interval, each output constituent's bounded fraction, the shared joint simplex, characterization and unknown remainder; it carries source evidence plus pinned catalog/method provenance into the resolution record.

Tests cover complete and partial composition materialization. The partial test verifies the identified output interval and the unknown remainder remain distinct and unchanged. Exact commit `02e85213a682da8417f3f36d283b8e215a5485e1` passed both push and pull-request CI: [48170212877](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48170212877) and [48170230332](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48170230332); Rust engine and GUI typecheck/build passed.

**Execution boundary:** this creates a valid proof-carrying output pool value but does not yet replace an authoritative runtime inventory. Runtime inventory resolution/quantity validation, candidate staging of all inputs/outputs, run-pinned profile/catalog authorization, energy/cofactor/phase-volume validation and atomic publication/rollback remain open. The pool remains jointly bounded and non-operational for any consumer that would independently spend marginal maxima.


## BCC162 profile authorization and narrow candidate-staging checkpoint — 2026-12-08

Profile definitions now own exact-version aggregate chemical operation definitions. `ProfileDefinition::with_aggregate_chemical_effect_definitions` rejects cross-profile definitions and duplicate ID/version pairs; `ProfileCatalog::resolve_aggregate_chemical_effect` requires exact profile ID/version and exact operation ID/version. Tests cover exact resolution, absent versions, duplicates and profile mismatch. Exact profile/catalog code commit `2934994a9382d06c1cc628d5ff7bb3efecff9908` passed CI run [48171183415](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48171183415) (Rust and GUI jobs).

A narrow candidate staging method now accepts a proof-bound effect, profile catalog/version and material catalog. It verifies the exact profile-owned definition and exact material catalog version against the proof, requires ChemicalConversion, neutral energy, no cofactor/phase-volume side effects, point-valued mass input/output ports, and one common organism R-pool destination. It debits consumed inputs on an isolated clone and installs the proof-derived `BoundedMixedResolutionPool` at the destination, preserving joint composition and unknown remainder. Unsupported output dispositions/topologies fail closed. The `VersionedState` candidate wrapper checks both current revision and the proof's source-snapshot reference before staging. Exact staging commit `6306123f0b7eda83dde520904d90ec79789c2c9a` passed CI run [48171836136](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48171836136) (Rust and GUI jobs).

**Not yet a complete execution/commit path:** the caller must still supply the actual run-pinned profile catalog/version; complete side-effect ledgers beyond the neutral/no-effect subset are unsupported; there is no aggregate-specific transaction record/commit coordinator integration or end-to-end rollback/stale-race test yet. Candidate staging is isolated and does not publish authoritative state. Broader non-bijective derived feasible sets remain unimplemented.


## BCC162 end-to-end candidate proof — 2026-12-08

Added an end-to-end candidate test using a complete, exact one-constituent environmental source: the verifier proves elemental mass conservation, the operation resolves through an exact profile definition, the source patch is debited on a clone, and the output is installed as a bounded R6 pool. The test asserts the original runtime remains unchanged and the candidate retains the output identity, source total and exact zero unknown remainder.

The first test run exposed conservative LP projection rounding: the verifier's marginal input/output bounds may be slightly wider than a mathematically exact source quantity. Staging now requires an exact source total and exact source constituent fractions, then computes consumed input quantities directly from that source simplex. It never spends the widened marginal upper bound or selects a midpoint. Output pool materialization likewise retains the exact composition. Exact commit `67d47bf5ceffe84fe2943e07814b17b164593c49` passed CI run [48172761256](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48172761256), including Rust fmt/clippy/tests and GUI typecheck/build.

**Remaining gate:** the candidate method is not yet connected to the run's immutable configuration pins or the shared transaction commit coordinator. It is not a published state transition. Add stale-snapshot, rollback, multi-owner and commit metadata tests before treating this vertical slice as complete.


## BCC162 run-pinned candidate boundary — 2026-12-08

The aggregate candidate path is now exposed through `SimulationState::stage_aggregate_chemical_effect_candidate`, not only the lower-level `VersionedState` adapter. This entry point obtains the profile catalog, profile version and material catalog from the active SimulationState's retained run configuration, rejects an operation scoped to a different profile, and delegates to the snapshot/proof-bound candidate stage. Callers cannot substitute catalogs or profile versions at this boundary. Missing run pins fail closed. The returned runtime is still an isolated candidate; no authoritative publication occurs here. Exact code commit `a578483afacbde8fe5be00d4cd5a507a1175ae74` passed CI run [48173126956](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48173126956), Rust engine and GUI jobs.

**Remaining execution boundary:** typed aggregate transaction record, proof-to-transaction provenance, commit-scope/state-change validation, publication through the AUD-089 coordinator, and end-to-end stale/rollback tests. Non-neutral energy, cofactor and phase-volume effects remain unsupported by this first executable class.


## BCC162 typed transaction and atomic commit path — 2026-12-08

A typed `AggregateChemicalEffectRecord` now captures exact operation/profile versions, source snapshot, proof and method references, material catalog version, source total, source joint-composition fraction bounds, unresolved remainder, exact derived output composition, every input/output port (owner, location, disposition, material version and bit-preserved quantity interval), and energy/cofactor/phase-volume ledger. `Transaction` can retain and compare this record.

`SimulationState::commit_aggregate_chemical_effect` now validates request/definition/execution/snapshot references, requires the exact typed aggregate record, checks proof and method references in the conservation ledger, resolves all input/output owners, requires commit scope for every affected owner, and requires a material-inventory state-change reference for every material port. It stages using the active run's pinned catalogs and publishes the candidate through the shared AUD-089 atomic commit boundary. Unsupported energy/phase-volume state changes and generic partition/transfer records are rejected for this path. Exact commit `4efa62184ba4dde18d09f8a2f1f42ee81bf1a63f` passed CI [48174132629](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48174132629); exact port-to-state-change and proof/method conservation-reference validation passed CI [48174318002](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48174318002), Rust and GUI jobs.

**Verification still required:** end-to-end SimulationState commit test with real OperationRequest/OperationExecution/Transaction metadata, stale snapshot rejection at the commit boundary, rollback on a late failure, and proof that transaction registry/request/execution/state all advance together or not at all. Current end-to-end test covers candidate staging only; the commit path compiles and its validation gates are implemented but not yet integration-tested.


## BCC162 full commit acceptance checkpoint — 2026-12-08

The end-to-end test now exercises `SimulationState::commit_aggregate_chemical_effect` using the active run's pinned profile/material catalogs, a proof-bound environmental source port, an organism R6 bounded-pool output, typed port state-change references, owner scopes and the AUD-089 coordinator. It verifies: (1) successful publication debits the environmental source and credits the bounded organism pool while advancing the state revision and recording request/execution/transaction history; (2) a proof tied to an older source snapshot is rejected without publication; and (3) a late AUD-089 request-outcome failure after candidate staging leaves runtime state, registry and execution history unchanged. Exact head `72d6dc1d334f7f7a5457a9a581fa1953084f7470` passed CI run [48179722063](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48179722063), including Rust fmt, Clippy, workspace tests and GUI typecheck/build.

**Acceptance status:** the full commit/stale/rollback integration gate is now passed for the currently supported narrow BCC162 class. BCC162 is not globally closed: non-bijective/split output mappings, non-neutral energy, cofactors, phase-volume effects, broader owner topologies and the D6–D8 cross-resolution stress suite remain open. M1 remains gated.


## BCC162 typed transaction-port hardening — 2026-12-08

The aggregate chemical transaction ledger no longer stores accounting locations and port dispositions as debug-formatted strings. `AggregateChemicalPortRecord` now retains the exact `TransformationAccountingLocation` enum and a direction-tagged `AggregateChemicalPortDisposition` (`Input(AggregateInputDisposition)` or `Output(AggregateOutputDisposition)`). The full commit integration test asserts the environmental source input is `Consumed` and the organism R6 destination is a `Product`, so audit consumers can inspect semantics without parsing presentation strings. Exact commit `8e769c9f556ee6e795b4b8472b46659ebf1e3524` passed CI run [48180679834](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48180679834), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

This hardens the typed accounting boundary; it does not broaden the supported execution class. BCC162 remains narrow and fail-closed for split/non-bijective outputs, non-neutral energy, cofactors, phase-volume effects and broader owner topologies.


## BCC162 fail-closed side-effect regression — 2026-12-08

Extended the full commit integration test with a proof-bound proposal that retains the same valid material ports and feasible-set proof but declares a non-zero energy debit. Candidate staging rejects it with `UnsupportedSideEffects` and asserts the candidate runtime is byte-for-byte/equality unchanged. This directly tests that the current narrow execution adapter does not silently ignore or publish an unimplemented energy effect. Exact commit `e3abc49862e429fedf316e3e86713b0efb8f3049` passed CI run [48181295805](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48181295805), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

This is a negative safety regression, not support for energy-coupled aggregate chemistry. Cofactor and phase-volume effects remain unsupported by the current adapter and require their own explicit ledger/owner/atomicity contracts before execution.


## ARF-1 run-pinned policy and scoped override resolution — 2026-12-08

`SimulationConfig` can now retain an explicit run-level `AdaptiveResolutionPolicy`, and `SimulationState` carries it as authoritative run context. The policy is included in `SimulationSnapshot`; snapshot schema version advanced from 2 to 3 so restored runs retain the same resolution constraints. `AdaptiveResolutionPolicyOverride` provides optional state/process overlays. Overlays inherit unspecified fields, may narrow the permitted resolution range or disable refinement/coarsening, and fail with `OverrideWidensParent` if they attempt to widen the parent range or re-enable a disabled transition. `SimulationState::resolve_adaptive_resolution_policy` applies state then process overrides in order. Tests cover inheritance, narrowing, nested override composition, widening rejection, missing run policy and snapshot round-trip. Exact commit `48decf6ed4829e58882368792b69ada5ea9a96b2` passed CI [48182073445](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182073445), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

**ARF-1 remains partial:** the run policy is now pinned and persisted, and override resolution semantics exist. Persistent storage/identity of individual state/process overrides and migration of all adaptive operations to consume the run-resolved policy remain open. Existing APIs that accept a policy directly are not yet globally routed through this resolver.


## ARF-1 state/process override ownership — 2026-12-08

Extended policy ownership beyond transient resolver arguments. `SimulationConfig` can retain a state-level `AdaptiveResolutionPolicyOverride`; `SimulationState` carries it and persists it through snapshot schema v3. `ProcessExecution` can retain its own process-scoped override. `SimulationState::resolve_adaptive_resolution_policy_for_process` now resolves the immutable run policy → retained state override → exact process invocation override, preserving the monotonic-narrowing rule. CI [48182669278](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48182669278) passed Rust fmt/Clippy/workspace tests and GUI typecheck/build on code head `87a89803e5a866d807d0507c716184c944f03bb9`.

**ARF-1 remains partial:** all adaptive operations have not yet been migrated to consume this resolver, and process execution persistence/recovery is not yet integrated into the SimulationSnapshot model. The policy owner chain is defined and represented; universal enforcement remains open.


## ARF-1 policy-enforced adaptive candidate entry points — 2026-12-08

Added SimulationState-level candidate APIs for bounded mass refinement, identified-material refinement, mixed-pool coarsening and identified-pool coarsening. Each accepts the exact `ProcessExecution`, resolves run → state → process policy through `resolve_adaptive_resolution_policy_for_process`, and only then delegates to the existing snapshot-pinned `VersionedState` candidate builder. A new regression verifies adaptive candidate staging fails with `AdaptiveResolutionPolicyNotConfigured` when the run has no policy pin. Exact code head `a4659c5df16c0232d7807817c3db13cb3145693a` passed CI [48183221184](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183221184), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

**Remaining ARF-1/ARF-2 integration:** lower-level runtime methods still accept a policy argument directly for internal composition/testing; production call sites must migrate to the SimulationState entry points. State/process overrides are retained, but process execution history is not yet included in durable SimulationSnapshot recovery. Semantic qualifiers and broader quantity/composition bases remain open.


## ARF-1 process-policy enforcement on a real refinement candidate — 2026-12-08

Added an integration test using a real organism adaptive R6 pool. A process override that disables refinement causes the SimulationState candidate API to reject staging with `AdaptiveRefinement(RefinementNotPermitted)` and proves the authoritative runtime remains unchanged. A second process with no additional override successfully stages the same refinement candidate; the candidate contains the refined identified pool while the authoritative state remains unchanged. Exact code head `da3e9a34a44648d0607c6bae09f77d904b451aef` passed CI [48183821083](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48183821083), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

This demonstrates that process-level policy affects actual candidate staging, not just policy calculation. Production call-site migration remains open.


## ARF-1 adaptive policy bypass closure — 2026-12-08

The low-level `SimulationRuntimeState` adaptive refinement/coarsening mutation methods and the corresponding `VersionedState` candidate builders are now `pub(crate)`. External callers must use the public SimulationState candidate entry points, which require the exact ProcessExecution and resolve the retained run → state → process policy chain before snapshot-pinned staging. Existing internal tests retain access. Exact code head `5becb26e7245340363a6204e653a6df2c6ae18ea` passed CI [48184339055](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184339055), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

This closes the public API bypass around the new resolver for the four refinement/coarsening operations. Internal crate code still requires audit as new adaptive call sites are added; BCC155 whole-pool transfer and BCC161 partition APIs remain separate because they preserve representation rather than selecting a refinement/coarsening policy.


## ARF-2 basis-explicit bounded composition representation — 2026-12-08

Added `BoundedQuantityComposition`, `BoundedQuantityConstituentFraction` and `BoundedQuantityFraction`. The composition retains an explicit `MaterialQuantityBasis` (amount of substance, mass or count), characterization, exact material identity/version and jointly feasible fraction intervals. Complete compositions must admit a simplex sum of one; partial compositions retain a coupled unresolved-remainder interval. Tests cover amount/count basis retention, partial remainder, complete composition feasibility and duplicate identity rejection. No conversion between mass/moles/count is inferred, and this type is not yet wired into the mass-only feasible-set verifier or executable transaction staging. Exact code head `d04e390efe5d8f3d76e5c2ca703875101a7eee7e` passed CI [48184790073](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48184790073), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

**ARF-2 remains partial:** basis-specific conservation proofs, basis-aware material catalog data, refinement/coarsening operations and transaction integration are still required before molar/count compositions can be operational.


## ARF-2 basis-explicit composition retained by adaptive pools — 2026-12-08

`AdaptiveMaterialPool` can now retain an `EvidencedQuantityComposition` whose declared `MaterialQuantityBasis` must exactly match the pool's absolute total basis. Amount- and count-based pools can therefore retain bounded joint composition without converting it into mass fractions. The existing mass-refinement entry points explicitly reject this generic composition as `UnsupportedQuantityBasis`; no amount/count refinement is inferred. Tests verify amount/count pool retention, basis mismatch rejection and fail-closed mass refinement. Exact code head `4e8d4fd5b6833b8e8df18247dd1746d1ba70b167` passed CI [48185218024](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185218024), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

**ARF-2 remains partial:** basis-specific refinement/coarsening, conservation proofs, catalog semantics and transaction integration remain required before amount/count compositions are operational.


## ARF-2 amount-basis bounded refinement proposal — 2026-12-08

Added `AdaptiveMaterialPool::propose_amount_refinement` for evidence-backed amount-of-substance compositions. It requires an amount-basis pool total and amount-basis joint composition, resolves exact material ID/version definitions from the catalog, derives constituent amount intervals from the shared simplex, and computes the coupled unresolved-remainder interval. The pure `BoundedQuantityRefinementProposal` retains the source total, every bounded allocation, remainder, composition and evidence. Tests verify interval calculations and prove count-basis refinement still fails closed pending a discrete integer-lattice solver. Exact code head `ccf25ff19b1b006358a60a1d7ad1325ce5d32f8c` passed CI [48185694907](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185694907), Rust fmt/Clippy/workspace tests and GUI typecheck/build.

This is a pure proposal, not a runtime mutation or transaction. Amount-basis runtime staging/commit, count-lattice feasibility and stoichiometric chemical transformation proofs remain open.


## BCC163 — correlated multi-output feasible-set representation (2026-12-08)

**Starting checkpoint:** PR #38 code head `c5fc86d9fb6a2a0d3cf6248233c8b869b2b70c48`; exact-head CI run [48185845830](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185845830) passed. Documentation-sync CI run [48185838812](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48185838812) passed. PR #38 remains open and draft.

**Why this is the next gate:** the current verifier can optimize output projections over the shared bounded-composition simplex, but exact persistent output-pool materialization is restricted to bijective one-to-one unit-mass-yield relabeling. General split/multi-output transformations can create correlations between sibling outputs that cannot safely be reconstructed from independent marginal intervals.

**Required BCC163 contract:**
- Retain the exact source feasible set, evidence, catalog version, transformation mapping and unresolved remainder in one immutable proof object.
- Represent sibling outputs as projections of that same shared proof; do not turn marginal extrema into independently spendable quantities.
- Expose a projection only when its bounds are jointly feasible under the retained source constraints and mapping.
- Preserve explicit material identity/version and output disposition for every output, including coproduct, residual and waste.
- Validate total mass and directly evidenced elemental-mass conservation over the complete feasible set.
- Reject unsupported quantity bases, incomplete composition evidence, non-conservative mappings and any output representation that cannot preserve the required correlations.
- Keep the first increment pure: verifier and proof representation only. Do not authorize runtime mutation or widen the executable adapter until output-owner staging, side-effect accounting and atomic rollback are separately proven.

**Acceptance tests:** multi-output split with a shared source uncertainty; jointly infeasible combination of individually feasible output maxima; complete and partial source composition; unresolved remainder preservation; duplicate/missing output disposition; material catalog version mismatch; mass/elemental conservation failure; unsupported basis; deterministic proof serialization/equality. Every rejected case must leave runtime untouched because this increment has no runtime mutation API.

**Out of scope for this first increment:** energy-coupled conversion, cofactor turnover, phase-volume effects, count-lattice refinement and general owner-topology runtime commits. These remain explicit later gates. BCC147 sequencing remains controlling: adaptive/general foundation first, M1 pathway expansion paused.


### BCC163 implementation increment 1 — shared correlated output set

Added `CorrelatedAggregateOutputSet` and borrowed `CorrelatedAggregateOutputProjection` views in `aggregate_feasible_set.rs`. The set owns one verifier-created `AggregateFeasibleSetProof`; every sibling output projection is borrowed from that same proof and retains access to the common source simplex, evidence and full constituent-to-output mapping. The API does not construct independent output pools from marginal intervals.

A regression uses two source constituents constrained by one complete simplex. Each output has a 10 kg marginal maximum although the source total is 10 kg; the test verifies both projections share the exact same source proof and that the marginal maxima cannot be interpreted as two independently available 10 kg pools. Exact code commit: `037e79cce659997221dbe70d3cdf25ff5f21accc`. CI run [48206148248](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206148248) was queued at this checkpoint; do not record it as passed until completion.

**Scope remains intentionally incomplete:** this increment retains shared lineage but does not yet provide a general joint-output allocation/feasibility query, materialize sibling runtime pools, or authorize execution. Next: add a joint-output feasibility operation over the shared source simplex and test explicit infeasible output vectors before any runtime integration.


### BCC163 implementation increment 2 — conservative joint-output vector check

Added `classify_joint_output_allocation` to the shared correlated output set. It constructs the output-by-source yield matrix from the retained proof, solves only full-column-rank systems, and checks the recovered source constituent masses against the common source-total interval, constituent fraction bounds and coupled unresolved-remainder bounds. A requested vector is classified as feasible, infeasible, or underdetermined. Rank-deficient mappings return `Underdetermined`; the verifier does not guess among possible source allocations.

Tests cover rejection of two independently maximized 10 kg outputs from one 10 kg source, acceptance of a jointly feasible 6 kg + 4 kg vector, and fail-closed handling of a rank-deficient mapping. Code commit: `d97fee483b5573b8be56028d3ae23f37318a9e13`. GUI CI passed; Rust CI attempts [48206644583](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206644583) and [48206652041](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48206652041) failed during rustup/toolchain download, before compiler diagnostics. A third retry is queued. Do not record the Rust checks as passed.

**Remaining proof limits:** the joint vector check is conservative and only returns a feasible result when the output matrix uniquely identifies source constituent masses. Rank-deficient mappings remain indeterminate even if some feasible allocation may exist. No runtime staging or transaction authorization is added.


### BCC163 increment 2 validation correction — 2026-12-09

The joint-output vector feasibility increment is now validated at code head `a2a9f88f66d1c759edad117dd0254729fae19966`. Initial Rust CI exposed one Clippy `needless_range_loop` warning in the row-reduction solver; the solver was rewritten with iterator-based row operations. Final CI run [48207330653](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48207330653) passed GUI typecheck/build, `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (474 passed, 0 failed). This validates the proof/classifier increment only. Runtime staging, materialization and transaction publication remain unimplemented; rank-deficient cases remain explicitly `Underdetermined`. The tldraw status card could not be read back after the latest attempt, so no synchronization claim is made; ARF-7 remains open.


### BCC163 — correlated output transaction and runtime staging increment (2026-12-09)

The aggregate chemical transaction ledger now retains the complete source-to-output mapping (source/output material IDs and versions, mass yields, and dispositions) instead of requiring the proof to collapse to a single derived output composition. The transaction coordinator has a specialized aggregate-chemistry commit gate that checks the transaction record against the verifier-derived record before atomic publication; the SimulationState aggregate-chemistry path now uses that gate.

Runtime staging now supports one source constituent splitting into multiple exact, point-valued mass outputs (for example product plus coproduct) at one organism R-pool destination. Each output amount is derived from the same source allocation and yield matrix, reconciled against the verifier's output bounds, and merged into the destination inventory as one candidate update. The integration regression exercises a 1 kg source split into 0.4 kg product and 0.6 kg coproduct, and the end-to-end SimulationState commit test now checks the identified inventory result.

Validation at head `0758c439272a8b4b76afac4d0a212419ec96ea56`: CI [48209052617](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48209052617) passed both Rust checks and GUI typecheck/build. Earlier failed runs during this increment were caused by compile/test integration issues and have been corrected; they are superseded by this passing head.

**Remaining boundary:** runtime staging still requires complete, point-valued mass composition, neutral energy, no cofactor or phase-volume effects, and all outputs to one organism R-pool destination. General bounded multi-output pools, cross-owner correlated output lifecycle, broader side-effect accounting and fully generalized transaction materialization remain the main work. M1 remains paused until the adaptive foundation is complete. The tldraw status-card read-back remains unavailable; ARF-7 remains open and the board is not claimed synchronized to this code head.


## BCC163 — exact sibling outputs across multiple runtime owners (2026-12-09)

The aggregate-chemistry runtime candidate now routes each exact point-valued sibling output through its own declared organism R-pool accounting location, rather than requiring all output ports to target one resource pool. Every debit and credit is applied to one isolated candidate runtime; any invalid destination or late failure discards the whole candidate. The verifier-derived source-to-output mapping remains the authority for each material/disposition quantity, and duplicate output material/disposition ports are rejected because the proof currently exposes one joint bound for that aggregate output rather than an independently justified per-owner split.

This expands the executable topology only for complete, point-valued mass source composition, neutral energy, no cofactors or phase-volume effects, one common input owner, and organism R-pool output destinations. Bounded interval-valued output storage, multi-owner input staging, cross-owner correlated inventory lifecycle/withdrawal, and broader side-effect accounting remain open. CI for code head `4d5057a88a37e3a95829d900dc004da237d3be94` is running; do not treat this increment as validated until it passes.


### BCC163 follow-up — distinct R-pool destinations proven (2026-12-09)

The end-to-end stale-safe atomic-commit regression now exercises one source split into a 0.4 kg product and a 0.6 kg coproduct, with the product routed to organism R6 and the coproduct to organism R7. Both destinations are published through one aggregate chemical transaction. Code head `43f4cff1889207bc82a942f57f6289725793a4ff` passed CI run [48289166519](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48289166519), including Rust formatting, Clippy, workspace tests and GUI checks.

Scope remains point-valued outputs only. The next major step is a persistent shared correlated-output runtime representation for bounded intervals, with joint withdrawal/consumption checks and atomic updates across all referenced owners. M1 remains paused.


## Correlated output realization boundary — 2026-12-09

The shared output ledger now distinguishes two different states that must not be conflated:

1. **Proof-space bounds:** the verifier retains one correlated set of possible sibling outputs. Marginal intervals are not independently spendable balances.
2. **Realized runtime inventory:** a concrete output vector is selected and accepted only if `CorrelatedAggregateOutputSet::classify_joint_output_allocation` verifies it against the common source proof. The resulting `CorrelatedAggregateOutputLedger` retains the proof, the selected exact output vector, and cumulative withdrawals.

Partial withdrawals are now supported *after* realization, independently bounded by each selected exact output quantity. A proposed batch is checked together and returns a replacement ledger; overdraw is rejected without changing the prior ledger. This corrects the earlier overly restrictive API that treated consumption deltas as if they were a complete output realization.

The regression covers a jointly verified 4 kg / 6 kg sibling realization, a partial withdrawal from one sibling, further withdrawals across both siblings, and rejection of overdraw. CI passed on code head `6e04b03e0629b533bf06075e6e6e89a261f6b64e` (runs [48298404264](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48298404264) and [48298415244](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48298415244)).

**Still open:** this ledger is not yet attached to runtime resource-pool entries; the runtime still needs a persistent group registry and guarded multi-owner debit path. It also does not yet represent a still-uncertain output polytope as consumable inventory. Runtime integration must preserve this distinction rather than silently choosing marginal bounds.


## Runtime registration of correlated output inventory — 2026-12-09

The proof-backed output lifecycle now reaches `SimulationRuntimeState` for exact point-valued aggregate chemical conversions:

- Each committed conversion registers one runtime-owned correlated output group. The group retains the common verifier proof, the concrete realized output vector, and one owner/material link per verifier-ordered output projection.
- Ordinary material-effect debits are rejected when they target a registered correlated output. This prevents a transformation from silently spending a sibling balance without updating its shared ledger.
- `stage_correlated_output_withdrawal` stages one output withdrawal against the group ledger and the exact owner inventory on a cloned runtime. Both changes publish together, or neither does.
- The runtime integration regression verifies a 0.4 kg / 0.6 kg two-owner conversion, a 0.1 kg partial withdrawal from the first owner, matching inventory/ledger balances, and failure-atomic rejection of a 0.31 kg overdraw.
- Because the group registry is part of `SimulationRuntimeState`, it is carried by runtime clones and the existing versioned snapshot state.

Validation passed on code head `a3723abfe85e925ee893140a988acf5fd964560c`: Rust formatting, Clippy, all 476 Rust tests, and GUI typecheck/build. CI runs [48303992778](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48303992778) and [48304004152](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48304004152) passed.

**Remaining limits:** this integration covers exact realized outputs from the current narrow BCC163 path. Still-uncertain output polytopes are not yet spendable runtime inventory. Other direct inventory mutation paths must be audited and routed through the correlated guard before claiming universal enforcement. Energy/cofactor/phase-volume effects and broader multi-input/output topologies remain open.

## ARF-1 process-history snapshot persistence — 2026-12-09

SimulationState now retains ordered ProcessExecution records with stable-ID duplicate rejection and controlled replacement after attempts/operation records are updated. SimulationSnapshot persists and restores that history; the snapshot schema is now v4. Regression coverage verifies snapshot recovery and duplicate-ID rejection.

Exact code head: e87b7b7c7641531175ee1d83b2f9bf4c24a07d59. Exact-head CI run [48307326140](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48307326140) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

This closes process-history storage/recovery only. Migration of remaining production adaptive-operation call sites and the remaining generalization/runtime acceptance gates are still open; no M1 readiness claim is made.

## Correlated-output inventory pathway guards — 2026-12-09

The runtime guard now covers both debits and credits against registered correlated outputs. Adaptive refinement/coarsening and bounded-pool ownership transitions reject pools containing registered outputs; the direct D1 R6-transfer credit and legacy R6-to-product debit paths also reject changes to a registered sibling output. A regression verifies that the legacy R6 conversion cannot debit a registered correlated output outside the shared ledger. The authorized atomic correlated-withdrawal path remains the only supported withdrawal route.

Exact code head: 44f53a9ec820611d0f740c62b81c24463dd84b38. Exact-head CI run [48308084284](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48308084284) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

This closes the identified direct-mutation pathways for the currently supported exact realized R-pool output representation. It does not claim support for uncertain output-polytope runtime inventory or broader side-effect classes.

## Generalized multi-input/multi-output runtime regression — 2026-12-09

The end-to-end aggregate-chemical runtime/commit regression now exercises two distinct source constituents and input ports, each with its own transformation mapping, producing four sibling outputs across two organism R-pool owners in one atomic transaction. It verifies the exact output quantities, shared correlated-output registration, owner-specific inventories, and a ledger-authorized partial withdrawal. This is the currently supported complete, point-valued mass execution class; it does not widen support to uncertain runtime output polytopes or non-neutral side effects.

Exact code head: 6208315a4ac25401c12205350f48cb2a381ca33c. Exact-head CI run [48308959171](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48308959171) passed formatting, Clippy, all 477 workspace tests, and GUI typecheck/build.

## Multi-owner aggregate input staging — 2026-12-09

Removed the unnecessary single-input-owner restriction from the verified aggregate runtime adapter. Proof binding still requires exactly one matching input port per proof input bound; each port is independently resolved and debited from its declared owner, and the commit coordinator requires all resolved owner scopes. The end-to-end regression now sources two constituents from separate environmental patches, transforms them into four sibling outputs across two organism R-pools, and commits the complete operation atomically.

Exact code head: 96d0576e76033d9f08c0e11585062984e02fbced. Exact-head CI run [48309830013](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48309830013) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

## Correlated multi-output execution across mixed-resolution pools — 2026-12-09

The end-to-end generalized multi-owner conversion regression now starts with mixed R6 and R7 pools containing pre-existing identified material plus unresolved mass remainders. A two-input/four-output conversion credits both mixed pools while preserving their pre-existing entries and unresolved remainders. Correlated withdrawals update the selected identified entry without changing the unresolved remainder, and direct coarsening of a pool containing registered correlated outputs is rejected through the adaptive guard.

Exact code head: 12056f379d852df3890e548bac7d708ea30846d2. Exact-head CI run [48310252539](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48310252539) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

## Final correlated-pool transition guard coverage — 2026-12-09

Extended the correlated-output guard to both source and destination pools for bounded-pool transfers and partitions. This prevents a transfer from adding material into, or moving material out of, a pool whose identified entries are still governed by a shared correlated-output ledger.

Exact code head: 0967d065b9651d2849f1d24d03e02c82e4e9caaa. Exact-head CI run [48310820248](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48310820248) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.


## BCC164 — generalized aggregate transformation side-effect integration (2026-12-09)

**Code head:** `2dbea22998593c0e1a12a7ac309e8aa24afe79ed`  
**CI:** [48322211545](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48322211545) passed Rust formatting, Clippy, workspace tests, and GUI typecheck/build.

The proof-bound aggregate chemical candidate path now stages the following on one isolated runtime candidate:

- Principal material inputs and all proof-derived sibling outputs, retaining the correlated output proof/ledger.
- Exact ATP production/consumption through the existing organism-owned ATP reserve, denominated in mol ATP and linked to an explicit Energy state-change reference.
- Exact point-valued cofactor consumption/production through explicit accounting locations. Cofactor material IDs/versions must resolve in the pinned material catalog; owner, direction, quantity bounds and evidence are retained in the transaction record.
- Supported phase-volume effects through the existing checked patch-volume adapter. The complete effect (patch, category, direction, magnitude, state-change reference, physical basis and provenance) is retained and must match the transaction's PhaseVolume record and exact state-change reference.

A connected regression stages material conversion, ATP production, cofactor production and a phase-volume increase together, then verifies all four changes in the candidate. Failed candidate staging still leaves the authoritative runtime untouched.

**Important boundary:** physical energy measured in joules remains separate from ATP and is still rejected when non-neutral by this generic adapter. It cannot be converted to ATP or applied to a generic energy owner that does not exist. The profile/snapshot-pinned D3 gradient reserve remains a specialized physical-energy path. Interval-valued cofactors and retained-cofactor inventory-presence semantics remain fail-closed. Aggregate chemical runtime execution remains limited to the verified point-valued mass realization; uncertain output polytopes are not yet consumable inventory.

**ARF-3 remains partial.** Remaining work is the explicit physical-energy owner/adapter contract where scientifically supported, uncertainty-aware cofactor/output execution, full direct-inventory-mutation audit, and broad multi-input/output and cross-resolution acceptance. M1 remains paused; this checkpoint does not close Glm, D6–D8, or population scaling.


## BCC165 — physical joule owner and D3 reserve integration (2026-12-09)

**Implementation:** `AggregatePhysicalEnergyEffect` now requires an explicit owner reference, Energy state-change reference and evidence reference. The transaction record retains all three and the aggregate commit gate requires the exact Energy state-change reference.

A dedicated `VersionedState::commit_verified_aggregate_chemical_effect_with_d3_energy` path binds non-neutral aggregate joule consumption to the organism-owned D3 gradient reserve. It requires the owner reference `{organism_id}/d3-gradient`, matching aggregate definition/D3 profile, identical energy-evidence provenance, a consumed-only joule effect, exact equality between declared joules and work derived from the snapshot-pinned D3 contract/gradient/proton amount, and the resulting snapshot revision. The reserve debit and all material, ATP, cofactor and phase-volume changes are committed together through the aggregate transaction boundary. The ordinary aggregate candidate path still rejects non-neutral joule effects; there is no generic/unowned joule bypass.

**Boundary:** this adapter supports only evidence-backed D3 gradient-reserve consumption. It does not infer energy production, ATP conversion, or a universal energy owner. Other physical energy domains need their own typed owner contracts. Interval-valued cofactors and uncertain correlated output inventories remain gated. Code head `77c8c206170d82f20dbbd9dcc6ebd4db335f4515` and synchronized docs head passed CI [48326137576](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48326137576). The owner-binding constructor has regression coverage; a full end-to-end aggregate+D3 transaction regression remains outstanding. ARF-3 remains partial and M1 remains paused.


## BCC166 — D3 energy coupling acceptance boundary (2026-12-09)

The D3 reserve debit now rejects exact exhaustion (a successful debit must leave a strictly positive reserve) and distinguishes exact depletion from overdraw. Runtime regression coverage verifies that successful partial debits update the reserve snapshot, exact depletion and overdraw both fail, stale gradient evidence fails, and each rejected debit leaves the candidate unchanged.

The aggregate/D3 commit path now also requires the aggregate proposal itself to contain an exact consumed proton input: same material ID and catalog version as the D3 contract, owned by the organism cytosol, and with a point-valued molar quantity equal to the proton extent used to derive joule work. A regression verifies an unlinked aggregate conversion is rejected before publication and leaves versioned state, request outcome and execution history unchanged.

**Important remaining schema gap:** the current aggregate feasible-set proof is mass-basis. It cannot yet prove a molar D3 proton input, so the new guard correctly fails closed; there is not yet a positive end-to-end aggregate+D3 commit. The next implementation must carry an exact, catalog-pinned molar substrate port through the same proof and transaction, or provide an equivalently strong D3 coupling certificate bound to that verified transformation. Do not relax the guard or infer a mass↔mole conversion. CI passed on code head `bc79fd975fdd7dadf628b5f1838ba8db5eb33643` [48328823320](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48328823320). ARF-3 remains partial; M1 remains paused.

## Superseding integration checkpoint — 2026-12-09 (BCC162–BCC167 merged)

The generalized accounting stack is merged into `implementation/step-0-foundation`:
- PR #38 (BCC162 / ARF-1/2 foundation): merge `cc8d815150391b209f8570a4383ed5f9ab32113c`.
- PR #50 (BCC164 transaction effects): merge `691106b24388156c163a80878f5b9668c7d576ac`.
- PR #53 (BCC167 molar identity-transfer proof and D3 coupling): merge `b3c0ac347257f782297985aa6ff64cfb60acc716`.
- Post-merge CI [48351442779](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48351442779) passed.

BCC167 proves a successful combined aggregate-conversion + D3 commit. The exact catalog-pinned molar proton identity transfer is carried as its own evidence-backed port alongside the mass-basis aggregate proof. No mass↔mole conversion is inferred. The D3 debit, material effects and other supported transaction effects publish atomically.

### Corrected remaining gates

- **ARF-1 — sufficient for the current foundation:** run/state/process policy inheritance and monotonic overrides are retained; process execution history is persisted in snapshot schema v4; the four public adaptive candidate APIs resolve the exact process policy; low-level refinement/coarsening mutation and candidate APIs are crate-private. A source audit of all 38 Rust files found no production call sites bypassing the policy-enforced SimulationState APIs; direct low-level uses are implementation internals or tests. There is therefore no production call-site migration to invent before a real biological operation needs refinement/coarsening. Future callers must use the process-scoped SimulationState APIs.
- **ARF-2 — partial, not a current M1 blocker:** mass-basis refinement/coarsening and explicit amount/mass/count representation exist; amount-basis refinement is proposal-only and count refinement remains fail-closed. Do not add universal conversions. Implement another basis only when a selected M1 pathway requires it.
- **ARF-3 — supported executable class validated:** proof-bound point-valued mass transformations support multiple inputs/outputs, multiple owners, mixed R-pool destinations, persistent correlated-output groups and ledger-authorized withdrawals. Exact ATP, point-valued cofactor effects, retained cofactor availability, supported phase-volume effects and the specialized D3 physical-energy debit share the atomic transaction boundary. The D3 proton identity transfer is explicit and separate from the mass simplex.
- **ARF-3 remaining limits:** uncertain output-polytope runtime inventories and interval-valued cofactor execution remain unsupported. These are deferred unless a required M1 operation needs them; they are not blanket prerequisites for returning to M1.
- **ARF-4:** D1→D2→D3 mixed-R6 integration is validated. D4/D5 mixed-R2 migration is recorded in M1 acceptance issue #14. D6–D8 remain the next pathway work.
- **ARF-5:** focused aggregate/detailed Glm coexistence acceptance remains. Keep this to a compatibility test, not a Glm chemistry expansion.
- **ARF-6:** population-scale benchmarks are deferred; they do not block M1 restart.
- **ARF-7:** GitHub plan/register/roadmap and tldraw status must be reconciled to this checkpoint.

### Return-to-M1 stopping rule

After the focused Glm coexistence acceptance passes and project status is synchronized, resume M1 at D6 Gate 1 (BCC141): close the profile-owned peptidoglycan target/precursor identity and dependency manifest before implementing D6 chemistry. Do not reopen completed D1–D5 work or add uncertain-inventory, count-basis, universal-conversion or population-scale projects as prerequisites without a demonstrated D6–D8 dependency.

## Sequencing correction — 2026-12-09: do not make Glm execution a pre-D6 gate

The focused Glm review found that current coverage already validates (a) exact production Glm species identities/catalog extension, (b) the four profile-scoped Glm transformation definitions and three intermediate handoffs, and (c) detailed identified-material processing in mixed-resolution R2 through the existing D4/D5 pathway tests. The Glm reaction definitions themselves are intentionally structural only; finite substrate sourcing, machinery state, kinetics and runtime execution remain future work.

Requiring a Glm runtime coexistence test before D6 would therefore force Glm execution work into the foundation exit gate. That is not necessary to begin D6 Gate 1 and would expand scope. **Defer Glm runtime integration until the selected M1 route actually requires it.** ARF-5 remains an eventual compatibility/stress-test gate, not a prerequisite for D6 Gate 1.

Proceed to D6 Gate 1 (BCC141): reconcile the already-approved mDAP profile target with exact ionic/speciation identity and a finite, profile-owned supply dependency. BCC146 documents the alternative mDAP biosynthesis routes but does not select one; do not invent an organism enzyme manifest or silently choose a route. Keep D6 chemistry blocked until the profile's route/source choice is evidence-backed.

## BCC168 — M1 D6 Gate 1 profile route slot (2026-12-09)

Added the profile-owned `PeptidoglycanSupplyRoute` target-demand slot. It is valid only for peptidoglycan support and supports an explicit unresolved state. The regression records the approved mDAP chemotype while retaining unresolved exact material identity and supply route; the required-slot assessment remains non-executable until those values are evidenced. PR #54 merged as `69a50f0602c42aa84d432f518567681fd833ef81`; post-merge CI [48353672634](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48353672634) passed.

This is the first D6 Gate 1 profile-contract increment only. The next real gap is resolving the exact mDAP species/speciation and a finite profile-owned supply route. Do not choose a route or organism enzyme manifest by default. Glm runtime execution remains deferred until the selected M1 route requires it; it is not a pre-D6 foundation gate.


## BCC169 — mDAP exact chemical identity candidate (2026-12-09)

The first profile's approved mDAP chemotype now has a version-1 production material candidate for the meso-2,6-diaminopimelic-acid dizwitterion: ChEBI:57791 / PubChem CID 1549101, formula C7H14N2O4, net formal charge 0, stereochemistry (2S,6R), and InChIKey GMKMEZVLHJARHF-SYDPRGILSA-N. PubChem identifies this as the major species at pH 7.3. The profile has not yet pinned its numeric cytosolic pH, so this is an exact candidate identity, not an implicit pH decision. Catalog extension is explicit and versioned; duplicate identities are rejected. PR #55 merged as 09e88b3f7fea71f813f99c0a3da1186e4e482dfa; CI 48360662151 passed. The finite mDAP supply route and profile machinery remain unresolved; no D6 reaction is executable.


## BCC182 — M1 sequencing and adaptive-resolution status correction (2026-12-09)

The older return-to-M1 snapshots are superseded for execution sequencing. Merged PR #38/BCC162, PR #50/BCC164 and PR #53/BCC167 plus post-merge CI 48351442779 establish the current supported aggregate accounting checkpoint. ARF-1 policy-enforced candidate APIs and process-history snapshot schema v4 are implemented; ARF-2 amount/count and uncertainty semantics remain partial; ARF-3 uncertain correlated-output inventories and interval-valued cofactor execution remain unsupported. These limitations are deferred unless a concrete M1 operation requires them.

D1→D2→D3 mixed-R6 and D4→D5 mixed-R2 connected proofs exist separately. The next acceptance is Issue #66, which requires both in one founder/environment run and a continuous revision chain with full positive and negative atomicity assertions. M1 work is active; M1 viability is not demonstrated. After Issue #66, continue D6 (approved profile-owned mDAP succinylase route and finite-source/execution closure), D7, D8 and Issue #67's engine-backed renderer. Do not treat synthetic fixtures as calibrated biological defaults or broaden foundational work without a demonstrated dependency.


## BCC183 — Issue #66 positive-path integration verified (2026-12-10)

Draft PR #68 combines the existing D1→D2→D3 mixed-R6 proof and D4→D5 mixed-R2 proof in one founder, one finite environment, one SimulationState and one continuous revision chain. The integrated regression asserts each operation's committed revision and request/execution outcome, transaction history, finite aqueous L-glutamate debit, ATP debit/balance, and final preservation of the unresolved R6/R2 remainders and their evidence. Exact head `a9eb31f3fa2cdd1dbc23ef56beaec671a2cad030` passed CI run `48442183971`: `cargo fmt`, Clippy with warnings denied, all 503 workspace tests, and GUI typecheck/build.

PR #68 remains draft and Issue #66 remains OPEN. Remaining acceptance work: explicit combined-state failure/rollback cases for insufficient source, stale proposal/snapshot, wrong material version and destination, ATP underflow, and late commit failure. Each must assert no changes to affected environmental/organism owners, ATP, state revision, transaction registry, request outcome or execution history. Synthetic fixture quantities and coefficients remain test-only; no biological calibration claim is made.


## Superseding project checkpoint — 2026-12-10

This section supersedes older handoff instructions and status snapshots above where they conflict. Historical implementation records remain intact.

### Adaptive-resolution disposition

- **ARF-1 — sufficient for current foundation use.** Run/state/process policy inheritance and monotonic overrides, process-history persistence (snapshot schema v4), and policy-enforced public SimulationState adaptive candidate APIs are implemented. Low-level mutation/candidate APIs are crate-private. A source audit found no production call sites bypassing the policy-enforced APIs.
- **ARF-2 — partial; not a current M1 blocker.** Evidence-backed mass-basis refinement/coarsening, explicit identified-plus-unresolved ownership, and amount/mass/count representation exist. Amount-basis refinement is proposal-only and count-basis execution remains fail-closed. Add a basis or qualifier only when a selected M1 operation requires it.
- **ARF-3 — supported executable class validated; broader generalization deferred.** Proof-bound point-valued mass transformations support multiple inputs/outputs and owners, correlated outputs, and the verified ATP, point-valued cofactor, supported phase-volume and specialized D3 physical-energy effects under atomic commit. Uncertain output-polytope runtime inventories and interval-valued cofactor execution remain unsupported. These are not blanket M1 prerequisites.
- **ARF-4 — D1–D5 integration verified.** Issue #66 was completed by PR #76; the combined founder/environment D1–D5 path and rollback matrix are merged. Post-merge CI run [48604220029](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/48604220029) passed on integration head `fd5215199a754d0e3b393464d68f7ed210299c0f`. D6–D8 remain open.
- **ARF-5 — deferred.** Existing Glm identities and structural definitions remain available; runtime compatibility is not a pre-D6 gate unless the selected M1 route requires it.
- **ARF-6 — deferred.** Population-scale benchmarks do not block the current single-founder M1 milestone.
- **ARF-7 — in progress.** Board, this plan, roadmap, decision register and issue tracking are being reconciled to the current integration head.

### M1 environment and biological status

The production reference configuration now builds and pins the finite 721-patch radius-15 world, 100 µm depth, 1.0 nL aqueous volume per patch, 2 nM background / 15 nM synthetic L-aspartate hotspots, 20 °C, pH 7.2, 101.325 kPa and a closed boundary. The initial suspended-mineral phase is explicitly omitted by approved T0 policy; later suspended material remains representable. Catalog identity/version and configuration/run pinning are implemented.

This establishes the configured initial environment, not a viable organism. L-aspartate D4 uptake remains disabled: AcaP lacks an execution-ready response law at 2–15 nM; GltPh has incompatible sodium-gradient/temperature/profile requirements; the mesophilic *Streptomyces hydrogenans* system-I lead still lacks retrievable numerical L-aspartate kinetics and molecular transporter identity. Do not alter the approved field or invent transporter parameters.

The selected mDAP succinylase route has exact participant identities and PLP/Zn cofactor decisions, but finite source amounts, source accessibility, route energy/redox budgets, coproduct disposition and executable D6 transactions are not closed. D7 assembly, D8 post-T0 maintenance, the engine-backed renderer (Issue #67), and finite-horizon viability remain open.

### Current execution sequence

1. Reconcile the finite-resource dependency ledger against the approved 1.0 nL aqueous patch convention and T0 suspended-mineral omission. Retire the obsolete volume/source assumptions in older records.
2. Close the D4 accessibility gate for required M1 inputs without changing the approved aspartate field or inventing kinetics. If no compatible realizer is evidenced, preserve the external stock as inaccessible and assess alternative evidence-backed source routes.
3. Complete the finite D6 input budget: L-aspartate, pyruvate, succinyl-CoA, glutamate, ATP/ADP/Pi, NADPH/NADP+, PLP, Zn2+, water, and every coproduct/residual owner. Distinguish finite T0 stocks, environmental acquisition, internal synthesis and retained catalytic cofactors.
4. Implement only the smallest route-specific D6 operations supported by that closed budget, using the existing generalized transformation and atomic transaction machinery.
5. Close D7 and D8, then connect Issue #67 renderer to committed Rust state and demonstrate finite-horizon M1 viability.

### Scope guard

Do not resume broad enzyme-identity expansion, universal conversion work, uncertain-output generalization, interval-cofactor execution, population scaling or a second chemistry subsystem. Add complexity only when a specific selected M1 operation cannot be represented correctly with the existing contracts. Unknown remains unknown; an inaccessible resource is not available; a catalog identity is not a finite stock; and a passing software integration test is not biological viability.


**Current next work item:** [Issue #88 — M1 finite environmental source manifest and D6 input budget](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/88). The active-line board and documentation are reconciled; default `main` branch synchronization is separate and must not be attempted as a blind merge.


### M1 multi-material source-field builder — PR #89 merged

PR #89 merged to the integration line as `924dd42eb540a2669f61c40b2471ba52b927c4a7`. Post-merge CI #48610839959 passed. The M1 environment builder now accepts multiple exact-version aqueous material fields with an explicit state for every patch: present with a quantity, explicitly absent, or unresolved. It validates full 721-patch coverage, unique material fields, exact catalog resolution, quantity basis and aqueous phase partition, and writes per-patch provenance metadata. The existing L-aspartate builder remains a compatibility wrapper and its approved field is unchanged.

The new builder does not create any additional production source stock, choose concentrations, or enable transport. The production reference world still materializes only L-aspartate until Issue #88 closes source quantities and accessibility. Synthetic ATP fixtures in the tests are test-only.

Validation: PR CI #48610590157 passed — cargo fmt, Clippy, GUI typecheck/build, and 541 Rust tests. Post-merge push CI #48610839959 passed.
