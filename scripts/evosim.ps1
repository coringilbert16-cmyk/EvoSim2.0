[CmdletBinding()]
param(
    [ValidateSet("menu","setup","sync","verify","sim","gui","status","help")]
    [string]$Command = "menu",
    [string]$Branch = "implementation/step-0-foundation"
)
$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$WebRoot = Join-Path $RepoRoot "web"
$RunRoot = Join-Path $RepoRoot "artifacts/local-runs"
New-Item -ItemType Directory -Force -Path $RunRoot | Out-Null
$Stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$LogPath = Join-Path $RunRoot "control-center-$Stamp.log"
Set-Location $RepoRoot

function Write-Header([string]$Text) {
    Write-Host ""
    Write-Host "=== EvoSim2.0 | $Text ===" -ForegroundColor Cyan
    Write-Host "Repository: $RepoRoot"
    Write-Host "Branch target: $Branch"
    Write-Host "Log: $LogPath"
}
function Require-Command([string]$Name, [string]$InstallHint) {
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Required command '$Name' was not found. $InstallHint"
    }
}
function Get-FailureHighlights([string]$Label, [string[]]$Lines) {
    $Patterns = @(
        '^\s*error(\[[A-Z0-9]+\])?:',
        '^\s*warning:',
        '^\s*--> ',
        '^\s*FAILED\b',
        '^\s*FAIL\b',
        '^\s*test .+ \.\.\. FAILED',
        '^\s*E\s+',
        '^\s*short test summary info',
        '^\s*=+\s*(FAILURES|ERRORS|short test summary info)',
        '^\s*Diff in ',
        '^\s*at .+\.(rs|py|ts|tsx|js|jsx|css|html):\d+',
        '^\s*.+\.(rs|py|ts|tsx|js|jsx):\d+:\d+'
    )
    $Highlights = @($Lines | Where-Object {
        $Line = "$_"
        ($Patterns | Where-Object { $Line -match $_ } | Select-Object -First 1)
    } | ForEach-Object { "$_" } | Select-Object -Unique)

    if ($Label -eq "Rust formatting" -and $Highlights.Count -eq 0) {
        $Highlights = @($Lines | Where-Object { "$_" -match '^\s*(Diff in|at |\s*--> )' } | ForEach-Object { "$_" })
        if ($Highlights.Count -eq 0) { $Highlights = @($Lines | Where-Object { "$_".Trim() } | ForEach-Object { "$_" }) }
    }
    if ($Label -eq "Python analysis tests" -and ($Lines -join [Environment]::NewLine) -match 'no tests ran') {
        $Highlights += "No Python tests were collected. Check analysis/tests and pytest configuration."
    }
    if ($Highlights.Count -eq 0) {
        $Highlights = @($Lines | Where-Object { "$_".Trim() } | Select-Object -Last 8 | ForEach-Object { "$_" })
    }
    return @($Highlights | Select-Object -First 16)
}
function Invoke-Logged([string]$Label, [scriptblock]$Action) {
    Write-Host ""
    Write-Host "[$Label]" -ForegroundColor Yellow
    "[$(Get-Date -Format o)] START $Label" | Add-Content $LogPath

    # Capture native stdout/stderr so the app can show a concise failure report.
    # The complete output remains in the run log for deeper diagnosis.
    $PreviousErrorActionPreference = $ErrorActionPreference
    $CapturedOutput = @()
    try {
        $ErrorActionPreference = "Continue"
        $CapturedOutput = @(& $Action 2>&1 | ForEach-Object { "$_" })
        $Code = $LASTEXITCODE
        if ($null -eq $Code) { $Code = 0 }
    } finally {
        $ErrorActionPreference = $PreviousErrorActionPreference
    }

    if ($CapturedOutput.Count -gt 0) {
        $CapturedOutput | Add-Content $LogPath
    }
    "[$(Get-Date -Format o)] EXIT $Label = $Code" | Add-Content $LogPath

    if ($Code -eq 0) {
        Write-Host "  PASS  $Label" -ForegroundColor Green
    } else {
        Write-Host "  FAIL  $Label (exit $Code)" -ForegroundColor Red
        $script:Failures += [pscustomobject]@{
            Label = $Label
            Code = $Code
            Details = @(Get-FailureHighlights $Label $CapturedOutput)
        }
        foreach ($Detail in $script:Failures[-1].Details) {
            Write-Host "        $Detail" -ForegroundColor Red
        }
        if ($script:Failures[-1].Details.Count -eq 16) {
            Write-Host "        …additional diagnostics are in the detailed run log." -ForegroundColor DarkGray
        }
    }
    return $Code
}
function Show-Help {
@"
EvoSim2.0 local controls (Windows)

  .\evosim.ps1                 Open the interactive menu
  .\evosim.ps1 setup           Install project dependencies
  .\evosim.ps1 sync            Safely fast-forward the current branch from GitHub
  .\evosim.ps1 verify          Run Rust, GUI, and Python checks locally
  .\evosim.ps1 sim             Run the current Rust engine executable
  .\evosim.ps1 gui             Start the existing React GUI
  .\evosim.ps1 status          Show branch, commit, and working-tree status

Optional: -Branch "implementation/step-0-foundation"
"@ | Write-Host
}
function Show-Status {
    Write-Header "Repository status"
    Require-Command git "Install Git for Windows."
    git status --short --branch
    git log -1 --format="HEAD: %h %s (%cI)"
    git remote -v
}
function Setup-Dependencies {
    Write-Header "Dependency setup"
    Require-Command git "Install Git for Windows."
    Require-Command cargo "Install Rust using https://rustup.rs/."
    Require-Command rustc "Install Rust using https://rustup.rs/."
    Require-Command node "Install Node.js 24 LTS from https://nodejs.org/."
    Require-Command npm "Install Node.js 24 LTS from https://nodejs.org/."
    Require-Command python "Install Python 3.11+ from https://www.python.org/downloads/."
    if (-not (Test-Path (Join-Path $RepoRoot ".venv"))) {
        python -m venv .venv
        if ($LASTEXITCODE -ne 0) { throw "Could not create Python virtual environment." }
    }
    & (Join-Path $RepoRoot ".venv/Scripts/python.exe") -m pip install --upgrade pip
    if ($LASTEXITCODE -ne 0) { throw "Could not update pip." }
    & (Join-Path $RepoRoot ".venv/Scripts/python.exe") -m pip install -e ".[dev]"
    if ($LASTEXITCODE -ne 0) { throw "Could not install Python project dependencies." }
    Push-Location $WebRoot
    try {
        npm install --no-package-lock
        if ($LASTEXITCODE -ne 0) { throw "npm install failed." }
    } finally { Pop-Location }
    Write-Host "Dependencies installed. Rust uses Cargo's normal workspace resolution."
}
function Sync-Repository {
    Write-Header "Safe GitHub sync"
    Require-Command git "Install Git for Windows."
    $CurrentBranch = (git branch --show-current).Trim()
    if ($LASTEXITCODE -ne 0 -or -not $CurrentBranch) { throw "Could not determine current Git branch." }
    if ($CurrentBranch -ne $Branch) {
        throw "You are on '$CurrentBranch', not '$Branch'. Switch branches yourself, then rerun sync. No checkout was performed."
    }
    $Changes = @(git status --porcelain)
    if ($Changes.Count -gt 0) {
        $Changes | Write-Host
        throw "Working tree is not clean. Commit or safely stash your changes before syncing. Nothing was overwritten."
    }
    git fetch origin $Branch
    if ($LASTEXITCODE -ne 0) { throw "Git fetch failed. Check network access and GitHub authentication." }
    git pull --ff-only origin $Branch
    if ($LASTEXITCODE -ne 0) { throw "Fast-forward sync failed. Local and remote history may have diverged; no reset or force operation was attempted." }
    git log -1 --format="Updated to %h %s"
}
function Verify-All {
    Write-Header "Local verification"
    $script:Failures = @()
    $script:Skipped = @()
    Require-Command cargo "Install Rust using https://rustup.rs/."
    Require-Command node "Install Node.js 24 LTS from https://nodejs.org/."
    Require-Command npm "Install Node.js 24 LTS from https://nodejs.org/."
    Require-Command python "Install Python 3.11+ from https://www.python.org/downloads/."
    Invoke-Logged "Rust formatting" { cargo fmt --all -- --check } | Out-Null
    Invoke-Logged "Rust Clippy" { cargo clippy --workspace --all-targets -- -D warnings } | Out-Null
    Invoke-Logged "Rust workspace tests" { cargo test --workspace } | Out-Null
    $ControlCenter = Join-Path $RepoRoot "control-center"
    if (Test-Path (Join-Path $ControlCenter "package.json")) {
        Push-Location $ControlCenter
        try { Invoke-Logged "Desktop application JavaScript syntax" { npm run test } | Out-Null }
        finally { Pop-Location }
    }
    if (-not (Test-Path (Join-Path $WebRoot "node_modules"))) {
        Write-Host "GUI dependencies missing. Run .\evosim.ps1 setup first." -ForegroundColor Yellow
        $script:Failures += [pscustomobject]@{ Label = "GUI typecheck and production build"; Code = "not run"; Details = @("GUI dependencies are missing. Run Install / update dependencies first.") }
    } else {
        Push-Location $WebRoot
        try { Invoke-Logged "GUI typecheck and production build" { npm run build } | Out-Null }
        finally { Pop-Location }
    }
    $Python = Join-Path $RepoRoot ".venv/Scripts/python.exe"
    if (-not (Test-Path $Python)) {
        $script:Skipped += "Python analysis tests (Python environment not installed)"
        Write-Host "SKIP  Python analysis tests — run Install / update dependencies to create the environment." -ForegroundColor DarkYellow
    } else {
        $PythonTests = @(Get-ChildItem -Path (Join-Path $RepoRoot "analysis") -Recurse -File -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -match '^(test_.*|.*_test)\.py
    foreach ($Failure in $script:Failures) {
        Write-Host ""
        Write-Host "FAILED: $($Failure.Label) (exit $($Failure.Code))" -ForegroundColor Red
        foreach ($Detail in $Failure.Details) {
            Write-Host "  $Detail" -ForegroundColor Red
        }
    }
    Write-Host ""
    Write-Host "Detailed log (full command output): $LogPath" -ForegroundColor Cyan
    return 1
}
function Run-Simulation {
    Write-Header "Rust simulation executable"
    Require-Command cargo "Install Rust using https://rustup.rs/."
    Write-Host "NOTICE: current executable is a foundation demonstration. It advances the clock one tick; it is not sustained M1 biological simulation."
    cargo run -p evosim-core --bin evosim 2>&1 | Tee-Object -FilePath $LogPath -Append
    return $LASTEXITCODE
}
function Run-Gui {
    Write-Header "React GUI"
    Require-Command npm "Install Node.js 24 LTS from https://nodejs.org/."
    if (-not (Test-Path (Join-Path $WebRoot "node_modules"))) { throw "GUI dependencies missing. Run .\evosim.ps1 setup first." }
    Write-Host "NOTICE: GUI uses the documented preview adapter; it is not connected to the authoritative Rust engine yet."
    Write-Host "Stop the GUI with Ctrl+C."
    Push-Location $WebRoot
    try { npm run dev -- --host 127.0.0.1 2>&1 | Tee-Object -FilePath $LogPath -Append }
    finally { Pop-Location }
    return $LASTEXITCODE
}
function Show-Menu {
    while ($true) {
        Write-Host "`nEVOSIM2.0 LOCAL CONTROL CENTER" -ForegroundColor Cyan
        Write-Host "1. Setup dependencies"
        Write-Host "2. Sync from GitHub (clean working tree; fast-forward only)"
        Write-Host "3. Run full local verification"
        Write-Host "4. Run Rust simulation executable"
        Write-Host "5. Launch GUI"
        Write-Host "6. Repository status"
        Write-Host "0. Exit"
        $Choice = Read-Host "Select an action"
        switch ($Choice) {
            "1" { Setup-Dependencies }
            "2" { Sync-Repository }
            "3" { Verify-All | Out-Null }
            "4" { Run-Simulation | Out-Null }
            "5" { Run-Gui | Out-Null }
            "6" { Show-Status }
            "0" { return }
            default { Write-Host "Choose one of the listed numbers." }
        }
        [void](Read-Host "Press Enter to return to the menu")
    }
}

try {
    switch ($Command) {
        "menu" { Show-Menu; exit 0 }
        "setup" { Setup-Dependencies; exit 0 }
        "sync" { Sync-Repository; exit 0 }
        "verify" { $Result = Verify-All; exit $Result }
        "sim" { Run-Simulation; exit $LASTEXITCODE }
        "gui" { Run-Gui; exit $LASTEXITCODE }
        "status" { Show-Status; exit 0 }
        "help" { Show-Help; exit 0 }
    }
} catch {
    Write-Host "`nERROR: $_" -ForegroundColor Red
    Write-Host "See the project Windows setup guide for requirements and recovery steps."
    exit 1
}
 })
        if ($PythonTests.Count -eq 0) {
            $script:Skipped += "Python analysis tests (no Python tests have been authored yet)"
            Write-Host "SKIP  Python analysis tests — the analysis package is intentionally empty; no test files exist yet." -ForegroundColor DarkYellow
        } else {
            Invoke-Logged "Python analysis tests" { & $Python -m pytest } | Out-Null
        }
    }
    Write-Host ""
    Write-Host "Verification summary" -ForegroundColor Cyan
    $TotalCount = 6
    $PassedCount = $TotalCount - $script:Failures.Count - $script:Skipped.Count
    if ($script:Failures.Count -eq 0) {
        Write-Host "RESULT: $PassedCount passed | $($script:Skipped.Count) skipped | $TotalCount total" -ForegroundColor Green
        foreach ($Skip in $script:Skipped) { Write-Host "SKIP: $Skip" -ForegroundColor DarkYellow }
        Write-Host "Detailed log: $LogPath"
        return 0
    }
    Write-Host "RESULT: $($script:Failures.Count) failed | $PassedCount passed | $($script:Skipped.Count) skipped | $TotalCount total" -ForegroundColor Red
    foreach ($Skip in $script:Skipped) { Write-Host "SKIP: $Skip" -ForegroundColor DarkYellow }
    foreach ($Failure in $script:Failures) {
        Write-Host ""
        Write-Host "FAILED: $($Failure.Label) (exit $($Failure.Code))" -ForegroundColor Red
        foreach ($Detail in $Failure.Details) {
            Write-Host "  $Detail" -ForegroundColor Red
        }
    }
    Write-Host ""
    Write-Host "Detailed log (full command output): $LogPath" -ForegroundColor Cyan
    return 1
}
function Run-Simulation {
    Write-Header "Rust simulation executable"
    Require-Command cargo "Install Rust using https://rustup.rs/."
    Write-Host "NOTICE: current executable is a foundation demonstration. It advances the clock one tick; it is not sustained M1 biological simulation."
    cargo run -p evosim-core --bin evosim 2>&1 | Tee-Object -FilePath $LogPath -Append
    return $LASTEXITCODE
}
function Run-Gui {
    Write-Header "React GUI"
    Require-Command npm "Install Node.js 24 LTS from https://nodejs.org/."
    if (-not (Test-Path (Join-Path $WebRoot "node_modules"))) { throw "GUI dependencies missing. Run .\evosim.ps1 setup first." }
    Write-Host "NOTICE: GUI uses the documented preview adapter; it is not connected to the authoritative Rust engine yet."
    Write-Host "Stop the GUI with Ctrl+C."
    Push-Location $WebRoot
    try { npm run dev -- --host 127.0.0.1 2>&1 | Tee-Object -FilePath $LogPath -Append }
    finally { Pop-Location }
    return $LASTEXITCODE
}
function Show-Menu {
    while ($true) {
        Write-Host "`nEVOSIM2.0 LOCAL CONTROL CENTER" -ForegroundColor Cyan
        Write-Host "1. Setup dependencies"
        Write-Host "2. Sync from GitHub (clean working tree; fast-forward only)"
        Write-Host "3. Run full local verification"
        Write-Host "4. Run Rust simulation executable"
        Write-Host "5. Launch GUI"
        Write-Host "6. Repository status"
        Write-Host "0. Exit"
        $Choice = Read-Host "Select an action"
        switch ($Choice) {
            "1" { Setup-Dependencies }
            "2" { Sync-Repository }
            "3" { Verify-All | Out-Null }
            "4" { Run-Simulation | Out-Null }
            "5" { Run-Gui | Out-Null }
            "6" { Show-Status }
            "0" { return }
            default { Write-Host "Choose one of the listed numbers." }
        }
        [void](Read-Host "Press Enter to return to the menu")
    }
}

try {
    switch ($Command) {
        "menu" { Show-Menu; exit 0 }
        "setup" { Setup-Dependencies; exit 0 }
        "sync" { Sync-Repository; exit 0 }
        "verify" { $Result = Verify-All; exit $Result }
        "sim" { Run-Simulation; exit $LASTEXITCODE }
        "gui" { Run-Gui; exit $LASTEXITCODE }
        "status" { Show-Status; exit 0 }
        "help" { Show-Help; exit 0 }
    }
} catch {
    Write-Host "`nERROR: $_" -ForegroundColor Red
    Write-Host "See the project Windows setup guide for requirements and recovery steps."
    exit 1
}
