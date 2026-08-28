"""
Example 3: Asynchronous High-Concurrency Scraping Pipeline
Run with: python examples/python/03_async_engine.py
"""

import asyncio
import time
import umbrust

async def main():
    print("=== Example 3: Asynchronous High-Concurrency Scraping ===\n")

    # 1. Initialize Sync Engine with Batch Capabilities
    engine = umbrust.Engine(browser_profile="chrome", _impersonate_tls=True)

    urls = [
        "https://quotes.toscrape.com",
        "https://news.ycombinator.com",
    ]

    print(f"Executing concurrent batch fetch across {len(urls)} target URLs...")
    t0 = time.perf_counter()
    responses = engine.fetch_batch(urls, concurrency=4)
    t1 = time.perf_counter()

    for resp in responses:
        doc = resp.document()
        title = doc.css_first("title") or "No Title"
        print(f"✓ Fetched: {resp.url} [Status {resp.status}] | Title: '{title.strip()}'")

    print(f"\nBatch fetch completed in {t1 - t0:.2f} seconds.")

if __name__ == "__main__":
    asyncio.run(main())
