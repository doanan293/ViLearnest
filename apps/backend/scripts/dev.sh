#!/bin/sh
# Starts the API for local work, with the local database unless `.env` names another one. Only the
# local database is migrated from here.
set -eu

LOCAL_DATABASE=postgres://postgres:local@localhost:5432/vilearnest
export APP_ENV="${APP_ENV:-development}" DATABASE_URL="${DATABASE_URL:-$LOCAL_DATABASE}"
cd "$(dirname "$0")/.."
if [ "$DATABASE_URL" = "$LOCAL_DATABASE" ]; then cargo run --quiet --locked --bin migrate; fi
exec cargo run --quiet --locked --bin backend-http
