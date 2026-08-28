# Umbrust Python Engine & Bindings

High-throughput, anti-bot resilient distributed scraping engine Python bindings powered by PyO3 and Tokio.

## Features
- **Zero-Copy DOM Extraction**: Fast CSS selector, XPath, and Text queries.
- **RAG & LLM Markdown Parsing**: Clean document extraction bypassing navigation chrome and clutter.
- **Anti-Bot TLS Fingerprinting**: Direct mimicry of Chrome 128, Firefox 124, and Safari 17.
- **LangChain Integration**: Built-in `UmbrustLoader` for LLM pipelines.
- **AsyncIO Ready**: Non-blocking `AsyncEngine` integration.

## Usage

```python
import asyncio
from umbrust import Engine, AsyncEngine, Document

# Synchronous usage
engine = Engine(browser_profile="chrome", impersonate_tls=True)
res = engine.fetch("https://quotes.toscrape.com")
print(f"Status: {res.status}")

doc = res.document()
quotes = doc.css(".quote .text")
print("Extracted quotes:", quotes)

# LangChain Document Loader
from umbrust import UmbrustLoader
loader = UmbrustLoader(["https://quotes.toscrape.com"])
docs = loader.load()
print(docs[0]["page_content"])
```
