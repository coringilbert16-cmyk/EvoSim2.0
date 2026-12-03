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

The world is finite and spatially structured, with a configurable finite two-dimensional hexagonal patch tessellation, local patch state and six edge-sharing axial neighbor relationships. Environmental materials retain their identities whether or not an organism can use them. Environmental energy sources/gradients, physical and chemical conditions, local material inventories, boundaries, and organism occupancy are represented explicitly.

Organisms may occupy multiple patches through an explicit spatial footprint. The finite hex topology, twelve distinct headings and adjacent-patch-only redistribution constraint are **established**. Actual transport equations, movement mechanics and condition-dynamics algorithms remain **undecided** and must be separately approved. No automatic pooling, silent replenishment, hidden external input, edge wraparound or unaccounted matter/energy exchange is allowed. Closed, open and reservoir boundaries have explicit semantics. Environmental transformations use the same shared transformation/accounting framework, not a second reaction engine.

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

Environmental organic matter is admitted to the modeled inventory only when it originates from the modeled evolutionary tree. Organic matter without traceable provenance from that tree is excluded; it is not a generic background nutrient or feedstock. Initial candidates such as glucose, complex dissolved organic matter, particulate organic matter, humic matter and detritus require an explicit provenance source before inclusion. If provenance is absent or cannot be established, keep the material excluded pending a decision. Lineage-derived material is not automatically accessible or usable: compatible acquisition/processing capabilities and valid transformations remain necessary. Non-organic environmental materials remain governed by the open environmental-material catalogue.
