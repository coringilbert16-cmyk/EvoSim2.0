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

The BCC108 regression executed successfully as part of CI run #2404: all 308 workspace tests passed and formatting plus GUI typecheck/build passed. Clippy exposed two pre-existing BCC107 test cleanups, now corrected in follow-up commits. A CI result for the final Clippy-cleanup commit is still outstanding; full CI success is not claimed.

## Commits

- Code: `820bfb0971669c09f3c31a638a95715fc2e7a02a`
- Transformation matrix: `ec136e04391fd7d673a03c58a92a6a6ad6928353`
- Roadmap: `da6c8a794a98e087338a62c5437b7e0980b2a5a7`


**BCC108 verification update (2026-12-07):** CI run #2404 / run ID 47871520623 executed the BCC108 regression and all **308 workspace tests passed**; formatting passed and GUI typecheck/build passed. Clippy initially failed on a pre-existing BCC107 test's unused import/moved value, then on the recommended slice-reference lint after the first correction. Both diagnostics were corrected in profile test cleanup commits `5f3729e01c822f22df7d73a29c2a4336a2535186` and `322d61ac3e2b1172fa2449592bb8733c08fe9565`. A CI run for the final Clippy-cleanup commit has not yet been returned, so final Clippy/CI success is not claimed.
