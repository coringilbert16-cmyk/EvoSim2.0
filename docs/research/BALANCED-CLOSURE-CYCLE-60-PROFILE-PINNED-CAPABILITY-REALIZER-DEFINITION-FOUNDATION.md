# BCC60 — Profile-Pinned Capability/Realizer Definition Foundation

**Date:** 2026-12-05  
**Status:** First reusable source schema added; organism-root integration and verification open  
**Scope:** Implement the first bounded source increment from BCC58/BCC57 without selecting a transporter, species, kinetic law, or numerical D1 parameter.

## 1. Source change

Added `crates/evosim-core/src/capability.rs` and exported it from `lib.rs`.

The module introduces:
- `EvidenceValue<T>`: explicit Approved/Derived/Provisional/Unresolved status, optional value and profile-scoped provenance. Unresolved values cannot carry defaults; resolved values cannot omit their value.
- `TransportResponseLawReference`: nonzero versioned law identity plus supported-domain description. The law equation, parameters and evidence remain separately governed and are not embedded or invented here.
- `CapabilityRealizerDefinition`: immutable capability ID/version, profile pin, functional-machinery class, substrate-acceptance evidence and response-law evidence.
- `CapabilityExpressionState`: distinct mutable expression/relative-abundance state with explicit status and dimensionless provenance; no default expression is inferred.
- `CapabilityInstanceState`: binds a configured definition version and host structure to its expression state without taking ownership of membrane material.

The schema reuses `ParameterStatus` and `ParameterProvenance` validation patterns while keeping organism capability configuration out of `EnvironmentConfiguration`.

## 2. Validation and tests authored

Constructor validation rejects zero versions, profile/provenance mismatch, unresolved values with payloads, resolved values without values, empty or duplicate substrate identities, invalid abundance (non-finite or negative), and non-dimensionless expression provenance.

Focused tests were authored for unresolved evidence preservation, profile mismatch, duplicate substrate identity, expression-state validation and unit enforcement.

## 3. Explicit limits

This is a reusable definition/instance schema foundation only. It is not yet attached to `OrganismStateAggregate` or the existing `FunctionalRealizerState` collection. It does not implement:
- environmental or organism-owned free-glucose activity/quantity state;
- phase/volume mapping or membrane effective-area derivation;
- an evidence-backed transport response law or parameter set;
- D1 evaluation context/result or Eligible/Blocked/Unresolved evaluator;
- D1 candidate generation, BCC53 accounting integration or transaction publication.

The M1 profile remains a generalized genome-configured heterotrophic-prokaryote reference profile. Glf remains a precedent only. D1 remains disabled pending evidence.

## 4. Verification

Source files were read back from `implementation/step-0-foundation`; the new module and `pub mod capability;` export are present. CI run #47519405380 initially failed with both jobs exposing zero steps, no runner identity and no artifacts. A failed-jobs retry was requested (attempt 2); its outcome must be read back before any test/build claim. No local compiler/test execution is claimed.

## 5. Next implementation boundary

1. Integrate `CapabilityInstanceState` into the authoritative organism aggregate with host-structure and definition/profile pin validation.
2. Add distinct, explicitly unresolved external and internal free-glucose state with a compatible physical basis; do not infer it from patch total inventory or R6 total.
3. Add a revision-pinned read-only D1 evaluation context/result. It must return Unresolved/Blocked until all required evidence and a supported response law are present.
4. Only then connect Eligible proposals to BCC53 candidate accounting and BCC51/BCC52 atomic publication.

No checklist completion, D1 execution, M1 viability or milestone acceptance is claimed.
