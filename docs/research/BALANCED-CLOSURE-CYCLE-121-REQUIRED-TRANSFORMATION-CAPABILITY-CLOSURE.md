# BCC121 — Required transformation-to-capability closure

**Date:** 2026-12-07  
**Scope:** Exact profile-level dependency closure for required transformations

## Problem

Transformation definitions already carried exact capability ID/version prerequisites, and profiles separately carried required capability declarations. However, catalog construction did not enforce that a required transformation's capability prerequisites existed in the same profile and were themselves declared required. A profile could therefore mark an operation essential while leaving its machinery capability optional or undefined.

## Implementation

At immutable ProfileCatalog construction, each exact required transformation definition is resolved. Every capability ID/version named by that transformation is checked against the profile:

1. The exact capability definition must exist.
2. The exact capability ID/version must also appear in the profile's required-capability manifest.

Missing definitions and non-required capabilities produce distinct typed errors containing the transformation and capability identities/versions. The check runs at catalog construction so it is independent of the order in which profile builder methods were called.

Combined with BCC120, a required transformation now closes this static declaration chain:

**required transformation → exact required capability realizer → required machinery class.**

Regression tests cover missing capability definition, capability present but optional, and a fully closed positive case.

## What this closes

- A required transformation cannot reference a capability definition absent from its profile.
- A required transformation cannot rely on a capability omitted from founder-required capabilities.
- The capability realizer's machinery class must also be declared required (BCC120).

## What this does not close

This is a static dependency-manifest invariant. It does not prove that required machinery is instantiated at T0, expressed or activated, structurally assembled, supplied with finite materials/ATP, available at the required time, or renewable after T0. It does not resolve transformation material handoffs, cycles, execution ordering, quantitative feasibility, kinetic laws, ATP costs or resource contention. Optional transformations may still reference optional capabilities.

## Acceptance

- [x] Exact required transformation capability definitions are resolved.
- [x] Required transformations cannot depend on non-required capabilities.
- [x] Typed errors identify missing versus optional capability dependencies.
- [x] Positive and negative regression cases added.
- [ ] T0 machinery presence/activation closure.
- [ ] Transformation material handoff and temporal dependency closure.
- [ ] Finite source → D4/D5 → D6/D7 machinery build and renewal pathways.
- [ ] Quantitative bootstrap and sustained self-maintenance proof.
