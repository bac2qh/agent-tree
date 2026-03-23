#!/bin/bash
# Slower mock session for testing — runs longer to exercise polling and idle detection.

echo "Starting database migration analysis..."
sleep 2

echo "> Reading migrations/001_initial.sql"
sleep 1
echo "  OK"
sleep 1

echo "Database is running PostgreSQL 15.4. Examining current schema..."
sleep 3

echo "> Running: psql -c 'SELECT version();'"
sleep 2
echo "  OK - PostgreSQL 15.4"
sleep 1

echo "Planning migration steps..."
sleep 3

echo "> Edit: migrations/002_add_columns.sql"
sleep 1
echo "  OK"
sleep 1

echo "Migration complete. Added new columns and indexes."
echo "Session finished."
