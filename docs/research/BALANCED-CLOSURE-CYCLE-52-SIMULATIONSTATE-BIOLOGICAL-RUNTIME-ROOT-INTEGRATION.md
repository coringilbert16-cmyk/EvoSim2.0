# BCC52 — SimulationState Biological Runtime Root Integration

**Date:** 2026-12-05  
**Status:** SOURCE IMPLEMENTED — UNVERIFIED  
**Scope:** Integrate the existing World, OrganismStateAggregate and SpatialOccupancy domains under one versioned SimulationState owner. This is an ownership/integration milestone, not biological operation execution.

## 1. Source audit finding

Before this cycle, `SimulationState` owned run/configuration pins, a `World` and tick only. `OrganismStateAggregate` already owned organism biological state, including `OrganismMaterialState` (R1–R10, ATP reserve and acquired-material inventory), structures, machinery, information, condition and explicit spatial state. `SpatialOccupancy` was a separate validated index. None of these organism state objects was reachable from the authoritative SimulationState root.

## 2. Unified runtime state

Added `crates/evosim-core/src/runtime.rs` and exported it from `lib.rs`.

`SimulationRuntimeState` now owns:
- The authoritative `World`.
- A collection of complete `OrganismStateAggregate` values.
- The `SpatialOccupancy` index, registered against that same world.

Adding an organism registers its exact explicit spatial state against the world before appending the organism aggregate. Existing footprint validation, world identity and collision checks are reused; the index is not independently fabricated. Candidate runtime states can be cloned, prepared and published through the transaction boundary.

## 3. SimulationState integration

`SimulationState` now owns one `VersionedState<SimulationRuntimeState>` instead of a separate unversioned `World` field. Its public world accessor delegates to this root. It exposes read-only runtime-state, revision and transaction-history accessors.

Added `SimulationState::commit_runtime_state`, which routes a fully prepared candidate, request, execution and Transaction through the BCC51/AUD-089 coordinator. A cross-owner candidate is therefore published under one state revision and one transaction registry, rather than separately mutating environment and organism owners.

Snapshots now retain the same versioned runtime root and transaction registry. The simulation snapshot schema was incremented from 1 to 2 because its authoritative state shape changed. Environment-configuration schema remains independent and unchanged.

## 4. Regression coverage authored

Extended SimulationState tests to assert:
- The initial runtime root has no organisms until explicitly registered.
- Initial revision is scoped by RunId.
- The transaction registry is part of the root.
- Snapshot round-trip preserves the runtime root and state revision.

Tests are authored but **not verified**. The repository's CI has repeatedly returned failed jobs with null step/log metadata, and no local Rust toolchain is available.

## 5. What this closes and what it does not

**Closed at source level:** the environment world, organism aggregates, spatial occupancy index and transaction history now have one authoritative versioned root reachable from SimulationState; the atomic coordinator is integrated at that root boundary.

**Still open:**
- No founder aggregate is automatically created or published at initialization.
- No domain-specific material/ATP/constituent conservation validator has been connected to commit.
- The organism spatial state and occupancy index are synchronized on registration; a complete movement/update API that stages both representations together remains to be implemented.
- Transaction persistence, concurrency, crash recovery and AUD-088 Indeterminate reconciliation remain open.
- No D1/D2 or other biological operation is executed.
- No M1 viability, sustained operation or reproduction is demonstrated.

## 6. Next closure target

Implement an authoritative cross-owner material transfer candidate against this root: exact local Patch inventory debit plus equal organism R6 credit, with no duplicate acquired-material credit, no conversion and direct ATP delta zero. Before wiring the operation, close the material-entry quantity arithmetic and inventory replacement APIs and validate complete conservation from the actual source/destination records. D1 remains blocked until its physical realizer, local availability, gradient and capacity basis are also resolved.


## 7. CI and source read-back

The source push triggered CI run [#47474125845](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47474125845) (run 1614). Rust engine and GUI typecheck/build jobs both report failure with null step lists and null log URLs; direct Rust job-log retrieval returns HTTP 404 / `BlobNotFound`. It is unknown whether compilation or tests started, so no build/test pass or source defect is established. Direct GitHub read-back confirms `runtime.rs` defines the root and `lib.rs` owns it through `VersionedState<SimulationRuntimeState>`, delegates commits, and retains it in snapshots. Source presence is not behavioral verification.
