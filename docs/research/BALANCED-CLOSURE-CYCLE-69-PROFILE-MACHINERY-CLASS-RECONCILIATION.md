# BCC69 — Profile-required machinery-class reconciliation

## Decision and implementation

The existing M1 founder baseline defines two required structures and thirteen required coarse functional machinery classes. These classes are not capability IDs and must not be translated into invented capability identities.

`ProfileDefinition` now carries a separate, optional `required_machinery_classes` list alongside its exact-version `required_capabilities` list. `with_required_machinery_classes` rejects duplicate class entries. The default remains empty so a profile is never silently assigned biological requirements.

The run-pinned founder/profile validator checks that every required machinery class has at least one organism-owned functional-machinery realizer of that class. An unresolved machinery collection cannot satisfy a requirement. This is a structural presence gate only; the independent M1 baseline validator remains responsible for checking functional condition, host structure integrity/function, exact structure cardinality, and the peptidoglycan carrier.

## Reconciliation outcome

- Existing M1 baseline: two structure kinds and thirteen machinery classes.
- Versioned profile capability requirements: exact capability ID plus definition version.
- Versioned profile machinery requirements: exact enum class, represented separately.
- No capability IDs, profile identity, species, quantities, or biological parameters were invented.
- No concrete generalized-M1 `ProfileDefinition` has yet been populated with the thirteen classes; the source baseline is exposed and the profile schema can now represent them.
- D1–D10 process/capability mapping remains incomplete. The class list is a founder architecture baseline, not proof that all process routes, budgets, or kinetics are executable.

## Verification status

Source changes and test source were committed. GitHub Actions execution is unavailable under the current usage limit. No compile or test pass is claimed. The new unit test covers separate storage and duplicate rejection; runtime founder-validation behavior still requires execution when CI capacity is restored.

## Next implementation

Continue the D1 environment evidence chain without inferring dissolved availability from aggregate patch stock. Add explicit phase-partitioned material accounting with exact material ID/version and quantity basis, then bind free aqueous substrate evidence to that authoritative phase ledger. Keep mass-to-mole conversion blocked unless a compatible sourced molecular-mass property is introduced. Internal free substrate must likewise be derived from authoritative organism-owned compartment state, not copied from R6 totals.
