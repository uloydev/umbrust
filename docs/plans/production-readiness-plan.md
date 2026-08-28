# Umbrust Production-Readiness Master Engineering Plan

**Status**: Active  
**Author**: Umbrust Systems Team (Tech Lead)  
**Target Quality Level**: 10/10 Enterprise Production-Ready

---

## 1. Executive Summary & Goals

Transform Umbrust from MVP/Alpha (6.5/10) to hardened, high-throughput distributed scraping engine (10/10):
1. Replace MVP stubs with production implementations (Redis Streams, CDP WebSocket loop, HTTP/2 framing).
2. Establish rigorous test safety nets (`proptest` DOM mutation suite, `wiremock` offline integration tests).
3. Integrate production observability (Prometheus `/metrics` exporter, structured JSON tracing).
4. Guarantee fault tolerance, zero memory leakage, and 0.0% data poisoning across continuous 24/7 cluster operations.

---

## 2. Phased Implementation Roadmap

### Phase 1: Distributed Queue & Stream Coordination (`umbrust-cluster`)
- **Objective**: Replace Redis list (`rpush`/`lpop`) with real Redis Streams (`XADD`, `XREADGROUP`, `XACK`, `XPENDING`, `XCLAIM`).
- **Technical Specs**:
  - `RedisClusterQueue`:
    - Auto-create stream and consumer group (`XGROUP CREATE ... MKSTREAM`).
    - Read batches via `XREADGROUP GROUP <group> <consumer> COUNT <batch> BLOCK <ms> STREAMS <key> >`.
    - Handle worker crash tolerance via background claim loop (`XPENDING` -> `XCLAIM` for tasks idle > 60s).
    - `acknowledge()` via `XACK`.
  - `DistributedBloomFilter`:
    - Multi-hash Bloom filter with Redis backing or shared memory sync for multi-node URL deduplication.
- **Verification Gate**:
  - Live Redis integration test testing 10,000 tasks, consumer crash injection, and `XCLAIM` task recovery.

---

### Phase 2: Asynchronous CDP WebSocket Controller (`umbrust-browser`)
- **Objective**: Replace HTTP driver fallback with full bidirectional WebSocket CDP event loop.
- **Technical Specs**:
  - Connect to browser WebSocket endpoint via `tokio-tungstenite`.
  - Implement full JSON-RPC 2.0 CDP dispatcher (`id` request/response routing via `tokio::sync::oneshot`).
  - Listen for streaming CDP events:
    - `Network.requestWillBeSent`: Track outbound URLs/headers.
    - `Network.responseReceived`: Extract status, MIME types, headers.
    - `Network.loadingFinished` -> `Network.getResponseBody`: Buffer XHR/Fetch payloads into `CapturedNetworkPayload`.
    - `Page.domContentEventFired` / `Page.loadEventFired`: Deterministic page load synchronization.
  - Lifecycle supervision: Enforce RSS memory ceiling and worker TTL with immediate termination and cleanup on crash.
- **Verification Gate**:
  - Integration test verifying headless Chrome CDP navigation and background JSON capture without memory leaks.

---

### Phase 3: Property-Based Testing & Test Safety Net (`umbrust-dom`, `umbrust-net`)
- **Objective**: Prove 0.0% data poisoning and resilient parser behavior.
- **Technical Specs**:
  - Add `proptest` / `quickcheck` dependency.
  - `test_proptest_dom_mutation`: Generate arbitrary HTML trees, mutate tag names/classes, assert `RelocationEngine` never emits invalid struct if schema validation constraints fail.
  - Add `wiremock` test server:
    - Mock 200 OK, 429 Too Many Requests, 503 Service Unavailable, and Cloudflare challenge pages.
    - Validate `AutoThrottleEngine` backoff curve (3x penalty convergence) under simulated HTTP load.
- **Verification Gate**:
  - 10,000 proptest iterations passing with zero panics or false-positive schema extractions.

---

### Phase 4: L4/L7 Transport & HTTP/2 Frame Tuning (`umbrust-net`)
- **Objective**: Maximize anti-bot bypass resilience.
- **Technical Specs**:
  - Implement custom TLS client builder selecting cipher suites, curves, and ALPN matching Chrome 128 / Firefox 124 / Safari 17.
  - Implement HTTP/2 connection pooling with custom frame parameters (`SETTINGS_HEADER_TABLE_SIZE`, `SETTINGS_INITIAL_WINDOW_SIZE`, `SETTINGS_MAX_FRAME_SIZE`).
  - Provide DoH resolver fallback (`Cloudflare` / `Quad9` DoH) to eliminate DNS leakage.
- **Verification Gate**:
  - Verification test asserting correct ALPN negotiation, header casing, and timeout handling.

---

### Phase 5: Spider Framework & Resilient Scheduler (`umbrust-spider`)
- **Objective**: Full spider lifecycle with checkpoints and concurrent execution.
- **Technical Specs**:
  - Tokio task pool scheduler bounded by semaphore concurrency.
  - Persistent checkpoint engine: serialize in-flight and visited URLs to disk/Redis on `SIGINT`/`SIGTERM` for graceful pause/resume.
  - Built-in templates: `CrawlSpider` (regex link extractor), `SitemapSpider` (XML parser), `ShopifySpider` (JSON API extractor).
  - Adaptive Proxy Pool with failure quarantine and success weight rebalancing.
- **Verification Gate**:
  - Unit & integration tests for checkpoint save/resume and proxy pool quarantine.

---

### Phase 6: Observability, CLI Shell, and MCP Server (`umbrust-cli`)
- **Objective**: Production metrics exporter and developer tooling.
- **Technical Specs**:
  - Prometheus metrics endpoint (`metrics-exporter-prometheus` on `:9000/metrics`):
    - `umbrust_requests_total` (labels: status, domain, proxy)
    - `umbrust_request_duration_seconds` (histogram)
    - `umbrust_browser_rss_bytes` (gauge per worker)
    - `umbrust_throttle_delay_ms` (gauge per domain)
  - Interactive scraping REPL (`umbrust shell`).
  - Worker cluster daemon (`umbrust worker --queue ...`).
- **Verification Gate**:
  - All workspace crates passing `make gate-check` with full test and lint coverage.

---

## 3. Engineering Invariants & Protocol

For every subsequent change:
1. **Plan First**: Document the target module's design, API contract, and failure modes before code modification.
2. **Safety Net**: Add unit/integration tests covering edge cases before or alongside implementation.
3. **Strict Gate Verification**: Run `make gate-check` (formatting, doc links, doc sync, type checks, clippy, unit tests) before considering any step complete.
