# ActivityWatch Development Environment Setup Script
# This script installs all ActivityWatch modules in development mode

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "ActivityWatch Development Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if running in virtual environment
$inVenv = $env:VIRTUAL_ENV
if ($inVenv) {
    Write-Host "[OK] Virtual environment detected: $env:VIRTUAL_ENV" -ForegroundColor Green
} else {
    Write-Host "[WARNING] No virtual environment detected." -ForegroundColor Yellow
    Write-Host "It's recommended to run this in a virtual environment." -ForegroundColor Yellow
    $continue = Read-Host "Continue anyway? (y/n)"
    if ($continue -ne "y") {
        Write-Host "Aborted." -ForegroundColor Red
        exit 1
    }
}

Write-Host ""
Write-Host "Installing ActivityWatch modules in development mode..." -ForegroundColor Cyan
Write-Host ""

# Function to install a module
function Install-Module {
    param (
        [string]$ModulePath,
        [string]$ModuleName
    )
    
    Write-Host "Installing $ModuleName..." -ForegroundColor Yellow
    
    if (-not (Test-Path $ModulePath)) {
        Write-Host "[ERROR] Directory not found: $ModulePath" -ForegroundColor Red
        return $false
    }
    
    Push-Location $ModulePath
    try {
        pip install -e . 2>&1 | Out-Null
        if ($LASTEXITCODE -eq 0) {
            Write-Host "[OK] $ModuleName installed successfully" -ForegroundColor Green
            Pop-Location
            return $true
        } else {
            Write-Host "[ERROR] Failed to install $ModuleName" -ForegroundColor Red
            Pop-Location
            return $false
        }
    } catch {
        Write-Host "[ERROR] Exception during installation: $_" -ForegroundColor Red
        Pop-Location
        return $false
    }
}

# Install modules in order (dependencies first)
$modules = @(
    @{Path = "aw-core"; Name = "aw-core"},
    @{Path = "aw-client"; Name = "aw-client"},
    @{Path = "aw-watcher-afk"; Name = "aw-watcher-afk"},
    @{Path = "aw-watcher-window"; Name = "aw-watcher-window"},
    @{Path = "aw-qt"; Name = "aw-qt"}
)

$success = $true
foreach ($module in $modules) {
    if (-not (Install-Module -ModulePath $module.Path -ModuleName $module.Name)) {
        $success = $false
        Write-Host ""
        Write-Host "Installation failed at $($module.Name)" -ForegroundColor Red
        Write-Host "Please check the error messages above." -ForegroundColor Red
        break
    }
    Write-Host ""
}

if ($success) {
    Write-Host "========================================" -ForegroundColor Green
    Write-Host "Setup completed successfully!" -ForegroundColor Green
    Write-Host "========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "1. Configure remote server (optional):" -ForegroundColor White
    Write-Host "   Edit: %APPDATA%\activitywatch\aw-client\aw-client.toml" -ForegroundColor Gray
    Write-Host "   Add [remote_server] section with your server address" -ForegroundColor Gray
    Write-Host ""
    Write-Host "2. Start ActivityWatch with system tray:" -ForegroundColor White
    Write-Host "   python -m aw_qt" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "3. Or run watchers individually:" -ForegroundColor White
    Write-Host "   python -m aw_watcher_afk" -ForegroundColor Gray
    Write-Host "   python -m aw_watcher_window" -ForegroundColor Gray
    Write-Host ""
    Write-Host "4. First-time users will see a registration dialog" -ForegroundColor White
    Write-Host "   Fill in your details to register with the server" -ForegroundColor Gray
    Write-Host ""
    Write-Host "For more information, see:" -ForegroundColor Cyan
    Write-Host "  - REMOTE_SERVER_SETUP.md (for centralized deployments)" -ForegroundColor Gray
    Write-Host "  - DEPLOYMENT_GUIDE.md (for server setup)" -ForegroundColor Gray
    Write-Host ""
} else {
    Write-Host ""
    Write-Host "Setup failed. Please fix the errors and try again." -ForegroundColor Red
    exit 1
}

