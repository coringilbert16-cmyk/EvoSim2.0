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


## Approved Simulation-Resolution Rule — AUD-127–131

Research may use molecular, enzymatic and pathway-level detail when needed to establish biological plausibility. The simulation must represent only the least detailed functional, material, energetic and spatial state sufficient to preserve consequential behavior and evolutionary flexibility. Supporting research detail is not automatically runtime state.

Default representation is aggregate and typed: functional machinery and consequential capacity/activity/condition; aggregate material pools and intermediates; aggregate membrane and peptidoglycan structures; and only the minimum carrier/lifecycle states needed for ownership, compatibility, conservation and recycling. Do not instantiate individual molecules, enzymes, polymer repeats, molecular coordinates or every biochemical intermediate by default.

Coarse-graining never relaxes chemical compatibility, constituent and matter conservation, energy accounting, finite resources, explicit inputs/outputs/coproducts, dependencies, ownership, atomic transaction effects or viable evolutionary transitions. Unknown required effects remain unresolved, not zero. Refine only when a concrete modeled outcome cannot be represented adequately; justify the minimum added state, accounting/dependency impact, computational cost and discriminating validation.

For M1 peptidoglycan, AUD-126's approved Lactococcus lactis-like reference chemotype remains a chemical/structural descriptor, not a molecule-level pathway mandate. AUD-129's carrier representation is simplified to aggregate reusable carrier-equivalent quantities in the minimum accounting states needed to distinguish available, engaged and recovery/recycling states. Named lipid intermediates and detailed enzyme/reaction sequences remain research evidence unless a concrete simulation outcome requires them.

For membrane lipid synthesis, named FASII enzymes and candidate phospholipid-synthesis components remain research references. The simulation-facing contract is a functional lipid-production/renewal capability with compatible aggregate inputs, outputs and coproducts, energy/redox requirements, machinery capability and lifecycle effects. No exact route, enzyme inventory, stoichiometry, coefficient or viability claim is established by this resolution decision.

AUD-127 and AUD-128 remain governing approved rules; AUD-126 remains approved as the PG reference chemotype; AUD-129 remains approved with the aggregate carrier-state simplification recorded here. This refinement does not reopen or replace those scientific decisions. Documentation reconciliation: the current GitHub repository contains the Master Charter and Step 0.1 record, but no Decision Status Register or Transformation Matrix Register file at the previously referenced paths; do not claim those files were updated. Their authoritative board status is reconciled by the corresponding AUD-131 board record pending repository restoration or canonical-path confirmation.


## Approved minimum expression and functional-machinery abstraction — 2026-12-04

The initial MVS uses the existing aggregate Information-system expression and regulation process with an opaque, finite, organism-owned heritable information state (R10). Expression guides configurable system characteristics; it does not directly create functioning capabilities.

The functional realizer is the actual functioning machinery represented by accounted R3 material and/or owned assembled structures, with condition, capacity, composition/ownership, damage and loss state. Do not create a second, duplicated expression-machine inventory or a free-standing capability flag. This preserves the existing Information, Materials and Structures ownership boundaries.

The candidate supply chain is D4 acquisition of finite environmental source material, D5 processing into compatible usable pools, D6 synthesis of R3 from R2 plus any defined co-inputs, and D7 assembly/renewal of functioning machinery structures. D8 coordinates maintenance requests and delegates material/energy work to ordinary operations; it is not a source of materials, ATP or restored condition.

R9 remains the information-material precursor category used for maintaining/copying R10 through the relevant information-copying operations (Category 6). R9 is not a universal input to every expression event or to general R3 machinery production. ATP remains a separate energy currency, not a material resource type.

T0 may seed the minimum functioning information state and machinery needed to begin ordinary operation. This initialization does not establish self-maintenance: post-T0 maintenance and replacement must use ordinary transactions and finite resources. If a realizer is lost, dependent functions become unavailable unless another functioning realizer supports them; no automatic regeneration is permitted.

This abstraction is approved. The following remain open and must not be inferred: minimum functional machinery partition; D4/D5 source and precursor mappings; complete D6/D7 target composition, co-inputs, coproducts and material/constituent balances; ATP costs and energy coupling; competition with membrane and PG renewal; failure behavior; executable ledgers, implementation and tests. No molecular sequence, nucleotide, ribosome, individual enzyme/protein inventory or molecular kinetics is required unless a demonstrated modeled behavior cannot be represented at this resolution.


## Shared M1 operation runtime/state interface — BCC21 — 2026-12-04

BCC21 specifies the minimum shared contract connecting M1 operation definitions to executable state: one authoritative state basis; explicit world, organism and operation/history ownership; immutable OperationRequest semantics; read-only evaluation/preparation; complete typed effect plans; stale-state and precondition revalidation; atomic commit-or-no-commit; and AUD-087–AUD-089 outcome, identity and history semantics. D8–D10 remain process coordinators, not ledger owners. ATP is distinct from physical world/structural energy. The contract is one reusable coordinator, not a new transformation category or subsystem-specific ledger.

The implementation audit found that the Rust simulation's environmental tick is active, but biological holders are deliberately detached during each production tick and restored afterward. Existing physical-energy settlement, physical-material storage and local reaction rollback are reusable foundations, not proof of the M1 aggregate ATP/material ledgers or generic AUD-089 operation coordinator. The exact tick ordering and scheduling policy remain open. See `docs/research/BALANCED-CLOSURE-CYCLE-21-SHARED-OPERATION-RUNTIME-STATE-INTERFACE.md`. No code implementation, executed acceptance tests or M1 viability is claimed.


## M1 state-to-implementation mapping — BCC22 — 2026-12-04

BCC22 maps all nine M1 workstreams to the inspected default branch of `EvoSim-` at `182028dfbca430494ab0eff0c772b63856fd52bb`. It distinguishes reusable legacy geometry, chemistry, physical-material and energy-settlement infrastructure from missing M1 aggregate material/ATP state, opaque R10 state, aggregate membrane/PG/machinery state, generic AUD-089 coordinator and active biological tick execution. The inspected source's environmental simulation remains active while biological holders are deliberately detached during the production tick.

A traceability mismatch remains: the BCC1 board card reports `PatchPhaseVolumes` and source verification, but the inspected default-branch tree contains no `PatchPhaseVolumes` symbol; the cited CI identifiers could not be resolved as workflow-run IDs in that repository. The exact earlier source branch/commit must be reconciled before treating that claim as current-main evidence. See BCC22. No M1 implementation or viability is claimed.


## Source-baseline correction — BCC21/BCC22 — 2026-12-04

The M1 implementation authority is `EvoSim2.0` branch `implementation/step-0-foundation`, not the separate legacy `EvoSim-` repository. The active M1 branch contains the Rust core, `PatchPhaseVolumes`, typed identities and the Step 0.1 implementation contracts. Its `SimulationState::step()` advances the clock only; no environmental or biological processes execute. Patch phase-volume initialization/capacity validation exists, but dynamic post-initialization effects and atomic transaction integration do not. The prior BCC22 statement that the M1 source lacked `PatchPhaseVolumes` is superseded. See corrected BCC21/BCC22 records.

GitHub comparison shows main and the active implementation branch have diverged; main contains 33 documentation-only commits not yet in the implementation branch, including BCC7–BCC20 and the December 4 generalization/EVO-WORLD-002 updates. The implementation branch contains the Rust core and its own Step 0.1/decision/matrix/roadmap artifacts. Synchronize through a reviewable documentation PR; do not merge the divergent histories wholesale.
