#!/bin/sh
# Checks every SQL query against a database and writes the result to `.sqlx`, so that later builds
# need no database. With `--check` it only says whether that folder is up to date.
set -eu

# An existing DATABASE_URL is ignored on purpose: it may point at a real database.
DATABASE_URL="${SQLX_CHECK_DATABASE_URL:-postgres://postgres:local@localhost:5440/vilearnest_test_sqlx}"
SQLX_OFFLINE=false
export DATABASE_URL SQLX_OFFLINE

cargo sqlx database setup --source services/api/migrations
cargo sqlx prepare --workspace "$@"
