# EvoSim 2.0 Master Charter

## Central Principle

Build a biologically credible artificial world in which living systems maintain themselves, reproduce, and evolve through material and energy processes.

EvoSim provides the mechanisms and conditions for this to happen. It does not script organisms, species, ecosystems, or evolutionary outcomes.

## Purpose and Long-Term Scope

The world may contain individual cells, competing populations, heredity, mutation, natural selection, adaptation, organism–environment interactions, material cycling, ecosystems, new forms of life, and increasing biological complexity.

Model enough physical and chemical reality to support credible behavior. Do not attempt to simulate the entire universe or every chemical interaction.

## Core Requirement: Generative Configuration Space

Represent a broad, extensible space of plausible cellular configurations—not one prescribed cell, membrane, metabolism, genome, or reproductive architecture.

For every necessary capability, define:

1. **Function:** What must be accomplished, independent of implementation.
2. **Mechanisms:** Useful biological alternatives, including compatible combinations.
3. **Properties:** Configurable variables, ranges, trade-offs, and physical or chemical limits.
4. **Evolution:** How mechanisms, components, regulation, and properties can be inherited, modified, gained, lost, or reorganized.

## Simplicity and Abstraction Rule

Find the smallest coherent set of general mechanisms that reproduces the important functions and behaviors.

- Prefer one unified mechanism with dynamic properties over many specialized implementations.
- Accept incomplete coverage when omitted cases are rare, peripheral, or do not change modeled behavior.
- Add a distinct mechanism only when the general model cannot represent an important capability or would become misleading.
- Do not add special cases merely to increase coverage. Document the limitation instead.
- Choose abstractions for their explanatory and simulation value, not their catalog size. Keep them extensible.
- Do not redesign or duplicate chemistry. Chemistry is the shared foundation for materials, reactions, constraints, and energy accounting.

“Every possible” means the plausible configuration space expressible by the chosen mechanisms, not exhaustive enumeration. Do not impose an arbitrary biological ceiling.

## Reference Biology

Use *E. coli* as the initial reference for discovering functions, dependencies, mechanisms, properties, ranges, and validation tests.

An *E. coli*-informed cell is a benchmark configuration—not the blueprint, default architecture, only supported organism, or limit of the simulation.

Compare other bacteria, archaea, and broader biological systems to identify alternatives. Clearly distinguish established biology, model assumptions, and implementation choices.

## Capability Map

The following are functional domains, not six fixed modules:

1. **Boundary integrity, compartmentalization, and selective exchange**
2. **Metabolism and energy transformation**
3. **Biosynthesis of building blocks and cellular components**
4. **Heritable information, gene expression, protein production, and machinery renewal**
5. **Regulation, environmental response, homeostasis, and maintenance**
6. **Growth, genome replication, reproduction, and division**

Material inventory, transport, energy accounting, spatial conditions, and evolutionary processes support multiple capability domains. They are shared foundations and cross-cutting processes, not necessarily separate modules.

## Non-Negotiable Scientific Constraints

1. **Matter conservation:** Matter never appears or disappears.
2. **Energy accounting:** Work requires an energy source and has a cost; energy is never free.
3. **Biochemical causality:** Reactions require substrates and catalysts; products cannot be created arbitrarily.
4. **Finite resources:** Uptake, synthesis, growth, and reproduction are limited by available matter and energy.
5. **Functional specificity:** Distinct pools and machinery retain their distinct roles.
6. **Physical constraints:** Transport, diffusion, rates, and spatial interactions obey defined limits.
7. **Heritable causality:** Evolution arises from inherited variation, not scripted improvement.
8. **Reproducibility:** Identical initial conditions and random seeds produce repeatable runs.

Abstractions must preserve these constraints at the level relevant to the biological behavior being modeled.

## Spatial World Geometry — EVO-WORLD-002

The world is built from finite axial-hex patch layers. Every patch has the same uniform, invariant physical depth; depth is shared world geometry, never an independently variable per-patch property. Three-dimensional space is represented by stacking these two-dimensional axial-hex layers. Each layer retains six lateral edge-sharing neighbors; explicitly present patches at the same axial coordinates in immediately adjacent layers are vertical neighbors.

The initial single-cell ecosystem uses one patch depth in each configured horizontal column. One patch's uniform depth is sufficient for the initial environment; column stack counts may vary in later profiles. The world model must not impose a permanent one-layer ceiling, but this does not imply that organisms can directly create layers or that layer count is genome-controlled. Additional layers require explicit world configuration or a separately justified and specified world-changing mechanism.

Patch identity distinguishes axial coordinates and layer index. Patch volume is derived from shared planar hex geometry and the uniform depth. Cross-layer movement, transport, diffusion, collision, barriers, occupancy and boundary behavior require explicit physically valid contracts; adjacency never implies automatic pooling or unaccounted transfer. Uniform depth, conservation, reproducibility and single authoritative state ownership remain mandatory.

Numerical depth, inter-layer laws/rates, layer-footprint rules, dynamic layer creation/removal, persistence migration and computational scaling remain open. See `docs/EVO-WORLD-002-UNIFORM-PATCH-DEPTH-STACKED-LAYERS.md`.

## Project Boundaries

- No artificial evolutionary goals or arbitrary scoring of complexity, intelligence, or efficiency.
- No predetermined paths or required progression from simple to complex.
- No free resources or silent replenishment of cellular machinery.
- No biological shortcuts: growth and reproduction require causal processes.
- No unnecessary attempt to simulate the entire universe.
- No fixed biological ceiling, while also avoiding implementation of every known exception.
