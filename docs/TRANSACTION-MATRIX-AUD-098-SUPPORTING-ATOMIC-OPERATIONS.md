# Transaction Matrix — AUD-098 Supporting Atomic Operations

**Date:** 2026-12-03  
**Status:** APPROVED  
**Authority:** User approval in the EvoSim2.0 project conversation; authoritative planning board remains the governing decision record.  
**Scope:** Close the abstract boundary decisions for supporting atomic operations required by D1–D10 and coordinated biological processes. This record does not specify biochemical equations, numerical parameters, or implementation details.

## Decision summary

AUD-098 is approved with three boundaries:

1. Deliberate structural deconstruction and natural structural loss/degradation are distinct semantic atomic operations. They share the same material-accounting, provenance, and conservation invariants, but are not collapsed into one operation because their causes, authorization, and biological meanings differ.
2. Heritable-information copying is distinct from physical information-carrier synthesis. Information modification and recombination are separately definable atomic operations when they produce an independently meaningful change to information state; they must not be hidden inside carrier synthesis or treated as free side effects.
3. Candidate establishment is ordinarily derived from the candidate's committed state and the applicable establishment criteria. It does not require a separate transaction merely to duplicate facts already established by committed state. A distinct establishment transaction is justified only if a future model defines establishment as an independently state-changing event with its own effects and invariants.

## 1. Structural deconstruction versus structural loss

### 1.1 Deliberate structural deconstruction

A deliberate deconstruction operation is an authorized, purposeful transformation of an existing structure into recoverable or otherwise explicitly accounted constituent materials and components.

Its abstract contract must specify:

- the source structure and its authoritative identity;
- the components/materials eligible for recovery;
- any energy, catalyst, machinery, or other prerequisites;
- the disposition of each constituent, including unrecoverable or transformed fractions;
- the resulting structure and material-state changes;
- provenance linking every output and loss to the source structure and committed transaction.

Deconstruction must not imply that every constituent is recovered unchanged. Any conversion, damage, dissipation, or unrecoverable fraction must be represented by an explicit permitted outcome and corresponding accounting.

### 1.2 Natural structural loss and degradation

Natural loss/degradation represents damage, breakdown, leakage, decay, or other non-deliberate structural change arising from biological or environmental processes.

Its abstract contract must specify:

- the affected structure and causal process/context;
- the portion and properties affected;
- the resulting fragments, released materials, altered components, or other accounted products;
- any energy or environmental exchange required by the modeled mechanism;
- the residual structure and its resulting functional state;
- provenance and causal attribution.

### 1.3 Shared invariants

Both operations use the same authoritative material inventories and transformation/commit mechanism. Neither may create or destroy matter. Every constituent must be accounted for as retained, transferred, converted, released, or explicitly represented as an unresolved/non-recoverable modeled fraction. They may not create independent shadow inventories.

The semantic distinction is mandatory even where their material effects happen to be numerically identical.

## 2. Heritable-information operations

### 2.1 Physical carrier synthesis

Carrier synthesis creates or assembles the physical material structure that can hold information. It is governed by the ordinary material, energy, and structural accounting rules.

Carrier synthesis does not itself define the information payload, copy a sequence, or imply inheritance.

### 2.2 Information copying

Information copying creates a new information-bearing state based on an existing information-bearing state. It is a distinct operation from carrier synthesis.

Its abstract contract must account for:

- source information identity/version;
- destination information-bearing state or carrier;
- copying fidelity and any explicitly modeled errors;
- required material, machinery, and energy inputs;
- causal provenance from source to copied information;
- the committed destination state and any by-products or costs.

Copying is not free, does not imply perfect fidelity unless a model explicitly specifies it, and does not silently synthesize the destination's physical carrier.

### 2.3 Information modification and recombination

Information modification and recombination may be represented as separate atomic operations when they create an independently meaningful information-state change.

Examples of semantic classes include alteration, rearrangement, combination, or exchange of information-bearing content. These are abstract classes, not a commitment to particular molecular mechanisms.

Such operations must:

- identify all source information states and the resulting information state;
- preserve provenance and lineage;
- specify any material/energy/machinery requirements;
- represent changes and errors explicitly;
- avoid duplicating or silently replacing the physical carrier inventory.

A particular biological mechanism may combine copying and modification only if the resulting transaction remains atomic, causally explicit, and fully accounted. The semantic distinctions must remain observable in the operation definition and record.

## 3. Candidate establishment

Candidate status is normally derived from committed candidate state plus explicit establishment criteria. The system should not add a separate transaction solely to restate that a candidate satisfies conditions already represented in authoritative state.

The following distinctions remain mandatory:

- A candidate may exist as a modeled state before it is established.
- Establishment criteria must be explicit and evaluated against authoritative committed state.
- Candidate identity and parent/source provenance must be preserved.
- Establishment must not silently create, duplicate, or transfer material.
- Establishment must not be conflated with candidate creation, information copying, reproductive preparation, or process completion.

If a future biological model defines establishment as an independently state-changing event—for example, one that changes ownership, occupancy, lifecycle state, or other authoritative state—then that event may require its own atomic transaction. Such a transaction must have a distinct effect and invariant; it must not be introduced merely as a redundant status flag.

## 4. Shared transaction contract

All operations above use the common transaction architecture:

- An immutable operation request expresses the semantic intent.
- Each handling attempt is represented by an execution record.
- Evaluation uses the defined authoritative snapshot and does not itself mutate state or reserve resources.
- A successful transaction/commit contains the complete atomic effect.
- A request may authorize at most one successful transaction.
- Transaction and execution histories are append-only.
- Material, energy, information, structural, and lifecycle effects are causally traceable to their originating request and committed transaction.
- Failed, rejected, or interrupted execution does not partially commit effects.
- Coordinating processes (including D8–D10) orchestrate atomic operations; they do not own shadow inventories or silently widen atomicity across multiple commits.
- A multi-operation process may leave earlier successful commits in place if a later operation fails. Process failure does not retroactively erase valid commits.

These invariants apply regardless of whether an operation is initiated directly or coordinated as part of a larger biological process.

## 5. Inventory implications

The abstract supporting-operation inventory must include, at minimum, the following semantic capabilities where required by a modeled process:

| Capability | Abstract boundary | Accounting authority |
|---|---|---|
| Deliberate structural deconstruction | Purposeful breakdown of an identified structure | Shared material inventories and transformation commits |
| Natural structural loss/degradation | Non-deliberate structural change with explicit causal context | Shared material inventories and transformation commits |
| Physical information-carrier synthesis | Creation/assembly of physical carrier material | Shared material inventories and transformation commits |
| Heritable-information copying | Copy of an existing information state to a destination state | Information state plus shared material/energy accounting |
| Information modification/recombination | Independent change or combination of information state | Information state plus shared material/energy accounting |
| Candidate establishment | Derived from committed state and explicit criteria by default | Authoritative candidate/lifecycle state; separate transaction only for an independent state change |

This is a semantic minimum, not a demand for one hardcoded implementation per row. Compatible mechanisms may share a general engine while retaining distinct operation definitions and provenance.

## 6. Explicit non-decisions

AUD-098 does not determine:

- molecular mechanisms or reaction equations;
- stoichiometry, kinetics, rates, thresholds, or numerical tolerances;
- exact genome encoding or mutation operators;
- exact data structures, persistence format, locking, or concurrency implementation;
- whether every listed semantic capability is needed by the initial reference organism;
- the complete material/resource mapping for D1–D10.

Those remain subject to the subsequent inventory, dependency, conservation, and biological-mechanism audits.

## 7. Audit disposition

**AUD-098: CLOSED — APPROVED.**

The three boundary questions are resolved at the abstract architecture level. The next required work is to incorporate these capabilities into the universal atomic-operation inventory, then perform the end-to-end dependency and conservation audits across D1–D10 and their supporting processes.

The authoritative planning board should carry the corresponding decision entry. This GitHub record documents the approved decision and does not supersede the board.


## 8. Reconciliation with existing canonical board definitions

The following existing board definitions are retained; AUD-098 clarifies their atomic boundaries and does not authorize replacement or renaming:

- `mvs.functional_structure.maintenance_repair_turnover v1` remains a Category 7 biological ProcessDefinition coordinating maintenance, repair, replacement, controlled dismantling and turnover. Its modes request the required underlying fundamental transformations. It is not itself an atomic deconstruction or degradation transaction.
- `mvs.heritable_state.copy_inherit_offspring_establishment v1` remains a Category 6 biological ProcessDefinition coordinating copying, variation, allocation/transmission, candidate construction/establishment and parent outcome. Its stages remain distinct and explicitly accounted; the ProcessDefinition is not one indivisible transaction.
- Existing Category 4 physical functional-material synthesis and Category 5 structure assembly/construction remain separate from information copying and from Category 7 maintenance/repair/turnover.

### Clarification: process stages versus atomic operations

A process may describe a stage named "copy", "dismantle", "turnover", or "establishment". That stage name does not by itself determine the transaction boundary. The stage must request the appropriate underlying atomic transformation(s), each with explicit inputs, outputs, owner changes, conservation effects and commit evidence.

For candidate establishment, construction and allocation are committed through their underlying operations. Whether a candidate becomes an established viable organism is evaluated from the candidate's committed authoritative state against the applicable viability criteria. Do not add a redundant transaction merely to restate that the criteria passed. If establishment also changes an independently authoritative lifecycle, population, identity, ownership or occupancy state, that state change must be included in the appropriate atomic commit (or in a distinct transaction only where it is genuinely a separate state-changing operation).

### No premature catalog migration

AUD-098 creates semantic requirements, not new canonical D-identifiers, TransformationDefinition IDs, ProcessDefinition IDs, or implementation schema. Preserve existing identities and version history. The subsequent inventory audit must decide whether each semantic capability maps to an existing definition, a new fundamental definition, a composite, or a process-coordinated sequence. Any new definition requires its own explicit identity, scope, inputs/outputs and versioned contract.
