# Build script for ActivityWatch Watchers Installer
# This script builds a Windows installer (.exe) for watchers only
# Requires: AW_SERVER_URL environment variable to be set

param(
    [string]$ServerUrl = $env:AW_SERVER_URL,
    [string]$OutputDir = "watcher-installers",
    [string]$Version = "0.1.0",
    [string]$InnoSetupPath = $null
)

$ErrorActionPreference = "Stop"

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "ActivityWatch Watchers Installer Builder" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host ""

# Check for server URL
if (-not $ServerUrl) {
    Write-Host "ERROR: AW_SERVER_URL environment variable is not set!" -ForegroundColor Red
    Write-Host "Please set it before running this script:" -ForegroundColor Yellow
    Write-Host '  $env:AW_SERVER_URL = "https://your-server.com"' -ForegroundColor Yellow
    exit 1
}

Write-Host "Server URL: $ServerUrl" -ForegroundColor Green
Write-Host "Output Directory: $OutputDir" -ForegroundColor Green
Write-Host "Version: $Version" -ForegroundColor Green
Write-Host ""

# Set version in environment for Inno Setup
$env:AW_VERSION = $Version

# Check if Python is available
$pythonCmd = Get-Command python -ErrorAction SilentlyContinue
if (-not $pythonCmd) {
    Write-Host "ERROR: Python is not found in PATH!" -ForegroundColor Red
    exit 1
}

Write-Host "Found Python: $($pythonCmd.Source)" -ForegroundColor Green

# Check if PyInstaller is installed
Write-Host "Checking PyInstaller..." -ForegroundColor Yellow
$pyInstallerCheck = python -c "import PyInstaller; print(PyInstaller.__version__)" 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: PyInstaller is not installed!" -ForegroundColor Red
    Write-Host "Please install it: pip install pyinstaller" -ForegroundColor Yellow
    exit 1
}
Write-Host "Found PyInstaller: $pyInstallerCheck" -ForegroundColor Green

# Check if Inno Setup is available
Write-Host "Checking Inno Setup..." -ForegroundColor Yellow

# If path was provided as parameter, use it
if ($InnoSetupPath -and (Test-Path $InnoSetupPath)) {
    $innoSetupPath = $InnoSetupPath
} else {
    # Try to find Inno Setup in common locations
    $innoSetupPath = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 5\ISCC.exe",
        "${env:ProgramFiles}\Inno Setup 5\ISCC.exe",
        "${env:LOCALAPPDATA}\Programs\Inno Setup 6\ISCC.exe",
        "${env:LOCALAPPDATA}\Programs\Inno Setup 5\ISCC.exe"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1

    # Also check if ISCC is in PATH
    if (-not $innoSetupPath) {
        $isccCmd = Get-Command ISCC -ErrorAction SilentlyContinue
        if ($isccCmd) {
            $innoSetupPath = $isccCmd.Source
        }
    }
}

if (-not $innoSetupPath) {
    Write-Host "ERROR: Inno Setup is not found!" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install Inno Setup from: https://jrsoftware.org/isinfo.php" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Or if Inno Setup is already installed, you can:" -ForegroundColor Yellow
    Write-Host "  1. Add ISCC.exe to your PATH, or" -ForegroundColor Yellow
    Write-Host "  2. Pass the path as a parameter:" -ForegroundColor Yellow
    Write-Host '     .\scripts\build-watcher-installer.ps1 -InnoSetupPath "C:\Path\To\Inno Setup 6\ISCC.exe"' -ForegroundColor Yellow
    exit 1
}
Write-Host "Found Inno Setup: $innoSetupPath" -ForegroundColor Green

# Create output directories
$watcherDistDir = Join-Path $OutputDir "watchers"
$watcherDistDir = Join-Path (Resolve-Path .) $watcherDistDir
New-Item -ItemType Directory -Force -Path $watcherDistDir | Out-Null

Write-Host ""
Write-Host "Building watchers with PyInstaller..." -ForegroundColor Cyan

# Build aw-watcher-afk
Write-Host "Building aw-watcher-afk..." -ForegroundColor Yellow
Push-Location aw-watcher-afk
python -m PyInstaller aw-watcher-afk.spec --clean --noconfirm
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Failed to build aw-watcher-afk!" -ForegroundColor Red
    Pop-Location
    exit 1
}
# Remove destination directory if it exists to avoid conflicts
$destDir = "$watcherDistDir\aw-watcher-afk"
if (Test-Path $destDir) {
    Remove-Item -Path $destDir -Recurse -Force -ErrorAction SilentlyContinue
}
New-Item -ItemType Directory -Force -Path $destDir | Out-Null
Copy-Item -Path "dist\aw-watcher-afk\*" -Destination $destDir -Recurse -Force
Pop-Location

# Build aw-watcher-window
Write-Host "Building aw-watcher-window..." -ForegroundColor Yellow
Push-Location aw-watcher-window
python -m PyInstaller aw-watcher-window.spec --clean --noconfirm
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Failed to build aw-watcher-window!" -ForegroundColor Red
    Pop-Location
    exit 1
}
# Remove destination directory if it exists to avoid conflicts
$destDir = "$watcherDistDir\aw-watcher-window"
if (Test-Path $destDir) {
    Remove-Item -Path $destDir -Recurse -Force -ErrorAction SilentlyContinue
}
New-Item -ItemType Directory -Force -Path $destDir | Out-Null
Copy-Item -Path "dist\aw-watcher-window\*" -Destination $destDir -Recurse -Force
Pop-Location

# Build aw-qt
Write-Host "Building aw-qt..." -ForegroundColor Yellow
Push-Location aw-qt
python -m PyInstaller aw-qt.spec --clean --noconfirm
if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Failed to build aw-qt!" -ForegroundColor Red
    Pop-Location
    exit 1
}
# Remove destination directory if it exists to avoid conflicts
$destDir = "$watcherDistDir\aw-qt"
if (Test-Path $destDir) {
    Remove-Item -Path $destDir -Recurse -Force -ErrorAction SilentlyContinue
}
New-Item -ItemType Directory -Force -Path $destDir | Out-Null
Copy-Item -Path "dist\aw-qt\*" -Destination $destDir -Recurse -Force
Pop-Location

# Create embedded config file with server URL
Write-Host "Creating embedded config file..." -ForegroundColor Yellow
$configJson = @{
    server_url = $ServerUrl
    version = $Version
    build_date = (Get-Date -Format "yyyy-MM-ddTHH:mm:ssZ")
} | ConvertTo-Json -Compress

$configPath = Join-Path $watcherDistDir "watcher-config.json"
$configJson | Out-File -FilePath $configPath -Encoding UTF8
Write-Host "Created config file: $configPath" -ForegroundColor Green

# Build installer with Inno Setup
Write-Host ""
Write-Host "Building installer with Inno Setup..." -ForegroundColor Cyan
$issPath = Join-Path (Resolve-Path .) "scripts\package\watcher-installer\watcher-setup.iss"
# Pass OutputDir to Inno Setup as a define
# Convert OutputDir to absolute path and then to relative path from Inno Setup script
$projectRoot = (Resolve-Path .).Path
if (-not [System.IO.Path]::IsPathRooted($OutputDir)) {
    $outputDirAbsolute = Join-Path $projectRoot $OutputDir
} else {
    $outputDirAbsolute = $OutputDir
}
# Ensure the directory exists for Resolve-Path
if (-not (Test-Path $outputDirAbsolute)) {
    New-Item -ItemType Directory -Force -Path $outputDirAbsolute | Out-Null
}
$outputDirAbsolute = (Resolve-Path $outputDirAbsolute).Path
& $innoSetupPath "/DDistDir=$outputDirAbsolute" $issPath

if ($LASTEXITCODE -ne 0) {
    Write-Host "ERROR: Failed to build installer!" -ForegroundColor Red
    exit 1
}

$installerPath = Join-Path $OutputDir "activitywatch-watchers-setup.exe"
Write-Host ""
Write-Host "=========================================" -ForegroundColor Green
Write-Host "Build completed successfully!" -ForegroundColor Green
Write-Host "=========================================" -ForegroundColor Green
Write-Host "Installer location: $installerPath" -ForegroundColor Green
Write-Host ""

