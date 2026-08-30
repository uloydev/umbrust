# Umbrust System Integration Testing (SIT) Master Test Plan

**Role:** Senior QA Systems Integration Engineer  
**Product:** Umbrust Enterprise Anti-Bot Resilient Distributed Scraping Engine  
**Version:** 0.1.0  
**Status:** Active / Production Baseline  

---

## 1. Executive Summary & Integration Architecture

Umbrust is a high-throughput, anti-bot resilient distributed scraping engine written in pure Rust (1.78+) with Model Context Protocol (MCP) server integration, PyO3 Python bindings, and an embedded Web Studio control plane (Axum + SeaORM + React 19).

This document establishes the **System Integration Testing (SIT)** specification. Every test case verifies real component-to-component boundaries, distributed concurrency invariants, failure domain isolation, and anti-poisoning contracts without mocked stubs or simplified shortcuts.

```
                                  [ SIT Test Orchestration ]
                                               │
             ┌─────────────────────────────────┼────────────────────────────────┐
             ▼                                 ▼                                ▼
     ┌───────────────┐                 ┌───────────────┐                ┌───────────────┐
     │ Mock Network  │                 │ Cluster Infra │                │ Browser Grid  │
     │ WireMock /    │                 │ Redis Cluster │                │ Headless      │
     │ DoH Stub      │                 │ Postgres/SQL  │                │ Chromium/CDP  │
     └───────┬───────┘                 └───────┬───────┘                └───────┬───────┘
             │                                 │                                │
             └─────────────────► [ Umbrust Engine Under Test ] ◄────────────────┘
                                 ├── umbrust-net     ├── umbrust-cluster
                                 ├── umbrust-dom     ├── umbrust-ui (Axum/SeaORM)
                                 ├── umbrust-browser ├── umbrust-ui/ui (React 19)
                                 ├── umbrust-spider  ├── umbrust-cli / MCP / PyO3
```

---

## 2. SIT Coverage & Traceability Matrix

| Suite ID | Subsystem Integration Boundary | Core Invariants Verified | Total Cases |
| :--- | :--- | :--- | :--- |
| **SIT-NET-01..09** | `umbrust-net` ↔ BoringSSL ↔ DoH ↔ Proxies | JA4/ALPN mimicry, DoH leak prevention, connection pooling, proxy failover, QUIC, client hints | 9 Cases |
| **SIT-DOM-01..09** | `umbrust-dom` ↔ SIMD ↔ Schema Contracts | 0.0% silent data poisoning, AVX2 distance, AST parsing, RAG markdown, regex selectors, large docs | 9 Cases |
| **SIT-BRW-01..09** | `umbrust-browser` ↔ Chromium CDP ↔ Solver | RAII RSS cap (<750MB), OOM recycling, Turnstile solver, stealth injection, tab crash recovery, iframe | 9 Cases |
| **SIT-SPD-01..09** | `umbrust-spider` ↔ Throttler ↔ Pipeline | EMA 3x backoff on 429/503, proxy quarantine, checkpoint restore, link extractor, session cookies | 9 Cases |
| **SIT-CLS-01..09** | `umbrust-cluster` ↔ Redis Streams ↔ Bloom | `XAUTOCLAIM` stale leases, DLQ archive, PEL leak prevention, two-tier Bloom, poison recovery | 9 Cases |
| **SIT-API-01..09** | `umbrust-ui` ↔ Axum ↔ SeaORM ↔ JWT/RBAC | Argon2id auth, RBAC permissions, live DOM inspector, WS telemetry, SeaORM migrations, SPA embed | 9 Cases |
| **SIT-GUI-01..13** | `umbrust-ui/ui` ↔ Backend WS ↔ Flow IDE | React 19 XYFlow DAG, Monaco sync, virtualized logs, DLQ, RBAC, DOM inspector, auth, shortcuts | 13 Cases |
| **SIT-EXT-01..08** | `umbrust-cli` ↔ MCP ↔ PyO3 ABI3 Bindings | Stdio JSON-RPC 2.0, Python GIL release, zero-copy buffer transfer, REPL, worker daemon, LangChain | 8 Cases |

---

## 3. Comprehensive Detailed SIT Test Cases

---

### Suite 1: Network Transport & Anti-Bot Mimicry (`umbrust-net`)

#### `SIT-NET-01`: BoringSSL ClientHello Fingerprint & JA4 Parity Integration
* **Objective:** Validate TLS handshake sequence, ALPN tokens, cipher suites, and elliptic curves match targeted real browser fingerprints.
* **Preconditions:** TLS test responder (WireMock / test server) with packet inspection enabled.
* **Integration Points:** `BoringTlsFetcher` ↔ `TlsProfile` ↔ `boring::ssl::SslConnector`.
* **Test Steps:**
  1. Initialize `BoringTlsFetcher` with `FingerprintProfile::Chrome128`.
  2. Dispatch HTTPS `GET` request to TLS inspection endpoint.
  3. Repeat steps 1–2 for `FingerprintProfile::Firefox124` and `FingerprintProfile::Safari17`.
* **Expected Invariants:**
  - Chrome128 advertises ALPN `[h2, http/1.1]`, curves `[X25519, SECP256R1, SECP384R1]`, and cipher suite sequence matching Chrome 128 JA4 specification.
  - HTTP/2 initial settings frame enforces `SETTINGS_MAX_CONCURRENT_STREAMS`, `SETTINGS_INITIAL_WINDOW_SIZE: 6291456`.
  - Zero OpenSSL default cipher leakage.

#### `SIT-NET-02`: Encrypted DNS-over-HTTPS (DoH) Leak Prevention Across Proxies
* **Objective:** Ensure DNS resolution routes strictly through encrypted DoH resolver without leaking host IP or plaintext DNS queries across proxy boundaries.
* **Preconditions:** Local DNS monitor on UDP 53; upstream HTTP proxy configured in `RequestSpec`.
* **Integration Points:** `DohResolver` ↔ `BoringTlsFetcher` ↔ Proxy Transport.
* **Test Steps:**
  1. Configure `BoringTlsFetcher` with `DohResolver` (`https://cloudflare-dns.com/dns-query`).
  2. Issue request to target host via proxy URL.
  3. Monitor local network interface for plaintext UDP port 53 traffic.
* **Expected Invariants:**
  - 0 plaintext UDP 53 packets emitted.
  - Domain resolved via encrypted HTTPS payload before socket connection.

#### `SIT-NET-03`: Proxy Transport Cache & Failover Handling
* **Objective:** Verify proxy client instance reuse and connection reuse under sustained load.
* **Integration Points:** `BoringTlsFetcher` proxy pool cache ↔ Proxy node.
* **Test Steps:**
  1. Dispatch 20 concurrent requests with identical proxy URL `http://user:pass@proxy1.local:8080`.
  2. Verify internal `proxy_clients` `RwLock` cache hit count.
* **Expected Invariants:**
  - Single `reqwest::Client` created and stored in proxy cache; reused across all 20 requests.
  - No connection leaks or socket exhaustion.

#### `SIT-NET-04`: HTTP/2 Stream Multiplexing & Connection Pool Re-use
* **Objective:** Ensure multiple concurrent requests to the same origin reuse the underlying HTTP/2 TCP connection.
* **Integration Points:** `BoringTlsFetcher` ↔ HTTP/2 Server.
* **Test Steps:**
  1. Dispatch 50 asynchronous requests to single domain within 100ms.
  2. Inspect server-side active TCP socket count.
* **Expected Invariants:**
  - All 50 requests multiplexed across existing HTTP/2 session without opening 50 TCP handshakes.

#### `SIT-NET-05`: HTTP/3 (QUIC) Transport Negotiation & ALTSVC Fallback
* **Objective:** Verify HTTP/3 QUIC connection negotiation when advertised via `Alt-Svc` headers, falling back gracefully to HTTP/2 on UDP packet loss.
* **Integration Points:** `umbrust-net` ↔ `quiche` QUIC transport ↔ HTTP/2 fallback.
* **Test Steps:**
  1. Target server advertises `Alt-Svc: h3=":443"; ma=2592000`.
  2. Dispatch request and observe protocol upgrade to QUIC.
  3. Block UDP traffic on firewall to simulate network drop and retry request.
* **Expected Invariants:**
  - First request upgrades to HTTP/3 QUIC frames.
  - Upon UDP failure, transport automatically falls back to BoringSSL HTTP/2 without failing `RequestSpec`.

#### `SIT-NET-06`: Browser Client Hints & Anti-Bot Header Normalization
* **Objective:** Validate precise header casing, order, and client hints (`Sec-CH-UA`, `Sec-Fetch-Dest`, `Sec-Fetch-Mode`, `Sec-Fetch-Site`).
* **Integration Points:** `BrowserProfile::apply_headers` ↔ `BoringTlsFetcher`.
* **Test Steps:**
  1. Generate request using `FingerprintProfile::Chrome128`.
  2. Inspect transmitted HTTP header map on WireMock endpoint.
* **Expected Invariants:**
  - Headers contain exact Chrome 128 `sec-ch-ua: '"Chromium";v="128", "Not;A=Brand";v="24", "Google Chrome";v="128"'`.
  - Header order matches Chrome browser dispatch sequence.

#### `SIT-NET-07`: TLS Session Ticket Resumption & Zero-RTT
* **Objective:** Ensure subsequent requests to the same TLS 1.3 host leverage Session Tickets for 0-RTT/1-RTT resumption.
* **Integration Points:** BoringSSL SSL Session Cache ↔ `BoringTlsFetcher`.
* **Test Steps:**
  1. Perform initial handshake to TLS 1.3 origin.
  2. Perform second request after 100ms.
* **Expected Invariants:**
  - Handshake roundtrips reduced from 2-RTT to 1-RTT session resumption; session ticket acknowledged.

#### `SIT-NET-08`: Authenticated Proxy Transport with Special Characters & Token Rotation
* **Objective:** Ensure proxy URLs containing percent-encoded credentials, special characters (`!@#$%^&*()`), and IPv6 endpoints parse correctly.
* **Integration Points:** `BoringTlsFetcher::get_or_create_proxy_client` ↔ Upstream Proxy.
* **Test Steps:**
  1. Supply proxy URL `http://user%40corp:P%40ss%23123!@[::1]:8080`.
  2. Execute fetch request.
* **Expected Invariants:**
  - Proxy URL parsed without corruption; authentication header constructed with decoded credentials.

#### `SIT-NET-09`: Transport Socket Timeout, Keep-Alive & TCP RST Resilience
* **Objective:** Verify request timeout boundaries and socket pool reclamation upon unexpected remote TCP RST.
* **Integration Points:** `BoringTlsFetcher` ↔ Tokio TCP Stream.
* **Test Steps:**
  1. Configure `RequestSpec` with `timeout = 500ms`. Target server delays response for 2000ms.
  2. Target server immediately responds with TCP RST packet.
* **Expected Invariants:**
  - Timeout returns `Err(UmbrustError::Transport(TransportError::Timeout))`.
  - TCP RST returns clean `TransportError` without thread panic or deadlocked client locks.

---

### Suite 2: DOM Parsing, SIMD Distance & Schema Contract Guards (`umbrust-dom`)

#### `SIT-DOM-01`: 0.0% Silent Data Poisoning via Strict Schema Contracts
* **Objective:** Prove heuristic candidate node with high SIMD score is rejected when violating typed `validator` contracts.
* **Preconditions:** Struct `ProductRecord` implementing `SchemaContract` with validation `price > 0.0 && title.len() >= 3`.
* **Integration Points:** `RelocationEngine` ↔ `tl` Arena Parser ↔ `validator`.
* **Test Steps:**
  1. Input mutated HTML: `<span class="pricing">{"title": "AB", "price": -10.0}</span>`.
  2. Target fingerprint set to price container with `min_similarity = 0.60`.
  3. Call `RelocationEngine::relocate_and_parse::<ProductRecord>()`.
* **Expected Invariants:**
  - Returns `Err(ExtractionError::SchemaInvariantViolated)`.
  - Zero partial or corrupted records committed downstream.

#### `SIT-DOM-02`: SIMD Vector Distance Calculation Across Mutated Layouts
* **Objective:** Verify AVX2/NEON vector distance calculations correctly identify target nodes under DOM depth and sibling shifts.
* **Integration Points:** `umbrust-dom::simd` ↔ `ElementFingerprint` ↔ `tl` parser.
* **Test Steps:**
  1. Baseline fingerprint: `{ tag: "div", depth: 4, sibling_index: 2, text_len: 120 }`.
  2. Feed mutated HTML where target shifted to sibling index 3, depth 4, identical text length.
  3. Execute `calculate_simd_distance_batch()`.
* **Expected Invariants:**
  - SIMD distance score evaluates within expected delta (`<= 0.15`).
  - Target node selected over distractor elements with mismatched text lengths.

#### `SIT-DOM-03`: Zero-Alloc RAG Markdown Extraction Pipeline
* **Objective:** Ensure DOM-to-Markdown extractor strips scripts, styles, and comments without memory explosion on large HTML documents.
* **Integration Points:** `MarkdownExtractor` ↔ `tl` AST Walker.
* **Test Steps:**
  1. Feed 50MB synthetic HTML page containing tables, deep nested divs, `<script>`, `<style>`, and navigation headers.
  2. Execute `MarkdownExtractor::to_markdown()`.
* **Expected Invariants:**
  - Memory consumption remains bounded (<2x input size).
  - All `<script>` and `<style>` content completely stripped; tables formatted as valid Markdown.

#### `SIT-DOM-04`: CSS and XPath Selector Extraction Invariants
* **Objective:** Verify `Document::css`, `Document::css_first`, and `Document::xpath` return exact text representations.
* **Integration Points:** `umbrust-dom::selector::Document` ↔ `tl` and `scraper` parsers.
* **Test Steps:**
  1. Parse HTML containing nested elements, classes, and IDs.
  2. Query valid and invalid CSS/XPath selectors.
* **Expected Invariants:**
  - Invalid selectors return `ExtractionError::NodeNotFound` or `ExtractionError::InvalidSelector` rather than panics.

#### `SIT-DOM-05`: SIMD AVX2/NEON Fallback to Scalar Math on Heterogeneous Hardware
* **Objective:** Verify automatic runtime detection of CPU SIMD features falls back cleanly to scalar vector math without crashing.
* **Integration Points:** `umbrust-dom::simd` feature detection (`is_x86_feature_detected!("avx2")`).
* **Test Steps:**
  1. Force non-AVX2 scalar execution path in test suite.
  2. Compare distance calculation results between SIMD and scalar paths across 10,000 candidate nodes.
* **Expected Invariants:**
  - Scalar and SIMD results match with floating point parity (`abs(simd - scalar) < 1e-6`).

#### `SIT-DOM-06`: Deeply Nested & Malformed HTML Tree Recovery
* **Objective:** Test parsing HTML with unclosed tags, 500-level deep div nests, and null byte injections.
* **Integration Points:** `Document::parse` ↔ `tl::ParserOptions`.
* **Test Steps:**
  1. Feed HTML with 500 unclosed `<div>` tags and inline `<script>` tags containing unescaped HTML.
  2. Query `.css("div")`.
* **Expected Invariants:**
  - Parser recovers without stack overflow (guaranteed by iterative AST traversal).
  - Valid DOM handle returned; query extracts expected textual contents.

#### `SIT-DOM-07`: Complex SchemaContract Validation with Enum State Transitions
* **Objective:** Verify extraction validation over multi-variant enum types, nested lists, and URL formats.
* **Integration Points:** `SchemaContract` ↔ `validator` ↔ `serde_json`.
* **Test Steps:**
  1. Define schema struct requiring `email: #[validate(email)]`, `sku: #[validate(regex = "SKU-\\d+")]`, `status: EnumVariant`.
  2. Attempt parsing valid and invalid JSON payloads.
* **Expected Invariants:**
  - Invalid SKU format rejected with `SchemaInvariantViolated`.
  - Valid payload parses directly into typed domain model.

#### `SIT-DOM-08`: Text Pattern Substring & Tag Filter Extraction
* **Objective:** Test `Document::find_by_text(pattern, tag_filter)` across large documents.
* **Integration Points:** `Document::find_by_text` ↔ `tl` Tag Iterator.
* **Test Steps:**
  1. Search for substring "Copyright 2026" with `tag_filter = Some("footer")`.
  2. Search for substring "Pricing" with `tag_filter = None`.
* **Expected Invariants:**
  - Only elements matching both tag and text filter returned.
  - Case-insensitive substring matching succeeds across UTF-8 boundaries.

#### `SIT-DOM-09`: Peak Heap Allocation Invariant under 100MB Document Parsing
* **Objective:** Verify `tl` arena memory allocation does not exceed 1.5x of input HTML size.
* **Integration Points:** `Document::parse` ↔ `tl::VDom`.
* **Test Steps:**
  1. Parse 100MB synthetic e-commerce listing HTML.
  2. Track heap memory allocation delta via global allocator hooks.
* **Expected Invariants:**
  - Peak allocated memory remains strictly <= 150MB.
  - Memory freed immediately when `Document` drops out of scope.

---

### Suite 3: Supervised Browser Engine & Anti-Bot Solvers (`umbrust-browser`)

#### `SIT-BRW-01`: RAII Browser Lease & RSS Memory Ceiling Supervision
* **Objective:** Verify child Chromium process is gracefully terminated and recycled before exceeding RSS memory ceiling.
* **Preconditions:** `BrowserPoolConfig` with `max_rss_bytes = 250MB`, `max_requests_per_process = 5`.
* **Integration Points:** `BrowserPool` ↔ `SupervisedWorker` ↔ `sysinfo::System`.
* **Test Steps:**
  1. Initialize `BrowserPool`. Acquire `BrowserLease`.
  2. Execute navigation causing memory allocation beyond 250MB (DOM node bomb).
  3. Release lease (drop `BrowserLease`).
  4. Request new lease from pool.
* **Expected Invariants:**
  - Unhealthy worker identified via `is_healthy(&mut sys)`; terminated via SIGTERM/SIGKILL.
  - New healthy Chromium process spawned; pool capacity maintained without OOM.

#### `SIT-BRW-02`: CDP Controller Anti-Detection & Network Interception
* **Objective:** Validate stealth JS injection and background XHR payload interception.
* **Integration Points:** `CdpController` ↔ Headless Chromium WebSocket.
* **Test Steps:**
  1. Launch `CdpController::execute_navigation_session()` against test page containing `fetch('/api/v1/pricing')`.
  2. Test page queries `window.navigator.webdriver`.
* **Expected Invariants:**
  - `navigator.webdriver` returns `undefined`.
  - `captured_xhr` contains full response body, headers, and status of `/api/v1/pricing`.
  - Configured ad/tracker domains blocked via `Network.setBlockedURLs`.

#### `SIT-BRW-03`: Cloudflare Turnstile Automated Challenge Solver
* **Objective:** Emulate human mouse trajectories and solve challenge checkboxes via CDP.
* **Integration Points:** `TurnstileSolver` ↔ `CdpController`.
* **Test Steps:**
  1. Navigate browser to mock Turnstile challenge page containing iframe and `#challenge-stage`.
  2. Invoke `TurnstileSolver::solve_challenge(cdp, Duration::from_secs(10))`.
* **Expected Invariants:**
  - Solver identifies iframe/container coordinates; dispatches smooth mouse movement and click events.
  - Polls `cf-turnstile-response` input; returns `Ok(true)` upon clearance.

#### `SIT-BRW-04`: Clean-Room Profile Directory Sanitization on Worker Drop
* **Objective:** Ensure temporary profile directories created for isolated browser runs are wiped from disk on shutdown.
* **Integration Points:** `SupervisedWorker` ↔ Temporary filesystem (`/tmp/`).
* **Test Steps:**
  1. Spawn worker with isolated profile dir.
  2. Terminate worker. Check directory existence.
* **Expected Invariants:**
  - Profile directory and child lock files completely removed; 0 file descriptor leaks.

#### `SIT-BRW-05`: Browser Worker Pool Exhaustion & Semaphore Queueing
* **Objective:** Verify concurrent requests beyond `max_instances` wait gracefully on semaphore permits without spawning extra processes.
* **Integration Points:** `BrowserPool::acquire` ↔ `tokio::sync::Semaphore`.
* **Test Steps:**
  1. Configure `BrowserPoolConfig` with `max_instances = 2`.
  2. Spawn 5 concurrent tasks requesting `acquire()`.
* **Expected Invariants:**
  - Exactly 2 worker processes spawned.
  3. Remaining 3 tasks wait until prior leases drop and complete successfully in FIFO order.

#### `SIT-BRW-06`: Child Chromium Crash & SIGKILL Lease Reclamation
* **Objective:** Verify that sudden crash of Chromium process (SIGKILL / external OOM killer) is caught and does not hang the driver.
* **Integration Points:** `CdpController` ↔ Process Signal Monitor.
* **Test Steps:**
  1. Acquire `BrowserLease`.
  2. Send `kill -9 <pid>` to Chromium process during active navigation.
  3. Await navigation result.
* **Expected Invariants:**
  - Driver returns `Err(BrowserError::CdpError)` or `WorkerRecycled`.
  - Dead worker discarded from pool; subsequent `acquire()` spawns fresh worker.

#### `SIT-BRW-07`: Nested iframe & Shadow DOM Element Traversal
* **Objective:** Test locating and interacting with elements embedded inside nested cross-origin iframes and open/closed shadow roots.
* **Integration Points:** `CdpController::evaluate_expression` ↔ CDP `Runtime.evaluate`.
* **Test Steps:**
  1. Load page containing nested iframe hosting form inputs.
  2. Execute traversal script to read input values.
* **Expected Invariants:**
  - Traversal script accesses iframe content document; returns text contents without security exception.

#### `SIT-BRW-08`: Custom Header & Session Cookie Injection in CDP
* **Objective:** Verify setting authentication cookies and custom authorization headers before initial page request.
* **Integration Points:** `CdpController` ↔ `Network.setExtraHTTPHeaders` / `Network.setCookies`.
* **Test Steps:**
  1. Set cookie `session_id=umbrust_secret_token`.
  2. Navigate to authenticated page.
* **Expected Invariants:**
  - Target server receives cookie on initial document request; page renders in logged-in state.

#### `SIT-BRW-09`: Resource Blocking for Accelerated Crawling (Images/Media/Fonts)
* **Objective:** Validate blocking images, stylesheets, media, and third-party trackers to achieve 5x faster page load times.
* **Integration Points:** `CdpController` ↔ `Network.setBlockedURLs`.
* **Test Steps:**
  1. Enable resource blocking for `.png`, `.jpg`, `.woff2`, `.mp4`.
  2. Navigate to heavy media landing page.
* **Expected Invariants:**
  - Zero image or media network requests fulfilled; DOM navigation completes in <500ms.

---

### Suite 4: Spider Concurrency, EMA AutoThrottle & Checkpointing (`umbrust-spider`)

#### `SIT-SPD-01`: EMA AutoThrottle Dynamic Convergence & 3x Backoff
* **Objective:** Verify dynamic request delay adjustments based on response latency and 3x penalty on HTTP 429/503.
* **Integration Points:** `AutoThrottleEngine` ↔ `CrawlEngine`.
* **Test Steps:**
  1. Initialize `AutoThrottleEngine` with `target_latency = 200ms`, `min_delay = 50ms`, `max_delay = 5s`.
  2. Record 10 successful responses with 200ms latency. Measure inter-request gap.
  3. Inject HTTP 429 response. Measure subsequent `acquire_slot()` sleep duration.
* **Expected Invariants:**
  - Successful requests converge to ~50ms inter-request delay.
  - Single HTTP 429 instantly triples latency sample in EMA formula, escalating delay to >1.5s immediately.

#### `SIT-SPD-02`: Adaptive Proxy Quarantine Pool Recovery Cycle
* **Objective:** Validate proxy node quarantine after consecutive failures and restoration upon cooldown expiry.
* **Integration Points:** `ProxyPool` ↔ `ProxyNode` health scoring.
* **Test Steps:**
  1. Add 3 proxies to `ProxyPool`.
  2. Report 3 consecutive connection timeouts on Proxy A (`report_failure`).
  3. Fetch next proxy via `get_proxy()`.
  4. Advance time past quarantine cooldown; report successful health probe on Proxy A.
* **Expected Invariants:**
  - Proxy A marked quarantined; excluded from `get_proxy()` rotation.
  - Proxy A restored to active pool once health probe succeeds.

#### `SIT-SPD-03`: Spider Crash-Recovery State Checkpointing
* **Objective:** Verify crawling pipeline saves visited URLs and resumes without re-scraping completed pages.
* **Integration Points:** `CrawlEngine` ↔ `CrawlCheckpoint` ↔ Disk JSON serialization.
* **Test Steps:**
  1. Start `CrawlSpider` across 50 URLs with `checkpoint_interval = 10`.
  2. Abruptly cancel Tokio runtime after 25 items scraped.
  3. Restart `CrawlEngine` loading saved checkpoint file.
* **Expected Invariants:**
  - First 25 URLs skipped via in-memory deduplication filter.
  - Remaining 25 URLs scraped and output appended without duplicates.

#### `SIT-SPD-04`: Robots.txt Compliance Engine & Crawl-Delay Adherence
* **Objective:** Verify `RobotsComplianceEngine` parses disallow rules and obeys user-agent specific crawl-delay directives.
* **Integration Points:** `RobotsComplianceEngine` ↔ `RequestSpec` dispatch.
* **Test Steps:**
  1. Feed `robots.txt` with `Disallow: /admin/` and `Crawl-delay: 2`.
  2. Attempt to crawl disallowed URL and allowed URL.
* **Expected Invariants:**
  - Request to `/admin/` blocked with `RobotsDenied` error.
  - Allowed requests respect 2-second rate limit.

#### `SIT-SPD-05`: Link Extractor Regex Rule Filtering & Canonical URL Normalization
* **Objective:** Verify `LinkExtractor` extracts links matching allow regexes while ignoring query tracking parameters and fragment identifiers.
* **Integration Points:** `LinkExtractor` ↔ `CrawlRule` ↔ `url::Url`.
* **Test Steps:**
  1. Extract links from HTML with allow regex `^https://example\.com/products/.*`.
  2. Input links containing `?utm_source=twitter#review-section`.
* **Expected Invariants:**
  - Fragment identifiers stripped (`#review-section`).
  - Tracking parameters sanitized; non-matching links filtered out.

#### `SIT-SPD-06`: Session Manager Cookie Jar Isolation across Concurrent Spider Runs
* **Objective:** Ensure distinct spider instances maintain isolated cookie jars and session states without cross-contamination.
* **Integration Points:** `SessionManager` ↔ `CrawlEngine`.
* **Test Steps:**
  1. Run Spider 1 with Session A (User 1 login cookie).
  2. Run Spider 2 with Session B (User 2 login cookie) concurrently against same origin.
* **Expected Invariants:**
  - Requests from Spider 1 transmit only Session A cookies; Spider 2 transmits only Session B cookies.

#### `SIT-SPD-07`: Spider Templates Integration (`ShopifySpider`, `SitemapSpider`)
* **Objective:** Validate pre-built spider templates correctly parse sitemap XML structures and Shopify JSON pagination endpoints.
* **Integration Points:** `ShopifySpider` / `SitemapSpider` ↔ `CrawlEngine`.
* **Test Steps:**
  1. Execute `SitemapSpider` against XML sitemap containing nested `<sitemapindex>` and `<urlset>`.
  2. Execute `ShopifySpider` targeting `/products.json?limit=250&page=1`.
* **Expected Invariants:**
  - Sitemap spider recursively expands all sitemap indices.
  - Shopify spider paginates until empty product array returned.

#### `SIT-SPD-08`: Multi-Format Item Exporter Stream Multiplexing
* **Objective:** Ensure scraped items can be concurrently exported to JSONL, CSV, and Parquet streaming sinks without blocking fetch loops.
* **Integration Points:** `ItemExporter` ↔ Tokio async channel.
* **Test Steps:**
  1. Stream 10,000 extracted items through `ItemExporter`.
  2. Verify output files (`.jsonl`, `.csv`).
* **Expected Invariants:**
  - All 10,000 items written with zero data loss or header formatting corruption.

#### `SIT-SPD-09`: Work-Stealing Concurrency & Tokio Worker Balance
* **Objective:** Validate Tokio multi-threaded scheduler balances fetch tasks evenly across configured worker threads under varying response latencies.
* **Integration Points:** `CrawlEngine::with_concurrency(16)` ↔ Tokio Runtime.
* **Test Steps:**
  1. Dispatch 100 requests where 20 requests take 1000ms and 80 requests take 50ms.
* **Expected Invariants:**
  - Fast tasks complete without being blocked behind slow requests.

---

### Suite 5: Distributed Cluster & Queue Coordination (`umbrust-cluster`)

#### `SIT-CLS-01`: Redis Streams Task Enqueue, Consumer Group Dequeue & ACK
* **Objective:** Test end-to-end task lifecycle over Redis Streams without message loss.
* **Preconditions:** Redis 7.x server instance active.
* **Integration Points:** `RedisClusterQueue` ↔ Redis `XADD`, `XREADGROUP`, `XACK`.
* **Test Steps:**
  1. Initialize `RedisClusterQueue` with group `umbrust-workers`.
  2. Enqueue 100 `RequestSpec` items into stream `umbrust:jobs:crawl`.
  3. Dequeue tasks across 2 distinct consumer IDs (`worker-1`, `worker-2`).
  4. Acknowledge completed tasks. Inspect stream Pending Entry List (PEL).
* **Expected Invariants:**
  - All 100 tasks distributed across consumers without duplication.
  - PEL count drops to 0 after `acknowledge()` calls.

#### `SIT-CLS-02`: Stale Task Recovery via `XAUTOCLAIM` & Dead-Letter Stream (DLQ)
* **Objective:** Verify abandoned tasks from crashed workers are reclaimed and sent to DLQ after exceeding retry limit.
* **Integration Points:** `WorkerDaemon` ↔ `XAUTOCLAIM` ↔ `umbrust:jobs:dlq`.
* **Test Steps:**
  1. Worker A dequeues task `spec_crash_1` but terminates without ACK.
  2. Worker B runs with `stale_min_idle = 1s`, `ack_policy = AckPolicy::DeadLetter`.
  3. Task fails execution repeatedly until retry budget exhausted.
* **Expected Invariants:**
  - Worker B reclaims task via `XAUTOCLAIM`.
  - Failed task archived to Redis stream `umbrust:jobs:dlq` with error diagnostics.
  - Original stream entry acknowledged; PEL leak prevented.

#### `SIT-CLS-03`: Two-Tier Bloom Filter Deduplication
* **Objective:** Ensure in-memory FastBloom pre-filter eliminates round-trips to central Redis Bloom filter.
* **Integration Points:** `DistributedBloomFilter` ↔ `fastbloom::BloomFilter` ↔ Redis.
* **Test Steps:**
  1. Add URL `https://example.com/item/100` to `DistributedBloomFilter`.
  2. Query `contains()` on same instance. Measure Redis command execution count.
* **Expected Invariants:**
  - Second lookup resolved in <1µs from local FastBloom; 0 Redis network commands issued.

#### `SIT-CLS-04`: Poison Message Quarantine & Deserialization Recovery
* **Objective:** Verify malformed payloads in Redis Streams are handled per `PoisonPolicy` without crashing worker daemon.
* **Integration Points:** `RedisClusterQueue` ↔ `PoisonPolicy` ↔ `WorkerDaemon`.
* **Test Steps:**
  1. Inject raw invalid JSON string into Redis Stream.
  2. Dequeue with `PoisonPolicy::AutoAck` and `PoisonPolicy::DeadLetter`.
* **Expected Invariants:**
  - Worker logs deserialization failure, acknowledges or archives poison task, and continues processing subsequent valid items.

#### `SIT-CLS-05`: Multi-Consumer Group Queue Partitioning & Independent Offsets
* **Objective:** Validate that separate consumer groups (e.g. `analytics-group` and `storage-group`) read identical stream streams independently.
* **Integration Points:** `RedisClusterQueue` ↔ Multiple Redis Consumer Groups.
* **Test Steps:**
  1. Create two consumer groups on stream `umbrust:events`.
  2. Dequeue and ACK in Group 1. Inspect Group 2 read position.
* **Expected Invariants:**
  - Group 2 retains all stream messages unread; independent stream offsets preserved.

#### `SIT-CLS-06`: Redis Connection Manager Auto-Reconnect on Transient Network Split
* **Objective:** Ensure `ConnectionManager` re-establishes connectivity without dropping active worker daemon loops when Redis temporarily restarts.
* **Integration Points:** `RedisClusterQueue` ↔ Redis `ConnectionManager`.
* **Test Steps:**
  1. Start `WorkerDaemon`.
  2. Restart Redis instance.
  3. Resume enqueuing tasks after Redis startup.
* **Expected Invariants:**
  - Worker logs warning during outage; automatically reconnects and resumes processing tasks once Redis is reachable.

#### `SIT-CLS-07`: DLQ Re-injection Batching with Custom Header Overrides
* **Objective:** Verify re-injecting quarantined DLQ tasks back into active crawling queue with modified proxy or solver settings.
* **Integration Points:** `WorkerDaemon` ↔ `umbrust:jobs:dlq` ↔ Active Queue.
* **Test Steps:**
  1. Reclaim 10 tasks from DLQ with override parameter `proxy_url = "http://premium-residential:8080"`.
  2. Enqueue back to `umbrust:jobs:crawl`.
* **Expected Invariants:**
  - Tasks removed from DLQ and enqueued with updated proxy settings.

#### `SIT-CLS-08`: Distributed Bloom Filter Scalability & Saturation Handling
* **Objective:** Test distributed Bloom filter behavior when local filter exceeds capacity (10M keys).
* **Integration Points:** `DistributedBloomFilter` ↔ Dynamic bit vector scaling.
* **Test Steps:**
  1. Insert 1,000,000 unique URLs.
  2. Check false positive rate against 50,000 non-inserted URLs.
* **Expected Invariants:**
  - False positive rate remains strictly <= 0.1% (0.001).

#### `SIT-CLS-09`: Graceful WorkerDaemon Shutdown & Signal Cancellation
* **Objective:** Verify graceful shutdown via `watch::Receiver` cancellation token ensures in-flight tasks finish before worker termination.
* **Integration Points:** `WorkerDaemon::run_with_shutdown` ↔ `tokio::sync::watch`.
* **Test Steps:**
  1. Worker begins fetching long-running task.
  2. Send shutdown signal via watch channel.
* **Expected Invariants:**
  - In-flight task completes and is acknowledged; daemon loop exits with `Ok(())`.

---

### Suite 6: Web Studio Backend & RBAC Architecture (`umbrust-ui`)

#### `SIT-API-01`: Argon2id Password Authentication & JWT Claim Verification
* **Objective:** Verify secure password hashing and strict JWT role/issuer validation.
* **Integration Points:** `AuthManager` ↔ Axum `auth_middleware` ↔ SeaORM.
* **Test Steps:**
  1. Register user `admin@umbrust.io` with password `SecurePassword123!`.
  2. Verify DB storage contains Argon2id PHC format salt and hash (no plaintext).
  3. Login, obtain JWT token, and inspect claims (`sub`, `iss: "umbrust-studio"`, `aud: "umbrust-users"`, `exp`).
  4. Submit request with expired token or forged secret.
* **Expected Invariants:**
  - Valid token grants access to `/api/v1/auth/me`.
  - Forged or expired token rejected with HTTP 401 Unauthorized.

#### `SIT-API-02`: Multi-Tenant RBAC Authorization Enforcement
* **Objective:** Validate role boundaries (`Admin`, `Operator`, `Viewer`) on mutation endpoints.
* **Integration Points:** Axum Route Handlers ↔ `AuthUser` Extractor ↔ `UserRole`.
* **Test Steps:**
  1. Authenticate as `Viewer`. Attempt `POST /api/v1/spiders` and `PUT /api/v1/users/:id/role`.
  2. Authenticate as `Operator`. Attempt `POST /api/v1/spiders` (Create) and `PUT /api/v1/users/:id/role` (Admin only).
  3. Authenticate as `Admin`. Execute all endpoints.
* **Expected Invariants:**
  - Viewer receives HTTP 403 Forbidden on all POST/PUT/DELETE routes.
  - Operator creates spiders successfully but blocked from user management (HTTP 403).
  - Admin executes all operations successfully (HTTP 200/201).

#### `SIT-API-03`: Live DOM Remote Inspector API Integration
* **Objective:** Test remote DOM fetching, CSS/XPath extraction, and schema contract validation via UI inspector endpoint.
* **Integration Points:** `/api/v1/inspect/dom` ↔ `DomInspector` ↔ `BoringTlsFetcher` ↔ `Document`.
* **Test Steps:**
  1. Send `POST /api/v1/inspect/dom` with `url`, `css_selector: "h1.title"`, `xpath: "//div[@class='price']"`.
  2. Inspect response JSON structure.
* **Expected Invariants:**
  - Returns HTTP 200 with extracted matches, node attributes, execution latency, and rendered preview HTML.

#### `SIT-API-04`: Real-Time WebSocket Telemetry Streaming Hub
* **Objective:** Verify live log and metric broadcasting to connected Web Studio clients.
* **Integration Points:** `TelemetryHub` ↔ `ws_telemetry_handler` ↔ Tokio broadcast channel.
* **Test Steps:**
  1. Connect 5 WebSocket clients to `/ws/telemetry?token=<JWT>`.
  2. Emit crawl execution events and cluster metrics via `TelemetryHub::broadcast()`.
* **Expected Invariants:**
  - All 5 clients receive structured JSON telemetry frames with zero drops.
  - Connection gracefully closed upon client disconnect or invalid token query.

#### `SIT-API-05`: SeaORM Schema Migrations on SQLite and PostgreSQL
* **Objective:** Verify idempotent database schema setup across both SQLite and PostgreSQL dialects without runtime drift.
* **Integration Points:** `crates/umbrust-ui/src/storage.rs` ↔ SeaORM `Schema`.
* **Test Steps:**
  1. Initialize storage against SQLite `:memory:` and PostgreSQL test container.
  2. Run table initialization multiple times.
* **Expected Invariants:**
  - All tables (`users`, `spiders`, `crawl_runs`, `quarantined_tasks`) created successfully; re-running initialization is idempotent.

#### `SIT-API-06`: Embedded Static Asset Serving & SPA HTML5 History Fallback
* **Objective:** Ensure single-binary deployment serves compiled Vite frontend assets with gzip/brotli compression and falls back to `index.html` for client-side routing.
* **Integration Points:** `static_embed.rs` ↔ `rust-embed` ↔ Axum Router.
* **Test Steps:**
  1. Request `GET /assets/index-D_Dhi94w.js`.
  2. Request `GET /studio/editor/sp-shopify-01` (client-side route).
* **Expected Invariants:**
  - Asset served with `Content-Type: application/javascript` and caching headers.
  - Non-file route returns `index.html` with status 200 OK.

#### `SIT-API-07`: Spider CRUD Lifecycle & Declarative YAML Validation
* **Objective:** Verify creating, listing, updating, and deleting spiders validates configuration YAML schema.
* **Integration Points:** `/api/v1/spiders` ↔ `StudioStorage`.
* **Test Steps:**
  1. Create spider with invalid YAML syntax.
  2. Create spider with valid YAML.
  3. Delete spider and verify cascade deletion of associated crawl run records.
* **Expected Invariants:**
  - Malformed YAML rejected with HTTP 400 Bad Request.
  - Valid spider stored; deletion cleans up related records.

#### `SIT-API-08`: Security Headers & CORS Lockdown
* **Objective:** Validate security headers (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, CSP) and restricted CORS origins.
* **Integration Points:** Axum Security Middleware.
* **Test Steps:**
  1. Execute `curl -I http://localhost:3000/api/v1/cluster/overview`.
* **Expected Invariants:**
  - All standard enterprise security headers present in HTTP response.

#### `SIT-API-09`: Cluster Overview Metrics Endpoint Aggregation
* **Objective:** Verify `/api/v1/cluster/overview` returns aggregated cluster QPS, active nodes, and DLQ counts.
* **Integration Points:** `/api/v1/cluster/overview` ↔ `StudioStorage` + `TelemetryHub`.
* **Test Steps:**
  1. Query `GET /api/v1/cluster/overview`.
* **Expected Invariants:**
  - Returns structured JSON matching `ClusterOverviewResponse` specification.

---

### Suite 7: Web Studio Frontend Control Plane & UI/UX Operations (`crates/umbrust-ui/ui`)

#### `SIT-GUI-01`: Top Navigation, Tab Switching & Global Command Palette (Cmd+K / Ctrl+K)
* **Objective:** Verify seamless tab routing, view state preservation, keyboard shortcuts, and search filtering across views.
* **Component:** `App.tsx` ↔ `NavigationSidebar` ↔ Command Palette Modal.
* **Test Steps:**
  1. Click through all navigation tabs (`Cluster Overview`, `Studio Flow IDE`, `DOM Inspector`, `Crawl Jobs & Logs`, `Dead Letter Queue`, `RBAC Access Control`).
  2. Press `Cmd+K` (macOS) / `Ctrl+K` (Linux/Windows) to trigger Command Palette.
  3. Type query "DOM Inspector" and hit `Enter` or click the item.
  4. Press `Escape` to close palette.
* **Expected Invariants:**
  - Active tab switches with instantaneous render (<16ms, 60 FPS).
  - Selected tab indicator updates with green accent border (`#22C55E`).
  - Command Palette filters 6 navigation options accurately; pressing `Enter` or clicking routes to target view and closes modal.

#### `SIT-GUI-02`: Real-Time WebSocket Telemetry HUD & Live Recharts Synchronization
* **Objective:** Ensure incoming telemetry updates Cluster Throughput (QPS), Active Tokio Workers, Redis Streams Lag, Two-Tier Bloom saturation, and dynamic Recharts graphs.
* **Component:** `OverviewDashboard.tsx` ↔ `useTelemetry.ts` ↔ Recharts (`AreaChart`, `LineChart`).
* **Test Steps:**
  1. Load Overview tab with active WebSocket stream receiving 1-second cadence updates.
  2. Verify metric cards (QPS, Pods, Redis Lag, Bloom Saturation %).
  3. Click any metric card (e.g. Cluster Throughput card) to test deep navigation to relevant sub-views (`Studio`, `Jobs`, `DLQ`, `Inspector`).
  4. Inspect latency multi-line chart tooltips on mouse hover.
* **Expected Invariants:**
  - Topbar HUD displays live pulse indicator, latency (ms), and fleet capacity.
  - Multi-line chart displays 3 synchronized metrics (`QPS`, `Worker RSS (MB)`, `TLS Latency (ms)`) with formatted `JetBrains Mono` tooltips.
  - Clicking metric cards routes directly to corresponding functional tabs.

#### `SIT-GUI-03`: Visual Flow DAG Editor Drag-and-Drop & Custom Node Injection
* **Objective:** Validate XYFlow DAG editing, adding custom nodes (`+CDP Solver`, `+Guard`), connecting handles, and edge animations.
* **Component:** `StudioFlowEditor.tsx` ↔ `FlowNodes.tsx` (`SourceNode`, `FetcherNode`, `ParserNode`, `GuardNode`, `BrowserSolverNode`, `SinkNode`).
* **Test Steps:**
  1. Open Studio Flow IDE tab.
  2. Click `+CDP Solver` and `+Guard` buttons in topbar.
  3. Drag new nodes across canvas and connect node source handles to target handles.
  4. Inspect canvas zoom, pan, and mini controls.
* **Expected Invariants:**
  - Nodes render distinct color-coded badges and border accents matching design system.
  - Animated green connecting edges render between nodes upon connection.
  - Node position and topology state changes persist without React re-render loops.

#### `SIT-GUI-04`: Monaco Code Editor Synchronization & Pipeline Save/Run Lifecycle
* **Objective:** Verify bi-directional synchronization between YAML editor, Monaco code changes, SeaORM saving, and Tokio pipeline execution.
* **Component:** `StudioFlowEditor.tsx` ↔ `@monaco-editor/react` ↔ `api.createSpider` ↔ `api.startSpider`.
* **Test Steps:**
  1. Edit YAML in Monaco editor (e.g. change `concurrency: 32` or update selector).
  2. Click `Save Pipeline`. Observe visual confirmation badge ("Saved to SeaORM").
  3. Click `Run Test Batch`. Observe spinning spinner and execution notification banner displaying run ID and Tokio cluster pod dispatch.
* **Expected Invariants:**
  - Monaco editor renders with `JetBrains Mono` font, syntax highlighting, and zero scroll delay.
  - `Save Pipeline` triggers API call and displays affirmative green badge for 2.5s.
  - `Run Test Batch` dispatches execution and displays detailed notification banner.

#### `SIT-GUI-05`: Live Zero-Copy DOM Inspector & Multi-Profile Extraction
* **Objective:** Test remote URL DOM inspection, TLS profile selection (Chrome128, Firefox124, Safari17), and simultaneous CSS/XPath synthesis.
* **Component:** `DomInspectorView.tsx` ↔ `api.inspectDom` ↔ `DomNodeData`.
* **Test Steps:**
  1. Navigate to DOM Inspector tab. Input target URL `https://quotes.toscrape.com`.
  2. Select TLS profile `Chrome 128 (JA4)` and click `Inspect DOM` (or press `Enter`).
  3. Click individual element cards in Left Column to inspect generated CSS and XPath selectors.
  4. Click `Copy CSS` and `Copy XPath` buttons.
* **Expected Invariants:**
  - Displays HTTP status, live SIMD arena badge, and total extracted nodes.
  - Selected node card gains green highlight ring (`#22C55E`).
  - Copy buttons write selector to system clipboard and show green checkmark confirmation.

#### `SIT-GUI-06`: Zero-Alloc RAG Markdown Preview & One-Click Copy
* **Objective:** Ensure clean LLM RAG Markdown generated by the Rust backend renders cleanly in inspector view.
* **Component:** `DomInspectorView.tsx` ↔ Clean Markdown AST Display.
* **Test Steps:**
  1. Execute DOM inspection on article/catalog page.
  2. Review Right Column preview containing Markdown AST.
  3. Click `Copy RAG Markdown` button.
* **Expected Invariants:**
  - Formatted Markdown renders with clear headings, lists, tables, and no unparsed HTML tags.
  - Full markdown copied to clipboard with confirmation feedback.

#### `SIT-GUI-07`: High-Throughput Virtualized Log Terminal Filtering & Search
* **Objective:** Test rendering 10,000+ log lines using `@tanstack/react-virtual` with zero frame drops under real-time log flooding.
* **Component:** `JobsView.tsx` ↔ `@tanstack/react-virtual` ↔ `LogEntry`.
* **Test Steps:**
  1. Navigate to Crawl Jobs & Logs tab.
  2. Switch log level filters (`ALL`, `INFO`, `WARN`, `ERROR`).
  3. Type search keyword (e.g. `spider`, `tls`, `200`) in search input.
  4. Rapidly scroll through terminal container.
* **Expected Invariants:**
  - Terminal scrolls at locked 60 FPS without layout thrashing.
  - Only visible DOM nodes rendered; filters apply instantly across log buffer.
  - Color-coded badges accurately reflect log levels (`INFO: blue`, `WARN: amber`, `ERROR: red`).

#### `SIT-GUI-08`: Pipeline Runs State Management & JSONL Export
* **Objective:** Verify active crawler run controls (Pause, Resume) and client-side JSONL export.
* **Component:** `JobsView.tsx` ↔ `SpiderRunItem` table ↔ Browser Download API.
* **Test Steps:**
  1. Click `Pause` on a running crawl run; observe status transition to `PAUSED` and banner notification.
  2. Click `Resume` on paused run; observe status transition back to `RUNNING`.
  3. Click `Export All JSONL`.
* **Expected Invariants:**
  - Row status badge updates dynamically (`RUNNING: pulsing green`, `PAUSED: amber`, `COMPLETED: blue`).
  - File `umbrust_runs_<timestamp>.jsonl` downloaded with valid formatted JSON array.

#### `SIT-GUI-09`: Dead Letter Queue (DLQ) Quarantine Task Inspection
* **Objective:** Validate quarantined task payload rendering, interception reason analysis, and retry counts.
* **Component:** `DlqView.tsx` ↔ `DLQTask` cards.
* **Test Steps:**
  1. Navigate to Dead Letter Queue tab.
  2. Inspect quarantined task cards showing `task_id`, `attempts/max_attempts`, target URL, reason banner, and JSON context.
* **Expected Invariants:**
  - Visual alerts display distinct red/amber borders (`#EF4444`).
  - Formatted JSON payload renders in scrollable code block.

#### `SIT-GUI-10`: DLQ Task Re-queue with Supervised CDP Solver & Bulk Purge
* **Objective:** Test re-queueing individual tasks with CDP browser solver and bulk purge operations.
* **Component:** `DlqView.tsx` ↔ `handleRequeue` ↔ `handlePurgeAll`.
* **Test Steps:**
  1. Click `Re-queue with Supervised CDP Solver` on task `dlq-1`.
  2. Observe loading spinner during re-queue dispatch and subsequent task removal.
  3. Click `Purge All Quarantined`.
* **Expected Invariants:**
  - Task transitions out of list with confirmation message.
  - `Purge All` empties task list and displays empty DLQ state with green checkmark illustration.

#### `SIT-GUI-11`: RBAC Account Management, Role Matrix & Invite Flow
* **Objective:** Test user account listing, 3-tier role matrix display (`Admin`, `Operator`, `Viewer`), and team member invitation modal.
* **Component:** `RbacView.tsx` ↔ `AuthModal.tsx` ↔ `api.listUsers` ↔ `api.register`.
* **Test Steps:**
  1. Navigate to RBAC Access Control tab.
  2. Inspect Authorized Accounts table and Role Matrix cards.
  3. Click `Invite Team Member`. Fill form with email, temporary password, and select role `Operator`.
  4. Submit form.
* **Expected Invariants:**
  - New user registered via API, role assigned, and account table dynamically refreshed.
  - Action confirmation notification banner displayed for 3 seconds.

#### `SIT-GUI-12`: In-Place Role Elevation & Permission Guarding
* **Objective:** Verify changing user roles in table triggers immediate backend update.
* **Component:** `RbacView.tsx` ↔ `api.updateUserRole`.
* **Test Steps:**
  1. In the Authorized Accounts table, locate a user with `Operator` role.
  2. Change dropdown selection to `Admin`.
  3. Refresh table or verify updated badge.
* **Expected Invariants:**
  - Role update API request sent; badge updates to purple `Admin` tag upon success.
  - Error banner shown if current session lacks role modification permissions.

#### `SIT-GUI-13`: Authentication Lifecycle (Login, Session Check, Logout)
* **Objective:** Verify modal authentication, JWT storage, `/api/v1/auth/me` session recovery, and clean logout.
* **Component:** `AuthModal.tsx` ↔ `App.tsx` Profile Footer ↔ `api.client.ts`.
* **Test Steps:**
  1. Click `Authenticate Operator` in sidebar footer.
  2. Switch between `Login` and `Create Account` tabs in modal.
  3. Enter valid credentials and submit.
  4. Observe sidebar profile card showing email and role badge.
  5. Click `Terminate Session`.
* **Expected Invariants:**
  - Successful login stores JWT token in `localStorage`, closes modal, and displays profile card.
  - Reloading browser preserves session via `getMe()`.
  - `Terminate Session` clears token, resets user state, and displays `Authenticate Operator` button.

---

### Suite 8: CLI, PyO3 Bindings & Model Context Protocol (`umbrust-cli` / `umbrust-py`)

#### `SIT-EXT-01`: Model Context Protocol (MCP) Stdio JSON-RPC 2.0 Server
* **Objective:** Verify MCP AI agent tools (`fetch_url`, `extract_css`, `extract_markdown`).
* **Integration Points:** `umbrust-cli mcp` ↔ Stdio Stream ↔ `McpServer`.
* **Test Steps:**
  1. Pipe JSON-RPC request to stdin:
     `{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"fetch_url","arguments":{"url":"https://example.com"}}}`.
  2. Read response from stdout.
* **Expected Invariants:**
  - Returns valid JSON-RPC 2.0 response containing fetched HTML, status, and headers.
  - Malformed JSON returns standard JSON-RPC parse error (`code: -32700`).

#### `SIT-EXT-02`: Python PyO3 ABI3 Async Bridge & GIL Release
* **Objective:** Validate zero-copy buffer transfer and GIL release during asynchronous Python crawls.
* **Integration Points:** `umbrust-py` ↔ Python `asyncio` loop ↔ PyO3.
* **Test Steps:**
  1. Execute Python script invoking `umbrust.fetch_async(spec)` across 100 URLs concurrently.
  2. Run compute-heavy Python thread in parallel.
* **Expected Invariants:**
  - GIL released via `allow_threads` during Tokio network I/O.
  - Parallel Python compute thread experiences 0 GIL starvation.
  - Memory transfers use zero-copy `bytes::Bytes`.

#### `SIT-EXT-03`: Interactive REPL Shell Command Execution
* **Objective:** Test `umbrust shell` interactive command execution, URL fetching, and DOM inspection.
* **Integration Points:** `umbrust-cli` REPL ↔ `rustyline` ↔ `BoringTlsFetcher`.
* **Test Steps:**
  1. Run `open https://example.com`.
  2. Run `css h1` and `md`.
* **Expected Invariants:**
  - Session retains fetched document in memory; subsequent queries execute instantly against cached DOM.

#### `SIT-EXT-04`: CLI Worker Daemon Mode (`umbrust worker`) & Redis Connection
* **Objective:** Verify standalone worker daemon startup, CLI flag parsing (`--queue`, `--consumer-id`, `--redis-url`), and task consumption.
* **Integration Points:** `umbrust-cli::main` ↔ `WorkerDaemon` ↔ Redis.
* **Test Steps:**
  1. Launch `umbrust worker --queue test:stream --consumer-id worker-node-1 --redis-url redis://127.0.0.1:6379`.
  2. Push task to Redis stream.
* **Expected Invariants:**
  - Daemon connects, dequeues task, executes fetcher, and acknowledges without errors.

#### `SIT-EXT-05`: Prometheus Metrics Exporter HTTP Endpoint (`--metrics-port`)
* **Objective:** Ensure CLI worker exposes valid Prometheus metrics scraping endpoint.
* **Integration Points:** `umbrust-cli` ↔ `metrics-exporter-prometheus`.
* **Test Steps:**
  1. Start worker with `--metrics-port 9090`.
  2. Execute `curl http://localhost:9090/metrics`.
* **Expected Invariants:**
  - Returns standard Prometheus text format containing `umbrust_requests_total`, `umbrust_latency_seconds`, `umbrust_worker_rss_bytes`.

#### `SIT-EXT-06`: PyO3 LangChain Document Loader & Vector Store Ingestion Bridge
* **Objective:** Validate Python extension integrates directly with LangChain `Document` schemas without data transformation bottlenecks.
* **Integration Points:** `umbrust-py::PyDocument` ↔ LangChain Python interface.
* **Test Steps:**
  1. Call `doc = umbrust.Document(html)`.
  2. Call `doc.to_markdown()`.
* **Expected Invariants:**
  - Clean markdown string returned directly into Python runtime without intermediate JSON overhead.

#### `SIT-EXT-07`: Python Exception Mapping (`PyValueError`, `PyRuntimeError`)
* **Objective:** Ensure all internal Rust errors are mapped to idiomatic Python exceptions rather than aborting the Python process.
* **Integration Points:** `umbrust-py` error conversions ↔ CPython runtime.
* **Test Steps:**
  1. Pass malformed CSS selector to `PyDocument::css`.
  2. Pass invalid URL to `umbrust.fetch`.
* **Expected Invariants:**
  - Python catches `ValueError` or `RuntimeError` with descriptive error string.

#### `SIT-EXT-08`: PyAsyncio Concurrent Coroutine Scheduler Interop
* **Objective:** Verify running 500 concurrent `asyncio.gather` tasks against `umbrust.fetch_async` does not exhaust Python event loop file descriptors.
* **Integration Points:** `umbrust-py` ↔ Tokio Runtime Handle.
* **Test Steps:**
  1. Launch 500 concurrent coroutines in `asyncio`.
* **Expected Invariants:**
  - All 500 futures resolve without event loop deadlocks.

---

## 4. End-to-End SIT Scenario Execution Flows

### Scenario E2E-01: Anti-Bot Resistant Distributed E-Commerce Scraping & DLQ Lifecycle

```
[Web Studio / CLI]
       │
       ▼ (1. Enqueue 500 Product URLs)
[Redis Cluster Queue: umbrust:jobs:crawl]
       │
       ▼ (2. Dequeue with Group Lease)
[WorkerDaemon Node (BoringSSL Chrome 128 + AutoThrottle)]
       ├── Status 200 OK ────────► [SIMD Arena Relocation Engine]
       │                                  │
       │                                  ▼ (Strict Schema Validation)
       │                           [Valid Record] ──► [ItemExporter (JSONL)]
       │                                  │
       │                                  ▼ (Schema Contract Failed)
       │                           [ExtractionError] ──► Discard (0% Poison)
       │
       ├── Status 403/Challenge ──► [RAII Headless Browser Pool]
       │                                  │
       │                                  ▼ (CDP + Turnstile Solver)
       │                           [Bypassed Body] ──► [ItemExporter]
       │
       └── Retry Budget Exceeded ─► [Dead-Letter Stream: umbrust:jobs:dlq]
                                          │
                                          ▼ (WebSocket Telemetry)
                                   [Web Studio DLQ Inspector Alert]
```

### Scenario E2E-02: Multi-Node Cluster Failover & Stale Lease Reclaim under Node Outage

```
[Master Dispatcher] ──► Enqueue 1,000 URLs to Redis Stream
                              │
             ┌────────────────┴────────────────┐
             ▼ (500 Tasks)                     ▼ (500 Tasks)
     [Worker Pod 1]                     [Worker Pod 2]
             │                                 │
     [SIMULATE SIGKILL]                        │ (Actively Processing)
             │                                 │
      (500 Tasks Orphaned)                     │
             │                                 │
             └────────► [XAUTOCLAIM Scan] ─────┘
                        (Worker Pod 2 Reclaims 500 Tasks)
                               │
                               ▼
                        [100% Crawl Completion]
```

### Scenario E2E-03: RAG Knowledge Base Ingestion via MCP AI Agent

```
[Claude / OpenAI Agent]
       │
       ▼ (1. tools/call: fetch_url "https://news.ycombinator.com")
[Umbrust MCP Server over Stdio]
       │
       ▼ (2. BoringSSL Chrome 128 Transport)
[Raw HTML Response]
       │
       ▼ (3. Zero-Alloc MarkdownExtractor)
[Clean RAG Markdown Document]
       │
       ▼ (4. JSON-RPC Result)
[AI Agent Ingests Direct Markdown to Vector DB]
```

### Scenario E2E-04: Full Web Studio Operator Workflow: Visual Pipeline to Live Execution

```
[Operator in Web Studio UI]
       │
       ▼ (1. Drag Nodes in XYFlow IDE + Configure Selectors)
[Visual Pipeline Canvas]
       │
       ▼ (2. Bi-Directional AST Sync)
[Monaco Editor: spider-config.yaml]
       │
       ▼ (3. Click "Save Pipeline")
[SeaORM SQLite/PostgreSQL Database]
       │
       ▼ (4. Click "Run Test Batch")
[Axum Route: POST /api/v1/spiders/:id/start]
       │
       ▼ (5. Tokio Cluster Fleet Execution)
[WebSocket Telemetry Hub: /ws/telemetry]
       │
       ▼ (6. Real-Time UI Feedback)
[Overview Recharts Graphs + Virtualized Log Terminal]
```

---

## 5. Non-Functional Integration Gates & Quality Standards

| Subsystem | Metric | Gate Threshold | Tooling / Check |
| :--- | :--- | :--- | :--- |
| **Data Integrity** | Heuristic False-Positive Rate | **Strict 0.0% Poisoning** | `cargo test -p umbrust-dom` |
| **Browser Supervision** | RSS Memory per Worker | **< 750 MB Max RSS** | `sysinfo` Watchdog Test |
| **Cluster PEL** | Leaked Redis Pending Entries | **0 Leaked Leases** | `redis-cli XPENDING` verification |
| **Code Coverage** | Workspace Line Coverage | **≥ 90.0%** | `cargo llvm-cov --workspace` |
| **Frontend Gates** | TypeScript & Build Bundle | **0 Errors, Strict Mode** | `npm run build` in `crates/umbrust-ui/ui` |
| **System Gates** | Full Workspace Quality Gate | **100% Green** | `make gate-check` |

---

## 6. Execution Command Quick Reference

```bash
# 1. Run Complete Workspace Rust SIT Integration Suite
RUST_BACKTRACE=1 cargo test --workspace --all-targets -- --nocapture

# 2. Run Redis Cluster Live Integration Tests (Requires local Redis)
cargo test -p umbrust-cluster --test live_redis_tests -- --nocapture

# 3. Run Web Studio Backend & SeaORM SQLite SIT Tests
cargo test -p umbrust-ui --test seaorm_sqlite_tests -- --nocapture

# 4. Verify Frontend Control Plane Build & Type Checks
cd crates/umbrust-ui/ui && npm run build

# 5. Full Quality Gate Verification
make gate-check
```
