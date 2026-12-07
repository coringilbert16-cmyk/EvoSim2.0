# BCC122 — T0 functional machinery readiness

**Date:** 2026-12-07  
**Scope:** Founder/profile pre-publication validation

## Problem

Founder/profile validation previously established that required machinery classes and capability instances were present, but presence alone did not establish that the required machinery could function at T0. A class could be represented by an impaired realizer or a realizer hosted on a damaged/nonfunctional structure. A required capability instance could have unresolved or zero expression abundance.

## Implementation

The exact-version founder/profile gate now requires:

- Every required machinery class to have a realizer whose condition is Functional.
- That realizer's host structure to exist in the same organism and be Intact, Functional, and have positive resolved composition.
- Every required capability to have its exact profile-scoped capability instance.
- The instance expression state to be Approved or Derived and have strictly positive relative abundance.
- The required capability's matching realizer to agree on capability ID, machinery class and host structure, and pass the same functional-host check.

Distinct errors identify missing classes, nonfunctional classes, missing required capabilities, unresolved capability-definition evidence, unexpressed capabilities and nonfunctional capability realizers.

## Scope boundary

This validates the founder's declared T0 state against the pinned profile. It does not prove the realizer's chemistry, kinetic performance, substrate/ATP sufficiency, rate capacity, future renewal or bootstrap ordering. Positive expression is an explicit readiness condition, not a claim that an unresolved transport or reaction law is executable. It also does not infer additional machinery requirements beyond the profile.

## Acceptance

- [x] Required machinery class presence is distinguished from functional T0 readiness.
- [x] Required machinery host structure must be intact, functional and positively composed.
- [x] Required capability expression must be execution-ready and positive.
- [x] Required capability realizer must match exact identity, class and host.
- [x] Regression test rejects zero expression abundance and accepts positive execution-ready expression.
- [x] Regression test rejects unresolved accepted-substrate/response-law definition evidence.
- [x] Integrated preflight resolves accepted-substrate identities against the run-pinned material catalog.
- [ ] Regression test for unknown accepted-substrate material identity/version.
- [ ] Regression tests for impaired realizers and invalid host structures.
- [ ] CI verification for the new T0 rejection cases.
- [ ] Quantitative operational/bootstrap feasibility.
- [ ] Material/ATP supply and post-T0 renewal closure.


## CI correction record

The first CI attempt for the new gate found one strict-Clippy warning (unnecessary_map_or) and two regression-fixture failures because the fixture attached a genome/profile binding to unresolved heritable information. The code now uses Option::is_none_or (the CI toolchain is Rust 1.100), and the fixture supplies an explicit intact heritable carrier in R10 before binding the genome. A new CI run is required to verify these corrections.
