#!/usr/bin/env bash
# check-docs-code-sync.sh — verify code matches architecture docs & declarations
set -euo pipefail
cd "$(dirname "$0")/.."

fail=0
err() { echo "DOCS-CODE-SYNC ERROR: $1" >&2; fail=1; }

echo "Verifying crate manifests and structural alignment..."

# 1. Verify all crates exist
CRATES=(
  "umbrust-core"
  "umbrust-net"
  "umbrust-dom"
  "umbrust-browser"
  "umbrust-spider"
  "umbrust-cluster"
  "umbrust-cli"
  "umbrust-py"
)

for crate in "${CRATES[@]}"; do
  if [ ! -d "crates/$crate" ]; then
    err "Crate crates/$crate declared in ARCHITECTURE.md and PRD.md does not exist"
  fi
  if [ ! -f "crates/$crate/Cargo.toml" ]; then
    err "Manifest crates/$crate/Cargo.toml missing"
  fi
done

# 2. Check essential domain traits in umbrust-core
if ! grep -q "pub trait Fetcher" crates/umbrust-core/src/traits.rs 2>/dev/null; then
  err "Fetcher trait missing from umbrust-core/src/traits.rs"
fi

if ! grep -q "pub trait ClusterQueue" crates/umbrust-core/src/traits.rs 2>/dev/null; then
  err "ClusterQueue trait missing from umbrust-core/src/traits.rs"
fi

# 3. Check error taxonomy in umbrust-core
if ! grep -q "pub enum UmbrustError" crates/umbrust-core/src/error.rs 2>/dev/null; then
  err "UmbrustError enum missing from umbrust-core/src/error.rs"
fi

# 4. Check DOM RelocationEngine & SchemaContract
if ! grep -q "pub struct RelocationEngine" crates/umbrust-dom/src/adaptive.rs 2>/dev/null; then
  err "RelocationEngine missing from umbrust-dom/src/adaptive.rs"
fi

if ! grep -q "pub trait SchemaContract" crates/umbrust-dom/src/adaptive.rs 2>/dev/null; then
  err "SchemaContract missing from umbrust-dom/src/adaptive.rs"
fi

# 5. Check Browser pool & worker
if ! grep -q "pub struct BrowserPool" crates/umbrust-browser/src/pool.rs 2>/dev/null; then
  err "BrowserPool missing from umbrust-browser/src/pool.rs"
fi

if ! grep -q "pub struct SupervisedWorker" crates/umbrust-browser/src/pool.rs 2>/dev/null; then
  err "SupervisedWorker missing from umbrust-browser/src/pool.rs"
fi

# 6. Check AutoThrottleEngine in umbrust-spider
if ! grep -q "pub struct AutoThrottleEngine" crates/umbrust-spider/src/throttle.rs 2>/dev/null; then
  err "AutoThrottleEngine missing from umbrust-spider/src/throttle.rs"
fi

if [ "$fail" -ne 0 ]; then
  echo "docs-code sync gate FAILED" >&2
  exit 1
fi

echo "docs-code sync OK"
