# BCC120 — Required capability-to-machinery closure

**Date:** 2026-12-07  
**Scope:** M1 profile dependency validation

## Problem

A profile could declare a capability as required while omitting the functional machinery class named by that capability's exact realizer from its required machinery manifest. That left two independently valid declarations with an incomplete dependency relationship: founder readiness could require the capability without also requiring its declared machinery class.

## Implementation

The profile catalog now validates every required capability against its exact versioned realizer and requires that realizer's machinery class to appear in the profile's required machinery-class manifest. A missing class returns the typed `RequiredCapabilityMachineryClassNotDeclared` error, including capability identity, definition version and machinery class.

Regression coverage verifies both rejection of an incomplete profile and acceptance when the corresponding machinery class is declared.

## What this closes

- Required capability identity/version resolves to its profile-owned realizer.
- The realizer's declared machinery class cannot be omitted from the profile's required machinery manifest.
- The validation occurs at catalog construction, after both declarations are available, so builder call order does not weaken the invariant.

## What this does not close

This is dependency-presence validation, not proof of biological feasibility. It does not establish that machinery is instantiated at T0, expressed/active, structurally assembled, supplied with materials or ATP, available at the time of operation, or renewable after T0. It does not infer additional dependencies between machinery classes, transformations, structures or environmental conditions. It also does not assign material/energy costs, stoichiometry, rates or bootstrap ordering.

The next closure increments must separately connect required transformations to their exact capability and machinery prerequisites, distinguish T0-present machinery from machinery activated or synthesized post-T0, and trace the finite material/ATP pathways that build and renew each essential component.

## Acceptance

- [x] Required capability realizer's machinery class is included in profile machinery requirements.
- [x] Missing machinery declaration is rejected with a typed error.
- [x] Positive and negative regression cases added.
- [ ] T0 instantiation and activation closure.
- [ ] Transformation-to-capability/machinery closure.
- [ ] Machinery synthesis, assembly and renewal pathways.
- [ ] Quantitative bootstrap feasibility and sustained self-maintenance evidence.
