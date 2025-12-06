import json
import os
import sys
import logging
from pathlib import Path
from urllib.parse import urlparse
from aw_core.config import load_config_toml

logger = logging.getLogger(__name__)

default_config = """
# ActivityWatch Client Configuration
# 
# For local server (default):
# The [server] section is used when running the server locally on the same machine.
#
# For remote/centralized server:
# Uncomment and configure the [remote_server] section to connect to a remote server.
# The remote_server section takes priority over [server] if configured.

[server]
hostname = "127.0.0.1"
port = "5600"

[client]
commit_interval = 10

[server-testing]
hostname = "127.0.0.1"
port = "5666"

[client-testing]
commit_interval = 5

# Remote Server Configuration (for centralized deployments)
# Uncomment and configure these settings to connect to a remote ActivityWatch server.
# When configured, this takes priority over [server] section above.
[remote_server]
# hostname = "activitywatch.example.com"
# port = "5600"
# protocol = "http"  # or "https" if your server uses SSL

# User Credentials (set automatically by registration process)
# These are managed by the registration dialog and should not be edited manually.
[user_credentials]
# user_id = ""
# user_token = ""
""".strip()


def get_embedded_server_url() -> tuple[str, str, str] | None:
    """
    Read embedded server URL from watcher-config.json file.
    Returns (hostname, port, protocol) or None if not found.
    """
    # Try to find watcher-config.json in common locations
    possible_paths = [
        # When installed via installer
        Path(os.path.dirname(sys.executable)) / "watcher-config.json",
        # When running from source/build directory
        Path(__file__).parent.parent.parent / "watcher-config.json",
        # In dist directory
        Path(__file__).parent.parent.parent.parent / "dist" / "watchers" / "watcher-config.json",
    ]
    
    # Also check if running from PyInstaller bundle
    if hasattr(sys, '_MEIPASS'):  # pylint: disable=protected-access
        meipass = getattr(sys, '_MEIPASS')
        possible_paths.insert(0, Path(meipass) / "watcher-config.json")
        # Also check parent directory of executable
        if hasattr(sys, 'executable'):
            possible_paths.insert(0, Path(sys.executable).parent / "watcher-config.json")
    
    for config_path in possible_paths:
        if config_path.exists():
            try:
                with open(config_path, 'r', encoding='utf-8') as f:
                    config = json.load(f)
                    server_url = config.get('server_url')
                    if server_url:
                        logger.info("Found embedded server URL: %s", server_url)
                        parsed = urlparse(server_url)
                        hostname = parsed.hostname or "127.0.0.1"
                        port = str(parsed.port) if parsed.port else ("443" if parsed.scheme == "https" else "5600")
                        protocol = parsed.scheme or "http"
                        return (hostname, port, protocol)
            except (json.JSONDecodeError, IOError, OSError) as e:
                logger.warning("Failed to read embedded config from %s: %s", config_path, e)
    
    return None


def load_config():
    config = load_config_toml("aw-client", default_config)
    
    # Check for embedded server URL first (highest priority)
    embedded_url = get_embedded_server_url()
    if embedded_url:
        hostname, port, protocol = embedded_url
        logger.info("Using embedded server URL: %s://%s:%s", protocol, hostname, port)
        # Override remote_server config with embedded values
        if "remote_server" not in config:
            config["remote_server"] = {}
        config["remote_server"]["hostname"] = hostname
        config["remote_server"]["port"] = port
        config["remote_server"]["protocol"] = protocol
    
    return config
