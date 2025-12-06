#!/bin/bash

# ActivityWatch Admin Database Initialization Script
# This script initializes the MongoDB database for the ActivityWatch central monitoring system

set -e

echo "================================================="
echo "ActivityWatch Admin Database Initialization"
echo "================================================="
echo ""

# Configuration
MONGODB_URI="${MONGODB_URI:-mongodb://localhost:27017}"
DATABASE_NAME="${DATABASE_NAME:-activitywatch}"

echo "MongoDB URI: $MONGODB_URI"
echo "Database Name: $DATABASE_NAME"
echo ""

# Check if mongosh is installed
if ! command -v mongosh &> /dev/null; then
    echo "Error: mongosh (MongoDB Shell) is not installed."
    echo "Please install MongoDB Shell from: https://www.mongodb.com/try/download/shell"
    exit 1
fi

echo "✓ MongoDB Shell found"
echo ""

# Prompt for admin credentials
read -p "Enter admin username (default: admin): " ADMIN_USERNAME
ADMIN_USERNAME="${ADMIN_USERNAME:-admin}"

read -sp "Enter admin password: " ADMIN_PASSWORD
echo ""

if [ -z "$ADMIN_PASSWORD" ]; then
    echo "Error: Admin password cannot be empty"
    exit 1
fi

echo ""
echo "Creating database and collections..."

# Create MongoDB initialization script
cat > /tmp/aw_init.js << EOF
// Switch to ActivityWatch database
db = db.getSiblingDB('$DATABASE_NAME');

// Create collections if they don't exist
db.createCollection('admins');
db.createCollection('users');
db.createCollection('buckets');
db.createCollection('events');

// Create indexes
print('Creating indexes...');

// Admin indexes
db.admins.createIndex({ username: 1 }, { unique: true });

// User indexes
db.users.createIndex({ email: 1 }, { unique: true });
db.users.createIndex({ user_id: 1 }, { unique: true });

// Bucket indexes
db.buckets.createIndex({ name: 1 }, { unique: true });
db.buckets.createIndex({ user_id: 1 });

// Event indexes
db.events.createIndex({ bucket_id: 1 });
db.events.createIndex({ timestamp: 1 });
db.events.createIndex({ bucket_id: 1, timestamp: -1 });

print('✓ Indexes created');
print('');

print('Database initialization complete!');
EOF

# Execute MongoDB initialization
mongosh "$MONGODB_URI" /tmp/aw_init.js

# Clean up temp file
rm /tmp/aw_init.js

echo ""
echo "✓ Database and collections created"
echo ""

echo "================================================="
echo "Database initialization complete!"
echo ""
echo "Next steps:"
echo "1. Start the ActivityWatch server with MongoDB enabled:"
echo "   MONGODB_URI=$MONGODB_URI cargo run --features mongodb_support"
echo ""
echo "2. Create the initial admin account by making a POST request:"
echo "   curl -X POST http://localhost:5600/api/0/admin/init \\"
echo "     -H 'Content-Type: application/json' \\"
echo "     -d '{\"username\":\"$ADMIN_USERNAME\",\"password\":\"$ADMIN_PASSWORD\"}'"
echo ""
echo "3. Access the admin panel at:"
echo "   http://localhost:5600/admin/login"
echo "================================================="

