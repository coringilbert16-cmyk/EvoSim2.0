# BCC39 — Aggregate structure state and peptidoglycan carrier accounting

**Date:** 2026-12-04  
**Status:** Coarse-grained source types and invariants added; tests authored; CI verification unavailable.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** MVS Step 6.1/6.3, AUD-105, AUD-110, AUD-129, AUD-131, BCC32–BCC38, EVO-STRUCT-001 and BCC21/AUD-087–089.

## 1. Purpose

Implement the minimum aggregate structure owner for the selected M1 architecture while preserving the approved abstraction level. Structure state must own incorporated material, distinguish physical integrity from functional impairment, and avoid molecule-level runtime agents. The PG carrier is a separate reusable material owner and must not be confused with R10 information-bearing material.

## 2. Source additions

Added to `crates/evosim-core/src/organism.rs`:

- `StructureKind`: CytoplasmicMembrane, PeptidoglycanSacculus, InternalAssembly and Accessory.
- `StructureComposition`: Present material entries or Unresolved.
- `StructuralIntegrity`: Intact, Damaged or Degraded.
- `StructuralFunction`: Functional, Impaired or Nonfunctional.
- `StructureState`: stable `StructureId`, structure kind, structure-owned composition, integrity and functional state.
- `OrganismStructureContents`: Present structure collection or Unresolved.
- `PeptidoglycanCarrierPool`: one material ID/version and three aggregate partitions: available, engaged and recovery/recycling.
- `PeptidoglycanCarrierContents`: Present, ExplicitlyAbsent or Unresolved.
- `OrganismStructureState`: structure collection plus the distinct PG carrier owner.

## 3. Accounting and integrity invariants

- A present structure composition must contain at least one material entry.
- A structure composition cannot repeat a material ID/version.
- A present structure collection must contain at least one structure and cannot repeat a StructureId.
- One material ID/version cannot be simultaneously owned by an R1–R10 pool, acquired-material inventory, structure composition or PG carrier pool.
- PG carrier partitions share one material ID/version and one quantity basis. Total carrier quantity is derived from the three partitions; checked addition detects overflow.
- The PG carrier is not R10 and is not incorporated into the PG sacculus composition. It is a separate reusable aggregate owner under AUD-129.
- Physical integrity and functional condition are separate axes. Damage does not automatically imply nonfunctionality; impairment does not imply material recovery.
- Unknown structure composition remains explicit. No empty vector is used to mean unresolved.

## 4. Deliberate abstraction boundary

No molecule, lipid, PG repeat, stem, cross-link, strand, enzyme, protein or molecular-coordinate agents are introduced. No numeric structure geometry, membrane permeability, mechanical coefficient, capacity, rate or ATP cost is assigned. Structure-kind presence and material compatibility are profile-validated later; this generic aggregate does not hard-code one universal cell architecture.

AUD-129's one aggregate PG sacculus and three carrier partitions are retained. The PG carrier's exact material identity and quantity remain profile data, not selected by this implementation. R10 continues to represent the separate heritable information-bearing carrier.

## 5. Focused tests authored

1. Empty Present structure composition is rejected.
2. Duplicate material ID/version inside one structure composition is rejected.
3. PG carrier partitions reject unlike quantity bases and derive a checked total.
4. Structure material cannot be double-owned by an existing R-pool.
5. Duplicate StructureId values are rejected.

Tests are authored only and have not been executed successfully.

## 6. Integration boundary

`OrganismStructureState` is not yet included in `FounderSeedEnvelope` or a complete organism root. Founder readiness therefore continues to mark Structures unresolved. Profile-specific requirements (M1 membrane and PG presence, composition/chemotype compatibility, enabled machinery and post-T0 lifecycle feasibility) remain open. Cross-owner validation against future machinery and information records must be added to the complete root.

## 7. Verification

CI run [#47468827647](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47468827647) reports Rust and GUI jobs failed, but both job-step lists and log URLs are null; direct log retrieval returns `BlobNotFound`. The failure cause is unknown. No build/test pass or source defect is established. The available environment still has no `rustc` or `cargo`.

## 8. Non-claims

No structure composition, material identity, quantity, chemotype, membrane lipid route, PG precursor recipe, carrier amount, energy cost, geometry, mechanical law, repair route, M1 viability or checklist completion is claimed.


### BCC39 source follow-up — structure definition version and local resolution boundary

Each `StructureState` now carries a nonzero `definition_version` alongside its stable `StructureId` and aggregate kind. The prior `is_fully_resolved` name has been narrowed to `is_locally_resolved`: it checks only that represented structure compositions and PG-carrier knowledge are locally resolved; it does not assert that profile-required membrane/PG kinds, machinery dependencies, material compatibility or M1 readiness are satisfied. CI run #47468992321 again reports both jobs failed with unavailable steps/logs; direct retrieval returns `BlobNotFound`. No verification claim changes.


## 9. BCC40 supersession — machinery, information and condition domains composed

BCC40 adds aggregate FM-01–FM-13 functional realizer state and dependency validation, opaque genome payload identity bound by reference to positive R10 carrier material, and lifecycle condition state with death-event consistency. `FounderSeedEnvelope` now composes materials, structures, machinery, information, condition and spatial/identity pins, revalidating cross-domain references. Founder readiness now dynamically reports locally unresolved domains and retains two unresolved profile gates: acquired-material compatibility/provenance and profile-requiredness/bootstrap feasibility. This supersedes the statement in §6 that only material and structure state exist in the founder envelope. The current source remains unverified; no root publication or M1 viability is claimed.
