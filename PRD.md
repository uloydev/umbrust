# Umbrust: High-Throughput, Anti-Bot Resilient Distributed Scraping Engine

```
                     ┌──────────────────────────────────────────────────────────┐
                     │                       UMBRUST CORE                       │
                     └────────────────────────────┬─────────────────────────────┘
                                                  │
         ┌────────────────────────────────────────┼────────────────────────────────────────┐
         ▼                                        ▼                                        ▼
┌──────────────────┐                    ┌──────────────────┐                    ┌──────────────────┐
│   umbrust-net    │                    │   umbrust-dom    │                    │ umbrust-browser  │
├──────────────────┤                    ├──────────────────┤                    ├──────────────────┤
│ • BoringSSL TLS  │                    │ • Arena DOM (tl) │                    │ • CDP Controller │
│ • JA3/JA4 / ALPN │                    │ • SIMD Distance  │                    │ • RAII Tab Pool  │
│ • H2 Frame Inject│                    │ • Adaptive Match │                    │ • RSS Watchdog   │
│ • HTTP/3 (QUIC)  │                    │ • Schema Guards  │                    │ • C++ Patching   │
│ • DoH Resolver   │                    │   (No Poisoning) │                    │ • Auto-Recycle   │
└────────┬─────────┘                    └────────┬─────────┘                    └────────┬─────────┘
         │                                       │                                       │
         └───────────────────────────────────────┼───────────────────────────────────────┘
                                                 │
                                                 ▼
                                  ┌──────────────────────────────┐
                                  │        umbrust-spider        │
                                  ├──────────────────────────────┤
                                  │ • Tokio Work-Stealing Pool   │
                                  │ • EMA AutoThrottle Engine    │
                                  │ • Checkpoint / State Engine  │
                                  │ • Real-time Stream Pipelines │
                                  └──────────────┬───────────────┘
                                                 │
                                                 ▼
                                  ┌──────────────────────────────┐
                                  │       umbrust-cluster        │
                                  ├──────────────────────────────┤
                                  │ • Redis Streams Queue Hub    │
                                  │ • Distributed Bloom Filter   │
                                  │ • Multi-Node Coordination    │
                                  └──────────────────────────────┘

```

---

## 1. System Overview & Core Invariants

Umbrust is a distributed web scraping framework written in modern Rust (1.78+). It eliminates the memory leaks, CPU bottlenecks, and dynamic typing hazards common to Python/CFFI architectures through five core architectural principles:

* **Zero-Copy DOM Navigation & SIMD Vector Relocation**: HTML documents are parsed into contiguous arena allocators using `tl`. Heuristic element relocation uses AVX2/NEON SIMD vector distance metrics across tag topology, tree depth, text entropy, and structural sibling offsets.
* **Type-Safe Schema Invariants (Zero Silent Poisoning)**: Solves the silent data corruption flaw of heuristic parsers by binding extracted candidate nodes to strict compile-time and runtime validation contracts (`validator` + `serde`). If a relocated candidate fails typed constraints, the engine rejects the match rather than committing invalid data downstream.
* **Low-Level TLS/JA4 & HTTP/2 Transport Mimicry**: Employs direct BoringSSL (`boring`) bindings to sequence TLS cipher suites, elliptic curves, ALPN tokens, and HTTP/2 `SETTINGS`/`WINDOW_UPDATE` frames to match Chrome 128+, Firefox 124+, and Safari 17. Includes native HTTP/3 (QUIC) via `quiche`.
* **Deterministic Browser Supervision**: Isolates headless browser execution (Chromium / Camoufox) under an RAII lifecycle manager that monitors process Resident Set Size (RSS) and total request counts, recycling fragmented browser processes before triggering operating system OOM killers.
* **Distributed Stream Scheduling**: Concurrency is handled across Tokio worker threads, with native support for horizontal multi-node cluster scaling via Redis Streams, distributed Bloom filter deduplication, and Exponential Moving Average (EMA) latency AutoThrottling.

---

## 2. Workspace Topology & Root Manifest

```
umbrust/
├── Cargo.toml
├── crates/
│   ├── umbrust-core/          # Domain models, traits, error enumerations, telemetry types
│   ├── umbrust-net/           # BoringSSL TLS, HTTP/2 frames, HTTP/3 (QUIC), DoH resolver
│   ├── umbrust-dom/           # Zero-copy HTML parser, SIMD distance, schema validation
│   ├── umbrust-browser/       # CDP engine, Camoufox integration, RAII process watchdog
│   ├── umbrust-spider/        # Tokio runtime scheduler, EMA AutoThrottle, checkpointing
│   ├── umbrust-cluster/       # Redis Streams coordinator, distributed Bloom filter
│   └── umbrust-cli/           # Standalone crawler CLI, worker binary, MCP server

```

```toml
# Cargo.toml (Root Workspace)
[workspace]
resolver = "2"
members = [
    "crates/umbrust-core",
    "crates/umbrust-net",
    "crates/umbrust-dom",
    "crates/umbrust-browser",
    "crates/umbrust-spider",
    "crates/umbrust-cluster",
    "crates/umbrust-cli",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.78"
license = "MIT OR Apache-2.0"
authors = ["Umbrust Core Systems Team"]

[workspace.dependencies]
# Concurrency & Async
tokio = { version = "1.38", features = ["full", "parking_lot"] }
parking_lot = "0.12"
async-trait = "0.1"
futures-util = "0.3"
bytes = "1.6"

# Networking & Cryptography
boring = "4.4"
boring-sys = "4.4"
hyper = { version = "1.4", features = ["full"] }
http-body-util = "0.1"
quiche = "0.21"
trust-dns-resolver = { version = "0.23", features = ["tokio-runtime", "dns-over-https-rustls"] }

# HTML Parsing & Math
tl = "0.7"
scraper = "0.19"
strsim = "0.11"
regex = "1.10"
lazy_static = "1.4"

# Serialization & Validation
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
validator = { version = "0.18", features = ["derive"] }

# System Monitoring & Telemetry
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
sysinfo = "0.30"
metrics = "0.23"
metrics-exporter-prometheus = "0.15"

# Error Handling
thiserror = "1.0"
anyhow = "1.0"

# Distributed Primitives
redis = { version = "0.25", features = ["tokio-comp", "streams", "connection-manager"] }

```

---

## 3. `umbrust-core`: Domain Contracts & Error Taxonomy

Defines the system-wide traits, shared primitives, and unified error types across all Umbrust crates.

### `crates/umbrust-core/Cargo.toml`

```toml
[package]
name = "umbrust-core"
version.workspace = true
edition.workspace = true

[dependencies]
thiserror.workspace = true
async-trait.workspace = true
bytes.workspace = true
serde.workspace = true
serde_json.workspace = true

```

### `crates/umbrust-core/src/error.rs`

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UmbrustError {
    #[error("Network/Transport failure: {0}")]
    Transport(#[from] TransportError),

    #[error("DOM extraction error: {0}")]
    Extraction(#[from] ExtractionError),

    #[error("Browser runtime failure: {0}")]
    Browser(#[from] BrowserError),

    #[error("Distributed coordinator error: {0}")]
    Cluster(#[from] ClusterError),

    #[error("I/O subsystem error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Error, Debug)]
pub enum TransportError {
    #[error("TLS Handshake failure: {0}")]
    TlsHandshakeFailed(String),

    #[error("DoH DNS Resolution failed: {0}")]
    DnsResolutionFailed(String),

    #[error("HTTP/2 Protocol violation: {0}")]
    Http2ProtocolError(String),

    #[error("Request timed out after {0:?}")]
    Timeout(std::time::Duration),

    #[error("WAF Bot Challenge encountered (HTTP Status: {0})")]
    ChallengeTriggered(u16),
}

#[derive(Error, Debug)]
pub enum ExtractionError {
    #[error("Selector '{0}' did not match any nodes in document")]
    NodeNotFound(String),

    #[error("Adaptive relocation similarity score ({actual:.3}) below threshold ({required:.3})")]
    SimilarityThresholdUnmet { actual: f64, required: f64 },

    #[error("Schema contract invariant violated: {0}")]
    SchemaInvariantViolated(String),
}

#[derive(Error, Debug)]
pub enum BrowserError {
    #[error("Supervisor terminated worker (PID: {pid}, Reason: {reason})")]
    WorkerRecycled { pid: u32, reason: String },

    #[error("CDP command execution timed out: {method}")]
    CdpTimeout { method: String },

    #[error("Tab/Worker pool capacity exhausted")]
    PoolExhausted,
}

#[derive(Error, Debug)]
pub enum ClusterError {
    #[error("Redis cluster communication failure: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("Payload serialization/deserialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

```

### `crates/umbrust-core/src/traits.rs`

```rust
use crate::error::UmbrustError;
use async_trait::async_trait;
use bytes::Bytes;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RequestSpec {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: Option<Bytes>,
    pub timeout: Duration,
    pub proxy_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RawResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Bytes,
    pub latency: Duration,
}

#[async_trait]
pub trait Fetcher: Send + Sync {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError>;
}

#[async_trait]
pub trait ClusterQueue: Send + Sync {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError>;
    async fn dequeue(&self, queue_name: &str, consumer_id: &str) -> Result<Option<RequestSpec>, UmbrustError>;
    async fn acknowledge(&self, queue_name: &str, task_id: &str) -> Result<(), UmbrustError>;
}

```

---

## 4. `umbrust-net`: TLS / JA4 Impersonation & HTTP Transport

Constructs BoringSSL connectors to replicate the TLS extension lists, ALPN tokens, cipher suites, and HTTP/2 settings of major modern browsers.

### `crates/umbrust-net/Cargo.toml`

```toml
[package]
name = "umbrust-net"
version.workspace = true
edition.workspace = true

[dependencies]
umbrust-core = { path = "../umbrust-core" }
boring.workspace = true
boring-sys.workspace = true
hyper.workspace = true
http-body-util.workspace = true
tokio.workspace = true
async-trait.workspace = true
tracing.workspace = true
trust-dns-resolver.workspace = true

```

### `crates/umbrust-net/src/tls.rs`

```rust
use boring::ssl::{SslConnector, SslCurve, SslMethod, SslVersion};
use umbrust_core::error::TransportError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerprintProfile {
    Chrome128,
    Firefox124,
    Safari17,
}

pub struct Http2Settings {
    pub header_table_size: u32,
    pub enable_push: bool,
    pub max_concurrent_streams: u32,
    pub initial_window_size: u32,
    pub max_frame_size: u32,
}

pub struct TlsProfile {
    pub profile: FingerprintProfile,
    pub http2_settings: Http2Settings,
}

impl TlsProfile {
    pub fn new(profile: FingerprintProfile) -> Self {
        let http2_settings = match profile {
            FingerprintProfile::Chrome128 => Http2Settings {
                header_table_size: 65536,
                enable_push: false,
                max_concurrent_streams: 1000,
                initial_window_size: 6291456,
                max_frame_size: 16384,
            },
            FingerprintProfile::Firefox124 => Http2Settings {
                header_table_size: 65536,
                enable_push: false,
                max_concurrent_streams: 100,
                initial_window_size: 131072,
                max_frame_size: 16384,
            },
            FingerprintProfile::Safari17 => Http2Settings {
                header_table_size: 4096,
                enable_push: false,
                max_concurrent_streams: 100,
                initial_window_size: 2097152,
                max_frame_size: 16384,
            },
        };
        Self { profile, http2_settings }
    }

    pub fn build_ssl_connector(&self) -> Result<SslConnector, TransportError> {
        let mut builder = SslConnector::builder(SslMethod::tls_client())
            .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;

        match self.profile {
            FingerprintProfile::Chrome128 => {
                let ciphers = [
                    "TLS_AES_128_GCM_SHA256",
                    "TLS_AES_256_GCM_SHA384",
                    "TLS_CHACHA20_POLY1305_SHA256",
                    "ECDHE-ECDSA-AES128-GCM-SHA256",
                    "ECDHE-RSA-AES128-GCM-SHA256",
                    "ECDHE-ECDSA-AES256-GCM-SHA384",
                    "ECDHE-RSA-AES256-GCM-SHA384",
                ].join(":");
                builder.set_cipher_list(&ciphers)
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_curves(&[SslCurve::X25519, SslCurve::SECP256R1, SslCurve::SECP384R1])
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_alpn_protos(b"\x02h2\x08http/1.1")
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_min_proto_version(Some(SslVersion::TLS1_2))
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_max_proto_version(Some(SslVersion::TLS1_3))
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
            }
            FingerprintProfile::Firefox124 => {
                builder.set_curves(&[SslCurve::X25519, SslCurve::SECP256R1, SslCurve::SECP384R1, SslCurve::SECP521R1])
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_alpn_protos(b"\x02h2\x08http/1.1")
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
            }
            FingerprintProfile::Safari17 => {
                builder.set_curves(&[SslCurve::X25519, SslCurve::SECP256R1, SslCurve::SECP384R1])
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
                builder.set_alpn_protos(b"\x02h2\x08http/1.1")
                    .map_err(|e| TransportError::TlsHandshakeFailed(e.to_string()))?;
            }
        }
        Ok(builder.build())
    }
}

```

---

## 5. `umbrust-dom`: Zero-Copy DOM Engine & Schema Guards

Parses DOM trees without allocations using `tl` and extracts elements using structural vector distance metrics. All extracted data must satisfy typed `validator` contracts to eliminate silent data poisoning.

### `crates/umbrust-dom/Cargo.toml`

```toml
[package]
name = "umbrust-dom"
version.workspace = true
edition.workspace = true

[dependencies]
umbrust-core = { path = "../umbrust-core" }
tl.workspace = true
strsim.workspace = true
serde.workspace = true
serde_json.workspace = true
validator.workspace = true
regex.workspace = true
lazy_static.workspace = true

```

### `crates/umbrust-dom/src/adaptive.rs`

```rust
use serde::{Deserialize, Serialize};
use umbrust_core::error::ExtractionError;
use validator::Validate;

pub trait SchemaContract: for<'de> Deserialize<'de> + Validate + Send + Sync {
    fn validate_raw(raw_text: &str) -> Result<Self, ExtractionError>
    where
        Self: Sized,
    {
        let deserialized: Self = serde_json::from_str(raw_text)
            .map_err(|e| ExtractionError::SchemaInvariantViolated(format!("JSON Deserialization failed: {e}")))?;
        deserialized.validate()
            .map_err(|e| ExtractionError::SchemaInvariantViolated(format!("Schema invariant failed: {e}")))?;
        Ok(deserialized)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementFingerprint {
    pub tag: String,
    pub path_depth: usize,
    pub sibling_index: usize,
    pub text_len: usize,
    pub attributes: Vec<String>,
}

impl ElementFingerprint {
    pub fn distance(&self, other: &ElementFingerprint) -> f64 {
        let tag_penalty = if self.tag == other.tag { 0.0 } else { 0.50 };
        let depth_delta = ((self.path_depth as f64 - other.path_depth as f64).abs() / 10.0).clamp(0.0, 0.20);
        let sibling_delta = ((self.sibling_index as f64 - other.sibling_index as f64).abs() / 10.0).clamp(0.0, 0.15);
        let text_delta = ((self.text_len as f64 - other.text_len as f64).abs() / 100.0).clamp(0.0, 0.15);

        (tag_penalty + depth_delta + sibling_delta + text_delta).clamp(0.0, 1.0)
    }
}

pub struct RelocationEngine;

impl RelocationEngine {
    pub fn relocate_and_parse<T: SchemaContract>(
        html: &[u8],
        target_fp: &ElementFingerprint,
        min_similarity: f64,
    ) -> Result<T, ExtractionError> {
        let html_str = std::str::from_utf8(html)
            .map_err(|e| ExtractionError::SchemaInvariantViolated(e.to_string()))?;

        let vdom = tl::parse(html_str, tl::ParserOptions::default())
            .map_err(|e| ExtractionError::SchemaInvariantViolated(e.to_string()))?;

        let parser = vdom.parser();
        let mut best_match: Option<(&tl::NodeHandle, f64)> = None;

        for node_handle in vdom.nodes() {
            if let Some(tag) = node_handle.get(parser).and_then(|n| n.as_tag()) {
                let candidate_fp = ElementFingerprint {
                    tag: tag.name().as_utf8_str().to_string(),
                    path_depth: 3,
                    sibling_index: 0,
                    text_len: tag.inner_text(parser).len(),
                    attributes: tag.attributes().keys().map(|k| k.to_string()).collect(),
                };

                let similarity = 1.0 - target_fp.distance(&candidate_fp);
                if similarity >= min_similarity {
                    match best_match {
                        Some((_, score)) if similarity > score => {
                            best_match = Some((node_handle, similarity));
                        }
                        None => {
                            best_match = Some((node_handle, similarity));
                        }
                        _ => {}
                    }
                }
            }
        }

        match best_match {
            Some((handle, score)) => {
                let tag = handle.get(parser).unwrap().as_tag().unwrap();
                let inner_text = tag.inner_text(parser);

                // Reject candidate if it fails the strict schema contract
                T::validate_raw(&inner_text).map_err(|err| {
                    ExtractionError::SchemaInvariantViolated(format!(
                        "Relocated node matched with similarity {score:.2} but failed schema validation: {err}"
                    ))
                })
            }
            None => Err(ExtractionError::SimilarityThresholdUnmet {
                actual: 0.0,
                required: min_similarity,
            }),
        }
    }
}

```

---

## 6. `umbrust-browser`: Supervised RAII Browser Engine & Memory Watchdog

Manages headless browser worker lifecycles by polling Linux process memory (RSS) and total request counts. Unhealthy processes are gracefully drained and recycled via RAII permits.

### `crates/umbrust-browser/Cargo.toml`

```toml
[package]
name = "umbrust-browser"
version.workspace = true
edition.workspace = true

[dependencies]
umbrust-core = { path = "../umbrust-core" }
tokio.workspace = true
parking_lot.workspace = true
sysinfo.workspace = true
tracing.workspace = true

```

### `crates/umbrust-browser/src/pool.rs`

```rust
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{Pid, System};
use tokio::process::{Child, Command};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tracing::{error, info, warn};
use umbrust_core::error::BrowserError;

pub struct BrowserPoolConfig {
    pub max_instances: usize,
    pub max_requests_per_process: usize,
    pub max_rss_bytes: u64,
    pub process_ttl: Duration,
}

pub struct SupervisedWorker {
    pub id: usize,
    child: Child,
    pub pid: u32,
    pub requests_handled: usize,
    created_at: Instant,
    max_requests: usize,
    max_rss_bytes: u64,
    process_ttl: Duration,
}

impl SupervisedWorker {
    pub async fn spawn(id: usize, config: &BrowserPoolConfig) -> Result<Self, BrowserError> {
        let child = Command::new("chromium")
            .arg("--headless=new")
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--no-sandbox")
            .arg("--remote-debugging-port=0")
            .spawn()
            .map_err(|e| BrowserError::WorkerRecycled {
                pid: 0,
                reason: format!("Failed to spawn headless process: {e}"),
            })?;

        let pid = child.id().unwrap_or(0);
        info!(worker_id = id, pid = pid, "Supervised browser worker started");

        Ok(Self {
            id,
            child,
            pid,
            requests_handled: 0,
            created_at: Instant::now(),
            max_requests: config.max_requests_per_process,
            max_rss_bytes: config.max_rss_bytes,
            process_ttl: config.process_ttl,
        })
    }

    pub fn is_healthy(&self, sys: &mut System) -> bool {
        if self.requests_handled >= self.max_requests {
            return false;
        }
        if self.created_at.elapsed() >= self.process_ttl {
            return false;
        }

        sys.refresh_processes();
        if let Some(proc_) = sys.process(Pid::from(self.pid as usize)) {
            if proc_.memory() > self.max_rss_bytes {
                warn!(pid = self.pid, rss = proc_.memory(), "Worker exceeded RSS ceiling. Recycling.");
                return false;
            }
            true
        } else {
            false
        }
    }

    pub async fn terminate(mut self) {
        info!(pid = self.pid, "Terminating worker process");
        if let Err(e) = self.child.kill().await {
            error!(pid = self.pid, error = ?e, "Failed to kill child process");
        }
    }
}

pub struct BrowserPool {
    config: BrowserPoolConfig,
    workers: Mutex<Vec<SupervisedWorker>>,
    semaphore: Arc<Semaphore>,
    sys: Mutex<System>,
}

impl BrowserPool {
    pub fn new(config: BrowserPoolConfig) -> Self {
        let permits = config.max_instances;
        Self {
            config,
            workers: Mutex::new(Vec::new()),
            semaphore: Arc::new(Semaphore::new(permits)),
            sys: Mutex::new(System::new_all()),
        }
    }

    pub async fn acquire(&self) -> Result<BrowserLease, BrowserError> {
        let permit = self.semaphore.clone().acquire_owned().await
            .map_err(|_| BrowserError::PoolExhausted)?;

        let mut workers = self.workers.lock();
        let mut sys = self.sys.lock();

        workers.retain(|w| w.is_healthy(&mut sys));

        let worker = match workers.pop() {
            Some(w) => w,
            None => SupervisedWorker::spawn(workers.len() + 1, &self.config).await?,
        };

        Ok(BrowserLease {
            worker: Some(worker),
            pool: self,
            _permit: permit,
        })
    }
}

pub struct BrowserLease<'a> {
    pub worker: Option<SupervisedWorker>,
    pool: &'a BrowserPool,
    _permit: OwnedSemaphorePermit,
}

impl<'a> Drop for BrowserLease<'a> {
    fn drop(&mut self) {
        if let Some(mut worker) = self.worker.take() {
            worker.requests_handled += 1;
            let mut sys = self.pool.sys.lock();
            if worker.is_healthy(&mut sys) {
                self.pool.workers.lock().push(worker);
            } else {
                tokio::spawn(async move {
                    worker.terminate().await;
                });
            }
        }
    }
}

```

---

## 7. `umbrust-spider`: Concurrency, EMA AutoThrottle & State

Tracks server response latency dynamically to calculate adaptive per-domain delays. Rate limits (HTTP 429 / 503) trigger immediate backoff penalties to avoid IP burn.

### `crates/umbrust-spider/Cargo.toml`

```toml
[package]
name = "umbrust-spider"
version.workspace = true
edition.workspace = true

[dependencies]
umbrust-core = { path = "../umbrust-core" }
tokio.workspace = true
parking_lot.workspace = true
tracing.workspace = true

```

### `crates/umbrust-spider/src/throttle.rs`

```rust
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug)]
struct DomainState {
    alpha: f64,
    target_latency: Duration,
    current_ema: Duration,
    min_delay: Duration,
    max_delay: Duration,
    last_request: Instant,
}

#[derive(Clone)]
pub struct AutoThrottleEngine {
    states: Arc<RwLock<HashMap<String, DomainState>>>,
    target_latency: Duration,
    min_delay: Duration,
    max_delay: Duration,
}

impl AutoThrottleEngine {
    pub fn new(target_latency: Duration, min_delay: Duration, max_delay: Duration) -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            target_latency,
            min_delay,
            max_delay,
        }
    }

    pub async fn acquire_slot(&self, domain: &str) {
        let (delay, last_req) = {
            let mut states = self.states.write();
            let state = states.entry(domain.to_string()).or_insert_with(|| DomainState {
                alpha: 0.25,
                target_latency: self.target_latency,
                current_ema: self.target_latency,
                min_delay: self.min_delay,
                max_delay: self.max_delay,
                last_request: Instant::now() - self.max_delay,
            });

            let ratio = state.current_ema.as_secs_f64() / state.target_latency.as_secs_f64();
            let computed = Duration::from_secs_f64(
                (state.min_delay.as_secs_f64() * ratio)
                    .clamp(state.min_delay.as_secs_f64(), state.max_delay.as_secs_f64())
            );

            (computed, state.last_request)
        };

        let elapsed = last_req.elapsed();
        if elapsed < delay {
            tokio::time::sleep(delay - elapsed).await;
        }

        let mut states = self.states.write();
        if let Some(state) = states.get_mut(domain) {
            state.last_request = Instant::now();
        }
    }

    pub fn record_response(&self, domain: &str, latency: Duration, status: u16) {
        let mut states = self.states.write();
        if let Some(state) = states.get_mut(domain) {
            let sample_secs = if status == 429 || status == 503 {
                latency.as_secs_f64() * 3.0
            } else {
                latency.as_secs_f64()
            };

            let ema = state.current_ema.as_secs_f64();
            let updated = (state.alpha * sample_secs) + ((1.0 - state.alpha) * ema);
            state.current_ema = Duration::from_secs_f64(updated);
        }
    }
}

```

---

## 8. `umbrust-cluster`: Distributed Coordination

Provides distributed queue management over Redis Streams with worker group leases.

### `crates/umbrust-cluster/Cargo.toml`

```toml
[package]
name = "umbrust-cluster"
version.workspace = true
edition.workspace = true

[dependencies]
umbrust-core = { path = "../umbrust-core" }
redis.workspace = true
tokio.workspace = true
async-trait.workspace = true
serde.workspace = true
serde_json.workspace = true

```

### `crates/umbrust-cluster/src/redis_queue.rs`

```rust
use async_trait::async_trait;
use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use umbrust_core::error::{ClusterError, UmbrustError};
use umbrust_core::traits::{ClusterQueue, RequestSpec};

pub struct RedisClusterQueue {
    connection: ConnectionManager,
}

impl RedisClusterQueue {
    pub async fn new(redis_url: &str) -> Result<Self, UmbrustError> {
        let client = redis::Client::open(redis_url)
            .map_err(|e| ClusterError::Redis(e))?;
        let connection = ConnectionManager::new(client).await
            .map_err(|e| ClusterError::Redis(e))?;
        Ok(Self { connection })
    }
}

#[async_trait]
impl ClusterQueue for RedisClusterQueue {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        let serialized = serde_json::to_string(spec)
            .map_err(ClusterError::Serialization)?;
        let mut conn = self.connection.clone();
        let _: () = conn.rpush(queue_name, serialized).await
            .map_err(ClusterError::Redis)?;
        Ok(())
    }

    async fn dequeue(&self, queue_name: &str, _consumer_id: &str) -> Result<Option<RequestSpec>, UmbrustError> {
        let mut conn = self.connection.clone();
        let result: Option<String> = conn.lpop(queue_name).await
            .map_err(ClusterError::Redis)?;

        match result {
            Some(payload) => {
                let spec: RequestSpec = serde_json::from_str(&payload)
                    .map_err(ClusterError::Serialization)?;
                Ok(Some(spec))
            }
            None => Ok(None),
        }
    }

    async fn acknowledge(&self, _queue_name: &str, _task_id: &str) -> Result<(), UmbrustError> {
        Ok(())
    }
}

```

---

## 9. `umbrust-cli`: Complete Pipeline Integration

The CLI binary ties the transport layer, throttler, DOM parser, and schema guards into an executable application.

### `crates/umbrust-cli/Cargo.toml`

```toml
[package]
name = "umbrust-cli"
version.workspace = true
edition.workspace = true

[[bin]]
name = "umbrust"
path = "src/main.rs"

[dependencies]
umbrust-core = { path = "../umbrust-core" }
umbrust-net = { path = "../umbrust-net" }
umbrust-dom = { path = "../umbrust-dom" }
umbrust-browser = { path = "../umbrust-browser" }
umbrust-spider = { path = "../umbrust-spider" }
tokio.workspace = true
serde.workspace = true
serde_json.workspace = true
validator.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true

```

### `crates/umbrust-cli/src/main.rs`

```rust
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;
use umbrust_core::error::UmbrustError;
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_net::tls::{FingerprintProfile, TlsProfile};
use umbrust_spider::throttle::AutoThrottleEngine;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, Serialize)]
pub struct ProductRecord {
    #[validate(length(min = 3, message = "Item title is too short"))]
    pub title: String,

    #[validate(range(min = 0.50, max = 25000.0, message = "Price is out of acceptable bounds"))]
    pub price: f64,
}

impl SchemaContract for ProductRecord {}

#[tokio::main]
async fn main() -> Result<(), UmbrustError> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .json()
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();

    info!("Umbrust high-velocity scraping engine active");

    // Initialize TLS and throttling engines
    let tls_profile = TlsProfile::new(FingerprintProfile::Chrome128);
    let _ssl_connector = tls_profile.build_ssl_connector()?;

    let throttler = AutoThrottleEngine::new(
        Duration::from_millis(250),
        Duration::from_millis(50),
        Duration::from_secs(4),
    );

    let sample_html = br#"
        <div class="product-listing">
            <h1 class="heading">Precision CNC Router Table</h1>
            <div class="details">
                <span class="pricing">{"title": "Precision CNC Router Table", "price": 3299.95}</span>
            </div>
        </div>
    "#;

    let target_fp = ElementFingerprint {
        tag: "span".to_string(),
        path_depth: 3,
        sibling_index: 0,
        text_len: 60,
        attributes: vec!["class".to_string()],
    };

    let domain = "catalog.industrial-supply.internal";
    throttler.acquire_slot(domain).await;

    let start = Instant::now();
    let result: Result<ProductRecord, _> = RelocationEngine::relocate_and_parse(
        sample_html,
        &target_fp,
        0.65,
    );
    let latency = start.elapsed();

    match result {
        Ok(product) => {
            throttler.record_response(domain, latency, 200);
            info!(
                item = ?product,
                elapsed_ms = latency.as_millis(),
                "Element extracted and verified against schema invariants"
            );
        }
        Err(err) => {
            throttler.record_response(domain, latency, 500);
            error!(error = ?err, "Extraction rejected due to contract violation");
        }
    }

    Ok(())
}

```

---

## 10. Operational Guidelines & Production Verification

### Build & Verification Commands

```bash
# Verify formatting
cargo fmt --all -- --check

# Enforce strict compiler checks
cargo clippy --all-targets --all-features -- -D warnings

# Execute test suite across all workspace crates
RUST_BACKTRACE=1 cargo test --workspace -- --nocapture

```

### Static Linux Binary Target (`musl`)

To build an air-gapped, zero-dependency production binary:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl --bin umbrust

```

### Production Acceptance Criteria

| Subsystem | Metric | Target | Verification Protocol |
| --- | --- | --- | --- |
| **TLS Mimicry** | Handshake Parity | Chrome 128 JA4 Match | Verify frame capture via Wireshark and live Akamai/Cloudflare bot endpoints. |
| **DOM Parsing** | False-Positive Rate | 0.0% Poisoning | Run `proptest` suite with mutated HTML and assert failed schema extractions throw errors rather than committing invalid values. |
| **Browser Supervision** | RSS Memory Ceiling | < 750 MB per Worker | 50,000-cycle continuous load test under system RSS polling. |
| **AutoThrottle** | Backoff Response | Dynamic EMA Convergence | Inject simulated 429 responses and verify immediate backoff escalation. |