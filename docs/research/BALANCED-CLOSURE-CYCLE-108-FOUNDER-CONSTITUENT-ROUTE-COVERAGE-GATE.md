# BCC108 — Founder constituent route-coverage gate

Date: 2026-12-07

## Change

Integrated profile-owned BCC107 target-demand route bindings into the existing integrated founder preflight in `crates/evosim-core/src/founder.rs`.

After required target slots are confirmed present, execution-ready and resolvable against the run-pinned material catalog, every independently required slot whose kind is `ConstituentMaterial` must also have a matching `TargetDemandRouteBinding`. Each binding is already validated by `ProfileDefinition` against the exact required transformation definition/version, required output port and exact material ID/version. Missing route coverage returns `FounderAssessmentError::TargetDemandRouteCoverageIncomplete`.

Added a regression test proving that an approved, catalog-resolved constituent-material target still fails integrated target preflight when no transformation-output route is bound.

## What this closes

- Prevents an identity-complete founder constituent target from being mistaken for a routed supply.
- Connects BCC107's route binding contract to the existing founder pre-publication gate.
- Preserves exact producer definition/version and output-port validation performed by the profile contract.

## What remains open

- No typed T0/seed-stock supply alternative is established by this increment. Required constituent slots without a transformation-output binding therefore fail closed, even if a user intends them to be supplied by seed stock; the next implementation must integrate an existing authoritative typed stock contract or add one without duplicating inventory ownership.
- The binding establishes identity/topology coverage only. It does not prove output quantity sufficiency, split/allocation, target extent, source accessibility, D4 environmental acquisition, uptake kinetics, ATP/redox coupling, or D5–D7 route sufficiency.
- Environmental source presence is not treated as acquired inventory. The existing D4-shaped source-phase debit/acquired-inventory credit remains the required accounting boundary.
- The founder assessment remains non-publishing where bootstrap feasibility and other M1 domains are unresolved.

## Verification

The regression is authored. GitHub Actions status has not yet been confirmed for this code commit; no test or CI pass is claimed.

## Commits

- Code: `820bfb0971669c09f3c31a638a95715fc2e7a02a`
- Transformation matrix: `ec136e04391fd7d673a03c58a92a6a6ad6928353`
- Roadmap: `da6c8a794a98e087338a62c5437b7e0980b2a5a7`
