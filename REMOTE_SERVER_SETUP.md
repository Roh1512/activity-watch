# Remote Server Setup Guide

This guide explains how to set up ActivityWatch with a centralized remote server for multi-user monitoring.

## Architecture Overview

- **Central Server**: Runs `aw-server-rust` with MongoDB for centralized data storage
- **Client Machines**: Run only the watchers (`aw-watcher-afk`, `aw-watcher-window`) via `aw-qt`
- **Admin Dashboard**: Accessible via web browser at the server address

## Server Setup

### 1. Install MongoDB

```bash
# Ubuntu/Debian
sudo apt-get install mongodb

# Start MongoDB service
sudo systemctl start mongodb
sudo systemctl enable mongodb
```

### 2. Configure Server Environment

Create `.env` file in `aw-server-rust/` directory:

```env
# MongoDB Configuration
MONGODB_URI=mongodb://localhost:27017
MONGODB_DB=activitywatch

# JWT Secret (generate a secure random string!)
# Generate with: openssl rand -hex 32
AW_JWT_SECRET=your-super-secure-secret-key-change-this

# Server Configuration
AW_HOST=0.0.0.0  # Listen on all interfaces
AW_PORT=5600

# Admin Mode
AW_ADMIN_MODE=true
AW_REQUIRE_REGISTRATION=true

# Admin Credentials (created automatically on first startup)
AW_ADMIN_USERNAME=admin
AW_ADMIN_PASSWORD=your-secure-admin-password
```

### 3. Build and Run Server

```bash
cd aw-server-rust
cargo build --release --bin aw-server
./target/release/aw-server
```

The server will:
- Connect to MongoDB
- Auto-create the admin account from `.env`
- Start listening on port 5600 (all interfaces)

### 4. Firewall Configuration

Ensure port 5600 is accessible to client machines:

```bash
# Ubuntu/Debian
sudo ufw allow 5600/tcp

# CentOS/RHEL
sudo firewall-cmd --permanent --add-port=5600/tcp
sudo firewall-cmd --reload
```

## Client Setup

### 1. Configure Remote Server Connection

On each client machine, create/edit the config file:

**Windows**: `%APPDATA%\activitywatch\aw-client\aw-client.toml`  
**Linux/macOS**: `~/.config/activitywatch/aw-client/aw-client.toml`

```toml
# ActivityWatch Client Configuration

# Local server (default) - not used when remote_server is configured
[server]
hostname = "127.0.0.1"
port = "5600"

[client]
commit_interval = 10

# Remote Server Configuration (takes priority over [server])
# Uncomment and configure these lines:
[remote_server]
hostname = "your-server.example.com"  # Replace with your server address
port = "5600"
protocol = "http"  # or "https" if using SSL

# User credentials (set automatically during registration)
[user_credentials]
# Managed automatically, do not edit
```

### 2. Configure aw-qt to Skip Server Startup

Create/edit the aw-qt config file:

**Windows**: `%APPDATA%\activitywatch\aw-qt\aw-qt.toml`  
**Linux/macOS**: `~/.config/activitywatch/aw-qt/aw-qt.toml`

```toml
# aw-qt Configuration for Remote Server Setup

[aw-qt]
# Only start watchers, not the server
autostart_modules = ["aw-watcher-afk", "aw-watcher-window"]

[aw-qt-testing]
autostart_modules = ["aw-watcher-afk", "aw-watcher-window"]
```

### 3. Start Watchers

Run aw-qt:

```bash
python -m aw_qt
```

Or use command-line to specify modules:

```bash
python -m aw_qt --autostart-modules "aw-watcher-afk,aw-watcher-window"
```

### 4. User Registration

On first run, the watchers will show a registration dialog:
- Fill in: Name, Email, Department, Employee ID (optional), Manager (optional)
- Credentials are saved locally and encrypted
- User data is sent to the remote server

## Admin Dashboard

### 1. Access the Dashboard

Navigate to: `http://your-server.example.com:5600/admin/login`

### 2. Login

Use the admin credentials from your server's `.env` file:
- Username: `admin` (or your custom value)
- Password: Your secure password

### 3. Dashboard Features

- **Statistics**: Total users, active users today/week, events, buckets
- **User List**: View all registered users with name, email, IP, last active
- **User Activity**: Click on any user to see their detailed activity
- **User Management**: Enable/disable users as needed

## Configuration Priority

The system uses the following priority for determining the server address:

1. **Command-line arguments** (`--host`, `--port`) - Highest priority
2. **`[server]` config section** - If values are non-default
3. **`[remote_server]` config section** - For centralized setups
4. **Default** (`127.0.0.1:5600`) - Fallback

This allows flexible deployments:
- Development: Use defaults (localhost)
- Testing: Use command-line args
- Production: Use `[remote_server]` config

## Deployment Examples

### Example 1: Simple LAN Deployment

**Server** (192.168.1.100):
```bash
cd aw-server-rust
AW_HOST=0.0.0.0 ./target/release/aw-server
```

**Clients** (aw-client.toml):
```toml
[remote_server]
hostname = "192.168.1.100"
port = "5600"
protocol = "http"
```

### Example 2: Cloud Deployment with Domain

**Server** (with SSL via reverse proxy):
```bash
cd aw-server-rust
./target/release/aw-server  # Behind nginx/caddy
```

**Clients** (aw-client.toml):
```toml
[remote_server]
hostname = "activitywatch.company.com"
port = "443"
protocol = "https"
```

### Example 3: Docker Deployment

```dockerfile
FROM rust:latest
WORKDIR /app
COPY . .
RUN cargo build --release --bin aw-server
CMD ["./target/release/aw-server"]
```

```yaml
# docker-compose.yml
version: '3'
services:
  mongodb:
    image: mongo:latest
    volumes:
      - mongodb_data:/data/db
  
  activitywatch:
    build: .
    ports:
      - "5600:5600"
    environment:
      - MONGODB_URI=mongodb://mongodb:27017
      - MONGODB_DB=activitywatch
      - AW_JWT_SECRET=your-secret
      - AW_ADMIN_USERNAME=admin
      - AW_ADMIN_PASSWORD=password
      - AW_HOST=0.0.0.0
    depends_on:
      - mongodb

volumes:
  mongodb_data:
```

## Troubleshooting

### Watchers Can't Connect to Server

1. Check server is running: `curl http://your-server:5600/api/0/info`
2. Verify firewall allows port 5600
3. Check `aw-client.toml` has correct `[remote_server]` settings
4. Look at watcher logs for connection errors

### MongoDB Authentication Errors

1. Check MongoDB is running: `systemctl status mongodb`
2. Verify `MONGODB_URI` in `.env` file
3. For authenticated MongoDB, use: `mongodb://username:password@host:port`

### Admin Login Fails

1. Check server logs for initialization message
2. Verify admin was created: Check MongoDB `admins` collection
3. Ensure `AW_JWT_SECRET` is set in `.env`
4. Password might be incorrect - update `.env` and restart server

### Users Not Appearing in Dashboard

1. Verify user registered successfully (check watcher logs)
2. Check MongoDB `users` collection
3. Ensure watchers are sending user credentials in headers
4. Verify server admin API endpoints are accessible

## Security Considerations

1. **Use HTTPS in Production**: Set up a reverse proxy (nginx/caddy) with SSL
2. **Secure MongoDB**: Enable authentication and use strong passwords
3. **Strong JWT Secret**: Use `openssl rand -hex 32` to generate
4. **Strong Admin Password**: Use a password manager to generate
5. **Network Security**: Use VPN or firewall rules to restrict access
6. **Regular Updates**: Keep all components up to date

## Backup and Maintenance

### Backup MongoDB Data

```bash
# Backup
mongodump --db activitywatch --out /backup/activitywatch-$(date +%Y%m%d)

# Restore
mongorestore --db activitywatch /backup/activitywatch-20231201/activitywatch
```

### Monitor Server Health

```bash
# Check server status
curl http://localhost:5600/api/0/info

# Check MongoDB status
mongo --eval "db.stats()"

# View server logs
journalctl -u activitywatch-server -f
```

## Support

For issues or questions:
- Check server logs: `aw-server-rust` output
- Check watcher logs: `~/.local/share/activitywatch/log/`
- MongoDB logs: `/var/log/mongodb/`
- Review this guide's troubleshooting section

