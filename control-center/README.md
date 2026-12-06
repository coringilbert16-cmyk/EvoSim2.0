# EvoSim2.0 Control Center

Windows desktop application for local project setup, GitHub synchronization, verification, simulation launch and GUI launch.

## Build the installer (maintainers)

Requirements: Windows 10/11, Git for Windows, Node.js 24 LTS, npm. Open PowerShell in this directory:

```powershell
npm install
npm run dist:win
```

The installer is written to `release/`. The application installs per-user and stores the working repository in the user's Documents folder as `EvoSim2.0`.

## First launch

1. Install Git for Windows if it is not already installed.
2. Launch **EvoSim2.0 Control Center**.
3. Select **Set up local project**. The application clones the approved branch once.
4. Once cloning completes, select **Setup dependencies** in the project launcher (`evosim.ps1 setup`) or use the setup command in the repository.
5. Use the desktop controls for sync, verification, Rust executable and GUI preview.

The app checks local prerequisites in its System readiness panel. It requires Git for Windows to clone, PowerShell to run tasks, Rust stable/MSVC for the engine, Node.js 24 LTS for the GUI, and Python 3.11+ for analysis tests. The dependency action creates a repository-local Python environment and installs Python development extras and GUI dependencies. Rust dependencies are fetched by Cargo during verification/build.

## Safety and boundaries

- The application clones only `implementation/step-0-foundation`.
- Sync refuses a dirty working tree or unexpected branch and uses the repository's fast-forward-only sync command.
- Git credentials remain in Git Credential Manager/SSH; no token is embedded or stored by this application.
- Tests and simulation execute locally. GitHub Actions is not needed.
- Logs and task output are local; use **Open logs folder** in the app to inspect them.
- The current Rust executable is a one-tick foundation demonstration, not sustained M1 life.
- The current GUI is a preview adapter and is not connected to the Rust engine.
- This initial shell does not yet include automatic toolchain installation, native engine/GUI integration, or signed installer distribution.
