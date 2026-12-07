# BCC107 — Founder target-demand to transformation-output integration

**Date:** 2026-12-07  
**Status:** Implemented; automated verification pending  
**Scope:** Generic profile contract integration only

## Change

`ProfileDefinition` now supports `TargetDemandRouteBinding` records. Each binding connects one independently required `ConstituentMaterial` target-demand slot to one exact required transformation definition/version and output port.

Validation requires:
- the target slot is independently present in the profile's required target-demand slot manifest;
- the exact profile-scoped target declaration contains that constituent slot;
- its value is an execution-ready exact material ID/version reference;
- the producer definition/version is included in the required-transformation manifest;
- the exact output port exists and is required;
- the output material reference exactly matches the target constituent material reference;
- no target slot is bound twice and no producer output endpoint is assigned to multiple target slots.

Existing bindings are revalidated when transformations, required transformations, target declarations, or required target slots are changed. A regression test covers a successful exact output-to-target binding and rejection when the target slot is not independently required.

## Architectural boundary

This creates identity-level target coverage. It does **not** establish:
- quantity or composition sufficiency;
- rate, capacity, kinetics, ATP or redox sufficiency;
- whether the output can be produced from T0 stock or environmental acquisition;
- D4–D7 biological route closure;
- founder viability or M1 completion.

An output-to-target binding is not a consumer handoff. Where material must pass through additional operations, the existing `TransformationDependency` contract continues to describe those producer-output → consumer-input edges. Split/allocation and merge/aggregation still require explicit operations.

## Verification

Code commit: `d1d20c774c3495da03870cbbe886ce7b7ab14b96`  
Implementation file: `crates/evosim-core/src/profile.rs`  
Automated CI status: pending confirmation.