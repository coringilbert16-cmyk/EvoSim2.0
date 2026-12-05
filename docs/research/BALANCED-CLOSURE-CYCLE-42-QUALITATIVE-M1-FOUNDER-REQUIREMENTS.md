# BCC42 — Qualitative M1 founder requirement validator

**Date:** 2026-12-04  
**Status:** Approved qualitative M1 gates encoded; quantitative route/bootstrap gates remain unresolved; current source not test-verified.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** AUD-112, BCC6-M1-MACHINERY-CONTRACT-01, BCC6-M1-CAP-01, BCC6-M1-ROUTE-01, AUD-117–121, AUD-129, AUD-131, BCC32–BCC41 and the Development Checklist.

## 1. Purpose

Turn the already-approved M1 architecture and minimum functional machinery contract into executable qualitative founder requirements. This closes known requiredness checks without inventing material identities, source recipes, quantities, ATP costs or kinetic thresholds.

## 2. M1 baseline requirements

Added `M1BaselineRequirements` in `founder.rs`, explicitly bound to the active `ProfileId`. Assessment rejects requirements whose profile pin differs from the run.

The qualitative baseline checks:

### Structures
- Exactly one cytoplasmic membrane.
- Exactly one peptidoglycan sacculus.
- Each required structure has a present, positive material composition.
- Each required structure is intact and functional.
- The PG carrier is present and has positive total quantity, using AUD-129's available/engaged/recovery-recycling accounting.

### Essential machinery
At least one functional realizer for each of the thirteen approved classes:
FM-01 boundary/passive exchange; FM-02 glucose acquisition; FM-03 homolactic carbon/ATP; FM-04 lactate disposition; FM-05 defined-source acquisition; FM-06 constituent processing; FM-07 amino-acid supply; FM-08 PG lifecycle; FM-09 membrane lipid renewal; FM-10 nucleotide/cofactor supply; FM-11 information expression/machinery renewal; FM-12 ion/pH/osmotic homeostasis; FM-13 maintenance coordination.

A realizer counts only when its own condition is Functional and its host structure is intact, functionally available, and has positive composition. The realizer/host references are already cross-validated by the organism aggregate.

### Information and condition
- Heritable information must be present and Intact.
- Its exact R10 carrier references must resolve to positive R10 inventory entries.
- Founder lifecycle state must be Living at T0.
- Dead requires a death-event reference; the lifecycle state does not imply a free-standing viability score.

### Acquired T0 material stock
- The approved T0 composite acquired-material inventory must be Present and have positive stock.
- Explicit absence or present-zero stock blocks the founder.
- Unresolved stock remains unresolved.
- Material identity, composition, source provenance and profile compatibility remain open.

## 3. Blocked versus unresolved

The readiness report now distinguishes:
- **Resolved:** the local state and qualitative requirement are represented and satisfied.
- **Unresolved:** required information is not established; it is not treated as absent or zero.
- **Blocked:** a known required condition is violated, such as missing/duplicate membrane or PG sacculus, absent PG carrier, nonfunctional required machinery, compromised information, non-living founder, or absent/zero acquired stock.

This avoids describing a known failure as merely unknown.

## 4. Deliberately unresolved quantitative gates

Two profile gates remain unconditionally unresolved:

1. **Acquired-material provenance and compatibility:** exact material catalog references, abiotic provenance, composite constituent definition, processable/non-usable fractions and compatibility with D4/D5/D6/D7.
2. **Resource, energy, route and bootstrap feasibility:** required per-profile R1–R10 states/amounts, ATP reserve adequacy, complete enabled-operation dependencies, operation energy effects, and feasibility of the first post-T0 action.

The validator does not require every R-pool to be positive. It does not choose a universal auxotrophy list, founder quantity, glucose amount, ATP reserve, lipid recipe, PG precursor recipe or numeric viability horizon. Those must follow the closed routes and actual founder demand.

## 5. Assessment integration

`assess_founder_batch` now receives `M1BaselineRequirements` alongside the active run, world, occupancy and founder batch. It checks profile-pin agreement, duplicate organism identity and spatial occupancy on a cloned projection. It then evaluates local state completeness and qualitative M1 blockers for each aggregate.

The assessment still does not publish the occupancy projection or any organism. `is_publishable()` remains false while the two quantitative/provenance gates are unresolved.

## 6. Focused tests authored

- Partial M1 candidate reports missing PG sacculus, absent PG carrier and missing FM classes as blockers.
- A Living lifecycle is not incorrectly reported as a lifecycle blocker.
- Baseline requirements are tied to the selected profile ID and expose exactly two required structure kinds and thirteen machinery classes.

Tests are authored only; no execution/pass is claimed.

## 7. Verification

CI run [#47470247574](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47470247574) for the qualitative validator revision reports both Rust and GUI jobs failed. Both jobs expose empty step lists, job-log retrieval returns `BlobNotFound`, and the artifact listing is empty despite the workflow's diagnostic-capture step. No command-level cause is available. The current environment has no `rustc` or `cargo`; tests are unverified.

## 8. Non-claims

No material identity, composition, provenance, founder quantity, ATP amount, energy cost, reaction equation, rate law, bootstrap success, finite-horizon viability, transaction execution, founder publication, Step 0.1 checklist completion or M1 viability is claimed.
