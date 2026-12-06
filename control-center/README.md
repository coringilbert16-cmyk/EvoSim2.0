# EvoSim2.0 Control Center

Windows desktop application for local project setup, GitHub synchronization, verification, simulation launch and GUI launch.

## Build the installer (optional maintainer task)

Requirements: Windows 10/11, Git for Windows, Node.js 24 LTS, npm. Open PowerShell in this directory:

```powershell
npm install
npm run dist:win
```

The installer is written to `release/`. The application installs per-user and stores the working repository in the user's Documents folder as `EvoSim2.0`.

## Easiest first launch

For normal use, download and extract the repository ZIP, then double-click `START-CONTROL-CENTER.bat` in the extracted folder. The launcher checks for Git and Node.js LTS and offers to install missing tools through Windows Package Manager. It then runs `npm install` for the desktop app and opens it. On first launch, select **Clone project once**. The app creates the real Git working copy in Documents. After that, use the desktop controls for dependency setup, sync, verification, the Rust executable and GUI preview.

The app checks local prerequisites in its System readiness panel. It requires Git for Windows to clone, PowerShell to run tasks, Rust stable/MSVC for the engine, Node.js 24 LTS for the GUI, and Python 3.11+ for analysis tests. The dependency action creates a repository-local Python environment and installs Python development extras and GUI dependencies. Rust dependencies are fetched by Cargo during verification/build.

## Safety and boundaries

- The application clones only `implementation/step-0-foundation`.
- The Control Center's **Update from GitHub** action checks the expected repository remote and branch, automatically preserves tracked and untracked local edits in a Git stash, fetches and fast-forwards only, then restores the edits. It does not depend on the version of `evosim.ps1` already present in Documents. It never resets or force-updates the branch. If restoration conflicts, Git retains the stash for recovery.
- Git credentials remain in Git Credential Manager/SSH; no token is embedded or stored by this application.
- Tests and simulation execute locally. GitHub Actions is not needed.
- Logs and task output are local; use **Open logs folder** in the app to inspect them.
- The current Rust executable is a one-tick foundation demonstration, not sustained M1 life.
- The current GUI is a preview adapter and is not connected to the Rust engine.
- The bootstrap can install Git and Node.js LTS through Windows Package Manager when available. It does not yet install Rust, Python or Visual Studio Build Tools. Native engine/GUI integration and signed installer distribution are also future work.
