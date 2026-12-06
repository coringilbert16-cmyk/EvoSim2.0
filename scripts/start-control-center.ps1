$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$App = Join-Path $Root "control-center"
Set-Location $App

function Refresh-Path {
    $env:Path = [Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [Environment]::GetEnvironmentVariable("Path","User")
    $Candidates = @("$env:ProgramFiles\nodejs", "$env:APPDATA\npm", "$env:ProgramFiles\Git\cmd", "$env:LOCALAPPDATA\Programs\Git\cmd")
    foreach ($Candidate in $Candidates) {
        if ((Test-Path $Candidate) -and ($env:Path -notlike "*$Candidate*")) { $env:Path = "$Candidate;$env:Path" }
    }
}
function Ensure-Tool([string]$Name, [string]$WingetId, [string]$Label) {
    if (Get-Command $Name -ErrorAction SilentlyContinue) {
        Write-Host "[ready] $Label" -ForegroundColor Green
        return
    }
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw "$Label is required but was not found. Install it from its official website, then double-click START-CONTROL-CENTER.bat again."
    }
    Write-Host "$Label is missing. Windows Package Manager can install it now." -ForegroundColor Yellow
    $Answer = Read-Host "Install $Label now? (Y/N)"
    if ($Answer -notin @("Y","y","YES","yes")) {
        throw "Install $Label, then double-click START-CONTROL-CENTER.bat again."
    }
    winget install --id $WingetId --exact --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0) { throw "Windows Package Manager could not install $Label. Install it manually and retry." }
    Refresh-Path
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "$Label was installed, but this terminal cannot see it yet. Close this window, reopen it, and double-click START-CONTROL-CENTER.bat again."
    }
    Write-Host "[installed] $Label" -ForegroundColor Green
}

try {
    Write-Host ""
    Write-Host "Checking the small set of tools needed to open the Control Center..." -ForegroundColor Cyan
    Ensure-Tool "git" "Git.Git" "Git for Windows"
    Ensure-Tool "node" "OpenJS.NodeJS.LTS" "Node.js LTS"
    Ensure-Tool "npm" "OpenJS.NodeJS.LTS" "npm"
    Write-Host ""
    Write-Host "Installing/updating the Control Center's own files (first run may take a few minutes)..." -ForegroundColor Cyan
    npm install
    if ($LASTEXITCODE -ne 0) { throw "Control Center dependency installation failed. Check your internet connection and try again." }
    Write-Host ""
    Write-Host "Starting EvoSim2.0 Control Center..." -ForegroundColor Green
    npm start
    if ($LASTEXITCODE -ne 0) { throw "The Control Center closed with an error. Run this launcher again; its output may help diagnose the problem." }
} catch {
    Write-Host ""
    Write-Host "SETUP NEEDS ATTENTION: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
