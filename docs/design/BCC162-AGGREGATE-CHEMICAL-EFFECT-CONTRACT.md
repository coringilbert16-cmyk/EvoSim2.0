# BCC162 — Aggregate-native chemical effect contract (design checkpoint)

**Status:** design proposal; no runtime implementation in this checkpoint  
**Tracking:** [Issue #31 — BCC161 aggregate-native transformation effects and conservation ledger](https://github.com/coringilbert16-cmyk/EvoSim2.0/issues/31)  
**Foundation:** [Adaptive Resolution Foundation Plan](../ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md)

## 1. Purpose

Define the smallest reusable contract that permits a chemical transformation to act directly on an aggregate representation without inventing constituent identities or treating correlated bounds as independent inventory.

The accepted BCC161 partition operation is a separate ownership-redistribution effect. It is not a chemical transformation and remains unchanged by this proposal.

The existing exact-material transformation engine remains authoritative for identified-material pathways. This design adds an aggregate-native route only where an operation can prove its effect over the complete represented feasible composition.

## 2. Existing mechanisms to reuse

The source audit found that the current engine already provides:

- Profile-scoped, versioned transformation definitions and exact profile/catalog resolution.
- Typed input and output ports, including consumed, transferred, retained and observed inputs; product, intermediate, coproduct, residual, waste and structural-incorporation outputs.
- Explicit quantity bases and rational stoichiometric coefficients.
- Constituent-balance validation against the retained material catalog.
- ATP effects and explicit phase-volume dispositions.
- Per-port resolution requirements and fail-closed refinement/defer/reject behavior.
- Isolated runtime candidate staging and the shared atomic transaction coordinator.
- Typed transaction records for bounded whole-pool transfer, aggregate partition and phase-volume effects.

Do not duplicate these systems or replace exact-material pathways.

## 3. The missing aggregate contract

Current transformation proposals carry exact `MaterialQuantity` effects and material-definition references. The default input/output resolution requirement is identified material. The constituent-balanced validator checks identified constituent ledgers. Runtime staging applies exact material effects, ATP effects and phase-volume effects to a cloned candidate.

What is missing is a typed aggregate chemical-effect record that binds:
- the exact profile-owned operation definition and version;
- the source-state revision and every affected owner;
- the source aggregate's total, unresolved remainder, composition evidence and joint feasible constraints;
- the transformation of that joint feasible set;
- all material dispositions and their quantity bases;
- energy/cofactor and phase-volume effects or explicit evidence-backed no-effect declarations;
- the resulting candidate and conservation evidence.

A generic list of independently bounded input/output quantities is insufficient if it discards correlations or allows marginal maxima to be spent independently.

## 4. Proposed operation contract

Each aggregate-native chemical operation must declare:

1. **Identity and authorization** — definition ID/version, profile ID/version, catalog version, supported operation kind, and required evidence.
2. **Owners and ports** — exact source/destination owner references and typed input/output port IDs, reusing existing port semantics where possible.
3. **Quantity basis** — the supported basis for each port and each conversion. No mass↔amount or count conversion without explicit evidence and a defined conversion rule.
4. **Resolution preconditions** — which aggregate/functional-subpool/identified states are supported; what happens when the evidence is insufficient (refine, defer, or reject).
5. **Feasible-set proof** — show that the proposed effect is valid for every represented feasible composition, or compute a conservative resulting joint feasible set without losing required correlations. If validity depends on hidden identity, reject/defer.
6. **Material disposition** — account for every input as consumed, transferred, retained or observed; and every output as product, intermediate, coproduct, recoverable output, residual, waste or structural incorporation. All quantities retain their dimensional basis. No unexplained disappearance or fabricated output.
7. **Separate side-effect ledgers** — explicit energy-carrier effects, cofactor effects, and phase-volume effects. Each is either supported with typed evidence or explicitly neutral/no-effect with evidence. Unresolved effects are not executable.
8. **Atomic publication** — candidate, all owners, material and side-effect ledgers, request outcome, execution event and transaction record publish together exactly once. Any stale basis, invalid proof, missing disposition, incompatible basis or failed staging leaves authoritative state and histories unchanged.

## 5. Feasibility and conservation rules

- The proof applies to the entire represented feasible set, not a representative or midpoint composition.
- Joint constraints remain joint. Marginal upper bounds are never independently spendable.
- Unknown constituents remain unknown. Do not infer species, identities, stoichiometry, phase allocation or conversion factors.
- Every consumed material quantity must be accounted for by products, coproducts, recoverable outputs, residuals or waste, using the operation's explicit accounting basis.
- Energy and cofactors are separate from material mass/amount accounting. They are not silently folded into a material balance.
- Phase-volume change is separately declared; material amount alone does not establish physical volume change.
- If the complete proof cannot be established, the operation does not mutate state.

## 6. Effect kinds and boundaries

Keep distinct effect kinds where proof or accounting differs:

- **Ownership partition:** already implemented by BCC161; uniform composition-preserving split, mass-basis only.
- **Identity-preserving transfer:** already supported by exact-material transformation and bounded whole-pool transfer mechanisms; do not rebuild.
- **Identified-material conversion:** existing exact-material path; preserve its current constituent and ATP checks.
- **Aggregate-native chemical conversion:** new capability under this design; requires the feasible-set proof and full typed disposition/side-effect ledger above.

This proposal does not authorize aggregate execution of arbitrary chemistry merely because an exact-material transformation definition exists.

## 7. Smallest implementation sequence

1. Add contract types and validation independently of runtime mutation.
2. Add a typed aggregate chemical disposition/side-effect record and bind it to the existing transaction model.
3. Prove one positive operation only after selecting a profile pathway whose stoichiometry, material identities, coproduct/residual outputs, energy/cofactor effects and quantity bases are already evidenced.
4. Add negative tests for hidden-identity dependence, ambiguous/infeasible joint bounds, missing output dispositions, incompatible bases, unresolved side effects, stale revision and rollback.
5. Integrate candidate staging and atomic publication through the existing runtime coordinator.
6. Run exact-head Rust formatting, Clippy, workspace tests and GUI checks; then run the connected Glm mixed-resolution stress test.

## 8. Explicitly unresolved design choice

The first chemistry-capable aggregate operation is **not selected here**. It must be selected from existing, evidence-backed profile chemistry after auditing candidate pathways and their full input/output/energy/cofactor/phase requirements. Do not invent a reaction or choose one solely because it is easy to implement.

Population scaling and D6–D8 organism-specific pathway expansion remain downstream of the generic aggregate contract and Glm gate.
