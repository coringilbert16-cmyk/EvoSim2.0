# Patch Phase-Volume Ownership — Decision Proposal

**Date:** 2026-12-04  
**Status:** APPROVED by user on 2026-12-04; interface mapping in progress; runtime implementation not started.  
**Affected contracts:** AUD-089, AUD-105, AUD-122, AUD-124, AUD-128, Step 0.1 patch geometry/phase-volume ledger.

## 1. Question

The implementation currently stores optional phase-volume values on each initial `Patch`, checks their represented sum against geometric patch volume in `World::new`, and validates status/provenance metadata in `EnvironmentConfiguration`. The inspected API has no post-construction transaction-facing update operation.

The unresolved question is whether phase volumes are static initial configuration metadata or dynamic environmental state.

## 2. Evidence and constraints

- The world patch has a fixed geometric capacity from the approved uniform-depth geometry.
- The phase-volume ledger partitions physical patch occupancy into aqueous, mineral-solid, organic-particle, other-occupied and optional unoccupied-non-liquid categories.
- Environmental material inventories are separate owner/location records.
- Material quantities currently have distinct amount-of-substance, mass and count bases.
- Material density properties are version-pinned and distinguish pure-substance reference, particulate bulk, effective aggregate and mixture/solution bases; density metadata explicitly does not authorize conversion by itself.
- A generic density-only conversion cannot cover all material quantity bases. Amount-to-volume needs further chemical/solution information; count needs an appropriate item/aggregate volume; mixture/solution volume may be non-additive.
- AUD-089 requires material and related authoritative state effects to commit atomically.

## 3. Options

### Option A — static phase-volume metadata

Phase volumes describe only the initial patch configuration and never change during simulation.

**Advantages**
- Minimal implementation.
- No volume transaction interface required.

**Disadvantages**
- Material movement, phase transitions, dissolution/precipitation and changing organism/particle occupancy could alter physical occupancy without the phase ledger reflecting it.
- A fixed aqueous/solid partition could become physically inconsistent with dynamic inventories.
- It risks turning a physical occupancy ledger into an initialization-only annotation.

**Disposition:** acceptable only if the model explicitly constrains phase geometry to be invariant, which is not currently an approved general rule.

### Option B — dynamic authoritative phase-volume state with explicit operation effects (recommended)

Phase volumes are dynamic patch-owned physical occupancy state. Initial values are seeded by the environment configuration. Any post-t0 operation that changes phase occupancy carries an explicit aggregate volume effect in its evaluated transaction. Material inventory and phase-volume changes commit atomically under AUD-089.

Rules:
1. The phase-volume ledger is not a second material inventory and cannot create, destroy or transfer matter.
2. Material inventory remains authoritative for material identity and quantity; phase-volume state remains authoritative for geometric occupancy.
3. Each operation declares a compatible phase-volume delta, or explicitly declares no volume effect only where that is physically established. Unknown volume effects remain unresolved and block quantitative spatial-capacity evaluation.
4. No universal mass-to-volume conversion is inferred from density metadata. A conversion is permitted only when quantity basis, density basis/phase, reference conditions and profile volume convention are compatible and sufficiently specified.
5. Where volume cannot be derived reliably, a route may carry an explicit aggregate volume delta supported by its physical operation contract. It must not invent a per-material coefficient.
6. Transfers between patches debit and credit both material and phase-volume owners in one atomic transaction; no intermediate over-capacity or duplicated volume state may be externally committed.
7. Phase transitions (e.g. dissolution or precipitation) update the relevant phase categories in the same transaction while preserving total geometric occupancy.
8. Organism/structure occupancy and environmental material occupancy must have distinct, non-overlapping contributors to the patch volume partition; no object may be counted in two categories.
9. The geometric capacity check remains a hard invariant after every committed update.

**Advantages**
- Preserves physical consistency as inventories and structures change.
- Retains aggregate simulation and avoids molecular geometry.
- Aligns volume changes with the same transaction and provenance model as material changes.
- Does not force a universal density or solution-volume model.

**Costs/open interface**
- Requires a transaction-level `PhaseVolumeEffect` (or equivalent existing schema extension) with patch, phase/category, signed volume delta, unit/basis, provenance and operation linkage.
- Requires validation of before/after capacity and conservation across patch transfers/phase changes.
- Some material operations will remain blocked until a compatible volume effect is available.

## 4. Recommendation

Adopt **Option B**: phase volumes are dynamic, patch-owned authoritative physical occupancy state; operation-supplied aggregate volume effects are committed atomically with associated material effects. Do not derive every volume change from density. Do not implement the update API until the user approves the ownership rule and the canonical transaction schema is mapped.

This recommendation is deliberately coarse-grained: it tracks aggregate phase occupancy, not molecules, particles, proteins or coordinates.

## 5. Approved decision

The user approved the following exact rule:

> Patch phase volumes are dynamic patch-owned physical occupancy state initialized by the environment configuration. Any post-t0 operation that changes phase occupancy must include an explicit, physically supported aggregate phase-volume effect in the same AUD-089 atomic commit as its material/structure effects. Density metadata alone never authorizes a conversion. Unknown required volume effects block quantitative spatial-capacity evaluation. The sum of represented phase volumes may never exceed the fixed geometric patch capacity.

Approval closes the ownership decision only. Runtime mutation/API/schema work remains gated on the AUD-089 mapping in [Phase-Volume Effect Mapping](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md); no implementation or test completion is implied.
