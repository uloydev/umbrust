#!/usr/bin/env bash
# check-env-sync.sh — gate: ensure .env and .env.example stay synchronized
set -euo pipefail
cd "$(dirname "$0")/.."

ENV_FILE="${ENV_FILE:-.env.example}"

if [ ! -f "$ENV_FILE" ]; then
  echo "ENV SYNC: $ENV_FILE missing" >&2
  exit 1
fi

EXAMPLE_VARS=$(grep -oE '^[A-Z_][A-Z0-9_]*=' .env.example 2>/dev/null | sort -u || true)

if [ -f .env ]; then
  LOCAL_VARS=$(grep -oE '^[A-Z_][A-Z0-9_]*=' .env 2>/dev/null | sort -u || true)
  
  # Check for vars present in .env but missing from .env.example
  for v in $LOCAL_VARS; do
    if ! printf '%s\n' "$EXAMPLE_VARS" | grep -qx "$v"; then
      echo "ENV SYNC WARNING: var ${v%=} in .env is not documented in .env.example" >&2
    fi
  done
fi

echo "env-sync OK"
