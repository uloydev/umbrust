# Umbrust Context & Domain Glossary

Umbrust is a high-throughput, anti-bot resilient distributed scraping engine written in Rust (1.78+).

## Domain Terms

**Fetcher**:
An async client implementing the `Fetcher` trait (e.g. `BoringTlsFetcher`, `ChromiumFetcher`) that executes a `RequestSpec` and returns a `RawResponse`.
_Avoid_: scraper (too broad), crawler

**RequestSpec**:
Immutable configuration describing an outbound HTTP/CDP request: method, URL, headers, body, timeout, and proxy URL.
_Avoid_: task, job (job is queue-level)

**RawResponse**:
Raw payload returned by transport: HTTP status code, response headers, binary byte body, and elapsed duration.
_Avoid_: payload, http_result

**ElementFingerprint**:
Structural vector metrics of a DOM node: tag name, DOM tree depth, sibling offset index, inner text length, and attribute keys.
_Avoid_: selector (selectors are brittle queries; fingerprints are structural signatures)

**Adaptive Relocation**:
Heuristic vector distance comparison (`tag_penalty + depth_delta + sibling_delta + text_delta`) used to find target elements after website DOM mutations.
_Avoid_: fuzzy match, xpath fallback

**Schema Guard (No Silent Poisoning)**:
Strict `validator` + `serde` contract validation executed on relocated candidate node contents. If schema constraints fail, extraction fails rather than emitting dirty data.
_Avoid_: soft validator, sanitizer

**Supervised Worker**:
A child browser process running isolated with an RAII permit, bounded by request count, process lifetime (TTL), and Resident Set Size (RSS) memory ceiling.
_Avoid_: browser instance, tab

**AutoThrottle Engine**:
Per-domain dynamic request rate limiter using Exponential Moving Average (EMA) of latency, triggering 3x latency penalty backoff on HTTP 429/503.
_Avoid_: rate limiter (rate limiters are fixed; this is adaptive feedback)

**Cluster Queue**:
Distributed work-stealing queue abstraction (`ClusterQueue` trait) implemented over Redis Streams with consumer group lease tracking.
_Avoid_: task queue, broker

**Worker Daemon**:
Supervised consumer daemon orchestrating task dequeues, stale-claim cadences, task execution across Fetchers, and task acknowledgment policies to prevent pending entry list (PEL) memory leaks.
_Avoid_: worker thread, loop, poller

**Browser Profile**:
A unified specification of client characteristics (User-Agent, client hint headers, TLS/ALPN parameters) simulating specific real browser engines (e.g. Chrome 128, Firefox 124, Safari 17).
_Avoid_: user agent string, fingerprint config

**Worker Health Policy**:
Pure evaluation policy comparing worker metrics (request count, uptime TTL, RSS memory bytes) against hard operational ceilings to determine when an isolated browser worker must be recycled.
_Avoid_: health check, OOM killer

**Crawl Pipeline**:
An integrated request lifecycle engine combining URL deduplication, dynamic proxy selection, adaptive rate control (AutoThrottle), fetch execution, and progress checkpointing.
_Avoid_: crawler loop, job executor

**Dead-Letter Stream (DLQ)**:
A designated Redis Stream (`umbrust:jobs:dlq`) where tasks exceeding maximum retry budgets are archived with error diagnostics and unacknowledged from the active stream.
_Avoid_: error log, discard bin

**Two-Tier Deduplication Filter**:
Hierarchical URL deduplication combining a local in-memory FastBloom pre-filter with a central Redis Bloom cluster to eliminate redundant network round-trips.
_Avoid_: local cache, visited set

**BoringSSL Transport Engine**:
Low-level TLS & HTTP/2 transport mimicking browser ClientHello extensions, cipher order, ALPN, and JA4 signatures.
_Avoid_: reqwest client, http wrapper

**SIMD Relocation Engine**:
Vectorized element distance computation using AVX2/NEON intrinsics over structural node fingerprints.
_Avoid_: loop comparison, scalar distance

**PyAsyncio Bridge**:
Zero-copy PyO3 async binding exposing Tokio futures directly to Python `asyncio` event loops.
_Avoid_: thread pool wrapper, blocking python bridge
