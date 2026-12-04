# Cycle 2 — Phase-Volume Effect Mapping to AUD-089

**Record:** BCC2-VOL-MAP-01  
**Date:** 2026-12-04  
**Decision:** BCC2-VOL-DEC-01 — APPROVED  
**Specification status:** Interface semantics mapped to the existing transaction contract  
**Implementation status:** Not implemented; no post-t0 runtime mutation or atomic transaction path is present in the inspected core modules  
**Authority:** AUD-089; approved dynamic patch phase-volume ownership decision; Step 0.1 patch phase-volume configuration and capacity contract

## 1. Purpose and scope

This record maps the approved dynamic patch phase-volume rule into the existing AUD-089 transaction boundary. It does not introduce a parallel transaction system, independent volume ledger, post-commit update path, material conversion rule, or molecular/particle geometry.

Patch phase-volume state is authoritative for aggregate geometric occupancy. Material inventories remain authoritative for material identity, composition and quantity. These are related state domains with distinct owners and must change atomically when one operation affects both.

## 2. Existing AUD-089 contract reused

AUD-089 already defines:
- one immutable-semantic OperationRequest;
- one or more OperationExecution handling records;
- exactly one successful Transaction/Commit per successful OperationRequest;
- all state changes of that atomic operation inside that transaction;
- complete affected scope, applicable conservation accounting, authoritative starting-state basis and resulting-state reference;
- atomic all-or-none cross-owner commit;
- append-only history and no duplicate effects on retries.

A phase-volume effect is therefore one typed state-change component inside the existing evaluated proposal and successful transaction. It is not a new transaction, a separate commit, a sidecar mutation, or a ProcessDefinition-owned effect. D8–D10 continue to coordinate underlying atomic requests; each successful request carries its own complete transaction.

## 3. Minimum semantic effect contract

Each required patch occupancy change must be represented by a typed effect with these semantic fields:

| Field | Required meaning |
|---|---|
| `patch_id` | Exact existing PatchId whose occupancy changes |
| `phase_category` | Existing category: aqueous, mineral-solid, organic-particle, other-occupied, or explicitly represented unoccupied/non-liquid volume |
| `signed_delta` | Signed aggregate physical-volume delta in canonical cubic metres (m³), using a typed quantity |
| `physical_basis` | Operation-supported aggregate basis, applicability and provenance |
| `effect_disposition` | Supported effect; explicit no-effect where physically established; or unresolved |
| causal references | Existing request, producing execution/evaluation, exact operation definition/version and transaction references from AUD-089 |

These are semantic requirements, not a final Rust field layout or serialization schema. Use existing identity and provenance references; do not duplicate their authority.

### Effect disposition

- **Supported effect:** an explicit aggregate signed volume delta is supplied with an adequate physical basis.
- **Explicit no-effect:** the operation contract establishes that occupancy does not change.
- **Unresolved:** the operation could change occupancy but no adequate supported effect is available. This is not zero and blocks quantitative spatial-capacity evaluation.

No default zero effect may be inferred from omission.

### Density and conversion

Density metadata alone never authorizes a volume conversion. Any density-derived effect additionally requires compatibility among quantity basis, density basis and phase, reference temperature/pressure, and the profile's volume convention. A molar quantity, item count, particulate bulk, effective aggregate, and mixture/solution quantity cannot be converted by one universal density-only formula.

Where derivation is not reliable, an operation may supply an explicit aggregate volume delta only if its physical contract supports that aggregate value. Do not invent per-material coefficients.

## 4. Evaluation and atomic-commit invariants

1. Evaluation remains read-only and proposes material, structure, occupancy and phase-volume effects together.
2. A successful transaction contains every phase-volume effect required by the operation; no post-commit repair/update path is permitted.
3. All affected patch owners and associated organism/structure owners participate in the same all-or-none AUD-089 commit.
4. The transaction's starting-state basis and resulting-state reference cover phase-volume state alongside every other affected authoritative state.
5. For each affected patch, candidate post-commit category totals are checked using safe arithmetic. No represented category may become negative.
6. The sum of represented phase-volume categories may not exceed the patch's fixed geometric capacity.
7. Patch-to-patch transfer effects debit and credit the correct patch owners in the same transaction. Equal volume deltas are required only when the physical operation establishes equal-volume transfer under the same basis. Do not assume volume conservation across phase changes or non-additive mixture/solution behavior.
8. Phase transitions update all affected categories atomically. Preserve total represented volume only when the physical operation establishes that invariant; otherwise require a supported aggregate outcome.
9. Organism/structure occupancy and environmental material occupancy are disjoint contributors. A structure must not be counted both as organism/structure occupancy and as environmental other-occupied volume.
10. Geometric capacity is invariant. A transaction cannot resize a patch to accommodate an over-capacity effect.
11. Phase-volume effects change occupancy accounting only. They cannot create, destroy, transfer or re-identify matter; material identity, quantity, composition and ownership remain in their existing authoritative ledgers.
12. An explicit no-effect disposition is allowed only where the operation contract establishes no occupancy change. Missing or unknown effect is not no-effect.

## 5. Mapping to current patch categories

The effect category vocabulary is limited to the categories already represented by `PatchPhaseVolumes`:
- aqueous;
- mineral solid;
- organic particle;
- other occupied;
- optional explicitly represented unoccupied/non-liquid volume.

The implementation must preserve the existing distinction between an absent phase-volume ledger and an explicitly present zero-valued ledger. It must also preserve the existing optionality/status/provenance semantics for unresolved initial configuration fields. This decision does not make every phase category mandatory in every profile.

The category `other occupied` must not be used as a catch-all that duplicates organism/structure occupancy. The canonical ownership and non-overlap partition must be explicit before an operation contributes to that category.

## 6. Required acceptance tests (specified, not executed)

- A supported single-patch positive effect updates the correct category and remains within capacity.
- A supported negative effect cannot drive a category below zero.
- Any transaction that would exceed fixed patch capacity is rejected with no owner changed.
- A multi-patch transfer commits all source and destination effects atomically or changes neither.
- A phase transition updates source and destination categories atomically.
- Equal-volume transfer is enforced only for a declared physically volume-preserving transfer basis.
- An explicit no-effect is accepted only for an operation contract that declares it.
- An unresolved required effect blocks quantitative spatial-capacity evaluation and is not coerced to zero.
- A density-only conversion without compatible basis/profile convention is rejected.
- Structure occupancy cannot be double-counted in environmental phase categories.
- Failed commit and retry cannot duplicate a phase-volume effect.
- Starting-state and resulting-state references include every affected patch phase-volume state.

No test is claimed executed by this specification.

## 7. Implementation boundary and next dependency

The inspected `crates/evosim-core/src` module set contains initial patch phase-volume configuration, provenance/status validation and geometric-capacity checks. It does not expose the complete AUD-089 request/evaluation/transaction/atomic-commit runtime. Consequently:

- Do not add a standalone public phase-volume mutator to `Patch` or `World`.
- Do not update phase volume after material/structure commit.
- Do not introduce a second transaction or ledger.
- Do not claim post-t0 atomic support from the existing initialization-time checks.
- Do not implement effect application until the canonical transaction state-change representation and cross-owner commit coordinator are available to extend.

**Next shared implementation dependency:** identify and close the canonical AUD-089 transaction state-change and multi-owner commit runtime; then add the phase-volume effect to that single path, with the acceptance tests above. This dependency is shared by material, energy, structure and environment operations, so it belongs in the balanced closure plan rather than a phase-volume-only implementation branch.

## 8. Related records

- [Decision Status Register](../DECISION-STATUS-REGISTER.md)
- [Transformation Matrix Register](TRANSFORMATION-MATRIX-REGISTER.md)
- [Cycle 2 Phase-Volume Ownership Decision](BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-OWNERSHIP-PROPOSAL.md)
- [Balanced Closure Roadmap](BALANCED-CLOSURE-ROADMAP.md)
