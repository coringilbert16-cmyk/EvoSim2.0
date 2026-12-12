# EvoSim 2.0 — Governing Scientific Charter

> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Local interpretation:** Five foundations, resource distinctions, energy accounting and evolutionary neutrality are established. The single-boundary membrane software abstraction is provisional. The functional/opaque information representation is established for the initial MVS profile; it does not prescribe the resolution of every future organism profile.


**Status:** Repository summary reconciled to the approved developmental board on 2026-12-01. The live EvoSim2.0 tldraw board and its numbered canonical contracts remain the detailed scientific authority. This file is a concise orientation, not a substitute for those specifications.

## Central principle

Build a biologically credible artificial world in which living systems maintain themselves, reproduce, and evolve through material and energy processes. EvoSim supplies mechanisms and conditions; it does not script organisms, species, ecosystems, or evolutionary outcomes.

## Integrated biological architecture

The model has five interdependent, genome-governed foundations:

1. **Materials** — functional material identities, inventories, transfers and constituent accounting. The ten canonical internal functional resource types R1–R10 remain distinct from environmental compounds and phases.
2. **Reactions** — one shared, configurable Transformation Engine for all seven functional categories: acquisition/release; breakdown/conversion; energy transformation; synthesis; assembly/construction; information copying/inheritance/reproduction; turnover/recycling/repair.
3. **Structures** — integrated physical structures with configurable composition, organization, properties, condition and performance. The reference MVS specifies one selective membrane and one external support layer (**established for that profile only**); the general model permits ordered multilayer structures. Representing the membrane as one organizational boundary is **provisional**, not a universal physical-layer limit.
4. **Energy** — one organismal ATP reserve as the abstract intracellular energy currency. Environmental energy sources and gradients are distinct potential sources, not a second spendable currency. Capture, transfer, work and dissipation are explicit and accounted.
5. **Information** — one finite, heritable information system that configures capabilities across all five foundations and is associated with its material carrier (**established**). An opaque payload is the **established initial-MVS abstraction**; higher-resolution sequence-, component- or molecule-level representation in future profiles is outside current scope and requires a separate scientific decision. Decoded DNA/RNA sequence simulation is not a current requirement.

The genome configures biological capabilities and versioned transformation rules. Capabilities determine what an organism can attempt; the shared engine evaluates whether an operation is currently valid. No preferred pathway, substrate, product, equation, complexity level or evolutionary outcome is hard-coded. A valid mutation or transformation is not necessarily beneficial.

Boundary, catalysis, energy coupling, construction and maintenance are cross-cutting functions, not additional foundations or separate engines.

## World and environment

The world is finite and spatially structured as a three-dimensional stack of uniform-depth patches. Its horizontal basis is a configurable finite pointy-top axial-hex tessellation with six lateral edge-sharing neighbors per layer. Every individual patch has the same invariant depth h; local vertical extent is represented by the number of explicitly present patches stacked in each (q,r) column, so column heights may differ without varying patch geometry. Patch identity includes (q,r,k). Environmental materials retain their identities whether or not an organism can use them. Environmental energy sources/gradients, physical and chemical conditions, local material inventories, boundaries, and organism occupancy are represented explicitly.

Organisms may occupy multiple patches through an explicit spatial footprint. The finite hex topology, twelve distinct headings and adjacent-patch-only redistribution constraint are **established**. The initial single-cell MVS uses one patch depth; this is not a permanent one-layer ceiling. Cross-layer transport, movement, collision, boundary, water-depth and condition-dynamics algorithms remain **undecided** and must be separately approved. No automatic pooling, silent replenishment, hidden external input, edge wraparound or unaccounted matter/energy exchange is allowed. Local vertical extent is represented by stacked patch count, not independently variable per-patch depth. Connected-water equalization by water-surface elevation remains a high-level target, but its reconciliation to discrete layers is open. Closed, open and reservoir boundaries have explicit semantics. Environmental transformations use the same shared transformation/accounting framework, not a second reaction engine.

## State ownership and execution

Each organism owns its genome/information, configured capabilities, internal resource pools, ATP, structures, footprint/location and biological condition. World/Environment owns patches, environmental inventories and sources, conditions, boundaries, occupancy and environmental dynamics. The Transformation Engine evaluates proposed operations and returns validated changes; it does not own state. The Simulation Engine coordinates time, phase scheduling, conflict resolution and atomic cross-owner commits. Observation and visualization are read-only.

Identical initial conditions, pinned configuration/model/catalog versions, deterministic random inputs and engine version must reproduce identical execution. Checkpoints preserve complete committed state, active process/scheduler state, random-generator state, event history and ledgers. Unsupported or corrupt state is rejected rather than silently reinterpreted.

## Initial Minimum Viable Simulation

The MVS is a reference profile, not a universal biological limit: one genome-configured heterotrophic prokaryotic organism in a finite, spatially structured freshwater environment. The older 40 × 40 notation is retained only as a historical reference label. It does not yet establish a numeric total of 1,600 patches, a rectangular layout, or a world radius. The initial profile must use an explicit finite axial-hex patch set; its actual patch count/shape migration remains unresolved until approved. The initial profile uses the seven approved functional transformation categories. The initial profile has ten registered transformation definitions D1–D10, each mapped to a canonical versioned mvs.* definition. This is an initial-profile register, not a universal fixed transformation count; future profiles and evolutionary variants may add definitions.

Baseline viability, damage/repair, reproduction, optional growth, and conditional death/post-death fate are separate test scenarios. Viability does not require growth or reproduction. Inactivity alone is not death. Successful offspring establishment creates a new organism and lineage record; an attempt does not. Death does not automatically erase structures, transfer ATP, free physical space, or recycle material.

## Non-negotiable constraints

- Matter and material constituents are conserved across environmental pools, organism pools, structures, intermediates, outputs and residuals.
- All work and energy transfers have explicit sources, ATP consequences and accounting; ATP remains distinct from material inventories and joule-valued energy.
- Transformations require compatible inputs, capabilities, conditions and capacity; failed or deferred work has no committed effect.
- Inventories, machinery, transport, growth and reproduction are finite and causally constrained.
- Spatial access, movement, occupancy and environmental dynamics obey defined limits.
- Heritable variation and selection arise from modeled consequences, not scripted improvement.
- No artificial evolutionary goals, complexity rewards, required progression or fixed biological ceiling.
- Reproducibility, immutable provenance, observability and independent scientific validation are required; software tests alone do not establish biological validity.

## Governing specification

See the [EvoSim2.0 developmental board](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW) and the canonical contract index (Steps 7.1–7.11) for authoritative entity schemas, units, transformations, scheduling, persistence, validation, configuration, events, acceptance tests, algorithms and numerical calibration. This repository translates those approved decisions into versioned implementation contracts; it does not silently redefine them.


## Transformation hierarchy — EVO-TRANS-HIER-001 (ESTABLISHED 2026-12-03)

The approved organization has three levels:

1. **Fundamental transformations** — individual defined operations that change material location/form, energy state, information state, structural organization or another declared state.
2. **Composite transformations** — coordinated combinations/sequences of fundamental transformations with explicit dependencies, intermediates, conditions and complete accounting.
3. **Biological processes** — higher-level biological functions composed from fundamental and/or composite transformations and coordinated over time by ProcessDefinitions.

These levels describe organization, not separate execution systems. All transformation definitions use the one shared Transformation Engine and common transaction boundary. ProcessDefinitions orchestrate work; they are not atomic transformations or state owners. The seven functional transformation categories remain orthogonal classifications, not hierarchy levels. A biological process may invoke a fundamental transformation directly where appropriate. Do not require every fundamental operation to belong to a composite or every composite to belong to one process.

## Environmental organic matter provenance — EVO-MAT-002 (ESTABLISHED 2026-12-03)

Biological organic matter must originate from organisms within the modeled evolutionary tree. This excludes pre-existing external biomass, dead organisms, biological waste, biological detritus and biogenic organic deposits from an assumed external ecosystem. Abiotic organic compounds may be included only when scientifically justified and relevant; they must be explicitly distinguished from biological material and do not imply an external biological community. Biogenic material must have traceable lineage/organism or originating-transformation provenance. Provenance does not make biological material automatically accessible or usable; compatible acquisition/processing capabilities and valid transformations remain necessary.


## Uniform-depth stacked spatial layers — EVO-WORLD-002 (ESTABLISHED 2026-12-04)

Every patch has the same invariant depth h. Three-dimensional space is represented by explicitly present uniform-depth patches stacked vertically; patch identity includes axial coordinates (q,r) and layer index k. A vertical column may contain a different number of patches from another column, so local vertical extent is derived from stack count rather than a per-patch depth value. Each layer retains six lateral axial-hex neighbors; a patch directly above or below is a vertical neighbor only when explicitly present. The initial single-cell MVS uses one patch depth. This is not a permanent one-layer limit. Vertical adjacency does not authorize automatic transfer or pooling. Cross-layer movement, transport, diffusion, barriers, collision, boundaries, water-level behavior, persistence and dynamic layer changes require explicit contracts. Uniform depth is a world-geometry invariant, not a per-patch genome trait. See [EVO-WORLD-002](EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md).


## Approved project-direction amendment — BCC59 (2026-12-05)

The user approved the following governing direction, recorded in [BCC59](research/BALANCED-CLOSURE-CYCLE-59-APPROVED-PROJECT-DIRECTION-AND-PRE-EVOLUTION-ACCEPTANCE.md):

- Use generalized quantitative biology: evidence-backed mechanisms and coarse-grained equations, with explicit provenance/uncertainty; no unnecessary molecule-by-molecule simulation or invented values.
- The initial environment is finite and explicit. No spontaneous material, hidden inputs or implicit replenishment. Necessary feedstocks may be explicitly introduced in scientifically appropriate accessible forms.
- The T0 founder may receive a finite heterogeneous composite stock sufficient to bootstrap enabled essential processes, including unusable material for discrimination tests. It must not be inexhaustible or replace environmental acquisition. Exact recipe/quantities remain open.
- Acceptance must establish sustained essential-function maintenance, then successful reproduction and viable descendants under finite resources.
- Evolution follows, and is not required to prove, successful reproduction.

Preserve the existing milestone boundary: M1 proves a viable self-maintaining founder; M2 proves reproduction and viable offspring establishment; M3 covers evolutionary dynamics. The overall pre-evolution organism proof requires M1 and M2 acceptance. This amendment does not newly select mechanisms, source recipes, numerical values or reproductive strategy.


## Biological parameter ranges and emergent viability — EVO-BIO-002 (ESTABLISHED 2026-12-12)

Biological parameters are generally represented as physically constrained, configurable ranges rather than universal fixed values. Keep three questions distinct: physical/chemical admissibility, functional viability demonstrated by actual modeled operation, and environmental competitiveness among configurations that function. The latter two are context-dependent outcomes, not synonyms for physical validity.

A parameter interval is not a probability distribution. Do not infer uniform sampling or any other sampling law from interval endpoints. Preserve parameter dependencies and validate coupled configurations; independently valid values can form an impossible or unsupported combination. Record evidence class, source, profile applicability, assumptions and uncertainty. A concrete founder is one realized instance and must retain traceability to the broader configured range.

Goldilocks zones should normally emerge from process response and interactions among traits and environmental conditions, not be hard-coded as universal optima. This principle does not authorize preferred environmental operating ranges that conflict with the existing universal-physical-validity policy. It does not select numerical ranges or a sampling algorithm.

The detailed contract and implementation sequence are in [Biological Parameter Ranges, Viability and Environmental Fit](BIOLOGICAL-PARAMETER-RANGES-AND-VIABILITY.md).
