# Umbrust Examples Directory

This directory contains standalone, runnable examples demonstrating the full feature set and capabilities of **Umbrust** across both **Rust** (native library) and **Python** (bindings / MCP / LangChain), including production and enterprise-scale deployment topologies.

---

## 🦀 Rust Examples

Each Rust example is configured as a standalone package inside the Cargo workspace.

| Path | Category | Key Components Demonstrated |
| :--- | :--- | :--- |
| [`examples/rust/01_dom_selectors_rag`](rust/01_dom_selectors_rag) | **Core DOM & RAG** | Zero-copy DOM Arena, fast CSS queries, XPath, and single-pass RAG markdown conversion (`umbrust-dom::Document`, `MarkdownExtractor`) |
| [`examples/rust/02_tls_antibot_fetch`](rust/02_tls_antibot_fetch) | **Anti-Bot Networking** | Low-level TLS & HTTP/2 impersonation of Chrome 128, Firefox 124, and Safari 17 (`umbrust-net::BoringTlsFetcher`, `FingerprintProfile`) |
| [`examples/rust/03_adaptive_schema_guards`](rust/03_adaptive_schema_guards) | **Self-Healing DOM** | Adaptive element relocation (SIMD vector distance) and Zero-Poisoning schema contracts (`umbrust-dom::RelocationEngine`, `validator`) |
| [`examples/rust/04_spider_crawler`](rust/04_spider_crawler) | **Crawl Pipelines** | Multi-threaded crawl engine with EMA AutoThrottle, Robots.txt, and proxy quarantine (`umbrust-spider::CrawlEngine`, `ProxyPool`) |
| [`examples/rust/05_enterprise_cluster_daemon`](rust/05_enterprise_cluster_daemon) | **Enterprise / Cluster** | Horizontal cluster task leases via Redis Streams (`XCLAIM`), Dead Letter Queues, and Two-Tier Bloom filter URL deduplication (`umbrust-cluster`) |
| [`examples/rust/06_financial_feed_ingestion`](rust/06_financial_feed_ingestion) | **Production Quant Ingestion** | High-assurance financial disclosure parser (SEC EDGAR) with strict Schema Contract enforcement preventing silent corruption |

### How to Run Rust Examples

```bash
# 1. DOM Selectors & RAG Markdown
cargo run -p example-dom-selectors-rag

# 2. TLS Impersonation & Anti-Bot Fetch (Online)
cargo run -p example-tls-antibot-fetch

# 3. Adaptive Relocation & Schema Invariants
cargo run -p example-adaptive-schema-guards

# 4. Tokio Crawl Engine & AutoThrottle Pipeline
cargo run -p example-spider-crawler

# 5. Enterprise Distributed Cluster Node & Bloom Filter
cargo run -p example-enterprise-cluster-daemon

# 6. Quantitative Financial Disclosure Feed
cargo run -p example-financial-feed-ingestion
```

---

## 🐍 Python Examples

Python examples demonstrate usage of `umbrust-py`, LangChain loaders, and MCP (Model Context Protocol).

| Path | Category | Key Components Demonstrated |
| :--- | :--- | :--- |
| [`examples/python/01_mcp_server.py`](python/01_mcp_server.py) | **AI & MCP** | FastMCP server exposing web fetching, CSS selector queries, and markdown conversion (`FastMCP`, `umbrust.Engine`, `umbrust.Document`) |
| [`examples/python/02_langchain_rag.py`](python/02_langchain_rag.py) | **RAG Pipelines** | LangChain `UmbrustLoader` for direct ingestion into RAG knowledge vector databases (`umbrust.UmbrustLoader`) |
| [`examples/python/03_async_engine.py`](python/03_async_engine.py) | **Async Scraping** | Asynchronous Tokio-backed concurrent batch scraping pipeline (`umbrust.Engine`, `fetch_batch`) |

### How to Run Python Examples

```bash
# Set up virtual environment and install dependencies
python3 -m venv .venv
source .venv/bin/activate
pip install maturin mcp
maturin develop -m crates/umbrust-py/Cargo.toml --release

# Run examples
python examples/python/02_langchain_rag.py
python examples/python/03_async_engine.py
python examples/python/01_mcp_server.py
```
