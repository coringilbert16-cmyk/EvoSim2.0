# Step 7.8 — Configuration & Parameters: Recovery Record

**Status:** RECOVERY COMPLETE; AUTHORITATIVE SPECIFICATION NOT RECOVERED  
**Decision authority:** EVO-CONFIG-001  
**Branch:** `implementation/step-0-foundation`  
**Date:** 2026-12-01  
**Finding:** AUD-022

## 1. Recovery result

The canonical Step 7 index lists **7.8 Configuration & Parameters**, but the live 20-page board contains no standalone 7.8 specification card. The repository contains no surviving standalone 7.8 specification file. The available records provide substantial overlapping configuration requirements, but none is explicitly approved as a complete replacement for Step 7.8.

No deleted or historical original text has been recovered. This record is a source inventory and reconstruction boundary, not the missing specification and not an approval to retire or renumber 7.8.

## 2. Surviving authoritative or partially authoritative sources

| Source | Status | What it supplies | What it does not settle |
|---|---|---|---|
| Canonical Data Contracts — Step Index | Established navigation | Confirms 7.8 title and place in canonical sequence | No detailed rules |
| MVS Step 6.6 — Reproducibility & Configuration State Schema | Approved | Configuration identity/versioning; initial world/environment; initial organism/genome inputs; model/catalog pins; parameters and numerical policy; RNG provenance; immutability; initialization; save/resume references | Does not settle every field, value, range, parameter owner, or the unresolved initial-placement owner |
| Step 7.3.2 — Run & Configuration Schemas | Reconstructed, not byte-for-byte recovered | RunConfiguration record, version pins, validation-before-run, reproducibility, broad ownership boundary | Is not a complete approved 7.8 replacement |
| Step 7.7.1 — Validation Model & Rules | Approved general framework | Validation layers, rule metadata, ownership, outcomes and test principles | Does not supply all configuration-specific ranges or cross-field rules |
| Steps 7.6.1–7.6.8 — Persistence & Recovery | Approved | Configuration/run provenance persistence, canonical serialization, consistency boundaries, versioning, restore/replay requirements | Does not define the complete authoring-time parameter schema |
| MVS Step 7.11B.3J — Consolidated Initial MVS Configuration | Approved profile integration specification | Initial-world configuration categories, material and energy accounting, organism initial state, spatial initialization, parameter status/provenance and calibration boundary | Defines the initial MVS profile, not the complete general configuration contract for all profiles |
| Step 0.1 configuration implementation record and roadmap | Implementation records | Typed parameter/provenance primitives, immutable versioned configuration, run pins, represented-field validation and explicit remaining gaps | Implementation facts do not approve missing scientific fields or replace 7.8 |

## 3. Reconstructed scope map — not a new approval

The surviving material indicates that a complete configuration contract must address at least these concerns. This is a coverage map, not a final field list:

1. Configuration identity, immutable versions, schema identity and content fingerprint.
2. Initial world geometry, finite patch set, boundaries and physical scale.
3. Initial environmental conditions and per-patch condition records.
4. Initial material inventories, units/bases, catalog references and spatial distributions.
5. Environmental energy-source definitions and finite initial availability, kept distinct from material inventories and organism ATP.
6. Initial organism/profile inputs, genome/capability references, internal reserves and initial placement inputs, without assigning placement-record ownership.
7. Model, material catalog, transformation, genome, capability and other definition/version references.
8. Parameter identity, typed value, unit, status, source, rationale, profile scope, applicable range and version.
9. Random seed, generator identity/version and initialization reproducibility inputs.
10. Pre-run completeness/consistency validation, diagnostics and atomic rejection of invalid configuration.
11. Configuration immutability after run initialization; any permitted intervention must be separately versioned and recorded.
12. Compatibility, schema evolution and migration policy.
13. GUI authoring/review requirements and exact pre-run configuration inspection, governed by the approved GUI requirements rather than invented here.
14. Configuration provenance required by run records, snapshots, persistence and replay.

## 4. Explicit unresolved matters that must remain unresolved

- Ownership of initial organism placement records: **UNDECIDED**.
- Salinity semantic basis and representation/derivation: **UNDECIDED**.
- Water-availability semantics and representation/derivation: **UNDECIDED**.
- Complete initial-world quantity/field schema and its profile-specific coverage: **INCOMPLETE**.
- Environmental energy-source field details and local availability/gradient schema: **INCOMPLETE**.
- Per-patch condition status/provenance and approved range/consistency rules: **INCOMPLETE**.
- Full profile-specific material inventory/distribution parameters and catalog resolution: **INCOMPLETE**.
- Approved numeric ranges, defaults and cross-field physical-consistency rules: **UNDECIDED unless separately sourced**.
- Configuration/model/catalog/schema version evolution and migration policy: **IMPLEMENTATION/DESIGN WORK OPEN**.
- Empty parameter-set rejection: **PROVISIONAL current implementation constraint only**, not a scientific or universal profile rule.

No numerical defaults, derivations, parameter owners or new scientific rules are selected by this recovery record.

## 5. Proposed disposition for user decision

The evidence supports **re-homing**, rather than pretending to recover the missing original wording:

- Retain Step 7.8 in the canonical index as a traceable legacy/missing-source entry until the user approves a disposition.
- If approved, designate the configuration portions of MVS Step 6.6 and Step 7.11B.3J as the substantive requirements sources; use Step 7.3.2 for run/configuration record structure; use Step 7.7 for general validation; and use Step 7.6 for persistence/version continuity.
- Create a single consolidated, explicitly reconstructed **Step 7.8 — Configuration & Parameters** contract that references those sources and states which requirements are general versus initial-MVS-profile-specific.
- Preserve every undecided item above as an open requirement; do not convert absence from the current schema into a scientific decision.
- Only after approval should the canonical index, board cross-references, roadmap, decision register and implementation contracts be changed to mark 7.8 re-homed/reconstructed.

**Approval required:** This record does not retire 7.8, approve a replacement, change scientific decisions, or authorize implementation of unresolved fields.
