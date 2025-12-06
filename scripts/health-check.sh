#!/bin/bash
# ActivityWatch Server Health Check Script
# This script checks if the server is running and restarts it if necessary

set -e

SERVER_URL="${SERVER_URL:-http://localhost:5600}"
SERVICE_NAME="${SERVICE_NAME:-activitywatch-server}"
MAX_RESTART_ATTEMPTS="${MAX_RESTART_ATTEMPTS:-3}"
LOG_FILE="${LOG_FILE:-/var/log/activitywatch/health-check.log}"

# Create log directory if it doesn't exist
mkdir -p "$(dirname "$LOG_FILE")"

log_message() {
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] $1" | tee -a "$LOG_FILE"
}

check_server() {
    # Check if server responds to health check endpoint
    if curl -f -s "$SERVER_URL/api/0/info" > /dev/null 2>&1; then
        return 0
    else
        return 1
    fi
}

restart_service() {
    log_message "Attempting to restart $SERVICE_NAME..."
    if systemctl restart "$SERVICE_NAME"; then
        log_message "Service restarted successfully"
        # Wait a bit for service to start
        sleep 5
        
        # Verify it's running
        if systemctl is-active --quiet "$SERVICE_NAME"; then
            log_message "Service is now active"
            return 0
        else
            log_message "ERROR: Service restart failed - service is not active"
            return 1
        fi
    else
        log_message "ERROR: Failed to restart service"
        return 1
    fi
}

# Main health check
log_message "Starting health check for $SERVER_URL"

if check_server; then
    log_message "Server is healthy"
    exit 0
else
    log_message "WARNING: Server health check failed"
    
    # Check if service is running
    if systemctl is-active --quiet "$SERVICE_NAME"; then
        log_message "Service is running but not responding - attempting restart"
    else
        log_message "Service is not running - attempting to start"
    fi
    
    # Attempt restart
    attempt=1
    while [ $attempt -le $MAX_RESTART_ATTEMPTS ]; do
        log_message "Restart attempt $attempt of $MAX_RESTART_ATTEMPTS"
        
        if restart_service; then
            # Wait and verify server is responding
            sleep 10
            if check_server; then
                log_message "Server is now healthy after restart"
                exit 0
            else
                log_message "Server restarted but still not responding"
            fi
        fi
        
        attempt=$((attempt + 1))
        if [ $attempt -le $MAX_RESTART_ATTEMPTS ]; then
            sleep 5
        fi
    done
    
    log_message "ERROR: Failed to restore server health after $MAX_RESTART_ATTEMPTS attempts"
    exit 1
fi

