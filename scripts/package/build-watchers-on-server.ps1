# Build watcher installer during server deployment
# This script should be called as part of the server build process

param(
    [string]$ServerUrl = $env:AW_SERVER_URL,
    [string]$OutputDir = "watcher-installers"
)

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "Building Watcher Installer for Server" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host ""

if (-not $ServerUrl) {
    Write-Host "WARNING: AW_SERVER_URL not set, skipping watcher installer build" -ForegroundColor Yellow
    Write-Host "To build installer, set: `$env:AW_SERVER_URL = 'https://your-server.com'" -ForegroundColor Yellow
    exit 0
}

Write-Host "Server URL: $ServerUrl" -ForegroundColor Green
Write-Host ""

# Build the installer
$buildScript = Join-Path $PSScriptRoot "..\build-watcher-installer.ps1"
if (-not (Test-Path $buildScript)) {
    Write-Host "ERROR: Build script not found: $buildScript" -ForegroundColor Red
    exit 1
}

& $buildScript -ServerUrl $ServerUrl -OutputDir $OutputDir

if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Failed to build watcher installer" -ForegroundColor Red
    exit 1
}

# Copy installer to server installers directory
$installerSource = Join-Path $OutputDir "activitywatch-watchers-setup.exe"
$installerDestDir = Join-Path (Resolve-Path .) "aw-server-rust\watcher-installers"
$installerDest = Join-Path $installerDestDir "activitywatch-watchers-setup.exe"

if (Test-Path $installerSource) {
    New-Item -ItemType Directory -Force -Path $installerDestDir | Out-Null
    Copy-Item $installerSource -Destination $installerDest -Force
    Write-Host ""
    Write-Host "Installer copied to: $installerDest" -ForegroundColor Green
} else {
    Write-Host "WARNING: Installer file not found at: $installerSource" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Watcher installer build complete!" -ForegroundColor Green

