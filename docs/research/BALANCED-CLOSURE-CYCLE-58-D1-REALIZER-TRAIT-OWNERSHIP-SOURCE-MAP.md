# BCC58 — D1 Realizer-Trait Ownership and Configuration Source Map

**Date:** 2026-12-05  
**Status:** Source-level ownership map complete; no schema extension made  
**Scope:** Determine where BCC55/BCC57's aggregate D1 realizer traits can live without duplicating ownership or confusing environment parameters, genome configuration, opaque information and current organism state.

## 1. Source findings

### 1.1 Existing organism realizer state

In crates/evosim-core/src/organism.rs, FunctionalRealizerState currently owns:
- CapabilityId;
- FunctionalMachineryClass;
- host StructureId;
- FunctionalRealizerCondition;
- declared RealizerDependency values.

FunctionalMachineryClass includes Fm02GlucoseAcquisition. The host structure and dependency references are validated by OrganismMachineryState. The record is a functional realizer reference; its material remains owned by the host structure.

It does **not** currently own:
- a versioned realizer-definition/profile reference;
- expression/abundance;
- substrate acceptance/selectivity/competition;
- affinity/response or turnover/rate traits;
- membrane effective area or permeability;
- source/destination activity state;
- units, evidence provenance or parameter approval status.

StructureState currently owns structure ID/kind/definition version/composition/integrity/function. Its source comments explicitly defer geometry, permeability, mechanical calibration and numeric capacity until an enabled operation requires a supported representation.

### 1.2 Existing configuration parameter system

In crates/evosim-core/src/configuration.rs:
- ConfigurationParameter<T> already binds a typed value to ParameterId, ParameterStatus, ParameterProvenance, unit symbol, source, rationale, ProfileId and required/optional status.
- Unresolved parameters explicitly carry no value; resolved statuses require a value.
- RunParameterSet validates one profile scope and duplicate parameter IDs.
- EnvironmentConfiguration owns profile-scoped run parameters and patch-local condition/phase-volume/material metadata.

This is a strong reusable pattern for parameter provenance and unresolved values. However, it is an **environment/run configuration** owner. It does not currently attach genome-configured per-organism capability traits to a particular FunctionalRealizerState. Reusing it as a hidden organism genome store would blur ownership.

### 1.3 Existing information/genome boundary

OrganismInformationState validates opaque heritable payload references against R10 carrier material. The initial MVS deliberately avoids sequence-level genome representation. The current OrganismStateAggregate owns materials, structures, machinery, information, condition and spatial state; it does not expose a separate typed GenomeConfiguration or per-capability rule-set owner.

The Master Charter says the genome configures capabilities and versioned transformation rules. The current source therefore has a conceptual charter-to-runtime gap: aggregate realizer classes exist, but a distinct, versioned, organism/profile configuration that explains how those capabilities are configured is not yet represented in this source layer.

### 1.4 Runtime and transaction boundary

SimulationState owns VersionedState<SimulationRuntimeState>, which owns the World and organism aggregates. BCC53 stages material accounting in a candidate; BCC51/BCC52 publish a complete candidate via the in-memory atomic commit boundary. D1 evidence and its evaluated proposal must be pinned to this state revision, but source/organism profile definitions should remain immutable configuration references rather than copied into every transaction.

## 2. Correct ownership separation

| Information | Correct owner | Current source status |
|---|---|---|
| D1 transformation identity/version and passive semantics | Versioned transformation definition/profile | Matrix/docs establish definition; runtime definition object not found in inspected module |
| Genome/profile selection of FM-02 capability and realizer variant | Versioned organism/profile capability configuration | Conceptually charter-defined; separate typed source owner not found |
| Realizer's current functional condition and host membrane | OrganismMachineryState / FunctionalRealizerState | Implemented |
| Realizer's configured expression/selectivity/response traits | Immutable versioned realizer/capability configuration referenced by the organism's configured capability | Not implemented |
| Membrane structure identity, composition, integrity/function | OrganismStructureState / StructureState | Implemented at aggregate level |
| Membrane effective area/transport-relevant physical traits | Versioned structure/realizer configuration or derived structural state, with one authoritative owner | Not implemented |
| External glucose identity/amount and patch conditions | World Patch and pinned environment/catalog configuration | Inventory and T/pH/pressure implemented; glucose semantic/phase/activity mapping absent |
| External free-glucose activity/concentration and accessible phase | Patch-local environmental state/configuration | Not implemented |
| Internal free-glucose state/activity and relationship to R6 | Organism-owned material/metabolic state | R6 exists; distinct free-glucose activity/compartment state absent |
| Evaluation interval, conditions, law version and basis revision | Immutable OperationEvaluationContext | Not implemented for D1 |
| Proposed transfer and physical-feasibility trace | Read-only D1 evaluation result | Not implemented |
| Source debit, destination credit and publication | Candidate SimulationRuntimeState + Transaction/VersionedState | Generic accounting and commit primitives implemented; D1 integration absent |

## 3. Design constraints for the next implementation

1. Do not place per-organism transporter abundance/selectivity/kinetics into EnvironmentConfiguration. Those traits belong to the organism's genome-configured capability/realizer definition.
2. Do not place mutable internal free-glucose amount only in configuration. It is organism-owned runtime state and must change atomically with R6 transfer.
3. Do not duplicate membrane material or create a second membrane owner to represent area/permeability.
4. Keep immutable definition/configuration values separate from dynamic state such as expression level, current functional condition and free-glucose amount. The exact division between configured trait and mutable expressed state must be explicit.
5. Reuse ConfigurationParameter/ParameterProvenance patterns where appropriate, but do not couple the organism configuration type to environment-only configuration ownership.
6. Keep unresolved traits explicit and block D1 eligibility; do not synthesize default values from the mere existence of FM-02 or an intact membrane.
7. Pin realizer/profile/structure-definition/catalog versions in the evaluation trace and preserve one state-revision basis for evaluation and commit.

## 4. Minimal next schema boundary

The source evidence supports a separate, immutable, versioned **capability/realizer definition** referenced by the organism's configured FM-02 capability, plus a distinct organism-owned **realizer expression state** only if expression is dynamic in the selected model. The immutable definition holds supported substrate acceptance/selectivity and the sourced response-law/parameter contract. The organism state holds which realizer definition is configured, its current functional/expression state and host structure reference. The membrane's structural state remains its existing owner.

A separate environmental free-glucose state is needed on the patch side and a distinct internal free-glucose state on the organism side. Neither should be inferred from the total patch inventory or total R6 pool. The exact concentration/activity/phase-volume mapping must be defined before choosing concrete Rust fields.

This is a boundary recommendation, not a new approved schema or an implementation. It avoids forcing D1-only kinetics into the generic FunctionalRealizerState constructor or adding D1-specific fields to all thirteen FM classes.

## 5. Disposition

- Existing generic parameter provenance/status pattern: reusable.
- Existing FM-02 realizer and membrane structure ownership: reusable.
- Versioned organism capability/realizer definition: missing from inspected source.
- Dynamic expression state: missing from inspected source.
- External and internal free-glucose state: missing from inspected source.
- Read-only D1 evaluation context/result: missing.
- BCC53 exact typed transfer accounting: present as candidate primitive only.
- D1 execution and M1 viability: not enabled/not demonstrated.

## 6. Next closure

The next implementation should first close the generic genome-configured capability-definition owner, not a one-off Glf object. It should support a profile-pinned, versioned realizer definition referenced by FM-02, with unresolved/present trait values and provenance, then attach the organism's configured instance and expression state without duplicating membrane/material ownership. The D1-specific evaluator can then consume that generic capability plus patch/organism free-glucose states.

No code or checklist status changes are made by this source map. Tests and CI status remain as previously recorded; no verification claim is added.
