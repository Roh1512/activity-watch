# Development Setup Guide

This guide explains how to set up ActivityWatch for development with the new admin monitoring features.

## Quick Start

### 1. Clone and Setup

```bash
git clone <repository-url>
cd activitywatch
```

### 2. Create Virtual Environment (Recommended)

**Windows:**
```powershell
python -m venv venv
.\venv\Scripts\Activate.ps1
```

**Linux/macOS:**
```bash
python3 -m venv venv
source venv/bin/activate
```

### 3. Install Dependencies

**Windows:**
```powershell
.\setup-dev.ps1
```

**Linux/macOS:**
```bash
chmod +x setup-dev.sh
./setup-dev.sh
```

This will install all modules in development mode:
- `aw-core`
- `aw-client`
- `aw-watcher-afk`
- `aw-watcher-window`
- `aw-qt`

## Running ActivityWatch

### Local Development (Server + Watchers)

1. **Start the server:**
```bash
cd aw-server-rust
cargo run --bin aw-server
```

2. **Start watchers with system tray:**
```bash
python -m aw_qt
```

This will:
- Show a system tray icon
- Start both watchers automatically
- Show registration dialog on first run
- Connect to localhost:5600

### Remote Server Setup

For centralized deployments where the server runs on a different machine:

#### Server Machine

1. **Configure `.env` file** in `aw-server-rust/.env`:
```env
MONGODB_URI=mongodb://localhost:27017
MONGODB_DB=activitywatch
AW_JWT_SECRET=generate-a-secure-secret-here
AW_ADMIN_USERNAME=admin
AW_ADMIN_PASSWORD=your-secure-password
AW_HOST=0.0.0.0
AW_PORT=5600
AW_ADMIN_MODE=true
AW_REQUIRE_REGISTRATION=true
```

2. **Build and run:**
```bash
cd aw-server-rust
cargo build --release --bin aw-server
./target/release/aw-server
```

#### Client Machines

1. **Configure remote server** - Edit `~/.config/activitywatch/aw-client/aw-client.toml`:
```toml
[server]
hostname = "your-server.example.com"
port = "5600"

[client]
commit_interval = 10
```

2. **Configure aw-qt to skip server** - Edit `~/.config/activitywatch/aw-qt/aw-qt.toml`:
```toml
[aw-qt]
autostart_modules = ["aw-watcher-afk", "aw-watcher-window"]
```

3. **Start watchers:**
```bash
python -m aw_qt
```

Or use command-line:
```bash
python -m aw_qt --autostart-modules "aw-watcher-afk,aw-watcher-window"
```

## First-Time User Registration

When watchers start for the first time, they will show a registration dialog:

1. Fill in your information:
   - Name
   - Email
   - Department (optional)
   - Employee ID (optional)
   - Manager (optional)

2. Click "Register"

3. Credentials are saved locally and used for all future connections

4. Admin can now see you in the dashboard

## Admin Dashboard

Access the admin panel at: `http://localhost:5600/admin/login`

Default credentials (from `.env`):
- Username: `admin`
- Password: (your configured password)

Features:
- View all registered users
- See user activity statistics
- Click on users to view detailed activity
- Enable/disable users

## Development Workflow

### Making Changes to Watchers

Since modules are installed in development mode (`pip install -e`), changes to the Python code are reflected immediately:

1. Edit watcher code (e.g., `aw-watcher-afk/aw_watcher_afk/afk.py`)
2. Restart the watcher
3. Changes take effect

### Making Changes to Server

1. Edit Rust code (e.g., `aw-server-rust/aw-server/src/endpoints/admin.rs`)
2. Rebuild: `cargo build --bin aw-server`
3. Restart the server

### Making Changes to Web UI

1. Edit Vue components (e.g., `aw-server-rust/aw-webui/src/views/AdminDashboard.vue`)
2. Rebuild: `cd aw-server-rust/aw-webui && npm run build`
3. Refresh browser

## Project Structure

```
activitywatch/
├── aw-core/              # Core models and utilities
├── aw-client/            # Python client library
│   └── aw_client/
│       ├── client.py     # Main client with remote server support
│       ├── config.py     # Configuration management
│       └── registration.py  # User registration dialog
├── aw-watcher-afk/       # AFK detection watcher
├── aw-watcher-window/    # Window tracking watcher
├── aw-qt/                # System tray application
├── aw-server-rust/       # Rust server with admin features
│   ├── aw-server/
│   │   └── src/
│   │       ├── admin_init.rs    # Auto-create admin
│   │       ├── auth.rs          # JWT & password handling
│   │       └── endpoints/
│   │           ├── admin.rs     # Admin API endpoints
│   │           └── registration.rs  # User registration API
│   └── aw-webui/         # Vue.js frontend
│       └── src/
│           ├── views/
│           │   ├── AdminLogin.vue
│           │   ├── AdminDashboard.vue
│           │   └── UserActivity.vue
│           └── stores/
│               └── admin.ts     # Admin state management
├── setup-dev.ps1         # Windows setup script
├── setup-dev.sh          # Linux/macOS setup script
├── REMOTE_SERVER_SETUP.md   # Remote deployment guide
└── DEPLOYMENT_GUIDE.md   # Server deployment guide
```

## Common Tasks

### Running Individual Watchers

```bash
# AFK watcher
python -m aw_watcher_afk

# Window watcher
python -m aw_watcher_window

# With testing mode
python -m aw_watcher_afk --testing
```

### Testing Registration

```bash
# Delete saved credentials to test registration dialog
# Windows:
del %APPDATA%\activitywatch\aw-client\user_credentials.json

# Linux/macOS:
rm ~/.config/activitywatch/aw-client/user_credentials.json

# Then start a watcher - registration dialog will appear
python -m aw_watcher_afk
```

### Viewing Logs

**Windows:**
```
%LOCALAPPDATA%\activitywatch\log\
```

**Linux/macOS:**
```
~/.local/share/activitywatch/log/
```

### Testing MongoDB Connection

```bash
# From Python
python -c "from pymongo import MongoClient; print(MongoClient('mongodb://localhost:27017').server_info())"

# From command line
mongosh --eval "db.adminCommand('ping')"
```

## Troubleshooting

### aw-qt Can't Find Modules

**Problem:** `Module aw-watcher-afk not found`

**Solution:** Run the setup script again:
```bash
.\setup-dev.ps1  # Windows
./setup-dev.sh   # Linux/macOS
```

### Registration Dialog Not Appearing

**Problem:** Watchers start but don't show registration

**Possible causes:**
1. Credentials already saved - delete `user_credentials.json` to test
2. Registration module not installed - run `pip install -e aw-client`
3. Server not in admin mode - check `.env` has `AW_ADMIN_MODE=true`

### MongoDB Connection Errors

**Problem:** `Failed to connect to MongoDB`

**Solutions:**
1. Install MongoDB: `sudo apt install mongodb` (Linux) or download from mongodb.com
2. Start MongoDB: `sudo systemctl start mongodb`
3. Check connection string in `.env`: `MONGODB_URI=mongodb://localhost:27017`

### Admin Login Fails

**Problem:** `Admin login error: bad auth`

**Solutions:**
1. Check MongoDB is running without authentication, or
2. Update `MONGODB_URI` with credentials: `mongodb://user:pass@localhost:27017`
3. Check admin was created - look for "Successfully created admin account" in server logs
4. Verify password in `.env` matches what you're entering

## Building for Production

### Build Server

```bash
cd aw-server-rust
cargo build --release --bin aw-server
# Binary at: ./target/release/aw-server
```

### Build Watchers (PyInstaller)

```bash
# AFK Watcher
cd aw-watcher-afk
pyinstaller aw-watcher-afk.spec

# Window Watcher
cd aw-watcher-window
pyinstaller aw-watcher-window.spec
```

### Package Everything

See `DEPLOYMENT_GUIDE.md` for complete packaging instructions.

## Contributing

When making changes:

1. Test locally first
2. Test with remote server configuration
3. Test registration flow
4. Verify admin dashboard shows correct data
5. Check logs for errors

## Support

For issues:
- Check server logs: `aw-server-rust` output
- Check watcher logs: `~/.local/share/activitywatch/log/`
- Check MongoDB logs: `/var/log/mongodb/`
- Review troubleshooting sections in this guide

