# EvoSim2.0 software architecture

> **Traceability:** This architecture is governed by [EVO-SW-001, EVO-ARCH-001, EVO-TRANS-001, EVO-EVOL-001, EVO-ENV-001, EVO-STRUCT-001 and EVO-INFO-001](DECISION-STATUS-REGISTER.md). The [Traceability and Synchronization Protocol](TRACEABILITY-AND-SYNCHRONIZATION.md) defines how board decisions, checklist tasks, implementation and tests remain aligned.


> **Decision status:** See [Decision Status Register](DECISION-STATUS-REGISTER.md). This document distinguishes **ESTABLISHED** requirements, **PROVISIONAL** implementation abstractions and **UNDECIDED** scientific mechanisms. Implementation status is not scientific approval.

**Architecture status:** Rust-core authority, single ownership of mutable state, read-only evaluation, atomic commit, and the shared Transformation Engine/Simulation Engine separation are established architectural requirements. Detailed domain algorithms remain open until separately specified.


## Authority boundaries

- `crates/evosim-core` is the sole authoritative simulation engine.
- `web/` is a presentation and interaction client. It must not implement biological rules.
- `analysis/` contains independent scientific analysis, validation, and experiment tooling.
- Versioned schemas and configuration files are the contracts between components.

## Engine design direction

The engine will be organized around explicit domain boundaries as the model matures:

1. Simulation lifecycle, deterministic scheduling, and event recording.
2. World and environmental material inventories.
3. Organism state, internal resource pools, structures, machinery, and information state.
4. Transformation definitions and execution through a shared engine.
5. Material and energy accounting with invariant checks.
6. Viability, maintenance, growth, reproduction, inheritance, and evolutionary variation.

These are boundaries for responsibility, not a requirement to create one crate per concept. Keep abstractions cohesive and avoid premature fragmentation.

## Determinism and reproducibility

A run is identified by its configuration, engine version, schema version, and random seed. Randomness must be owned by the engine and passed explicitly; do not use ambient global randomness. Scheduling and event ordering must be documented and stable.

## GUI contract

The GUI communicates through a typed `SimulationClient` interface. The current preview adapter exists only to develop layout and interaction while the engine bridge is built. It is explicitly non-authoritative and contains no biological logic.

The intended production bridge is Rust compiled to WebAssembly, with a versioned, typed boundary. Headless engine execution must remain possible without the GUI.

## Persistence

Snapshots must carry schema and engine versions. Restore must reject unsupported schemas rather than silently reinterpret state. Event logs and checkpoint format will be specified before long-running evolutionary runs are relied upon.

## Scientific constraints

All implemented processes must preserve the project's approved principles: finite inventories, explicit material transfers, explicit ATP accounting, causal transformations, mutable evolutionary rules without prescribed benefit, and reproducible runs. A successful build is not evidence of biological validity.

## Environment creation and control

Environment setup is a first-class GUI capability and a separate domain from organism setup. The intended workflow must let users create an environment, configure it, save it as a reusable scenario, duplicate or modify it, and select it when starting a run. Users should also be able to inspect the active environment during a run.

The environment editor should grow to expose the model's approved environmental variables, including:
- finite starting inventories and spatial distributions of environmental materials;
- relevant physical and chemical conditions, with explicit units and valid ranges;
- spatial structure, boundaries, and any environmental exchange or transport rules supported by the model;
- initial conditions and any permitted time-dependent environmental inputs or interventions.

This is a capability target, not a decision to introduce unsupported environmental mechanics. The exact fields, units, ranges, and spatial features must come from the scientific model specification and its calibration, not arbitrary GUI defaults.

The GUI submits a versioned environment configuration to the Rust engine. The engine validates and owns the authoritative environment state and all subsequent changes. The GUI must not silently replenish inventories, create energy, or apply biological/environmental rules itself. Any permitted intervention during a run must be an explicit engine operation recorded in the run's event history so that experiments remain reproducible.

Environment configurations and run snapshots must preserve enough information to reproduce a run, including schema/engine versions and the relevant initial conditions. Validation must reject invalid or unsupported configurations clearly rather than silently altering them.


## Board reconciliation — authoritative implementation boundaries (2026-12-01)

The approved board's integrated architecture and canonical contracts refine the high-level boundaries above:

- **Five foundations:** Materials, Reactions, Structures, Energy and Information are interdependent, genome-governed biological foundations. Seven reaction categories share one Transformation Engine; boundary, catalysis, energy coupling, construction and maintenance are cross-cutting functions, not extra engines/foundations.
- **State ownership:** Organisms own genome/information, configured capabilities, internal R1–R10 pools, ATP, structures/condition, footprint/location and biological condition. World/Environment owns grid/patch state, environmental material inventories and energy sources, local conditions, boundaries, occupancy validation and environmental dynamics. Neither state domain is moved into the Transformation Engine.
- **Two distinct engines:** The shared Transformation Engine evaluates organism-initiated and approved abiotic environmental operations, returning proposed validated changes. The Simulation Engine owns time, phase scheduling, consistent-snapshot evaluation coordination, explicit conflict resolution and atomic cross-owner commits. It does not own organism/world state or implement their biological/environmental mechanisms.
- **Environmental energy:** Source-dependent environmental energy potential and gradients are distinct from material inventories and the single organismal ATP reserve. Chemical energy remains associated with accounted substrates; external energy enters only through explicit source/boundary configuration. Capture and dissipation are accounted. Do not add an environmental ATP-like currency.
- **Spatial requirements:** The world is a finite three-dimensional stack of uniform-depth axial-hex patches. Every patch shares invariant depth h; patch identity is (q,r,k), and local vertical extent is represented by explicit stack count per horizontal column. Six lateral neighbors remain within each layer; explicitly present patches directly above/below are vertical neighbors. Organisms have twelve distinct travel headings at 30-degree intervals; these are not the six lateral patch-neighbor directions. Cross-layer movement and 3D footprint rules remain open. Organisms own multi-patch footprints and movement capabilities; Environment validates full-path/destination occupancy, boundaries and barriers. Local acquisition/release/capture is restricted to accessible patches; no automatic pooling. Movement is required in the first working simulation, but is not a separate foundation/category.
- **Structures:** Initial MVS uses one selective membrane plus one external support layer. The general Structures foundation permits an ordered multilayer envelope; transport behavior remains in Reactions Category 1.
- **Environmental processes:** Local material redistribution, source-dependent energy distribution/gradients, condition dynamics and replenishment are explicit and causal. Redistribution preserves identity and quantity. Closed/open/reservoir boundary semantics are distinct; no wraparound. Represented water availability, pH, salinity, temperature and pressure must be consistent with their modeled quantities/processes. The semantic basis and representation/derivation rules for water availability and salinity remain UNDECIDED; do not infer that either must be independently stored or derived.
- **Execution contract:** Phase sequence is environmental dynamics; organism assessment; action/movement requests; evaluation against a consistent snapshot; conflict resolution; atomic state-owner commit; applicable population/lifecycle processes. Processes have distinct triggers/rates and need not run each cycle. Evaluation is read-only; failure/deferment has no state effect.
- **Lifecycle/population:** Baseline viability, damage/repair, reproduction, optional growth and conditional death/post-death fate are separate acceptance scenarios. Offspring identity and lineage arise only on successful establishment. Death ends living occupancy but does not automatically remove structures, free physical space, transfer ATP or recycle matter.
- **Canonical contracts:** Stable typed identifiers, SI quantities, versioned schemas/configuration/model/catalogs, process/request/evaluation/transaction records, append-only causal events, ledgers and verified checkpoints are required. Checkpoints include active process/scheduler, clock, RNG state, event and ledger positions. Observation/visualization is read-only and must not affect outcomes.

The detailed contract pages remain authoritative for exact fields, algorithms, event payloads, acceptance tests and numerical values. This addendum records architecture traceability, not implementation completion.


## Spatial architecture amendment — EVO-WORLD-002 (2026-12-04)

Uniform patch depth is a world-geometry invariant. Three-dimensional space is built by vertically stacking uniform-depth patches, with patch identity (q,r,k) and potentially different stack counts by horizontal column. The prior continuous nonuniform per-patch bathymetric depth representation is superseded. Cross-layer movement/transport, water-level equalization in discrete columns, barriers/boundaries, persistence and computational strategy require explicit contracts before implementation. The initial single-cell MVS uses one patch depth. See the Decision Status Register and EVO-WORLD-002 decision record.


## Adaptive-resolution architecture direction — 2026-12-08

EvoSim2.0 uses adaptive, mixed-resolution biological representation. Resolution is contextual to a run, state or process; it is not a permanent property of an organism type. A simulation may mix aggregate pools, functional sub-pools, identified materials and selected detailed species, including different resolutions among cells.

Absolute dimensioned quantity remains the conserved accounting basis. Optional composition fractions, concentration/activity, functional availability, capacity and uncertainty/information-loss metadata are distinct and must not be conflated. Fractions never replace absolute quantity. Unknown composition must not be split into invented chemical identities.

R1–R10 remain universal functional accounting categories, not fixed chemical species. A transformation may operate on an aggregate only when its behavior and conservation constraints are valid at that resolution. If a hidden distinction matters, require evidence-backed refinement or fail closed without state change. Refinement/coarsening must conserve represented constituents and remain inside the existing read-only evaluation and atomic commit boundary.

Implementation is staged: establish the resolution contract and conservative refinement/coarsening; validate transformation compatibility; integrate R1–R10 and migrate D1–D8 incrementally; stress-test mixed-resolution Glm chemistry; then benchmark hundreds/thousands of cells. Pause expansion of detailed biochemical inventories until the abstraction boundary is proven. This is not a wholesale M1 rewrite and does not relax the general-biology requirement or the prokaryotic-first configuration boundary.

The durable contract and acceptance checklist are in [Adaptive-Resolution Foundation Plan](ADAPTIVE-RESOLUTION-FOUNDATION-PLAN.md). This is an approved engineering direction, not a claim that adaptive resolution is implemented or biologically validated.
