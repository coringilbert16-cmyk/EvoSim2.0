# BCC61 — Organism Capability Binding and Free-Substrate State

**Date:** 2026-12-05  
**Status:** Source foundation implemented; CI verification unavailable  
**Scope:** Continue BCC58/BCC60 with reusable machinery ownership and explicit compartment-state representation. No D1 transport law or numeric biological parameter is selected.

## 1. Organism machinery integration

`OrganismMachineryState` now owns an optional collection of typed `CapabilityInstanceState` records while preserving the existing constructor signature. A new builder validates each instance against exactly one existing functional realizer:
- capability identity must resolve;
- machinery class must match;
- host structure must match;
- duplicate typed instances are rejected.

Revalidation against the structure aggregate now preserves and rechecks the typed instances. `OrganismStateAggregate::new` uses this revalidation path, so the new state is retained by the authoritative organism root and cannot be silently dropped when the aggregate is rebuilt. Capability instances remain references; they do not duplicate membrane or other structural material ownership.

The instance retains its profile ID and definition version. A complete genome/profile owner and cross-check against the organism's configured genome profile remain future work; no profile is inferred from R10 opaque information.

## 2. External/internal free-substrate state

Added `CompartmentFreeSubstrateState` and `FreeSubstrateGradientState`:
- explicit external aqueous versus internal cytosol compartment;
- explicit material identity and version;
- explicit amount (mol) and represented phase volume (m³);
- separate provenance for amount and volume;
- concentration derived only when the complete state is present;
- validation of profile scope, units, positive volume, finite/nonnegative amount, compartment roles and matching material identity/version.

These are state/evidence snapshots, not extra material inventory. They must not be inferred from total patch inventory or R6 totals. They do not yet derive free glucose from the environment or organism material stores.

**Important scientific limit:** concentration difference is not automatically chemical-activity difference. No activity coefficient, transporter response law, membrane-area law or kinetic parameter is invented here. D1 must remain unresolved/disabled until compatible activity/response evidence and all other physical inputs are supplied.

## 3. Tests authored

Added tests for:
- typed capability instances matching an existing realizer and surviving machinery revalidation;
- rejection of mismatched host structure;
- distinct external/internal free-substrate concentrations;
- rejection of mismatched substrate material versions.

These tests are authored but not verified because the repository's Actions jobs continue to terminate before runner allocation/step execution.

## 4. Verification and remaining work

The source and documentation have been read back from the active branch. GitHub Actions runs report both jobs failed with empty step lists, runner ID 0 and no artifacts; retrying did not change that. No compile, clippy or test pass is claimed.

Next:
1. Restore usable CI runner/diagnostic execution and obtain a passing baseline.
2. Add the configured genome/profile owner and validate capability-instance profile/version references against it.
3. Connect external free-substrate observations to patch inventory/material-property and aqueous-phase evidence without double-counting inventory.
4. Connect internal free-substrate observations to organism compartment/volume evidence.
5. Implement a state-revision-pinned read-only D1 evaluator with Eligible/Blocked/Unresolved outcomes. It must require activity/response law, compatible physical quantities, membrane/realizer state and explicit uncertainty.
6. Only then integrate D1 candidate generation with BCC53 accounting and BCC51/BCC52 atomic publication.

No D1 execution, M1 viability or milestone acceptance is claimed.
