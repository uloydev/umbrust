# Umbrust 🦀 🕸️

**High-Throughput, Anti-Bot Resilient Distributed Scraping Engine & LLM Ingestion Pipeline**

[![Rust](https://img.shields.io/badge/rust-1.78%2B-orange.svg)](https://www.rust-lang.org)
[![Python](https://img.shields.io/badge/python-3.9%2B-blue.svg)](https://www.python.org)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Build & Test](https://img.shields.io/badge/gates-passing-green.svg)](Makefile)
[![Coverage](https://img.shields.io/badge/coverage-90.28%25-brightgreen.svg)](Makefile)

---

**Umbrust** is an industrial-grade web scraping and document extraction engine written in pure **Rust** with native **Python / PyO3** bindings and **Model Context Protocol (MCP)** support.

It eliminates the memory leaks, CPU bottlenecks, and silent data corruption common to Python/CFFI scraping architectures through **zero-copy DOM arena parsing**, **type-safe schema guards**, **low-level TLS/JA4 browser impersonation**, and **deterministic RAII browser process supervision**.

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
│ • TLS / ALPN     │                    │ • Arena DOM (tl) │                    │ • CDP Controller │
│ • JA3/JA4 Mimic  │                    │ • SIMD Distance  │                    │ • RAII Tab Pool  │
│ • HTTP/2 Tuning  │                    │ • Schema Guards  │                    │ • RSS Watchdog   │
│ • DoH Resolver   │                    │ • RAG Markdown   │                    │ • Auto-Recycle   │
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
                                  │ • Smart Proxy Quarantine     │
                                  │ • Spider Templates           │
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

## ⚡ Key Highlights & Benchmark Comparison

Compared against industry standards (**Scrapling**, **Selectolax**, **Parsel/Scrapy**, and **BeautifulSoup4**) on identical test fixtures (see full [BENCHMARK.md](BENCHMARK.md)):

* **115x Faster Nested CSS Queries**: Evaluates selectors directly across integer indices in contiguous arena buffers (`0.10 ms` vs `11.74 ms`).
* **31x Faster RAG Markdown Extraction**: Zero-allocation streaming parser converts messy HTML into clean LLM markdown (`5.07 ms` vs `161.24 ms`).
* **Zero Silent Data Poisoning**: Heuristic candidate nodes must satisfy compile-time type contracts (`validator` + `serde`) before extraction commit.
* **Deterministic Memory (Zero 24/7 Heap Leaks)**: Instantaneous deallocation upon arena drop; RAII process watchdog recycles fragmented Chromium instances at RSS thresholds.
* **Low-Level Anti-Bot Mimicry**: Sequences TLS cipher suites, elliptic curves, ALPN tokens, and HTTP/2 settings matching Chrome 128, Firefox 124, and Safari 17.

---

## 📦 Workspace Crate Topology

| Crate | Description | Key Modules / Traits |
| :--- | :--- | :--- |
| [`crates/umbrust-dom`](crates/umbrust-dom) | Zero-copy DOM arena, SIMD vector relocation, and RAG Markdown extraction | `Document`, `MarkdownExtractor`, `RelocationEngine` |
| [`crates/umbrust-net`](crates/umbrust-net) | TLS fingerprinting (Chrome/Firefox/Safari), HTTP/2 frame tuning, and DoH | `BoringTlsFetcher`, `FingerprintProfile`, `DohResolver` |
| [`crates/umbrust-browser`](crates/umbrust-browser) | CDP WebSocket controller, RAII browser pool, and Turnstile solver | `ChromiumFetcher`, `BrowserPool`, `TurnstileSolver` |
| [`crates/umbrust-spider`](crates/umbrust-spider) | Tokio crawl engine, EMA AutoThrottle, and proxy quarantine pool | `CrawlEngine`, `ProxyPool`, `AutoThrottleEngine` |
| [`crates/umbrust-cluster`](crates/umbrust-cluster) | Distributed Redis Streams task leases and two-tier Bloom filter dedup | `RedisClusterQueue`, `DistributedBloomFilter` |
| [`crates/umbrust-cli`](crates/umbrust-cli) | Standalone CLI binary, interactive scraping shell, and worker cluster daemon | `cargo run --bin umbrust` |
| [`crates/umbrust-py`](crates/umbrust-py) | High-performance Python extension module (PyO3 + ABI3) | `from umbrust import Engine, Document` |

---

## 🚀 Quickstart

### 1. Using Umbrust in Rust

Add the desired crates to your `Cargo.toml`:
```toml
[dependencies]
umbrust-dom = { path = "crates/umbrust-dom" }
umbrust-net = { path = "crates/umbrust-net" }
tokio = { version = "1", features = ["full"] }
```

```rust
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::selector::Document;
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Fetch with Chrome 128 TLS & HTTP/2 impersonation
    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let spec = RequestSpec::new("https://news.ycombinator.com");
    let response = fetcher.fetch(&spec).await?;

    // 2. Zero-copy Arena DOM queries
    let doc = Document::parse(&response.text_lossy())?;
    let titles = doc.css(".titleline > a")?;
    println!("Extracted {} headlines!", titles.len());

    // 3. Clean LLM / RAG Markdown conversion
    let markdown = MarkdownExtractor::to_markdown(&response.text_lossy());
    println!("RAG Markdown:\n{}", &markdown[..300]);

    Ok(())
}
```

---

### 2. Using Umbrust in Python

Compile the extension and import directly in Python:
```bash
python3 -m venv .venv
source .venv/bin/activate
pip install maturin
maturin develop -m crates/umbrust-py/Cargo.toml --release
```

```python
import umbrust

# Synchronous high-speed scraping
engine = umbrust.Engine(browser_profile="chrome")
res = engine.fetch("https://news.ycombinator.com")

print("Status:", res.status)

# Zero-copy CSS querying
doc = res.document()
titles = doc.css(".titleline > a")
print("Top Headline:", titles[0])

# Clean RAG Markdown conversion
clean_md = res.to_markdown()

# LangChain Document Ingestion
from umbrust import UmbrustLoader
loader = UmbrustLoader(["https://quotes.toscrape.com"])
docs = loader.load()
```

---

### 3. Model Context Protocol (MCP) Server

Umbrust exposes native scraping and DOM tools over MCP for LLMs and AI Agents (Claude Desktop, Kilo, Cursor):

```python
from mcp.server.fastmcp import FastMCP
import umbrust

mcp = FastMCP("Umbrust Scraping Engine")
engine = umbrust.Engine(browser_profile="chrome")

@mcp.tool()
def fetch_markdown(url: str) -> str:
    """Fetch website and convert directly to clean RAG markdown for LLM context."""
    return engine.fetch(url).to_markdown()

@mcp.tool()
def extract_elements(url: str, css_selector: str) -> list[str]:
    """Fetch website and extract text elements using zero-copy CSS selectors."""
    return engine.fetch(url).document().css(css_selector)

if __name__ == "__main__":
    mcp.run()
```

---

### 4. Interactive CLI & Worker Daemons

```bash
# Launch interactive REPL scraping shell
cargo run --bin umbrust -- shell

# Fetch single URL with anti-bot fingerprint & markdown output
cargo run --bin umbrust -- fetch --url "https://news.ycombinator.com" --profile chrome --markdown

# Launch Redis Stream distributed worker daemon
cargo run --bin umbrust -- worker --redis redis://127.0.0.1:6379/0 --queue umbrust:jobs:pending --group umbrust:workers --ack-policy always

# Expose Prometheus scraping metrics (:9000/metrics)
cargo run --bin umbrust -- metrics --port 9000
```

---

## 🛠️ Code Examples & Enterprise Use Cases

Detailed runnable examples are provided in the [`examples/`](examples) directory:

### Core & Scraping Workflows
* [`examples/rust/01_dom_selectors_rag`](examples/rust/01_dom_selectors_rag): Zero-copy DOM Arena, fast CSS queries, XPath, and single-pass RAG markdown conversion.
* [`examples/rust/02_tls_antibot_fetch`](examples/rust/02_tls_antibot_fetch): Low-level TLS & HTTP/2 impersonation of Chrome 128, Firefox 124, and Safari 17.
* [`examples/rust/03_adaptive_schema_guards`](examples/rust/03_adaptive_schema_guards): Adaptive element relocation (SIMD vector distance) and Zero-Poisoning schema contracts.
* [`examples/rust/04_spider_crawler`](examples/rust/04_spider_crawler): Multi-threaded crawl engine with EMA AutoThrottle, Robots.txt, and proxy quarantine.

### Enterprise & Production Topologies
* [`examples/rust/05_enterprise_cluster_daemon`](examples/rust/05_enterprise_cluster_daemon): Distributed Kubernetes worker scaling via Redis Streams task leases (`XAUTOCLAIM`), Dead Letter Queues, and Two-Tier distributed Bloom filters.
* [`examples/rust/06_financial_feed_ingestion`](examples/rust/06_financial_feed_ingestion): High-assurance financial disclosures (SEC EDGAR) with compile-time schema invariants preventing quantitative model corruption.

### Python, AI & RAG Pipelines
* [`examples/python/01_mcp_server.py`](examples/python/01_mcp_server.py): FastMCP server implementation for LLMs and AI Agents.
* [`examples/python/02_langchain_rag.py`](examples/python/02_langchain_rag.py): LangChain RAG loader pipeline.
* [`examples/python/03_async_engine.py`](examples/python/03_async_engine.py): Asynchronous concurrent batch scraping.

---

## 📚 Architecture & Documentation

- [Detailed System PRD](PRD.md)
- [Architecture & Crate Mapping](ARCHITECTURE.md)
- [Performance Benchmarks & Reproduction Guide](BENCHMARK.md)
- [Domain Language & Terminology](CONTEXT.md)
- [Production Readiness Roadmap](docs/plans/production-readiness-plan.md)
- [Architecture Decision Records (ADRs)](docs/adr/README.md)
- [Anti-Bot Threat Model](docs/engineering/threat-model.md)
- [Cluster Deployment Runbook](docs/runbooks/cluster-deployment.md)
- [Prometheus Observability Runbook](docs/runbooks/observability.md)

---

## 🛡️ Verification & Quality Gates

Umbrust enforces pre-commit quality gates across the workspace:

```bash
make gate-check
```
* Formatting verification (`cargo fmt --all -- --check`)
* Clippy strict linting (`cargo clippy --workspace --all-targets -- -D warnings`)
* Code-doc synchronization and dead-link validation
* Unit, integration, property-based, and live wiremock tests
* Strict **90%+ test branch & line coverage** (`cargo llvm-cov`)

---

## 📄 License

Dual-licensed under either **MIT License** or **Apache License, Version 2.0** at your option. See [LICENSE](LICENSE) for details.
