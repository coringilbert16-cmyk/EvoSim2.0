# EvoSim2.0

An evolutionary simulator beginning from the necessary functions of single-cellular life, with emergent evolution capable of growing into a whole ecosystem.

## Project specification

The live developmental specification and decision board is maintained in [tldraw — EvoSim2.0](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v-28739.-19869.8229.16130.page). The board is the working visual specification; this repository is the version-controlled implementation. Approved decisions should be translated into concise, traceable implementation contracts here. The board and repository are linked references, not an automatic bidirectional sync.

## Development roadmap

The milestone plan and live master checklist are maintained in [docs/DEVELOPMENT-ROADMAP.md](docs/DEVELOPMENT-ROADMAP.md). Completed tasks are marked there only after implementation and verification. The current active milestone is Step 0.1 — Executable software foundation.

## Software foundation

The implementation is organized as a Rust simulation engine, a TypeScript/React interactive GUI, and Python-based scientific analysis tools.

### Repository layout

- `crates/evosim-core/` — authoritative, UI-independent simulation kernel.
- `web/` — interactive GUI and typed simulation-client boundary.
- `analysis/` — independent scientific analysis and validation.
- `docs/` — architecture and implementation contracts.

### Getting started

**Rust engine**

```sh
cargo test --workspace
cargo run -p evosim-core
```

**GUI**

```sh
cd web
npm install
npm run dev
```

The GUI currently uses a clearly labeled preview adapter for interface development. It is not a biological simulation and is not authoritative. The Rust engine is the sole source of simulation behavior.

**Python analysis tools**

```sh
python -m venv .venv
. .venv/bin/activate
pip install -e ".[dev]"
```

## Current implementation status

Step 0 establishes the repository structure, Rust engine skeleton, GUI foundation, typed client boundary, Python analysis workspace, architecture notes, and CI checks. Biological transformations, material accounting, organism state, and evolutionary processes are not implemented yet.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the software boundaries and design constraints.
