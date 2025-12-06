# ActivityWatch Central Monitoring System - Complete Deployment Guide

This guide provides step-by-step instructions for deploying ActivityWatch with aw-server-rust, MongoDB, watchers, and the admin panel on a production server.

## Architecture Overview

The system consists of:

- **aw-server-rust**: Rust-based server with MongoDB backend for centralized data storage
- **MongoDB**: Database storing users, admin accounts, buckets, and events
- **Watchers**: Client applications (aw-watcher-afk, aw-watcher-window) that track user activity
- **aw-qt**: System tray application managing watchers on client machines
- **Admin Panel**: Vue.js web interface for viewing and managing user activity

## Prerequisites

### Server Requirements

- Linux server (Ubuntu 20.04+ recommended) or Windows Server
- 4GB RAM minimum (8GB recommended for 50+ users)
- 20GB storage minimum (more for larger deployments)
- Root/sudo access
- Internet connectivity

### Software Requirements

- Rust 1.70+ (for building aw-server-rust)
- MongoDB 4.4+ or 6.0+
- Node.js 16+ and npm (for building web UI)
- Python 3.8+ (for building watchers)
- Git

## Step 1: Server Preparation

### 1.1 Update System Packages

```bash
sudo apt-get update
sudo apt-get upgrade -y
```

### 1.2 Install Required Dependencies

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install Node.js and npm
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt-get install -y nodejs

# Install Python and build tools
sudo apt-get install -y python3 python3-pip python3-venv build-essential

# Install MongoDB (see Step 2)
```

## Step 2: Install and Configure MongoDB

### 2.1 Install MongoDB

**Ubuntu/Debian:**

```bash
# Import MongoDB GPG key
wget -qO - https://www.mongodb.org/static/pgp/server-6.0.asc | sudo apt-key add -

# Add MongoDB repository
echo "deb [ arch=amd64,arm64 ] https://repo.mongodb.org/apt/ubuntu focal/mongodb-org/6.0 multiverse" | sudo tee /etc/apt/sources.list.d/mongodb-org-6.0.list

# Install MongoDB
sudo apt-get update
sudo apt-get install -y mongodb-org

# Start and enable MongoDB
sudo systemctl start mongod
sudo systemctl enable mongod
```

**CentOS/RHEL:**

```bash
sudo yum install -y mongodb-org
sudo systemctl start mongod
sudo systemctl enable mongod
```

### 2.2 Secure MongoDB (Production)

Edit `/etc/mongod.conf`:

```yaml
security:
  authorization: enabled

net:
  bindIp: 127.0.0.1  # Only allow local connections
```

Create MongoDB admin user:

```bash
mongosh
use admin
db.createUser({
  user: "awadmin",
  pwd: "your-secure-password",
  roles: [ { role: "readWrite", db: "activitywatch" } ]
})
exit
```

Restart MongoDB:

```bash
sudo systemctl restart mongod
```

## Step 3: Clone and Build aw-server-rust

### 3.1 Clone Repository

```bash
cd /opt
sudo git clone https://github.com/ActivityWatch/activitywatch.git
sudo chown -R $USER:$USER activitywatch
cd activitywatch/aw-server-rust
```

### 3.2 Configure Environment Variables

Copy the example environment file:

```bash
cp env.example .env
```

Edit `.env` file:

```env
# MongoDB Configuration
MONGODB_URI=mongodb://localhost:27017
# For authenticated MongoDB:
# MONGODB_URI=mongodb://awadmin:your-secure-password@localhost:27017/activitywatch

MONGODB_DB=activitywatch

# JWT Secret (CRITICAL: Generate a secure random string!)
# Generate with: openssl rand -hex 32
AW_JWT_SECRET=your-super-secret-jwt-key-change-this-in-production

# Server Configuration
AW_HOST=0.0.0.0  # Listen on all interfaces
AW_PORT=5600

# Admin Mode
AW_ADMIN_MODE=true
AW_REQUIRE_REGISTRATION=true

# Admin Credentials (created automatically on first startup)
AW_ADMIN_USERNAME=admin
AW_ADMIN_PASSWORD=your-secure-admin-password-change-this
```

**Important:** Generate a secure JWT secret:

```bash
openssl rand -hex 32
```

### 3.3 Build aw-server-rust

```bash
# Build with MongoDB support feature
cargo build --release --features mongodb_support

# Build web UI (if not already built)
cd aw-webui
npm install
npm run build
cd ..
```

The built binary will be at: `target/release/aw-server`

## Step 4: Initialize Database

### 4.1 Run Database Initialization Script

```bash
cd scripts
chmod +x init_admin_db.sh
./init_admin_db.sh
```

Follow prompts to create initial admin account, or use the automatic initialization via environment variables.

### 4.2 Verify MongoDB Connection

```bash
mongosh activitywatch
db.users.find().count()
db.admins.find().count()
exit
```

## Step 5: Configure and Start Server

### 5.1 Test Server Startup

```bash
cd /opt/activitywatch/aw-server-rust
./target/release/aw-server
```

Verify server is running:

```bash
curl http://localhost:5600/api/0/info
```

### 5.2 Create Systemd Service

Create `/etc/systemd/system/activitywatch-server.service`:

```ini
[Unit]
Description=ActivityWatch Central Monitoring Server
After=network.target mongod.service
Requires=mongod.service

[Service]
Type=simple
User=activitywatch
Group=activitywatch
WorkingDirectory=/opt/activitywatch/aw-server-rust
EnvironmentFile=/opt/activitywatch/aw-server-rust/.env
ExecStart=/opt/activitywatch/aw-server-rust/target/release/aw-server
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
```

Create service user:

```bash
sudo useradd -r -s /bin/false activitywatch
sudo chown -R activitywatch:activitywatch /opt/activitywatch
```

Enable and start service:

```bash
sudo systemctl daemon-reload
sudo systemctl enable activitywatch-server
sudo systemctl start activitywatch-server
sudo systemctl status activitywatch-server
```

## Step 6: Configure Firewall

```bash
# Ubuntu/Debian (UFW)
sudo ufw allow 5600/tcp
sudo ufw reload

# CentOS/RHEL (firewalld)
sudo firewall-cmd --permanent --add-port=5600/tcp
sudo firewall-cmd --reload
```

## Step 7: Set Up Reverse Proxy (Recommended for Production)

### 7.1 Install Nginx

```bash
sudo apt-get install -y nginx
```

### 7.2 Configure Nginx

Create `/etc/nginx/sites-available/activitywatch`:

```nginx
server {
    listen 80;
    server_name activitywatch.yourdomain.com;

    # Redirect to HTTPS
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name activitywatch.yourdomain.com;

    ssl_certificate /etc/letsencrypt/live/activitywatch.yourdomain.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/activitywatch.yourdomain.com/privkey.pem;

    # SSL configuration
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;
    ssl_prefer_server_ciphers on;

    # Increase body size for large imports
    client_max_body_size 1000M;

    location / {
        proxy_pass http://localhost:5600;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # WebSocket support (if needed)
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
    }
}
```

Enable site:

```bash
sudo ln -s /etc/nginx/sites-available/activitywatch /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl reload nginx
```

### 7.3 Set Up SSL Certificate (Let's Encrypt)

```bash
sudo apt-get install -y certbot python3-certbot-nginx
sudo certbot --nginx -d activitywatch.yourdomain.com
```

## Step 8: Build Watcher Installer (Windows Clients)

This step guides you through building a Windows installer for ActivityWatch watchers that will connect to your central server. The installer packages `aw-watcher-afk`, `aw-watcher-window`, and `aw-qt` into a single executable installer.

### 8.1 Prerequisites on Build Machine

**System Requirements:**
- Windows 10/11 or Windows Server 2016+ (64-bit)
- Administrator privileges (for installing software)
- At least 2GB free disk space
- Internet connection (for downloading dependencies)

**Required Software:**
- Python 3.8 or higher
- PyInstaller (Python package)
- Inno Setup 5 or 6
- Git (for cloning repository)
- PowerShell 5.1+ (included with Windows 10+)

### 8.2 Install Python and PyInstaller

**8.2.1 Install Python**

1. Download Python from https://www.python.org/downloads/
2. Run the installer
3. **Important:** Check "Add Python to PATH" during installation
4. Verify installation:

```powershell
python --version
# Should show: Python 3.8.x or higher

pip --version
# Should show: pip version information
```

**8.2.2 Install PyInstaller**

Open PowerShell and install PyInstaller:

```powershell
pip install pyinstaller
```

Verify installation:

```powershell
python -c "import PyInstaller; print(PyInstaller.__version__)"
```

### 8.3 Install Inno Setup

**8.3.1 Download and Install**

1. Download Inno Setup from https://jrsoftware.org/isinfo.php
   - Recommended: Inno Setup 6 (latest version)
   - Inno Setup 5 is also supported
2. Run the installer with default settings
3. The installer will typically install to:
   - `C:\Program Files (x86)\Inno Setup 6\` (32-bit)
   - `C:\Program Files\Inno Setup 6\` (64-bit)

**8.3.2 Verify Installation**

The build script will automatically detect Inno Setup in common locations. To verify manually:

```powershell
# Check if ISCC.exe exists
Test-Path "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
Test-Path "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
```

**Optional:** Add Inno Setup to PATH (not required, but helpful):
- Add `C:\Program Files (x86)\Inno Setup 6` to your system PATH
- Or use the `-InnoSetupPath` parameter when running the build script

### 8.4 Clone ActivityWatch Repository

**8.4.1 Clone Repository**

Open PowerShell and navigate to your desired location:

```powershell
# Navigate to your projects directory
cd C:\Projects

# Clone the repository
git clone https://github.com/ActivityWatch/activitywatch.git
cd activitywatch
```

**8.4.2 Verify Repository Structure**

Ensure the following directories exist:
- `aw-watcher-afk/` (with `aw-watcher-afk.spec`)
- `aw-watcher-window/` (with `aw-watcher-window.spec`)
- `aw-qt/` (with `aw-qt.spec`)
- `scripts/build-watcher-installer.ps1`
- `scripts/package/watcher-installer/watcher-setup.iss`

### 8.5 Configure Build Environment

**8.5.1 Set Server URL**

The build script requires the server URL to be embedded in the installer. Set it as an environment variable:

```powershell
# For HTTPS (recommended for production)
$env:AW_SERVER_URL = "https://activitywatch.yourdomain.com"

# For HTTP (development/testing only)
$env:AW_SERVER_URL = "http://your-server-ip:5600"
```

**8.5.2 Verify Environment Variable**

```powershell
# Check that the variable is set
echo $env:AW_SERVER_URL
```

**Note:** This environment variable is only valid for the current PowerShell session. If you close PowerShell, you'll need to set it again.

**8.5.3 Optional: Set Permanent Environment Variable**

To set it permanently (optional):

```powershell
# Set for current user
[System.Environment]::SetEnvironmentVariable('AW_SERVER_URL', 'https://activitywatch.yourdomain.com', 'User')

# Or set for all users (requires admin)
[System.Environment]::SetEnvironmentVariable('AW_SERVER_URL', 'https://activitywatch.yourdomain.com', 'Machine')
```

### 8.6 Build Watcher Installer

**8.6.1 Basic Build Command**

Navigate to the repository root and run the build script:

```powershell
cd C:\Projects\activitywatch
.\scripts\build-watcher-installer.ps1
```

The script will:
1. Verify prerequisites (Python, PyInstaller, Inno Setup)
2. Build `aw-watcher-afk` with PyInstaller
3. Build `aw-watcher-window` with PyInstaller
4. Build `aw-qt` with PyInstaller
5. Create embedded config file with server URL
6. Package everything into an installer with Inno Setup

**8.6.2 Build with Custom Options**

The build script supports several optional parameters:

```powershell
# Custom server URL (overrides environment variable)
.\scripts\build-watcher-installer.ps1 -ServerUrl "https://custom-server.com"

# Custom output directory
.\scripts\build-watcher-installer.ps1 -OutputDir "C:\Builds\installers"

# Custom version number
.\scripts\build-watcher-installer.ps1 -Version "1.0.0"

# Specify Inno Setup path manually
.\scripts\build-watcher-installer.ps1 -InnoSetupPath "C:\Custom\Path\Inno Setup 6\ISCC.exe"

# Combine multiple options
.\scripts\build-watcher-installer.ps1 `
    -ServerUrl "https://activitywatch.yourdomain.com" `
    -OutputDir "watcher-installers" `
    -Version "1.0.0"
```

**8.6.3 Build Process Details**

The build process consists of several stages:

1. **Prerequisites Check**: Verifies Python, PyInstaller, and Inno Setup are available
2. **Directory Setup**: Creates output directories in `watcher-installers/watchers/`
3. **Build Watchers**: Each watcher is built separately:
   - `aw-watcher-afk`: Tracks user AFK (away from keyboard) status
   - `aw-watcher-window`: Tracks active window titles
   - `aw-qt`: System tray application that manages watchers
4. **Config File Creation**: Creates `watcher-config.json` with server URL and version
5. **Installer Packaging**: Uses Inno Setup to create the final `.exe` installer

**Expected Output During Build:**

```
=========================================
ActivityWatch Watchers Installer Builder
=========================================

Server URL: https://activitywatch.yourdomain.com
Output Directory: watcher-installers
Version: 0.1.0

Found Python: C:\Python39\python.exe
Found PyInstaller: 5.13.0
Found Inno Setup: C:\Program Files (x86)\Inno Setup 6\ISCC.exe

Building watchers with PyInstaller...
Building aw-watcher-afk...
Building aw-watcher-window...
Building aw-qt...
Creating embedded config file...
Created config file: C:\Projects\activitywatch\watcher-installers\watchers\watcher-config.json

Building installer with Inno Setup...

=========================================
Build completed successfully!
=========================================
Installer location: watcher-installers\activitywatch-watchers-setup.exe
```

### 8.7 Verify Build Output

**8.7.1 Check Installer File**

After the build completes, verify the installer was created:

```powershell
# Check if installer exists
Test-Path "watcher-installers\activitywatch-watchers-setup.exe"

# Get file information
Get-Item "watcher-installers\activitywatch-watchers-setup.exe" | Select-Object Name, Length, LastWriteTime
```

The installer should be approximately 40-60 MB in size.

**8.7.2 Verify Embedded Configuration**

Check that the config file was created correctly:

```powershell
# View config file
Get-Content "watcher-installers\watchers\watcher-config.json"
```

Expected output:
```json
{"server_url":"https://activitywatch.yourdomain.com","version":"0.1.0","build_date":"2024-01-15T10:30:00Z"}
```

**8.7.3 Test Installer (Optional)**

Before distributing, you can test the installer:

1. Run the installer on a test Windows machine
2. Verify it installs to `%LOCALAPPDATA%\ActivityWatch\Watchers`
3. Check that `watcher-config.json` contains the correct server URL
4. Verify watchers can connect to the server

### 8.8 Copy Installer to Server

**8.8.1 Prepare Server Directory**

On your server, create a directory for installers:

```bash
# Create installers directory
mkdir -p /opt/activitywatch/aw-server-rust/dist/installers
chmod 755 /opt/activitywatch/aw-server-rust/dist/installers
```

**8.8.2 Transfer Installer**

**Option 1: Using SCP (from Windows PowerShell or WSL)**

```powershell
# From Windows PowerShell (if OpenSSH is installed)
scp watcher-installers\activitywatch-watchers-setup.exe user@server:/opt/activitywatch/aw-server-rust/dist/installers/

# Or using WSL
wsl scp watcher-installers/activitywatch-watchers-setup.exe user@server:/opt/activitywatch/aw-server-rust/dist/installers/
```

**Option 2: Using SFTP Client**

Use an SFTP client like WinSCP, FileZilla, or similar:
- Connect to your server
- Navigate to `/opt/activitywatch/aw-server-rust/dist/installers/`
- Upload `activitywatch-watchers-setup.exe`

**Option 3: Using Web Upload**

If your server has a web interface for file uploads, use that to upload the installer.

**8.8.3 Verify on Server**

After uploading, verify the file on the server:

```bash
# Check file exists and get size
ls -lh /opt/activitywatch/aw-server-rust/dist/installers/activitywatch-watchers-setup.exe

# Verify permissions
chmod 644 /opt/activitywatch/aw-server-rust/dist/installers/activitywatch-watchers-setup.exe
```

**8.8.4 Serve via Admin Panel**

The admin panel can serve this installer via the `/api/0/admin/installer` endpoint. Users can download it directly from the admin interface.

### 8.9 Troubleshooting

**8.9.1 Python Not Found**

**Error:** `ERROR: Python is not found in PATH!`

**Solution:**
- Ensure Python is installed and added to PATH during installation
- Reinstall Python and check "Add Python to PATH"
- Or add Python manually to PATH:
  ```powershell
  # Find Python installation
  $pythonPath = (Get-Command python).Source
  $pythonDir = Split-Path $pythonPath
  
  # Add to PATH for current session
  $env:PATH += ";$pythonDir"
  ```

**8.9.2 PyInstaller Not Found**

**Error:** `ERROR: PyInstaller is not installed!`

**Solution:**
```powershell
# Install PyInstaller
pip install pyinstaller

# If pip is not found, use python -m pip
python -m pip install pyinstaller
```

**8.9.3 Inno Setup Not Found**

**Error:** `ERROR: Inno Setup is not found!`

**Solutions:**
1. Install Inno Setup from https://jrsoftware.org/isinfo.php
2. If already installed, specify the path manually:
   ```powershell
   .\scripts\build-watcher-installer.ps1 -InnoSetupPath "C:\Path\To\Inno Setup 6\ISCC.exe"
   ```
3. Add Inno Setup to PATH:
   - Add `C:\Program Files (x86)\Inno Setup 6` to system PATH
   - Restart PowerShell after adding to PATH

**8.9.4 Server URL Not Set**

**Error:** `ERROR: AW_SERVER_URL environment variable is not set!`

**Solution:**
```powershell
# Set the environment variable
$env:AW_SERVER_URL = "https://activitywatch.yourdomain.com"

# Or pass it as a parameter
.\scripts\build-watcher-installer.ps1 -ServerUrl "https://activitywatch.yourdomain.com"
```

**8.9.5 Build Fails for Specific Watcher**

**Error:** `ERROR: Failed to build aw-watcher-afk!` (or similar)

**Solutions:**
1. Check that the `.spec` file exists in the watcher directory
2. Verify Python dependencies are installed:
   ```powershell
   cd aw-watcher-afk
   pip install -r requirements.txt
   ```
3. Check for missing system dependencies (Windows SDK, Visual C++ Redistributable)
4. Review PyInstaller output for specific error messages
5. Try building the watcher manually:
   ```powershell
   cd aw-watcher-afk
   python -m PyInstaller aw-watcher-afk.spec --clean
   ```

**8.9.6 Installer Build Fails**

**Error:** `ERROR: Failed to build installer!`

**Solutions:**
1. Verify Inno Setup script exists: `scripts\package\watcher-installer\watcher-setup.iss`
2. Check that all watcher directories exist in `watcher-installers\watchers\`
3. Verify `watcher-config.json` was created
4. Check Inno Setup compiler output for specific errors
5. Ensure sufficient disk space (installer build requires temporary space)

**8.9.7 Permission Denied Errors**

**Error:** Permission denied when running script or creating files

**Solution:**
```powershell
# Run PowerShell as Administrator
# Right-click PowerShell → "Run as Administrator"

# Or check execution policy
Get-ExecutionPolicy
# If Restricted, set to RemoteSigned:
Set-ExecutionPolicy RemoteSigned -Scope CurrentUser
```

**8.9.8 Build Takes Too Long**

The build process can take 5-15 minutes depending on your system. This is normal because:
- PyInstaller bundles Python interpreter and all dependencies
- Three separate watchers are built
- Inno Setup compresses everything into a single installer

To speed up:
- Use an SSD instead of HDD
- Close other applications to free up resources
- Ensure adequate RAM (4GB+ recommended)

**8.9.9 Installer Doesn't Connect to Server**

If the built installer doesn't connect to the server:

1. Verify the server URL in `watcher-config.json` is correct
2. Check that the server is accessible from client machines
3. Verify firewall rules allow connections on port 5600 (HTTP) or 443 (HTTPS)
4. Test server connectivity:
   ```powershell
   # Test HTTP connection
   Test-NetConnection -ComputerName your-server-ip -Port 5600
   
   # Test HTTPS connection
   Invoke-WebRequest -Uri "https://activitywatch.yourdomain.com/api/0/info"
   ```

## Step 9: Client Configuration

### 9.1 Windows Client Setup

1. **Run Installer**: Execute `activitywatch-watchers-setup.exe` on client machine
2. **Installation Location**: Files installed to `%LOCALAPPDATA%\ActivityWatch\Watchers`
3. **First Run**: Registration dialog appears automatically
4. **Registration**: User provides:

   - Name
   - Email
   - Department (optional)
   - Employee ID (optional)
   - Manager (optional)

5. **Auto-start**: Watchers start automatically and connect to server

### 9.2 Manual Client Configuration (Linux/macOS)

Create `~/.config/activitywatch/aw-client/aw-client.toml`:

```toml
[server]
hostname = "127.0.0.1"
port = "5600"

[client]
commit_interval = 10

[remote_server]
hostname = "activitywatch.yourdomain.com"
port = "443"
protocol = "https"

[user_credentials]
# Managed automatically after registration
```

Configure aw-qt (`~/.config/activitywatch/aw-qt/aw-qt.toml`):

```toml
[aw-qt]
autostart_modules = ["aw-watcher-afk", "aw-watcher-window"]
```

Start watchers:

```bash
python -m aw_qt
```

## Step 10: Admin Panel Access

### 10.1 Access Admin Dashboard

Navigate to: `https://activitywatch.yourdomain.com/admin/login`

### 10.2 Login Credentials

- Username: From `AW_ADMIN_USERNAME` in `.env` (default: `admin`)
- Password: From `AW_ADMIN_PASSWORD` in `.env`

**Important:** Change default password immediately after first login!

### 10.3 Admin Panel Features

- **Dashboard**: View statistics (total users, active users, events, buckets)
- **User Management**: View all registered users, enable/disable tracking
- **User Activity**: View detailed activity for individual users
- **Export Data**: Download user activity data in JSON format
- **Installer Download**: Download watcher installer for distribution

## Step 11: Verification and Testing

### 11.1 Verify Server Status

```bash
# Check server is running
curl http://localhost:5600/api/0/info

# Check MongoDB connection
mongosh activitywatch --eval "db.stats()"

# Check service logs
sudo journalctl -u activitywatch-server -f
```

### 11.2 Test User Registration

```bash
curl -X POST http://localhost:5600/api/0/register \
  -H 'Content-Type: application/json' \
  -d '{
    "name": "Test User",
    "email": "test@example.com",
    "department": "IT",
    "password": "testpassword123"
  }'
```

### 11.3 Test Admin Login

```bash
curl -X POST http://localhost:5600/api/0/admin/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"your-admin-password"}'
```

## Step 12: Monitoring and Maintenance

### 12.1 Database Backup

Create backup script `/opt/activitywatch/scripts/backup.sh`:

```bash
#!/bin/bash
BACKUP_DIR="/backup/activitywatch"
DATE=$(date +%Y%m%d_%H%M%S)
mkdir -p $BACKUP_DIR
mongodump --uri="mongodb://localhost:27017/activitywatch" --out="$BACKUP_DIR/aw-$DATE"
# Keep only last 30 days
find $BACKUP_DIR -type d -mtime +30 -exec rm -rf {} +
```

Make executable and schedule:

```bash
chmod +x /opt/activitywatch/scripts/backup.sh
# Add to crontab: 0 2 * * * /opt/activitywatch/scripts/backup.sh
```

### 12.2 Log Management

Server logs:

```bash
# View logs
sudo journalctl -u activitywatch-server -n 100 -f

# Log rotation (configured in systemd)
sudo journalctl --vacuum-time=30d
```

### 12.3 Health Monitoring

Create health check script:

```bash
#!/bin/bash
# Check server health
if ! curl -f http://localhost:5600/api/0/info > /dev/null 2>&1; then
    echo "Server is down!"
    systemctl restart activitywatch-server
fi
```

## Troubleshooting

### Server Won't Start

1. Check MongoDB: `sudo systemctl status mongod`
2. Verify `.env` file syntax
3. Check logs: `sudo journalctl -u activitywatch-server -n 50`
4. Verify port 5600 is not in use: `sudo netstat -tulpn | grep 5600`

### Clients Can't Connect

1. Verify firewall allows port 5600/443
2. Check server is listening: `sudo netstat -tulpn | grep 5600`
3. Test connectivity: `curl http://server-ip:5600/api/0/info`
4. Check client config file paths and syntax

### MongoDB Connection Errors

1. Verify MongoDB is running: `sudo systemctl status mongod`
2. Check connection string in `.env`
3. Test connection: `mongosh "mongodb://localhost:27017"`
4. Check MongoDB logs: `sudo tail -f /var/log/mongodb/mongod.log`

### Admin Login Fails

1. Verify admin account exists: `mongosh activitywatch --eval "db.admins.find()"`
2. Check `AW_JWT_SECRET` is set in `.env`
3. Verify password matches `.env` file
4. Check token expiration (tokens expire after 1 hour)

## Security Checklist

- [ ] Changed default admin password
- [ ] Generated secure JWT secret (32+ characters)
- [ ] MongoDB authentication enabled
- [ ] MongoDB bound to localhost only
- [ ] HTTPS configured with valid SSL certificate
- [ ] Firewall configured to restrict access
- [ ] Regular backups scheduled
- [ ] Log rotation configured
- [ ] Server running as non-root user
- [ ] File permissions set correctly

## Scaling Considerations

### For 100+ Users

- Set up MongoDB replica set for high availability
- Use load balancer with multiple server instances
- Monitor and optimize MongoDB indexes
- Implement data retention policies (delete old events)

### Performance Tuning

- MongoDB: Add indexes on frequently queried fields
- Server: Increase connection pool size
- Network: Use CDN for static assets (if needed)

## Support and Resources

- GitHub: https://github.com/ActivityWatch/activitywatch
- Documentation: https://docs.activitywatch.net
- Forum: https://forum.activitywatch.net
- Server logs: `sudo journalctl -u activitywatch-server`
- MongoDB logs: `/var/log/mongodb/mongod.log`

