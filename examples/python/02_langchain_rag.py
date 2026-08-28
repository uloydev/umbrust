"""
Example 2: LangChain RAG Ingestion Pipeline with UmbrustLoader
Run with: python examples/python/02_langchain_rag.py
"""

import umbrust
from umbrust import UmbrustLoader

def main():
    print("=== Example 2: LangChain RAG Ingestion with UmbrustLoader ===\n")

    # Sample local HTML payload
    sample_html = """
    <!DOCTYPE html>
    <html>
    <head><title>Technical Architecture Guide</title></head>
    <body>
        <nav><a href="/home">Home</a></nav>
        <main>
            <h1>Distributed Scraping Engine Topologies</h1>
            <p>Umbrust operates zero-copy DOM memory arenas paired with low-level JA4 TLS fingerprinting.</p>
            <h2>Performance Characteristics</h2>
            <p>Selector evaluation latency is bounded at sub-millisecond ranges across multi-megabyte payloads.</p>
        </main>
        <script>analytics.track();</script>
    </body>
    </html>
    """

    # 1. Direct Document Parsing & Markdown Extraction
    doc = umbrust.Document(sample_html)
    print("Zero-Copy Markdown Output:")
    print(doc.to_markdown())

    # 2. Extract specific headings
    headers = doc.css("h1, h2")
    print("Extracted Headings:", headers)

    # 3. LangChain UmbrustLoader demonstration
    print("\nDemonstrating LangChain Document Loader integration:")
    loader = UmbrustLoader(["https://quotes.toscrape.com"])
    print(f"UmbrustLoader initialized with target URLs: {loader.urls}")

if __name__ == "__main__":
    main()
