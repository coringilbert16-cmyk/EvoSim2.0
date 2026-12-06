# Windows local development and Control Center

**Status:** First usable local orchestration layer; not yet a packaged desktop application.  
**Scope:** Local repository sync, dependency setup, verification, Rust executable launch and GUI launch.  
**Simulation authority:** `crates/evosim-core`; this tooling does not change scientific behavior.

## First-time setup

1. Install Git for Windows.
2. Install Rust stable with [rustup](https://rustup.rs/). The installer should include the MSVC toolchain; install the Visual Studio Build Tools C++ workload if Rust reports a missing linker.
3. Install Node.js 22 LTS from [nodejs.org](https://nodejs.org/).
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
   .\evosim.ps1
   ```

8. Choose **1 — Setup dependencies**. This creates the repository-local Python virtual environment, installs the Python development extras and installs the GUI npm dependencies. Cargo resolves Rust dependencies when checks/builds are run.

## Daily use

Run ` .\\evosim.ps1 ` from the repository root.

| Menu action | What it does |
|---|---|
| Setup dependencies | Installs Python and GUI dependencies locally |
| Sync from GitHub | Fetches and fast-forward-pulls the selected branch |
| Full local verification | Rust fmt, Clippy, Rust tests, GUI typecheck/build, Python pytest |
| Run Rust simulation | Runs `cargo run -p evosim-core --bin evosim` |
| Launch GUI | Starts the Vite development server on loopback |
| Repository status | Shows branch, working-tree changes, latest commit and remotes |

The commands can also be run directly, for example `.\ev osim.ps1 verify` (without the space: `.\ev os im.ps1` is not a valid command; use `.\ev os im.ps1` only if renamed). The canonical form is:

```powershell
.\evosim.ps1 setup
.\evosim.ps1 sync
.\evosim.ps1 verify
.\evosim.ps1 sim
.\evosim.ps1 gui
.\evosim.ps1 status
```

## Safety behavior

- Sync refuses to run if the working tree has tracked or untracked changes.
- Sync refuses to switch branches automatically.
- Sync uses `git pull --ff-only`; it never resets, force-pulls, discards files or rewrites local commits.
- GitHub authentication is delegated to the user's normal Git credential manager/SSH setup. No token is stored in project files.
- Local run logs are written beneath `artifacts/local-runs/`; generated build/dependency folders remain local.
- GitHub Actions is not required for any local command.

If sync refuses because the working tree is dirty, inspect `git status` and commit or stash changes deliberately. If fast-forward fails, inspect the local and remote histories; do not use `reset --hard` as a shortcut.

## Current limitations — do not confuse launchability with simulation completeness

- The Rust executable is a foundation demonstration: it constructs a small demonstration world and advances the simulation clock by one tick. It does not yet run sustained M1 biological life.
- The React GUI currently uses a preview adapter and is not connected to the Rust engine. Launching the GUI does not launch a biological simulation.
- Python tests are run locally by this control script but are not currently included in the checked-in GitHub Actions workflow.
- This is a PowerShell command/menu interface, not yet a packaged Windows desktop GUI/installer. Tauri or another desktop shell should be added only after this orchestration contract is exercised locally.
- No Windows test execution is claimed until the user runs the commands on a Windows machine and returns the logs.

## Acceptance checklist

- [ ] Clone the repository on Windows.
- [ ] Complete dependency setup.
- [ ] Run repository status.
- [ ] Sync a clean branch successfully.
- [ ] Verify dirty-tree protection prevents sync.
- [ ] Run all local checks and retain the generated log.
- [ ] Launch the Rust executable.
- [ ] Launch and stop the GUI.
- [ ] Confirm no GitHub Actions run is needed.
- [ ] After the engine bridge is implemented, launch the actual engine through the same control surface.
