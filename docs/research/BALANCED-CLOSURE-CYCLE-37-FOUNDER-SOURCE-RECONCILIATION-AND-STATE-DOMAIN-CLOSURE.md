# BCC37 — Founder source reconciliation and next state-domain closure

**Date:** 2026-12-04  
**Status:** Source reconciliation complete; verification remains blocked; next typed state domains scoped but not implemented.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** BCC32–BCC36, AUD-129, AUD-131, BCC1-M1-CAP-01, BCC21/AUD-087–089, Development Roadmap and authoritative governance board.

## 1. Purpose

Reconcile the live Rust source with the older BCC33 source map, correct the traceability index, and identify the smallest next implementation boundary. This is not a new biological decision and does not alter the Development Roadmap.

## 2. Verified source inventory

| Source | Present implementation | Explicit boundary |
|---|---|---|
| `lib.rs` | Exports `organism` and `founder`; separates environment-configuration and snapshot schema constants | SimulationState still owns only existing configuration/world/tick state; step advances tick only |
| `organism.rs` | R1–R10 category enum; per-pool contents and status; ATP reserve; fixed aggregate | No structure, acquired-material, machinery, information, condition or transaction owner |
| `founder.rs` | Run/profile-pinned seed envelope with organism ID, spatial state and resource aggregate; non-publishing batch assessment | Four biological domains always unresolved; no state-root publication, occupancy publication or snapshot integration |

### 2.1 Enforced by the current resource aggregate

- Exactly ten category records, one per R1–R10, canonicalized by category order.
- One ATP reserve, distinct from R1–R10 and from joule energy.
- Material ID/version uniqueness within each pool and across all R-pools.
- Per-entry material quantity basis; no category-wide basis or cross-basis summation.
- Present-zero, explicitly absent and unresolved remain distinct.

### 2.2 Not yet enforced

- Material-to-category compatibility and profile-requiredness.
- Cross-owner uniqueness between R-pools and future structures, information carrier and acquired-material inventory.
- Composition/condition/functional-capacity validation for structures and machinery.
- Information payload versus physical carrier separation in executable state.
- Biological condition and lifecycle gating.
- Complete organism root, all-or-none initialization, snapshot/restore and transaction execution.

## 3. Founder assessment behavior

`FounderSeedEnvelope` is a candidate declaration, not an initialized organism. `assess_founder_batch` validates run/profile agreement, unique organism IDs and spatial registration against a cloned occupancy projection. It then returns readiness reports with four unresolved domains:

1. Structures.
2. Essential machinery.
3. Heritable information and carrier.
4. Biological condition.

Since all four are mandatory and unresolved, `FounderBatchAssessment::is_publishable()` is false. The cloned occupancy projection is discarded after assessment. This is a safe non-publishing gate, not an all-or-none initializer.

## 4. Documentation reconciliation

- BCC33 remains a valid historical architecture/source plan; an addendum now supersedes its pre-BCC34–BCC36 source inventory.
- `TRACEABILITY-AND-SYNCHRONIZATION.md` now indexes the partial organism/founder modules and their verification boundary.
- `STEP-0.1-CROSS-ARTIFACT-AUDIT.md` records this reconciliation.
- The Development Roadmap remains the sole checklist. No item was marked complete.

## 5. CI and local verification

Run #47457612392 reports both Rust and GUI jobs failed. Job-step lists and log URLs are null; direct log retrieval for both jobs returns `BlobNotFound`. Therefore the failing command, whether compilation/tests began, and the cause are unknown. The available execution container has Node.js/Git but no `rustc` or `cargo`; network access to clone GitHub is unavailable. No independent Rust build or test result is claimed.

This is a verification/observability blocker, not evidence of a particular source defect. Do not treat an identical opaque rerun as diagnosis.

## 6. Next minimal state-domain implementation scope

The next balanced closure should implement only the missing aggregate state domains, using already-approved contracts and no guessed biological quantities:

### Structures
- One aggregate cytoplasmic membrane state and one aggregate PG sacculus state for the selected M1 architecture.
- Structure identity/version, composition descriptor/reference, functional/integrity condition, and any capacity/property required by enabled operations.
- Structure-owned material remains structure-owned; no duplication with free R-pools.
- PG uses AUD-129's single aggregate sacculus, typed compatible precursor classes, and one conserved carrier-equivalent partitioned into available, engaged and recovery/recycling states. No molecular or enzyme agents.
- Membrane uses aggregate lipid-production/renewal capability and compatible input/output accounting under AUD-131; no mandatory enzyme inventory.

### Essential machinery / realizers
- Aggregate functional realizer classes mapped to the enabled M1 capabilities (boundary/exchange, glucose acquisition, homolactic conversion, source acquisition/processing where enabled, PG lifecycle, membrane renewal, information expression/machinery renewal, and maintenance).
- Track identity/reference, functional condition, capacity only where needed, dependencies and structure ownership.
- Do not use free-standing capability booleans or protein-by-protein inventories.

### Information and carrier
- Opaque heritable information payload/reference remains separate from physical R10 material.
- Physical carrier state is aggregate and conserved; use only the minimum approved carrier states where the selected operation requires them.
- Expression machinery and information maintenance remain explicit; do not add genome sequences or replication mechanics to M1 unless required.

### Biological condition / lifecycle
- Represent only operation-relevant viability/condition, impairment/damage and loss state.
- Keep damage, repair, replacement, deliberate deconstruction/recovery and causal loss/degradation distinct.
- D8 coordinates child operations and owns no material/ATP effects.
- Do not embed scheduler time, reaction timing or unsupported numeric thresholds.

### Integration and tests
- Compose the four domains with existing `OrganismResourceState` under one authoritative organism root.
- Validate identity/version references, profile-requiredness, one-owner material accounting across all domains, and unresolved-required-state blocking.
- Add focused tests for every constructor/invariant before all-or-none publication or snapshot integration.
- Do not mark the founder publishable until every required domain is represented and validated.

## 7. Non-claims

This record does not select lipid chemistry, PG recipe coefficients, machinery protein identities, information sequence representation, founder quantities, ATP reserve values, operation costs, kinetic laws or environmental recipes. It does not implement the listed state domains, run tests, close M1 routes, or establish organism viability.


## 8. BCC38 supersession — acquired-material owner added

BCC38 adds `AcquiredMaterialInventory` and `OrganismMaterialState` to `organism.rs`. The latter groups the R1–R10/ATP aggregate with the single distinct acquired-material owner and rejects material ID/version duplication between them. `FounderSeedEnvelope` now composes `OrganismMaterialState`. Its readiness report has five unresolved domains: Structures, EssentialMachinery, HeritableInformationAndCarrier, BiologicalCondition, and AcquiredMaterialCompatibilityAndProvenance. The inventory's presence/absence/unresolved state is represented, but its profile compatibility and abiotic source provenance are not closed. This supersedes the narrower source inventory and four-domain count in §§2–3 above. All verification limitations in §5 remain.
