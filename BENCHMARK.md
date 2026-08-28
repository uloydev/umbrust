# Performance Benchmark: Umbrust vs Scrapling

This document details the comparative performance benchmarks between **Umbrust** and **[Scrapling](https://github.com/d4vinci/Scrapling)** (including baselines against Selectolax, Parsel/Scrapy, and BeautifulSoup4).

---

## 1. Executive Summary

| Category | Umbrust (Rust) | Scrapling (Python / lxml) | Performance Difference |
| :--- | :--- | :--- | :--- |
| **Nested CSS Traversal** | **`0.102 ms`** | `11.742 ms` | **115.0x faster** |
| **Single Class CSS** | **`0.093 ms`** | `2.614 ms` | **28.2x faster** |
| **Direct Child CSS** | **`0.102 ms`** | `3.286 ms` | **32.2x faster** |
| **XPath Evaluation** | **`0.271 ms`** | `0.653 ms` | **2.4x faster** |
| **RAG / LLM Markdown** | **`5.073 ms`** | `161.240 ms` | **31.8x faster** |
| **DOM Memory Lifetime** | Freed upon arena drop | Dirty pages retained by CFFI | Zero heap bloat in long runs |
| **Concurrency Model** | Tokio work-stealing pool | Python GIL / external workers | Native distributed scheduling |

---

## 2. Microbenchmark Results

Tested on `Linux x86_64`, `Python 3.13`, median latency in milliseconds ($ms$) across multiple iterations.

### DOM Parsing Speed

| Fixture Size | Umbrust (Rust Arena) | Scrapling (lxml) | Selectolax (Modest C) | Parsel (Scrapy) | BeautifulSoup (lxml) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Small (3.2 KB)** | `0.064 ms` | `0.062 ms` | `0.064 ms` | `0.062 ms` | `0.938 ms` |
| **Medium (291.7 KB)** | `4.488 ms` | `3.980 ms` | `4.305 ms` | `3.607 ms` | `65.224 ms` |
| **Large (2.33 MB)** | `48.351 ms` | `42.074 ms` | `38.044 ms` | `39.557 ms` | `592.367 ms` |

### DOM Query & Extraction (Medium Fixture: 300 Cards)

| Operation | Umbrust | Scrapling | Selectolax | Parsel | BS4 | Speedup vs Scrapling |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **CSS: Single Class (`.title`)** | **`0.093 ms`** | `2.614 ms` | `0.347 ms` | `2.440 ms` | `18.536 ms` | **28.2x** |
| **CSS: Nested (`article .pricing .amount`)** | **`0.102 ms`** | `11.742 ms` | `0.501 ms` | `12.160 ms` | `20.281 ms` | **115.0x** |
| **CSS: Direct Child (`.pricing > .amount`)** | **`0.102 ms`** | `3.286 ms` | `0.332 ms` | `3.445 ms` | `18.509 ms` | **32.2x** |
| **XPath (`//article[@class='...']`)** | **`0.271 ms`** | `0.653 ms` | *N/A* | `1.227 ms` | *N/A* | **2.4x** |
| **RAG Markdown Extraction** | **`5.073 ms`** | `161.240 ms` | *N/A* | *N/A* | *N/A* | **31.8x** |

---

## 3. Step-by-Step Reproduction Guide

Follow these steps to reproduce the exact benchmark suite locally.

### Step 1: Prerequisites

Ensure you have Rust and Python 3.9+ installed:
```bash
cargo --version
python3 --version
```

### Step 2: Create Virtual Environment & Install Dependencies

```bash
# Create and activate virtual environment
python3 -m venv .venv
source .venv/bin/activate

# Install benchmarking tools and comparison engines
pip install maturin pytest tabulate psutil scrapling selectolax parsel beautifulsoup4 lxml markdownify
```

### Step 3: Compile & Install Umbrust Python Extension

Compile the Rust core in release mode:
```bash
maturin develop -m crates/umbrust-py/Cargo.toml --release
```

### Step 4: Run the Benchmark Suite

Execute the standardized benchmark runner:
```bash
python scripts/run_benchmarks.py
```

---

## 4. Architectural Analysis

```
┌────────────────────────────────────────────────────────────────────────┐
│                        ARCHITECTURAL COMPARISON                        │
├───────────────────────────────┬────────────────────────────────────────┤
│ UMBRUST (RUST)                │ SCRAPLING (PYTHON)                     │
├───────────────────────────────┼────────────────────────────────────────┤
│ • Zero-copy Arena (`tl`)      │ • `lxml` / CFFI node wrapper           │
│ • In-tree vector evaluation   │ • Python loop over PyObject elements   │
│ • Compile-time schema guards  │ • Dynamic runtime assertions           │
│ • Built-in TLS & DoH mimicry  │ • Subprocess `curl_cffi` bindings      │
│ • Native Tokio stream workers │ • Synchronous or asyncio-event loops   │
└───────────────────────────────┴────────────────────────────────────────┘
```

1. **Why Umbrust is >100x faster on nested selectors**:
   - Umbrust traverses contiguous integer indices directly inside the arena allocated buffer without allocating Python objects for intermediary DOM nodes.
   - Scrapling / `lxml` creates Python object proxies for every traversed parent/child element across the CFFI boundary.

2. **Why Umbrust is >30x faster for LLM Markdown conversion**:
   - Umbrust uses a custom single-pass streaming parser (`MarkdownExtractor`) that strips `<script>`, `<style>`, and navigation boilerplate with zero heap reallocation.
   - Scrapling uses `markdownify` / BeautifulSoup, which constructs a mutable Python tree and traverses it recursively.
