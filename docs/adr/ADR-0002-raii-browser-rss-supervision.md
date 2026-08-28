# ADR-0002: RAII Supervised Browser Worker Pools & RSS Memory Bounds

## Status
Accepted

## Context
Headless browser automation (Chromium / CDP) is notoriously vulnerable to memory leaks and resource fragmentation. Long-running scraping processes that reuse browser instances or unmanaged tabs accumulate V8 heap fragmentation, detached DOM trees, and IPC socket buffers, eventually consuming 2–4 GB RSS per process and triggering operating system Out-Of-Memory (OOM) killer terminations.

## Decision
In `umbrust-browser`, we implement a supervised worker architecture wrapped in an RAII lease (`BrowserLease`). Each worker is isolated and actively monitored via `sysinfo` process polling. A worker is gracefully drained and terminated when:
1. It handles its maximum allocated request count (e.g. 500 requests).
2. It exceeds its process TTL (e.g. 3600 seconds).
3. Its Resident Set Size (RSS) memory exceeds the hard ceiling (e.g. 750 MB).

Upon release via `Drop`, if a worker is determined unhealthy, it is destroyed asynchronously and replaced with a fresh child process.

## Consequences
- **Positive**: Hard, deterministic memory ceiling per worker node under 24/7 scraping workloads.
- **Positive**: Zero unhandled browser crashes or OS OOM kills.
- **Negative**: Minor CPU overhead on process restart when workers recycle.
