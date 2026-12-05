# BCC36 — Organism Resource Aggregate and Single-Owner Validation

**Date:** 2026-12-04  
**Status:** Initial typed aggregate and validation implementation; CI verification pending/unavailable. This is not the complete organism root or founder initializer.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** BCC32–BCC35, EVO-MAT-001, EVO-ENER-001, MVS Step 6.3 and Step 7.2, BCC21/AUD-087–089.

## 1. Purpose and result

BCC35 created the minimum per-category pool and ATP primitives. BCC36 closes the next structural gap: a resource/energy aggregate must not permit a founder to contain fewer/more than the ten agreed pool categories, duplicate category records, or the same catalog-pinned material quantity under multiple internal pool owners.

Added `OrganismResourceState` to `crates/evosim-core/src/organism.rs`:

- Holds a fixed array of exactly ten `ResourcePoolState` records.
- Holds exactly one `AtpReserve`.
- Sorts pool records into canonical R1–R10 order at construction.
- Rejects incomplete category sets and duplicate categories.
- Rejects the same material ID/version being owned by more than one R-pool.
- Provides category-based read access and exposes the one ATP reserve.

This is a typed organism-owned resource/energy substate. It is deliberately not called or represented as the complete organism state root.

## 2. Ownership and validation boundary

### 2.1 Enforced now

| Invariant | Enforced by |
|---|---|
| Exactly one R1–R10 category record | `OrganismResourceState::new` |
| No duplicate category | `OrganismResourceState::new` |
| Canonical stable pool order | `OrganismResourceState::new` |
| No duplicate material ID/version inside one pool | `ResourcePoolState::new` |
| No duplicate material ID/version across R-pools | `OrganismResourceState::new` |
| One ATP reserve in the aggregate | Single required `AtpReserve` field |
| No category-wide quantity basis | Each catalog-pinned entry retains its own `MaterialQuantity` |
| Present zero distinct from absence/unresolved | `ResourcePoolContents` |

### 2.2 Deliberately not enforced yet

- Material-to-R-category compatibility. This requires exact material catalog definitions and profile mapping; a chemical constituent is not automatically usable in a pool.
- Duplicate ownership between an R-pool and a future assembled structure or separately acquired-material field. Those owners do not yet exist in the Rust organism root; the future founder validator must compare all owner domains together.
- Profile-requiredness and operation-specific readiness. An explicit absence or unresolved pool is evaluated against the enabled operations; there is no universal rule that all pools must be positive.
- Founder provenance, profile/run pins, spatial state, information carrier/payload, structure/machinery state and biological condition.
- All-or-none multi-founder initialization and snapshot integration.

The cross-pool key is the exact material ID/version pair. No implicit conversion or merging across quantity bases is introduced.

## 3. Source and tests

The source adds:
- `OrganismResourceState { pools: [ResourcePoolState; 10], atp_reserve: AtpReserve }`
- `IncompleteResourcePoolSet`, `DuplicateResourceCategory` and `DuplicateMaterialOwnership` validation errors.
- Construction-time canonical sorting and owner uniqueness validation.

Focused tests authored:
1. Exactly ten categories are required; each is accessible by typed category.
2. A missing category rejects construction.
3. A duplicate category rejects construction.
4. Reuse of the same material ID/version in two categories rejects construction.
5. Ten explicitly absent pools with a present zero ATP reserve remain a structurally valid resource/energy aggregate; no positive quantity is invented.

These tests have not been executed successfully. CI remains opaque: run #47457271047 reported both jobs failed with null step lists and log URLs. No specific source defect or test result is inferred.

## 4. Balanced workstream impact

| Workstream | Closure | Remaining |
|---|---|---|
| W1 Environment/world | No new ownership of environment inventory; exact catalog references reused | Founder world/spatial initialization and occupancy projection |
| W2 Material economy | Ten pools fixed and cross-pool duplicate material ownership rejected | Material compatibility, profile source mapping, structure/acquired-material cross-owner checks |
| W3 Energy | One required ATP reserve in the aggregate | ATP-producing/consuming routes and reserve feasibility |
| W4 Structures/interfaces | Establishes boundary for future cross-owner uniqueness | Structure records and comparison against structure-owned composition |
| W5 Information/genetics | R9/R10 remain separate typed categories | Opaque payload/carrier state and maintenance requirements |
| W6 Transformations | One authoritative resource/energy substate can be referenced by later transactions | BCC21 coordinator and D1/D2/D4–D7 operations |
| W7 Lifecycle | Zero/absent/unresolved states preserved for gate evaluation | T0 founder lifecycle and D8 maintenance |
| W8 Spatial | No competing location/occupancy state added | Founder spatial initialization |
| W9 Architecture/validation | Aggregate constructor enforces pool completeness and internal ownership | Complete organism root, initializer, snapshots, runtime and executable tests |

## 5. Disposition and next safe step

**Closed at structural source level:** exact ten-category aggregate, one ATP reserve, canonical pool ordering, within-pool and cross-pool material ownership uniqueness.

**Still open:** all cross-domain ownership against structures/acquired material, catalog/profile compatibility, provenance, founder spatial state, information and machinery/structure records, biological condition, all-or-none initializer, snapshot integration, transaction coordinator, CI observability and executed tests.

**Next safe step:** define the founder seed envelope that composes existing run/profile provenance, typed organism identity, `OrganismSpatialState`, `OrganismResourceState`, and explicitly unresolved future structure/information/condition domains without filling them with invented defaults. Then implement staged multi-founder validation and occupancy publication only when the remaining state-domain contracts are sufficiently specified.

No checklist completion count changes. No D1/D2 operation, post-T0 maintenance, route closure or M1 viability is claimed.

## 6. CI verification follow-up — 2026-12-04

Push run [#47457612392](https://github.com/coringilbert16-cmyk/EvoSim2.0/actions/runs/47457612392), triggered by the aggregate ownership implementation, completed with both Rust engine and GUI typecheck/build jobs reporting failure. Both jobs expose null step lists and null job-log URLs. The failing command and whether compilation/tests began remain unknown. No test/build pass or specific source defect is established. CI observability remains blocked.
