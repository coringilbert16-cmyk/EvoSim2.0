# BCC161 — aggregate-native transaction design

Status: design checkpoint; implementation and CI validation remain open.
Tracking: [Issue #31](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/31).
Base: `implementation/step-0-foundation` after BCC160.

## 1. Source audit

### Existing runtime boundary

`SimulationRuntimeState::stage_transformation_effects` currently:

1. Resolves input and output owners from definition-owned accounting ports.
2. Validates each used input and output against its port's resolution requirement.
3. Clones the complete runtime state.
4. Applies exact identified-material debits/credits, phase-volume effects and the explicitly owned ATP delta to the clone.
5. Replaces the candidate only after all staged operations succeed.

For an organism resource pool, a `MixedResolutionPool` exposes identified entries and a separately retained unresolved remainder. Material-specific effects are validated against the exact material identity/version. The unresolved remainder is not a named material input and cannot be consumed by an identity-dependent effect. This fail-closed boundary must remain.

### Existing aggregate evidence

- `BoundedMixedResolutionPool` carries a total quantity interval, identified allocations, unresolved remainder, a jointly feasible composition, and source evidence.
- `BoundedComposition` checks feasibility on the composition simplex. Its marginal constituent intervals are coupled; they cannot be treated as independent available quantities.
- `ResolutionInformationRecord` preserves source/target resolution, identity availability, unresolved remainder, evidence and transition lineage. It explicitly distinguishes addressable identities from non-operational joint bounds and aggregate-only identity.
- `BoundedPoolTransferRecord` already records a whole-pool transfer, including source/destination owner references, total bounds, identified allocations, unresolved remainder, joint composition, evidence and conservation references. BCC161 must not create a second whole-pool transfer representation.
- `MaterialQuantityInterval` supports basis-preserving interval scaling and addition. Its documentation explicitly does not infer covariance or correlations between independent intervals.
- `Transaction` currently records commit scope, state changes, conservation references, phase-volume effects and an optional bounded-pool transfer. `VersionedState::commit` stages registry/request/execution metadata on clones and publishes only after all fallible checks pass. It rejects specialized bounded-pool transfers unless the specialized validator is used.

## 2. Architectural gap

The existing runtime staging method is a candidate-state builder, not a complete aggregate transaction protocol. It has no general typed aggregate-effect record that binds:

- the exact transformation definition/version and source snapshot revision;
- the operation's allowed action over a complete represented feasible composition;
- every source and destination owner;
- all material debits, products, coproducts and residuals;
- separately owned energy/cofactor effects;
- the joint constraints that relate resulting quantities; and
- the conservation proof consumed by the commit coordinator.

The general transaction record also has no typed aggregate-effect/ledger attachment. Do not solve this by weakening the default identified-material resolution requirement or by adding untyped strings as the only proof.

## 3. Safety rule for aggregate-native effects

An aggregate-native operation is valid only if its contract defines an effect over the *entire represented feasible set*.

For every feasible source composition represented by the pool, one of the following must hold:

1. the operation's output and accounting are valid and uniquely determined at the supported aggregate resolution; or
2. the operation returns conservative output bounds together with the joint constraints/correlations needed to prevent incompatible marginal extrema from being combined.

If hidden constituent identity changes whether the operation is valid, changes its stoichiometry, or changes its output in a way the representation cannot preserve, the operation must defer/reject without mutation.

No midpoint selection, constituent invention, implicit mass↔mole conversion, or independent spending of marginal maxima is permitted.

## 4. Smallest generic vertical slice

The first executable proof should be a **composition-preserving aggregate partition**, not a biological reaction.

It takes one bounded aggregate pool and divides its total quantity between two explicit destinations using one exact, operation-owned dimensionless partition coefficient and its exact complement. The same partition is applied uniformly to every represented constituent and to the unresolved remainder. Because the operation is composition-preserving, it does not require hidden constituent identities or species-specific reaction rules.

This is deliberately narrow:

- It proves that an operation can consume and produce aggregate state without materializing constituent identities.
- It does not claim chemical conversion, metabolism, ATP generation, or a new biological pathway.
- It does not replace BCC155 whole-pool transfer; it handles a two-destination partition rather than moving an entire pool intact.
- It must retain the original total interval and a shared partition-lineage record. The two output intervals are correlated because they derive from the same source total; they must not be treated as independent intervals.
- The operation must preserve the same joint composition feasible set and information lineage in both outputs.
- If the quantity basis is Count and the exact partition cannot allocate integral counts without loss, the operation rejects rather than rounds.

A follow-on generic mapping can extend this contract to composition-dependent transformations only when an operation-specific proof establishes a valid mapping for every feasible composition. This first slice is not permission to apply arbitrary transformations to unknown material.

## 5. Proposed typed contract boundary

The implementation should separate four records rather than overload the current transfer record:

1. **Aggregate effect definition** — owned by the exact transformation definition/version; declares operation kind, source/destination port bindings, allowed resolution/characterization, quantity basis, composition action and whether energy/cofactor effects are permitted.
2. **Aggregate effect proposal** — pure evaluation result; binds source pool evidence and information record, exact source revision, destination owner references, partition coefficient, output aggregate states and shared lineage.
3. **Aggregate material ledger** — typed input/output entries with explicit dispositions (product, coproduct, recoverable residual, waste), same-basis arithmetic, and a conservation result. For the first partition slice, input total equals the sum of the two output totals by construction through the shared lineage, not by independent interval addition.
4. **Aggregate transaction attachment** — immutable evidence attached to the existing `Transaction`; exact definition/version, basis revision, owners, state-change references, conservation/energy ledger records and aggregate effect lineage.

Use the existing ATP effect only for explicitly owned energy changes. The first partition slice has a neutral ATP delta and must record that no energy is created or consumed; it must not infer ATP from material movement.

The runtime coordinator must stage all affected owners and ledger state on an isolated candidate. The final commit must reuse `VersionedState::commit`'s clone-before-publish pattern or a narrowly specialized coordinator entry point with equivalent atomicity. The candidate validator must bind the aggregate attachment to the exact source revision and resulting state.

## 6. Required tests

### Positive

- A bounded partial composition with an unresolved remainder can be partitioned without naming or materializing the unknown constituent.
- Both destinations retain the same joint composition constraints, composition evidence and `ResolutionInformationRecord` lineage.
- The shared source/partition record proves the two destination quantities jointly derive from one source interval.
- Exact and interval-valued mass and amount bases remain unchanged.
- A neutral energy effect is explicit and does not alter ATP.
- Transaction publication includes the aggregate effect and ledger attachment exactly once.

### Negative / fail-closed

- Identity-dependent operation against aggregate-only or jointly bounded identity.
- Infeasible joint composition or inconsistent source bounds.
- Independent output intervals presented without their shared source/partition lineage.
- Partition coefficients outside [0,1], or coefficients whose complement is not exact under the declared representation.
- Count partition that would create fractional counts.
- Mixed or incompatible quantity bases.
- Missing destination, residual/disposition or conservation evidence.
- Stale source snapshot or material version.
- Any failure during candidate validation or transaction registration leaves authoritative state, request/execution history and transaction registry unchanged.

## 7. Implementation order

1. Add the typed aggregate partition/effect records and pure constructor/validator in the resolution/transaction boundary.
2. Add a pure proposal that derives both output aggregates and shared lineage from one source aggregate.
3. Add one runtime staging path that updates both destinations on a clone while preserving resolution-information records.
4. Attach the typed effect and ledger to the transaction and validate it at the commit boundary.
5. Add the positive and negative tests above.
6. Run formatting, Clippy with warnings denied, all Rust tests, GUI typecheck/build, exact PR-head CI and post-merge CI.

Do not begin Glm until this gate is merged and validated.

## 8. Explicit exclusions

- Glm connected mixed-resolution stress test.
- D6–D8 organism-specific chemistry, mDAP, or new pathway stoichiometry.
- Population scaling.
- Partial spending of unresolved remainder except through the proven uniform partition in this slice.
- Any biological interpretation of the partition coefficient.
- Durable/global idempotency beyond the existing in-memory registry.


## 9. Reconciliation audit of the separate aggregate-transfer branch — 2026-12-08

A separate branch, `implementation/bcc161-aggregate-native-effects-ledgers`, was inspected against its common ancestor `12b7d18937292f4ee1b8716c1a71e073612c82ef`. It contains seven commits touching only `lib.rs`, `runtime.rs`, and `transaction.rs`; relative to the current foundation it is two commits behind and diverged. It must not be merged or fast-forwarded as-is.

That branch adds an `AggregatePoolTransferRecord` snapshot and a specialized `commit_adaptive_resource_pool_transfer_candidate` validator for an indivisible whole-pool ownership transfer. This is useful typed transfer evidence, but it is not the BCC161 aggregate-native partition/effect vertical slice: it has no two-destination partition, shared partition lineage, operation-owned partition coefficient, or aggregate material ledger for products/coproducts/residuals. The current foundation already has BCC155 `BoundedPoolTransferRecord` and its corresponding bounded whole-pool commit path.

**Disposition:** preserve the branch as an audit/reference source; do not merge its whole-pool transfer path as BCC161 closure and do not duplicate BCC155. If a future audit identifies a unique invariant worth carrying forward, port that invariant selectively onto the current foundation with tests. The active implementation remains the composition-preserving aggregate partition specified above.

The tldraw board connection was unavailable during this audit, so no board edit is claimed. GitHub remains the implementation record for this checkpoint.
