# BCC117 — General biological simulation foundation

**Date:** 2026-12-07  
**Status:** User-approved architectural requirement; implementation audit and enforcement in progress.

## Decision

M1 must implement a general biological simulation foundation. Prokaryotic biology is the first organism configuration, not the universal organism model. The initial M1 founder remains the approved monoderm, predominantly cytosolic heterotrophic reference organism. This decision does not expand M1's scientific acceptance scope to eukaryotes, colonies or multicellular life.

## Architectural separation

1. **Simulation kernel:** identity, versioning, state ownership, resource/energy accounting, transformations, atomic commits, scheduling/execution and spatial state. These contracts must not assume a particular cell architecture.
2. **Organism configuration:** genome/profile-bound architecture, structures, membranes, compartments, machinery, capabilities, transport and lifecycle definitions.
3. **Reference organism:** the concrete M1 monoderm configuration and its profile-specific requirements.
4. **Evolutionary extensions:** future configurations and transitions that can combine or alter the above without replacing the shared kernel.

## Future compatibility targets

The architecture must be capable of representing additional and nested membranes; membrane-bounded compartments and organelles; alternative genetic organization; cytoskeletal and intracellular transport machinery; organelle-specific inventories and processes; endosymbiosis and persistent symbiosis; cell colonies; multicellular individuals; differentiated cell types, tissues and organs; and plant-, fungal- and animal-like configurations.

These are compatibility targets, not claims of current implementation, promised automatic evolutionary outcomes, or M1 acceptance requirements. No fixed evolutionary sequence is imposed.

## Guardrails

- Do not encode one membrane, one PG sacculus, nucleoid organization, a fixed organelle set, one cell type or single-cell composition as universal kernel invariants.
- Keep the M1 envelope and metabolic choices in the M1 profile and its acceptance contract.
- Represent structures, compartments, boundaries, machinery and ownership explicitly and extensibly.
- Preserve shared material/constituent/energy conservation and atomic commit semantics across all organism configurations.
- Require explicit transport/transformation routes across compartment and membrane boundaries; never infer free movement or zero energetic cost.
- Model colonies and multicellular organisms as explicit organism/cell compositions with defined ownership, exchange and lifecycle contracts when those milestones are reached.
- Do not add speculative parameters or implement future eukaryotic biology prematurely to satisfy this architecture requirement.

## Immediate implementation task

Audit the existing organism, founder, profile, structure and capability contracts for assumptions that are accidentally universal rather than M1-profile-specific. Generalize shared-layer constraints only where necessary, preserve the M1 reference profile unchanged, and add regression tests proving the generalized contract. Track future biology as compatibility work rather than M1 viability deliverables.

## Acceptance evidence

This decision is documented and approved. It is not yet evidence that all future architectures are representable. Implementation closure requires a code-level audit, typed extensibility where missing, tests that separate profile-specific constraints from kernel invariants, and successful CI. M1 biological viability remains a separate integrated acceptance task.


## Implementation progress — first topology primitive

Added `CompartmentId` and an architecture-neutral `CompartmentTopology` in `crates/evosim-core/src/compartment.rs`, then attached optional validated topology to `OrganismStateAggregate` so it is retained as part of organism state. A compartment has an opaque ID, descriptive label, optional parent and optional explicit boundary structure. Nested compartments require a boundary; a root compartment may explicitly reference the cell's outer membrane. Topology validation rejects duplicate IDs, missing parents, self-parenting, cycles, missing boundary structures and unresolved organism structure state. Tests cover a membrane-bounded cytosol, a nested organelle-like compartment, organism-aggregate retention, missing boundary and parent-cycle rejection.

**Strict boundary:** this primitive represents topology only. It does not create per-compartment inventories, infer material movement, grant membrane permeability, model organelle energetics, or establish eukaryotic functionality. Those require separately evidenced ownership, transport, transformation and energy contracts. Existing M1 membrane/PG requirements remain in `M1BaselineRequirements`; they are not moved into the shared compartment model.

**Verification:** CI is running for the documentation and code commits; do not treat the primitive as verified until the workflow result is green.
