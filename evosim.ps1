[CmdletBinding()]
param(
    [ValidateSet("menu","setup","sync","verify","sim","gui","status","help")]
    [string]$Command = "menu",
    [string]$Branch = "implementation/step-0-foundation"
)
$ErrorActionPreference = "Stop"
& (Join-Path $PSScriptRoot "scripts/evosim.ps1") -Command $Command -Branch $Branch
exit $LASTEXITCODE
