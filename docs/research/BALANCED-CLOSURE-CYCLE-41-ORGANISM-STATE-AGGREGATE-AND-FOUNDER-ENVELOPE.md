# BCC41 — One authoritative organism state aggregate and founder envelope

**Date:** 2026-12-04  
**Status:** M1 organism state aggregate implemented as a typed candidate; profile gates, live-state integration and verification remain open.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** MVS Step 6.1/6.3, BCC32–BCC40, AUD-105, AUD-110, AUD-112, AUD-129, AUD-131, EVO-ARCH-001, EVO-SPAT-001, EVO-INFO-001 and AUD-087–089.

## 1. Purpose

Enforce the approved rule that one organism has one authoritative biological state aggregate. Avoid a collection of independently constructed state domains that can be combined inconsistently.

## 2. Source addition

Added `OrganismStateAggregate` to `crates/evosim-core/src/organism.rs`. It owns:

- Stable organism identity.
- Explicit spatial state (position, heading and footprint).
- One material/energy substate (R1–R10, ATP and acquired material).
- One structure/PG-carrier substate.
- One functional machinery/realizer substate.
- One opaque heritable information/R10-reference substate.
- One lifecycle/biological-condition substate.

Its constructor revalidates the cross-domain references before accepting the aggregate:
- No duplicate material ID/version ownership across R1–R10, acquired material, structure compositions and PG carrier.
- Machinery host structures and declared structure/capability dependencies resolve against the same structure aggregate.
- Heritable information references exact, positive-quantity R10 carrier entries from the same material aggregate.

This is the organism's M1 biological state aggregate. Run/profile configuration pins remain outside it; Environment retains its occupancy index; history and transaction coordination remain with their approved owners.

## 3. Founder envelope correction

`FounderSeedEnvelope` now contains only the run/profile pins and one `OrganismStateAggregate`. It no longer independently stores separate copies of organism ID, spatial state, materials, structures, machinery, information and condition. `assess_founder_batch` reads all organism state through the aggregate and stages the explicit footprint against a cloned occupancy projection.

The founder envelope and assessment remain non-publishing. The aggregate is not yet inserted into `SimulationState`, snapshots or historical records.

## 4. Readiness semantics

The assessment marks local state domains unresolved only when their representation is unresolved. It also retains two profile-level blockers:

1. Acquired-material catalog/profile compatibility and abiotic provenance.
2. Profile-requiredness and bootstrap feasibility: M1 structure/machinery requirements, source and constituent sufficiency, energy feasibility, enabled-route closure and a feasible first action.

A locally complete state aggregate is not equivalent to a functioning or viable organism. `FounderBatchAssessment::is_publishable()` remains false while these profile gates remain unresolved.

## 5. Verification

Added a focused test that constructs a structure aggregate against one material state, then attempts to compose it with a different material state that assigns the same material ID/version to R5. The aggregate constructor must reject the cross-owner duplication.

CI run [#47469696722](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47469696722) reports both Rust and GUI jobs failed. The job-step APIs return empty step lists; job logs return `BlobNotFound`; the diagnostic-artifact listing is empty. The workflow has been updated to capture Rust/GUI command output as artifacts, but this run produced no artifacts. No command-level failure cause is available. The current environment still lacks `rustc` and `cargo`; tests are authored but not executed locally.

## 6. Remaining work

- Close acquired-material source provenance, catalog/profile compatibility and finite T0 composite composition.
- Validate selected M1 structure requirements (one cytoplasmic membrane and one PG sacculus), enabled FM classes, positive/adequate R10 carrier and living T0 condition.
- Close enabled source-to-product routes and material/constituent/energy balances.
- Demonstrate bootstrap feasibility and first-action feasibility from declared founder reserves.
- Add all-or-none founder publication and snapshot/restore integration only after readiness is established.
- Obtain an actionable CI execution/logging path and run formatting, Clippy and tests successfully.

Birth time remains tied to simulation-time semantics, which are not yet defined beyond the current tick counter. Parent lineage and reproductive state remain M2; no reproduction prerequisite is introduced into M1.

## 7. Non-claims

No T0 material identities or quantities, source composition, chemistry, ATP reserve, energy costs, reaction rates, structure recipes, genome sequence, M1 viability, published organism, executed biological transaction or checklist completion is claimed.


## 8. BCC42 supersession — qualitative M1 requirements encoded

BCC42 adds `M1BaselineRequirements`, bound to the active profile ID, and qualitative checks for exactly one intact/functional cytoplasmic membrane and PG sacculus, positive structure composition, positive PG carrier, at least one functional FM-01–FM-13 realizer hosted by an intact/functionally available positive-composition structure, intact heritable information bound to positive R10 carrier stock, Living T0 lifecycle, and Present/positive acquired T0 stock. The readiness report now distinguishes Resolved, Unresolved and Blocked. Acquired-material provenance/compatibility and quantitative resource/energy/route/bootstrap feasibility remain unresolved, so no founder is publishable. See BCC42.
