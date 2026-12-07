# Balanced Closure Cycle 85 — Phase-volume runtime integration audit

**Record:** BCC85-PHASE-VOLUME-RUNTIME-01  
**Date:** 2026-12-07  
**Decision:** BCC2-VOL-DEC-01 — APPROVED; no scientific decision changed  
**Scope:** Reconcile the approved phase-volume effect contract against the current generic transformation proposal and AUD-089 runtime staging.

## Finding

The current runtime supports explicit environmental material-phase allocation, but it does not yet apply physical phase-volume effects.

TransformationProposal carries material input/output effects, constituent balances and ATP effects. It has no phase-volume effect collection or disposition. SimulationRuntimeState::apply_environmental_material_in_phase updates aggregate patch material inventory and the named phase-material allocation, then reconstructs the patch while copying patch.phase_volumes() unchanged. The generic environmental material path likewise preserves the prior phase-volume value.

Consequently, BCC83/BCC84 establish material phase allocation and cross-owner material transfer only. They do not establish dynamic physical occupancy accounting. A transaction can change material quantity/phase allocation while the physical volume ledger remains unchanged.

## Governing contract (unchanged)

BCC2-VOL-DEC-01 and BCC2-VOL-MAP-01 remain controlling:

- Phase volume is patch-owned authoritative geometric occupancy, distinct from material inventory.
- Every operation that changes occupancy must include a supported aggregate signed delta in m³ in the same AUD-089 transaction as related material/structure changes.
- Effect semantics identify the exact patch, existing phase/occupancy category, physical basis and provenance, and causal request/operation context.
- Disposition is supported effect, explicit no-effect where the operation contract establishes it, or unresolved. Missing/unresolved is not zero.
- Density metadata alone never authorizes conversion.
- Candidate category values must remain nonnegative and represented totals must remain within fixed geometric patch capacity.
- Material and volume state must publish all-or-none; no second transaction, sidecar ledger or post-commit repair.
- Organism/structure occupancy must not be double-counted as environmental occupancy.
- Absent phase-volume ledger remains distinct from an explicitly present zero ledger.

## Source audit

- crates/evosim-core/src/transformation.rs: proposal contains material effects, constituent balances and ATP; no phase-volume effects.
- crates/evosim-core/src/runtime.rs: phase-qualified material staging updates inventory allocations but preserves the existing PatchPhaseVolumes unchanged.
- crates/evosim-core/src/environment.rs: PatchPhaseVolumes represents aqueous, mineral-solid, organic-particle, other-occupied and optional unoccupied/non-liquid categories; it validates arithmetic at construction. World admission/replacement supplies the patch geometry needed for capacity checks.
- docs/research/BALANCED-CLOSURE-CYCLE-02-PHASE-VOLUME-EFFECT-MAPPING.md: approved effect semantics and acceptance cases remain the detailed contract.

## Required implementation sequence

1. Add a typed phase-volume effect/disposition to the shared transformation proposal without changing existing constructor semantics for callers that do not affect occupancy.
2. Bind every effect to an exact patch owner and one existing phase-volume category; require physical-basis/provenance evidence for supported deltas.
3. Require explicit no-effect only where the operation definition establishes it; reject unresolved required effects for quantitative occupancy evaluation.
4. Apply all effects to the isolated runtime candidate after material staging, using checked arithmetic and the existing fixed world geometry/capacity validation.
5. Preserve absent-ledger semantics: a supported occupancy effect cannot silently create a complete ledger from an absent ledger or infer missing categories.
6. Ensure all affected patches and related organism/material owners are covered by the same AUD-089 transaction state-change scope.
7. Add acceptance regressions for positive/negative deltas, underflow, capacity overflow, multi-patch all-or-none, phase transition, absent/unresolved ledger, explicit no-effect, density-only rejection, structure non-overlap and retry/idempotency.
8. Reconcile matrix, roadmap, decision register and board only after implementation and CI evidence exist.

## Boundary

This audit does not select any D1–D8 biological phase-volume delta, material density conversion, occupancy coefficient, or physical volume law. Existing synthetic BCC83/BCC84 material-phase fixtures are not physical volume evidence. Do not enable a route by assigning a guessed zero or guessed delta.

**Status:** Gap confirmed; implementation required. No source behavior, test count, checklist completion or M1 viability claim is changed by this record.

## BCC85 implementation update — 2026-12-07

**Status: initial typed runtime integration implemented and CI verified; full phase-volume transaction contract remains open.** The shared proposal now carries typed patch/category effects with three dispositions: supported signed-volume delta (with physical-basis and provenance references), explicit no-effect, and unresolved. The runtime applies supported effects to the isolated transformation candidate, uses checked increase/decrease arithmetic, rejects absent/unresolved required ledgers and category underflow, and relies on the existing World replacement validation to enforce fixed geometric capacity. Explicit no-effect is a no-op but still requires an existing patch owner. The AUD-089 state-change domain now includes PhaseVolume; the public commit path requires the affected environment owner scope and a PhaseVolume state-change reference for supported effects.

Three runtime regressions cover a supported category increase, underflow/capacity-overflow rollback, and unresolved versus explicit no-effect behavior. CI #2160 passed formatting, Clippy with warnings denied, all **275 workspace tests**, and GUI typecheck/build on commit `16baf8bca9724dfc87c5900e3cb936934d1f056e`.

**Remaining BCC85 work:** verify this through the public SimulationState commit path with a transaction carrying material/structure and PhaseVolume state changes together; add multi-patch and phase-transition atomicity tests; require a complete effect/state-change reference mapping for each affected patch; preserve physical-basis/provenance details in durable causal history rather than only the in-memory proposal; and add retry/idempotency and structure/environment non-overlap acceptance tests. No D1–D8 physical volume delta is selected. No density-only conversion, guessed zero, biological phase choice or M1 viability claim is introduced.


## BCC85 public transaction verification update — 2026-12-07

The public SimulationState::commit_transformation path now has both a successful paired-effect regression and a capacity-failure rollback regression. The success case debits organism product stock, credits environmental aggregate/phase material stock, and applies a synthetic supported aqueous-volume increase under the same AUD-089 transaction with a PhaseVolume state-change reference. The rollback case proposes an over-capacity volume increase and verifies that the state revision, product stock, environmental material stock and phase volume remain unchanged and the request is not committed.

CI #2168 passed formatting, Clippy with warnings denied, all **276 workspace tests**, and GUI typecheck/build on commit `4af64301cc55df7504ec0177ffed2ac985249566`.

The paired public commit and single-patch capacity rollback are now verified. Still open: multi-patch all-or-none and phase-transition acceptance; exact per-patch effect-to-state-change reference mapping; durable causal records preserving physical basis/provenance and exact effect values; retry/idempotency coverage for phase-volume effects; explicit structure/environment occupancy non-overlap; and definition-specific physical support. No D1–D8 volume delta or biological phase is selected.


## BCC85 exact state-change linkage and expanded public regressions — 2026-12-07

Supported phase-volume effects now carry an exact AUD-089 PhaseVolume state-change reference. The public commit boundary requires that exact reference to be present in the transaction, not merely any PhaseVolume-domain record. A regression deliberately supplies a mismatched reference and confirms rejection before any owner, volume, request outcome or revision is published. CI #2178 passed formatting, Clippy with warnings denied, all **277 workspace tests**, and GUI typecheck/build on commit `eb51dccf1460be9250f9751a52c09b1d5ab36ca8`.

The public paired success path, over-capacity rollback, and exact state-change-reference mismatch are now covered. Remaining: multi-patch/phase-transition/retry acceptance, durable causal records retaining physical basis/provenance and exact effect values, and structure/environment occupancy non-overlap. No biological D1–D8 phase-volume effect is selected.


## BCC85 multi-patch candidate atomicity verification — 2026-12-07

Phase-volume effects are now staged as a set against an isolated runtime candidate. A two-patch regression applies a valid first-patch increase followed by an over-capacity second-patch increase and verifies that neither patch changes. This confirms the volume-effect set is all-or-none within the candidate staging layer. CI #2185 passed formatting, Clippy with warnings denied, all **278 workspace tests**, and GUI typecheck/build on commit `67a0a55998fbd2f3b32e31cd5e79bd83894efc5d`.

Still open: multi-patch material-plus-volume transfer in the public AUD-089 path; phase-transition acceptance; retry/idempotency-specific regression; durable causal records retaining physical basis/provenance and exact effect values; and structure/environment occupancy non-overlap. No biological D1–D8 volume delta is selected.


## BCC85 phase-transition and replay verification — 2026-12-07

Added a supported synthetic phase-transition regression that decreases aqueous occupancy and increases organic-particle occupancy by the same explicitly declared physical volume, verifying both category updates occur together and the occupied-volume sum remains invariant for that fixture. The public paired material-plus-volume success regression now also retries the same proposal/transaction after commit and verifies the stale/replayed attempt cannot apply the phase-volume effect twice. CI #2193 passed formatting, Clippy with warnings denied, all **279 workspace tests**, and GUI typecheck/build on commit `528898a39138632ab95d8a7e0e2990d6e6dd5fc8`.

Verified BCC85 slices now include supported category increase/decrease, underflow and capacity rejection, absent/unresolved ledger rejection, explicit no-effect, exact per-effect state-change reference matching, public paired material+volume commit, public single-patch all-owner rollback, two-patch candidate all-or-none staging, explicit phase transition and replay protection. Still open: public multi-patch material-plus-volume transfer; durable causal records retaining exact effect values, physical basis/provenance and causal links; and structure/environment occupancy non-overlap validation. No universal equal-volume phase transition or biological D1–D8 volume delta is implied by the synthetic regression.


## BCC85 transaction-history payload retention — 2026-12-07

The AUD-089 Transaction now retains the complete typed phase-volume effect payload for the committed operation: patch owner, category, disposition, signed direction and exact magnitude bits, exact PhaseVolume state-change reference, physical basis and provenance. The public commit boundary requires the transaction's retained effect records to exactly match the evaluated proposal, in addition to requiring each supported effect's exact state-change reference. A public regression verifies these values are present in the committed TransactionRegistry history. CI #2205 passed formatting, Clippy with warnings denied, all **279 workspace tests**, and GUI typecheck/build on commit `184650e1b4b7ef0fb31a9b3dbc96a5445008cb75`.

This closes the in-memory transaction-record payload gap and retains the records through the existing state/snapshot structure. It does **not** claim an external durable database or cross-process persistence layer; TransactionRegistry remains an in-memory history/index. Still open: public multi-patch material-plus-volume transfer; D1/specialized-path reconciliation where physical occupancy may change; structure/environment occupancy non-overlap; and persistence beyond the current simulation snapshot model. No biological D1–D8 volume delta is selected.


## BCC87 public multi-patch material + phase-volume closure — 2026-12-07

The generic public AUD-089 path now has a successful single-request transfer from an organism-owned product inventory into two separate environmental patch owners, with both material inventories, aqueous phase allocations and phase-volume ledgers updated under one transaction. A paired public regression forces the second patch over fixed capacity after the first patch has a valid proposed change and verifies all-owner rollback, including the organism inventory, both patches, transaction history and state revision. CI #2223 passed formatting, Clippy with warnings denied, **281 workspace tests**, and GUI typecheck/build on `f5bea4e06d9d4d46a6e2bdc0f73eb16bbbbbcf66`. See BCC87. Remaining: specialized D1 volume/accounting reconciliation, environment versus organism/structure occupancy non-overlap, and persistence beyond in-memory transaction/snapshot history. Synthetic quantities/volumes are not biological parameters.


## BCC88 specialized D1 boundary and occupancy audit — 2026-12-07

Specialized D1 now rejects transactions that carry phase-volume effects because no approved physical-volume contract exists for its molar glucose uptake. This does not assert zero volume change. Regression verifies side-effect-free rejection. Audit confirms SpatialOccupancy indexes patch membership only; no authoritative organism/structure volume mapping currently reconciles with PatchPhaseVolumes.other_occupied. CI #2233 passed **282 workspace tests**, formatting, Clippy and GUI typecheck/build on `99ec2e8a9a49be4d88cec20e653201896675fc96`. See BCC88. Physical D1 volume and occupancy non-overlap remain unresolved.


## BCC90 specialized D2 volume boundary — 2026-12-07

The intracellular R6-to-product adapter now rejects phase-volume effects on its proposal or transaction because it does not own/stage environmental patch volume. Regression verifies side-effect-free rejection and preserves the valid conversion path. CI #2248 passed 282 tests, formatting, Clippy and GUI typecheck/build on `376cbce8861e50971f45209870a1add0fd5809ca`. Intracellular physical-volume accounting remains separate and unresolved. See BCC90.
