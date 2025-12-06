# ActivityWatch with Admin Monitoring - Quick Start

This is a modified version of ActivityWatch with centralized admin monitoring capabilities.

## What's New

✅ **Multi-User Tracking** - Each user registers with name, email, and details  
✅ **Admin Dashboard** - View all users and their activity from a web interface  
✅ **MongoDB Storage** - Centralized data storage for all users  
✅ **Remote Server Support** - Deploy server separately, watchers connect remotely  
✅ **JWT Authentication** - Secure admin and user authentication  
✅ **Auto Admin Setup** - Admin account created automatically from environment variables  

## Setup in 3 Steps

### Step 1: Install Modules

**Run the setup script:**

```powershell
# Windows (PowerShell)
.\setup-dev.ps1

# Linux/macOS
chmod +x setup-dev.sh
./setup-dev.sh
```

This installs all ActivityWatch modules in development mode.

### Step 2: Configure Server

**Edit `aw-server-rust/.env`:**

```env
MONGODB_URI=mongodb://localhost:27017
MONGODB_DB=activitywatch
AW_JWT_SECRET=your-secret-key-here
AW_ADMIN_USERNAME=admin
AW_ADMIN_PASSWORD=your-password
AW_ADMIN_MODE=true
AW_REQUIRE_REGISTRATION=true
```

**Start MongoDB** (if not already running):
```bash
# Linux
sudo systemctl start mongodb

# macOS
brew services start mongodb-community

# Windows - Download from mongodb.com and run as service
```

### Step 3: Run Everything

**Terminal 1 - Start Server:**
```bash
cd aw-server-rust
cargo run --bin aw-server
```

**Terminal 2 - Start Watchers:**
```bash
python -m aw_qt
```

On first run, you'll see a **registration dialog** - fill in your details!

## Access Points

- **User Dashboard**: http://localhost:5600
- **Admin Login**: http://localhost:5600/admin/login
- **Admin Dashboard**: View all users, their activity, statistics

## Remote Server Setup (Optional)

For centralized deployments where server runs on a different machine:

### On Server Machine

1. Configure `.env` as shown above
2. Set `AW_HOST=0.0.0.0` to listen on all interfaces
3. Run server: `./target/release/aw-server`

### On Client Machines

1. **Edit:** `~/.config/activitywatch/aw-client/aw-client.toml`
```toml
[server]
hostname = "your-server.example.com"
port = "5600"
```

2. **Edit:** `~/.config/activitywatch/aw-qt/aw-qt.toml`
```toml
[aw-qt]
autostart_modules = ["aw-watcher-afk", "aw-watcher-window"]
```

3. **Run:** `python -m aw_qt`

## Documentation

- **`DEVELOPMENT.md`** - Development setup, testing, troubleshooting
- **`REMOTE_SERVER_SETUP.md`** - Centralized deployment guide
- **`DEPLOYMENT_GUIDE.md`** - Production deployment instructions
- **`aw-server-rust/env.example`** - All environment variable options

## Troubleshooting

### aw-qt can't find modules
→ Run `.\setup-dev.ps1` again

### MongoDB connection error
→ Make sure MongoDB is running: `sudo systemctl start mongodb`  
→ Check `MONGODB_URI` in `.env`

### Admin login fails
→ Check server logs for "Successfully created admin account"  
→ Verify password in `.env` matches login

### Registration dialog doesn't appear
→ Delete `~/.config/activitywatch/aw-client/user_credentials.json` to test again

## Features

### For Users
- Register once with name, email, department
- Activity tracked automatically
- Data sent to centralized server
- Secure credential storage

### For Admins
- Login at `/admin/login`
- View dashboard with statistics
- See all registered users
- Click on users to view their activity
- Enable/disable user tracking
- Monitor IP addresses and last active times

## Support

Check the comprehensive guides:
- Development issues → `DEVELOPMENT.md`
- Deployment questions → `DEPLOYMENT_GUIDE.md` or `REMOTE_SERVER_SETUP.md`
- Configuration → `aw-server-rust/env.example` and config files

Enjoy your centralized activity monitoring! 🎉

