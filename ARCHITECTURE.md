# Umbrust System Architecture & Engineering Specifications

Reference the core system PRD in `PRD.md`.

## System Overview
Umbrust is a high-throughput, anti-bot resilient distributed scraping engine in Rust (1.78+). It delivers architectural superiority over Python-based alternatives (e.g. Scrapling) across speed, memory safety, anti-bot mimicry, distributed scaling, and data integrity.

## Crate Layout & Invariants
- `crates/umbrust-core`: Core traits (`Fetcher`, `ClusterQueue`), shared structs (`RequestSpec`, `RawResponse`, `CapturedNetworkPayload`), error enums (`UmbrustError`).
- `crates/umbrust-net`: BoringSSL TLS impersonation (Chrome128, Firefox124, Safari17, JA4/ALPN), HTTP/2 frame tuning, DoH resolver, QUIC/HTTP/3.
- `crates/umbrust-dom`: Zero-copy DOM parsing (`tl`), SIMD element distance relocation, `validator` schema contracts (0% silent data poisoning), zero-alloc RAG LLM Markdown extraction.
- `crates/umbrust-browser`: Supervised RAII headless browser pool, process RSS memory monitoring (`sysinfo`), auto-recycling, CDP command pipeline, background XHR/Fetch JSON capture.
- `crates/umbrust-spider`: Tokio work-stealing concurrency, EMA AutoThrottle with 3x rate-limit backoff, Adaptive Proxy Pool with latency/health quarantine, Spider Templates (`CrawlSpider`, `SitemapSpider`, `ShopifySpider`).
- `crates/umbrust-cluster`: Redis Streams coordination, distributed queueing, distributed Bloom filter deduplication.
- `crates/umbrust-cli`: Main executable binary, interactive scraping shell, worker daemon, and MCP AI server.

## Architectural Advantages Over Scrapling
1. **0.0% Data Poisoning**: Heuristic candidate nodes are validated against strict `validator` schemas. Bad layout relocations are rejected rather than committed.
2. **Deterministic Browser Memory (OOM Prevention)**: RAII browser permits monitor Linux process RSS; workers are drained and recycled before hitting OOM thresholds.
3. **Multi-Node Distributed Clustering**: Native Redis Streams queues and distributed Bloom filters replace single-process or disk-only crawl state.
4. **Zero-Copy Markdown / RAG Engine**: Native DOM-to-Markdown converter for LLM agents without Python string allocation bottlenecks.
5. **Native BoringSSL TLS/JA4 Handshakes**: Low-level C/Rust TLS configuration without Python/CFFI indirection.

## Quality & Pre-Commit Gates
- `make check`: Type check across all workspace crates
- `make test`: Run all workspace unit and integration tests
- `make lint`: Run clippy with `-D warnings`
- `make fmt-check`: Ensure rustfmt standards
- `make gate-check`: Run entire suite in sequence

## Engineering Roadmap & Plans
- Production Roadmap: `docs/plans/production-readiness-plan.md`
- Concurrency & Performance Remediation Plan: `docs/plans/remediation-plan-2026-08-28.md`
