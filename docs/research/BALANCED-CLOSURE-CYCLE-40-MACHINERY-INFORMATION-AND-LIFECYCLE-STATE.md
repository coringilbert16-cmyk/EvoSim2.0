# BCC40 — Aggregate machinery, opaque information and lifecycle condition

**Date:** 2026-12-04  
**Status:** Coarse-grained source state added and composed into founder envelope; tests authored; current revision not CI-verified.  
**Branch:** `implementation/step-0-foundation`  
**Authority:** MVS Step 6.1/6.3, EVO-INFO-001, BCC6-M1-MACHINERY-CONTRACT-01, BCC6-FM-D1-D10-XREF-01, AUD-105, AUD-110, AUD-112, AUD-129, AUD-131, BCC32–BCC39 and AUD-087–089.

## 1. Purpose

Complete the remaining coarse-grained founder state domains without turning research detail into molecular runtime state. Machinery is represented by functional realizer classes, information by an opaque versioned payload reference bound to accounted R10 material, and biological condition by explicit lifecycle state. Viability remains derived.

## 2. Aggregate machinery state

Added `FunctionalMachineryClass` with FM-01 through FM-13 classes from the approved minimum machinery contract. Added `FunctionalRealizerState`, `RealizerDependency`, `FunctionalMachineryContents` and `OrganismMachineryState`.

- Each realizer has a stable capability ID, functional class, host StructureId, functional condition and explicit capability/structure dependencies.
- Host structures and dependency references must exist in the supplied structure state. Duplicate capability IDs, duplicate dependencies and self-dependencies are rejected.
- Dependency cycles are not rejected by this container. Bootstrap feasibility is evaluated separately because a founder may begin with functioning machinery and a cycle is not automatically a deadlock.
- Machinery composition remains owned by its host structure. No second machinery-material inventory is created.
- Capacity, efficiency, rate laws and per-protein/per-enzyme identity are not added. The selected profile must later identify which FM classes are required and whether each is functional.

## 3. Opaque heritable information and R10 carrier binding

Added `MaterialDefinitionReference`, `HeritableInformationState`, `InformationIntegrity`, `OrganismInformationContents` and `OrganismInformationState`.

- The opaque payload is identified by existing `GenomeId` and `GenomeVersionId`; no DNA/RNA sequence, nucleotide, codon, gene or instruction-count state is introduced.
- The information record references one or more exact material ID/version pairs in R10.
- Carrier quantities remain owned only by the R10 pool; the information record stores references, not duplicate quantities.
- Every referenced R10 entry must exist and have positive quantity. An absent/unresolved R10 pool, missing carrier reference or present-zero carrier blocks a present information state.
- Information integrity is explicit (Intact or Compromised). Copying/reproduction remains outside M1 and is not implemented here.

## 4. Biological condition and lifecycle

Added `BiologicalConditionState`, `OrganismLifecycleState` and explicit condition contents.

- Lifecycle states are Developing, Living and Dead.
- Dead requires a death-event reference; Developing/Living cannot carry a death record.
- Viability is not stored as a health score or boolean. It is derived from authoritative materials, structures, realizers, environment and enabled essential operations.
- Structural damage/integrity remains owned by structure records; realizer impairment remains owned by machinery records. This condition record does not duplicate those facts.

## 5. Founder envelope integration

`FounderSeedEnvelope` now composes run/profile/organism identity, spatial state, `OrganismMaterialState`, `OrganismStructureState`, `OrganismMachineryState`, `OrganismInformationState` and `OrganismConditionState`.

Its constructor revalidates cross-domain relationships before accepting the envelope:
- Structure and PG-carrier material ownership against R1–R10 and acquired material.
- Machinery host/dependency references against the supplied structure state.
- Opaque information carrier references against positive R10 entries.

Founder assessment now reports local state domains dynamically. Structures, machinery, information/carrier and condition are unresolved only when their local representation is unresolved. Two gates remain unconditionally unresolved:
1. Acquired-material profile compatibility and abiotic source provenance.
2. Profile requiredness and bootstrap feasibility, including M1-required structures/FM classes, material/energy sufficiency, route dependencies and feasible first operation.

Consequently `FounderBatchAssessment::is_publishable()` remains false. The seed envelope is still not a published organism root; no SimulationState or snapshot integration exists.

## 6. Focused tests authored

- Machinery host structure must exist.
- Opaque information carrier must resolve to an exact positive R10 material entry.
- Zero-quantity R10 carrier is rejected.
- Lifecycle death-event consistency is enforced.
- Existing structure/resource/carrier ownership tests remain.

These tests are authored only; none is claimed as executed/passed.

## 7. Verification boundary

The latest observed CI run is #47468992321 on the preceding structure revision. Both Rust and GUI jobs failed with null step/log records; direct log retrieval returned `BlobNotFound`. No CI run result is available yet for the subsequent BCC40 source changes. The execution environment still lacks `rustc` and `cargo`. The current revision is therefore unverified.

## 8. Remaining work

- Add a single authoritative `OrganismStateRoot` and keep the founder seed envelope as an unpublished initialization candidate.
- Validate selected-profile requiredness: membrane and PG structure set, required FM classes, living T0 lifecycle, R10/information consistency, finite acquired-material inventory and actual source provenance.
- Close the enabled route graph, operation material/constituent balances and energy effects; prove bootstrap/first-action feasibility.
- Add founder assessment and all-or-none initializer tests, then integrate the published root with SimulationState and snapshots.
- Obtain usable CI logs or a Rust-enabled local environment before claiming tests pass.

## 9. Non-claims

No exact machinery composition, protein inventory, genome sequence, material source identity, founder quantity, chemistry, energy cost, kinetic law, structure recipe, reproduction behavior, M1 viability or Step 0.1 checklist completion is claimed.


## 10. BCC41 supersession — one authoritative organism aggregate

BCC41 adds `OrganismStateAggregate`, which owns organism identity, explicit spatial state, material/energy state, structures/PG carrier, machinery, opaque information and lifecycle condition. Its constructor revalidates cross-domain material ownership, machinery-to-structure references and information-to-R10 references. `FounderSeedEnvelope` now wraps this single aggregate plus run/profile pins rather than storing each state domain independently. It remains a non-publishing candidate; acquired-material provenance/profile compatibility and profile-requiredness/bootstrap feasibility remain unresolved. This supersedes §5's earlier description of the founder envelope as a flat list of independently stored domains.
