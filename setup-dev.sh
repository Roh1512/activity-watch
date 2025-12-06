#!/bin/bash
# ActivityWatch Development Environment Setup Script
# This script installs all ActivityWatch modules in development mode

set -e

echo "========================================"
echo "ActivityWatch Development Setup"
echo "========================================"
echo ""

# Check if running in virtual environment
if [ -n "$VIRTUAL_ENV" ]; then
    echo "[OK] Virtual environment detected: $VIRTUAL_ENV"
else
    echo "[WARNING] No virtual environment detected."
    echo "It's recommended to run this in a virtual environment."
    read -p "Continue anyway? (y/n) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "Aborted."
        exit 1
    fi
fi

echo ""
echo "Installing ActivityWatch modules in development mode..."
echo ""

# Function to install a module
install_module() {
    local module_path=$1
    local module_name=$2
    
    echo "Installing $module_name..."
    
    if [ ! -d "$module_path" ]; then
        echo "[ERROR] Directory not found: $module_path"
        return 1
    fi
    
    cd "$module_path"
    if pip install -e . > /dev/null 2>&1; then
        echo "[OK] $module_name installed successfully"
        cd - > /dev/null
        return 0
    else
        echo "[ERROR] Failed to install $module_name"
        cd - > /dev/null
        return 1
    fi
}

# Install modules in order (dependencies first)
modules=(
    "aw-core:aw-core"
    "aw-client:aw-client"
    "aw-watcher-afk:aw-watcher-afk"
    "aw-watcher-window:aw-watcher-window"
    "aw-qt:aw-qt"
)

success=true
for module in "${modules[@]}"; do
    IFS=':' read -r path name <<< "$module"
    if ! install_module "$path" "$name"; then
        success=false
        echo ""
        echo "Installation failed at $name"
        echo "Please check the error messages above."
        break
    fi
    echo ""
done

if [ "$success" = true ]; then
    echo "========================================"
    echo "Setup completed successfully!"
    echo "========================================"
    echo ""
    echo "Next steps:"
    echo ""
    echo "1. Configure remote server (optional):"
    echo "   Edit: ~/.config/activitywatch/aw-client/aw-client.toml"
    echo "   Add [remote_server] section with your server address"
    echo ""
    echo "2. Start ActivityWatch with system tray:"
    echo "   python -m aw_qt"
    echo ""
    echo "3. Or run watchers individually:"
    echo "   python -m aw_watcher_afk"
    echo "   python -m aw_watcher_window"
    echo ""
    echo "4. First-time users will see a registration dialog"
    echo "   Fill in your details to register with the server"
    echo ""
    echo "For more information, see:"
    echo "  - REMOTE_SERVER_SETUP.md (for centralized deployments)"
    echo "  - DEPLOYMENT_GUIDE.md (for server setup)"
    echo ""
else
    echo ""
    echo "Setup failed. Please fix the errors and try again."
    exit 1
fi

