#!/bin/bash
# ActivityWatch MongoDB Backup Script
# This script backs up the MongoDB database and retains backups for 30 days

set -e

BACKUP_DIR="${BACKUP_DIR:-/backup/activitywatch}"
MONGODB_URI="${MONGODB_URI:-mongodb://localhost:27017}"
DATABASE_NAME="${DATABASE_NAME:-activitywatch}"
RETENTION_DAYS="${RETENTION_DAYS:-30}"

DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_PATH="$BACKUP_DIR/aw-$DATE"

echo "========================================="
echo "ActivityWatch Database Backup"
echo "========================================="
echo "Backup directory: $BACKUP_DIR"
echo "Database: $DATABASE_NAME"
echo "Backup path: $BACKUP_PATH"
echo ""

# Create backup directory if it doesn't exist
mkdir -p "$BACKUP_DIR"

# Perform backup
echo "Starting backup..."
mongodump --uri="$MONGODB_URI" --db="$DATABASE_NAME" --out="$BACKUP_PATH"

if [ $? -eq 0 ]; then
    echo "✓ Backup completed successfully"
    echo "Backup location: $BACKUP_PATH"
    
    # Compress backup
    echo "Compressing backup..."
    tar -czf "$BACKUP_PATH.tar.gz" -C "$BACKUP_DIR" "aw-$DATE"
    if [ $? -eq 0 ]; then
        echo "✓ Backup compressed: $BACKUP_PATH.tar.gz"
        # Remove uncompressed backup
        rm -rf "$BACKUP_PATH"
    fi
    
    # Clean up old backups (keep only last N days)
    echo "Cleaning up backups older than $RETENTION_DAYS days..."
    find "$BACKUP_DIR" -type f -name "aw-*.tar.gz" -mtime +$RETENTION_DAYS -delete
    find "$BACKUP_DIR" -type d -name "aw-*" -mtime +$RETENTION_DAYS -exec rm -rf {} + 2>/dev/null || true
    
    echo ""
    echo "========================================="
    echo "Backup completed successfully!"
    echo "========================================="
else
    echo "ERROR: Backup failed!"
    exit 1
fi

