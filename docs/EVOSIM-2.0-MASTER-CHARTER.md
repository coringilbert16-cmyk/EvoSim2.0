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
