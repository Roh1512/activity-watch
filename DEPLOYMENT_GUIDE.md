# ActivityWatch Central Monitoring System - Deployment Guide

## Overview

This guide covers the deployment of ActivityWatch with central admin monitoring capabilities. The system allows administrators to monitor multiple users' activity from a central server using MongoDB as the database backend.

## Architecture

- **MongoDB**: Central database for storing user data, activity events, and admin accounts
- **aw-server-rust**: ActivityWatch server with admin API and MongoDB support
- **aw-watcher-\***: Client watchers that register users and send data to central server
- **aw-webui**: Web interface with admin dashboard

## Prerequisites

### Server Requirements

- Linux/macOS/Windows Server
- 4GB RAM minimum (8GB recommended)
- 20GB storage minimum
- MongoDB 4.4 or higher
- Rust 1.70+ (for building from source)

### Network Requirements

- Port 5600 (or custom port) open for HTTP connections
- Port 27017 for MongoDB (if using remote MongoDB)
- HTTPS recommended for production (use reverse proxy)

## Installation Steps

### 1. Install MongoDB

#### Ubuntu/Debian

```bash
# Import MongoDB public GPG key
wget -qO - https://www.mongodb.org/static/pgp/server-6.0.asc | sudo apt-key add -

# Create list file for MongoDB
echo "deb [ arch=amd64,arm64 ] https://repo.mongodb.org/apt/ubuntu focal/mongodb-org/6.0 multiverse" | sudo tee /etc/apt/sources.list.d/mongodb-org-6.0.list

# Install MongoDB
sudo apt-get update
sudo apt-get install -y mongodb-org

# Start MongoDB
sudo systemctl start mongod
sudo systemctl enable mongod
```

#### macOS

```bash
brew tap mongodb/brew
brew install mongodb-community
brew services start mongodb-community
```

#### Windows

Download and install from: https://www.mongodb.com/try/download/community

### 2. Initialize Database

Run the initialization script:

```bash
cd aw-server-rust/scripts
chmod +x init_admin_db.sh
./init_admin_db.sh
```

Follow the prompts to create the initial admin account.

### 3. Configure ActivityWatch Server

Edit the server configuration file (`~/.config/activitywatch/config.toml`):

```toml
[server]
hostname = "0.0.0.0"  # Listen on all interfaces
port = 5600

# Enable admin mode and MongoDB
[mongodb]
uri = "mongodb://localhost:27017"
database = "activitywatch"

admin_mode = true
require_registration = true
```

Set the JWT secret environment variable (generate a secure random string):

```bash
export AW_JWT_SECRET="your-super-secret-jwt-key-change-this-in-production"
```

### 4. Build and Start Server

```bash
cd aw-server-rust
cargo build --release --features mongodb_support
./target/release/aw-server
```

Or for development:

```bash
cargo run --features mongodb_support
```

### 5. Create Initial Admin Account

```bash
curl -X POST http://localhost:5600/api/0/admin/init \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"change-this-password"}'
```

### 6. Configure Client Watchers

On each client machine, watchers will need to register on first run. The registration dialog will appear automatically.

Alternatively, pre-configure credentials in `~/.config/activitywatch-client/config.toml`:

```toml
[remote_server]
enabled = true
host = "your-server-ip-or-domain"
port = 5600
protocol = "http"  # Use "https" in production

[user_credentials]
user_id = "user-id-from-registration"
user_token = "user-token-from-registration"
```

## Production Deployment

### Security Best Practices

1. **Use HTTPS**: Set up a reverse proxy (nginx/Apache) with SSL/TLS
2. **Change Default Credentials**: Update admin password immediately
3. **Firewall Configuration**: Restrict MongoDB access to localhost only
4. **JWT Secret**: Use a strong, randomly generated JWT secret
5. **MongoDB Authentication**: Enable MongoDB authentication

### MongoDB Security

Edit `/etc/mongod.conf`:

```yaml
security:
  authorization: enabled

net:
  bindIp: 127.0.0.1 # Only allow local connections
```

Create MongoDB admin user:

```javascript
use admin
db.createUser({
  user: "awadmin",
  pwd: "secure-password",
  roles: [ { role: "readWrite", db: "activitywatch" } ]
})
```

Update server config to use authentication:

```toml
mongodb_uri = "mongodb://awadmin:secure-password@localhost:27017/activitywatch"
```

### Nginx Reverse Proxy Configuration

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

    ssl_certificate /path/to/cert.pem;
    ssl_certificate_key /path/to/key.pem;

    location / {
        proxy_pass http://localhost:5600;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

### SystemD Service

Create `/etc/systemd/system/activitywatch-server.service`:

```ini
[Unit]
Description=ActivityWatch Central Monitoring Server
After=network.target mongod.service

[Service]
Type=simple
User=activitywatch
WorkingDirectory=/opt/activitywatch
Environment="AW_JWT_SECRET=your-secret-key"
ExecStart=/opt/activitywatch/aw-server-rust/target/release/aw-server
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:

```bash
sudo systemctl enable activitywatch-server
sudo systemctl start activitywatch-server
```

### Docker Deployment

Create `docker-compose.yml`:

```yaml
version: "3.8"

services:
  mongodb:
    image: mongo:6.0
    container_name: aw-mongodb
    volumes:
      - mongodb_data:/data/db
    environment:
      MONGO_INITDB_ROOT_USERNAME: root
      MONGO_INITDB_ROOT_PASSWORD: secure-password
    networks:
      - aw-network

  activitywatch:
    build:
      context: .
      dockerfile: Dockerfile
    container_name: aw-server
    ports:
      - "5600:5600"
    environment:
      MONGODB_URI: "mongodb://root:secure-password@mongodb:27017"
      AW_JWT_SECRET: "your-secret-key"
    depends_on:
      - mongodb
    networks:
      - aw-network

volumes:
  mongodb_data:

networks:
  aw-network:
    driver: bridge
```

## Client Configuration

### Automatic Registration

When watchers start for the first time, they will display a registration dialog. Users should provide:

- Name
- Email
- Department (optional)
- Employee ID (optional)
- Manager (optional)

The watcher will receive a `user_id` and `user_token` which are stored securely.

### Manual Registration via API

```bash
curl -X POST http://your-server:5600/api/0/register \
  -H 'Content-Type: application/json' \
  -d '{
    "name": "John Doe",
    "email": "john@company.com",
    "department": "Engineering",
    "employee_id": "EMP001"
  }'
```

Response:

```json
{
  "user_id": "uuid-here",
  "user_token": "token-here",
  "message": "Registration successful"
}
```

## Admin Dashboard

Access the admin dashboard at: `https://your-server/admin/login`

### Features

- **Dashboard Statistics**: Total users, active users, events
- **User Management**: View all registered users, enable/disable tracking
- **User Activity**: View detailed activity for individual users
- **Export Data**: Download user activity data in JSON format

### Default Admin Credentials

- Username: `admin`
- Password: (set during initialization)

**⚠️ Change the default password immediately after first login!**

## Monitoring and Maintenance

### Database Backup

```bash
# Backup MongoDB
mongodump --uri="mongodb://localhost:27017/activitywatch" --out=/backup/aw-$(date +%Y%m%d)

# Restore
mongorestore --uri="mongodb://localhost:27017/activitywatch" /backup/aw-20240101
```

### Log Files

Server logs are stored in:

- `~/.local/share/activitywatch/log/` (development)
- `/var/log/activitywatch/` (production)

### Health Check

```bash
# Check server status
curl http://localhost:5600/api/0/info

# Check admin authentication
curl -H "Authorization: Bearer $TOKEN" http://localhost:5600/api/0/admin/dashboard
```

## Troubleshooting

### Server Won't Start

1. Check MongoDB is running: `sudo systemctl status mongod`
2. Verify config file syntax
3. Check logs: `tail -f ~/.local/share/activitywatch/log/aw-server-rust.log`

### Clients Can't Connect

1. Verify firewall allows port 5600
2. Check server is listening on correct interface: `netstat -tulpn | grep 5600`
3. Test connectivity: `curl http://server-ip:5600/api/0/info`

### Registration Fails

1. Check MongoDB connection
2. Verify `require_registration` is enabled in config
3. Check server logs for errors

### Admin Login Fails

1. Verify JWT_SECRET environment variable is set
2. Check token hasn't expired (tokens expire after 1 hour)
3. Ensure admin account was created properly

## Scaling Considerations

### For Large Deployments (100+ Users)

1. **MongoDB Replica Set**: Set up MongoDB replication for high availability
2. **Load Balancing**: Use multiple server instances behind a load balancer
3. **Database Indexing**: Monitor and optimize MongoDB indexes
4. **Data Retention**: Implement automatic cleanup of old events

```javascript
// Example: Delete events older than 90 days
db.events.deleteMany({
  timestamp: { $lt: new Date(Date.now() - 90 * 24 * 60 * 60 * 1000) },
});
```

### Monitoring

Use MongoDB monitoring tools:

- MongoDB Atlas (cloud)
- MongoDB Ops Manager (self-hosted)
- Prometheus + Grafana

## Building Watcher Installer

To distribute watchers to client machines, you need to build a Windows installer that packages the watchers with your server URL embedded.

### Prerequisites

- Windows machine (or Windows VM) for building the installer
- Python 3.8+ with PyInstaller installed
- Inno Setup 5 or 6 installed
- PowerShell

### Build Process

1. **Set the server URL environment variable:**

```powershell
$env:AW_SERVER_URL = "https://your-server.com"
# Or for HTTP:
# $env:AW_SERVER_URL = "http://your-server.com:5600"
```

2. **Run the build script:**

```powershell
.\scripts\build-watcher-installer.ps1
```

The script will:

- Build `aw-watcher-afk`, `aw-watcher-window`, and `aw-qt` with PyInstaller
- Create an embedded config file (`watcher-config.json`) with your server URL
- Package everything into an Inno Setup installer
- Output: `dist/activitywatch-watchers-setup.exe`

3. **Copy installer to server:**

```powershell
# Create installers directory
New-Item -ItemType Directory -Force -Path "aw-server-rust\dist\installers"

# Copy installer
Copy-Item "dist\activitywatch-watchers-setup.exe" -Destination "aw-server-rust\dist\installers\"
```

### Installer Features

The installer includes:

- **aw-watcher-afk**: Tracks user activity/inactivity
- **aw-watcher-window**: Tracks active window and application
- **aw-qt**: System tray application with master enable/disable toggle
- **Embedded server URL**: Pre-configured to connect to your server
- **Registration dialog**: Shows on first run for user registration/login

### Client Installation

1. Download the installer from the web UI home page (admin login required)
2. Run `activitywatch-watchers-setup.exe` on the client machine
3. Installer places files in `%LOCALAPPDATA%\ActivityWatch\Watchers`
4. On first run, registration/login dialog appears
5. After registration, watchers start automatically and connect to your server

### Tray Icon Features

The tray icon provides:

- **Master Toggle**: Enable/Disable all tracking with one click
- **Module Management**: Individual control over each watcher
- **Status Indicators**: Visual feedback when tracking is disabled
- **Persistent State**: Tracking state persists across restarts

### Build Integration

To automatically build the installer during server deployment, add to your build script:

```powershell
# In your server build/deployment script
if ($env:AW_SERVER_URL) {
    Write-Host "Building watcher installer..."
    .\scripts\build-watcher-installer.ps1

    # Ensure installers directory exists
    $installerDir = "aw-server-rust\dist\installers"
    New-Item -ItemType Directory -Force -Path $installerDir | Out-Null

    # Copy installer
    Copy-Item "dist\activitywatch-watchers-setup.exe" -Destination "$installerDir\" -ErrorAction SilentlyContinue
} else {
    Write-Host "Warning: AW_SERVER_URL not set, skipping watcher installer build"
}
```

### Troubleshooting

**Installer build fails:**

- Ensure PyInstaller is installed: `pip install pyinstaller`
- Check that all watcher dependencies are installed
- Verify Inno Setup is installed and in PATH

**Installer not found on server:**

- Check that installer was copied to `dist/installers/` directory
- Verify file permissions allow server to read the file
- Check server logs for file path resolution

**Clients can't connect:**

- Verify server URL in `watcher-config.json` is correct
- Check firewall rules allow connections to server
- Ensure server is accessible from client network

## Support

For issues and questions:

- GitHub Issues: https://github.com/ActivityWatch/activitywatch
- Forum: https://forum.activitywatch.net
- Documentation: https://docs.activitywatch.net

## License

ActivityWatch is open source software licensed under the Mozilla Public License 2.0.
