# EvoSim2.0 software architecture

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
