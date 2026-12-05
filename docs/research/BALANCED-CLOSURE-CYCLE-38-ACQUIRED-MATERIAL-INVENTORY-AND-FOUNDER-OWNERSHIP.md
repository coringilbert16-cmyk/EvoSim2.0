# BCC38 — Acquired-material inventory and founder ownership integration

**Date:** 2026-12-04  
**Status:** Structural source implementation added; tests authored; CI verification unavailable.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** BCC32–BCC37, EVO-MAT-001/002, BCC21/AUD-087–089, MVS Step 6.1/6.3, AUD-105, AUD-131 and the sole Development Roadmap.

## 1. Purpose

Implement the missing owner boundary between the organism's R1–R10 functional resource pools and its separately owned acquired-material inventory. This distinction is required by BCC32 and the approved T0 composite-stock rule. It prevents D4/D5 source material from being conflated with already processed R-pools or D1's direct R6 destination.

## 2. Source additions

Added to `crates/evosim-core/src/organism.rs`:

- `AcquiredMaterialContents`: `Present(Vec<MaterialInventoryEntry>)`, `ExplicitlyAbsent`, or `Unresolved`.
- `AcquiredMaterialInventory`: one authoritative acquired-material owner. A present inventory must contain at least one entry; duplicate material ID/version entries are rejected. Each entry retains its own material version and quantity basis.
- `OrganismMaterialState`: groups `OrganismResourceState` (R1–R10 plus one ATP reserve) and the single acquired-material inventory. Its constructor rejects a material ID/version appearing in both a resource pool and acquired inventory.

Updated `FounderSeedEnvelope` in `founder.rs` to carry `OrganismMaterialState`, rather than the resource aggregate alone. Founder readiness now records `AcquiredMaterialCompatibilityAndProvenance` as unresolved in addition to the four previously identified domains.

## 3. Ownership and accounting boundary

- R1–R10 remain functional resource pools; the acquired-material inventory is a distinct owner, not an eleventh R-type.
- T0 composite stock, when specified by a selected profile, belongs to the acquired-material inventory. T0 placement is initialization, not a D4 uptake event.
- D1 selective glucose uptake continues to debit the local environment and credit R6 directly; it does not pass through or duplicate the acquired-material inventory.
- D4 may acquire a compatible whole source into the acquired-material inventory. D5 may process only compatible constituents; outputs, coproducts and residuals must move to their one authoritative owners through later transactions.
- Material identity/version uniqueness is enforced between R-pools and acquired material. Structure-owned composition is not yet implemented, so cross-owner uniqueness against structures remains open.
- Provenance, catalog resolution, profile compatibility, source composition and profile-requiredness are not inferred by this container and remain founder-validation obligations.

## 4. Focused tests authored

1. Present, explicitly absent and unresolved acquired-material states are distinct.
2. Empty Present inventory is rejected.
3. Duplicate material ID/version within acquired material is rejected.
4. Duplicate ownership between an R-pool and acquired material is rejected.
5. A distinct composite-seed material entry can coexist with an empty/absent R-pool set without double ownership.

These are authored tests only. They have not been executed successfully.

## 5. Verification and source hygiene

Removed an unused `MaterialDefinitionId` import from `organism.rs`, which would otherwise be a Clippy warning under the repository's `-D warnings` setting.

CI run [#47468341649](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47468341649) reports both Rust and GUI jobs failed. The job records contain null step lists and null log URLs; direct log retrieval returns `BlobNotFound`. No failing command or source defect is established. The available execution container has no `rustc` or `cargo`; no independent build/test result is available.

## 6. Remaining founder blockers

1. Structure state: aggregate membrane and PG sacculus, structure-owned composition, condition and integrity.
2. Essential machinery/realizers: aggregate FM-class realizers, structure ownership, condition and dependencies.
3. Heritable information: opaque finite payload/reference and integrity, distinct from R10 carrier material.
4. Biological condition/lifecycle: explicit lifecycle state; viability remains derived from structures, realizers, resources and enabled operations, not an arbitrary stored score.
5. Acquired-material compatibility/provenance: exact catalog and profile mapping, abiotic source provenance and selected-profile sufficiency.

The next source pass should keep these domains integrated and coarse-grained. Do not model individual lipids, PG repeats, enzymes, proteins, nucleotides or genome sequences. For PG, preserve AUD-129's one aggregate sacculus and carrier-equivalent partitions (available, engaged, recovery/recycling). Do not confuse that PG carrier with the separate R10 heritable-information carrier.

## 7. Non-claims

No material source identity, T0 quantity, recipe, founder composition, ATP amount, energy cost, reaction route, kinetic law or new biological mechanism is approved here. No complete organism root, initializer, snapshot integration, transaction runtime, passing test, M1 viability or Step 0.1 checklist completion is claimed.


## 8. BCC39 follow-up — aggregate structures and PG carrier

BCC39 adds `StructureState`, `OrganismStructureState`, and `PeptidoglycanCarrierPool` to `organism.rs`. The structure aggregate validates unique structure IDs and single ownership of material ID/version entries across R1–R10, acquired material, structure-owned compositions and the separate PG carrier. PG carrier accounting retains the AUD-129 available, engaged and recovery/recycling partitions under one material identity/version and one quantity basis. These records are not yet included in `FounderSeedEnvelope`; the founder structure gate therefore remains unresolved. See BCC39. CI run #47468827647 is opaque/failed with unavailable job logs; no tests are verified.
