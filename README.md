# EvoSim2.0

An evolutionary simulator beginning from the necessary functions of single-cellular life, with emergent evolution capable of growing into a whole ecosystem.

## Project specification

Start with the [Documentation Guide](docs/README.md) for a map of the repository's scientific specifications, decision records, implementation contracts and research documents.

The live developmental specification and decision board is maintained in [tldraw — EvoSim2.0](https://www.tldraw.com/f/DZn8hRKOr8bCzbSmYsRoW?d=v-28739.-19869.8229.16130.page). The board is the scientific decision authority; this repository is the version-controlled decision register, implementation contracts and code. The artifacts are not automatically synchronized: the mandatory controlled process is defined in [docs/TRACEABILITY-AND-SYNCHRONIZATION.md](docs/TRACEABILITY-AND-SYNCHRONIZATION.md). Every scientific decision and implementation task must use stable decision IDs and cross-reference the board, register, checklist, code and tests. A change is not reconciled until every affected artifact is reviewed and updated.

## Development roadmap

The milestone plan and master checklist are maintained in [docs/DEVELOPMENT-ROADMAP.md](docs/DEVELOPMENT-ROADMAP.md). Each task must link to its governing decision ID, board card, repository contract, implementation and verification evidence. Completed tasks are marked only after implementation, verification and cross-reference reconciliation. The current active milestone is Step 0.1 — Executable software foundation.

## Project traceability

The tldraw board includes a dedicated **00 — Governance & Traceability** page that explains the project-wide chain and current reconciliation watchlist. The version-controlled protocol below defines the working rules.

Read [the traceability and synchronization protocol](docs/TRACEABILITY-AND-SYNCHRONIZATION.md) before changing scientific requirements, architecture contracts, implementation scope or acceptance criteria. The [Decision Status Register](docs/DECISION-STATUS-REGISTER.md) distinguishes established, provisional, undecided and superseded decisions. The [cross-artifact synchronization audit](docs/STEP-0.1-CROSS-ARTIFACT-AUDIT.md) tracks documentation/status/link consistency separately from Step 0.1 specification, implementation, test and CI completion. The [pull request template](.github/PULL_REQUEST_TEMPLATE.md) enforces the same cross-reference review for proposed changes.

## Software foundation

The implementation is organized as a Rust simulation engine, a TypeScript/React interactive GUI, and Python-based scientific analysis tools.

### Repository layout

- `crates/evosim-core/` — authoritative, UI-independent simulation kernel.
- `web/` — interactive GUI and typed simulation-client boundary.
- `analysis/` — independent scientific analysis and validation.
- `docs/` — documentation index, scientific specifications, decision records, implementation contracts and research.

### Getting started

**Windows local Control Center**

The Windows desktop application source is in [`control-center/`](control-center/README.md). After downloading and extracting this repository, double-click `START-CONTROL-CENTER.bat`. It checks for Git and Node.js LTS, offers to install missing tools through Windows Package Manager, installs its own dependencies, and opens the Control Center. The app then clones the working Git copy into Documents. A standalone installer is optional follow-up work.

For a guided local workflow to set up dependencies, safely sync from GitHub, run Rust/GUI/Python checks, launch the current Rust executable, and start the GUI, see [Windows Local Development](docs/LOCAL-DEVELOPMENT-WINDOWS.md). From the repository root, run `powershell -ExecutionPolicy Bypass -File .\evosim.ps1` or `./evosim.ps1` in PowerShell. The desktop application source is present. After downloading the repository on Windows, double-click `START-CONTROL-CENTER.bat` to bootstrap and open it; the launcher can offer to install Git and Node.js LTS through Windows Package Manager. A polished standalone installer is optional follow-up work, not a prerequisite for trying the app.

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

Step 0.1 establishes the repository/toolchain foundation and executable primitives: typed persistent identifiers and SI quantities; versioned material identity and inventory entries; a finite axial-hex world with six edge-neighbors; twelve distinct organism headings; independent Cartesian position and explicit patch footprints with occupancy/path-sample validation; and typed, versioned environment configuration/run identity with provenance. These are foundation contracts, not a complete simulation. Full material/energy ledgers, environmental redistribution, physical movement execution, biological transformations and organism state, reproduction, and evolutionary processes are not implemented yet.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the software boundaries and design constraints.
