#!/bin/bash
set -e

echo "================================"
echo "Sentinel Database Connectivity Tests"
echo "================================"
echo ""

# Test 1: SQLite
echo "Test 1: SQLite Connectivity"
echo "----------------------------"
export DATABASE_URL="sqlite://./test_sqlite.db"
echo "Creating SQLite database..."
rm -f test_sqlite.db
sqlite3 test_sqlite.db < migrations/001_initial_schema.sql

echo "Verifying tables..."
TABLES=$(sqlite3 test_sqlite.db ".tables")
if [[ $TABLES == *"organizations"* ]] && [[ $TABLES == *"projects"* ]]; then
    echo "✅ SQLite: All tables created successfully"
else
    echo "❌ SQLite: Table creation failed"
    exit 1
fi

echo "Verifying default data..."
ORG_COUNT=$(sqlite3 test_sqlite.db "SELECT COUNT(*) FROM organizations;")
if [ "$ORG_COUNT" -eq "1" ]; then
    echo "✅ SQLite: Default data inserted successfully"
else
    echo "❌ SQLite: Default data insertion failed"
    exit 1
fi

rm -f test_sqlite.db
echo ""

# Test 2: PostgreSQL (requires Docker)
echo "Test 2: PostgreSQL Connectivity"
echo "--------------------------------"
if ! command -v docker &> /dev/null; then
    echo "⚠️  Docker not found, skipping PostgreSQL test"
    echo "   To test PostgreSQL, install Docker and run:"
    echo "   docker-compose up -d postgres"
    echo "   SENTINEL__DATABASE__URL=postgres://sentinel:sentinel@localhost:5432/sentinel cargo test"
else
    echo "Starting PostgreSQL container..."
    docker-compose up -d postgres

    echo "Waiting for PostgreSQL to be ready..."
    for i in {1..30}; do
        if docker-compose exec -T postgres pg_isready -U sentinel &> /dev/null; then
            echo "✅ PostgreSQL: Container is ready"
            break
        fi
        if [ $i -eq 30 ]; then
            echo "❌ PostgreSQL: Timeout waiting for database"
            exit 1
        fi
        sleep 1
    done

    echo ""
    echo "Note: PostgreSQL requires schema adaptation for production use."
    echo "The current SQL schema uses SQLite syntax. For PostgreSQL, you should:"
    echo "  1. Replace INTEGER PRIMARY KEY AUTOINCREMENT with SERIAL PRIMARY KEY"
    echo "  2. Replace INSERT OR IGNORE with INSERT ... ON CONFLICT DO NOTHING"
    echo ""
    echo "To test with the running PostgreSQL:"
    echo "  SENTINEL__DATABASE__URL=postgres://sentinel:sentinel@localhost:5432/sentinel cargo run"

    docker-compose down
fi

echo ""
echo "================================"
echo "Database Tests Complete!"
echo "================================"
