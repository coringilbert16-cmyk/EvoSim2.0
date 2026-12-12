# Windows local development and Control Center

**Status:** PowerShell orchestration layer and one-click Windows bootstrap are committed; first real Windows acceptance run remains pending. Standalone installer packaging is optional.  
**Scope:** Local repository sync, dependency setup, verification, Rust executable launch and GUI launch.  
**Simulation authority:** `crates/evosim-core`; this tooling does not change scientific behavior.

## Preferred user workflow

**Simple first use:** download the repository ZIP from GitHub and extract it. Double-click `START-CONTROL-CENTER.bat`. The launcher checks for Git and Node.js LTS, offers to install either through Windows Package Manager if available, installs the Control Center dependencies, and opens the desktop app. On first launch, select **Clone project once**; this creates the working Git copy in `Documents/EvoSim2.0`. From then on, use the desktop app. Rust and Python are required for the engine and analysis checks; the app shows whether they are present. A standalone installer is a convenience improvement, not a blocker for initial use.

For maintainers building a standalone installer, see [the Control Center build guide](../control-center/README.md).

## First-time setup (manual fallback / developer workflow)

1. Install Git for Windows.
2. Install Rust stable with [rustup](https://rustup.rs/). The installer should include the MSVC toolchain; install the Visual Studio Build Tools C++ workload if Rust reports a missing linker.
3. Install Node.js 24 LTS from [nodejs.org](https://nodejs.org/).
4. Install Python 3.11 or newer from [python.org](https://www.python.org/downloads/).
5. Clone the repository once and enter its directory:

   ```powershell
   git clone https://github.com/coringilbert16-cmyk/EvoSim2.0.git
   cd EvoSim2.0
   git switch implementation/step-0-foundation
   ```

6. If Windows blocks the script because of the current PowerShell execution policy, run this for the current terminal only:

   ```powershell
   Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
   ```

7. Start the control menu:

   ```powershell
   .\\evosim.ps1
   ```

8. Choose **1 — Setup dependencies**. This creates the repository-local Python virtual environment, installs the Python development extras and installs the GUI npm dependencies. Cargo resolves Rust dependencies when checks/builds are run.

## Daily use

Run `.\\evosim.ps1` from the repository root.

| Menu action | What it does |
|---|---|
| Setup dependencies | Installs Python and GUI dependencies locally |
| Sync from GitHub | Preserves tracked and untracked local edits in a temporary Git stash, fetches and fast-forward-pulls the selected branch, then restores the edits |
| Full local verification | Rust fmt, Clippy, Rust tests, GUI typecheck/build, Python pytest |
| Run Rust simulation | Runs `cargo run -p evosim-core --bin evosim` |
| Launch GUI | Starts the Vite development server on loopback |
| Repository status | Shows branch, working-tree changes, latest commit and remotes |

The commands can also be run directly from the repository root:

```powershell
.\\evosim.ps1 setup
.\\evosim.ps1 sync
.\\evosim.ps1 verify
.\\evosim.ps1 sim
.\\evosim.ps1 gui
.\\evosim.ps1 status
```

## Safety behavior

- Sync requires the expected project branch and official origin; it does not switch branches automatically.
- If tracked or untracked local edits exist, sync attempts to preserve them in a Git stash before updating, then restores them afterward. It does not discard edits.
- Sync uses `git pull --ff-only`; it never resets, force-pulls, discards files or rewrites local commits.
- If the update or restoration cannot complete safely, inspect the error and Git status. A failed restoration leaves the preservation stash available for recovery; do not delete it until the local edits are restored.
- GitHub authentication is delegated to the user's normal Git credential manager/SSH setup. No token is stored in project files.
- Local run logs are written beneath `artifacts/local-runs/`; generated build/dependency folders remain local.
- GitHub Actions is not required for any local command.

If fast-forward fails, inspect the local and remote histories; do not use `reset --hard` as a shortcut.

## Current limitations — do not confuse launchability with simulation completeness

- The Rust executable is a foundation demonstration: it constructs a small demonstration world and advances the simulation clock by one tick. It does not yet run sustained M1 biological life.
- The React GUI currently uses a preview adapter and is not connected to the Rust engine. Launching the GUI does not launch a biological simulation.
- Python tests are run locally by this control script but are not currently included in the checked-in GitHub Actions workflow.
- The Electron Windows Control Center source and `START-CONTROL-CENTER.bat` bootstrap are present. The bootstrap itself has not yet been exercised on a real Windows machine.
- The Control Center's JavaScript source has passed syntax parsing in the available V8 environment, but this is not a supported Node 24 test, Electron runtime test, Windows build, or clean-install acceptance result.

## Acceptance checklist

- [ ] Download/extract the repository ZIP on Windows and launch `START-CONTROL-CENTER.bat`.
- [ ] Complete the first clone into Documents from the app.
- [ ] Complete dependency setup.
- [ ] Run repository status.
- [ ] Sync a clean branch successfully.
- [ ] Verify sync preserves and restores tracked and untracked local edits.
- [ ] Run all local checks and retain the generated log.
- [ ] Launch the Rust executable.
- [ ] Launch and stop the GUI.
- [ ] Confirm no GitHub Actions run is needed.
- [ ] After the engine bridge is implemented, launch the actual engine through the same control surface.
