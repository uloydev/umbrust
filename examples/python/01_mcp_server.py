"""
Example 1: MCP Server with FastMCP and Umbrust
Run with: python examples/python/01_mcp_server.py
"""

try:
    from mcp.server.fastmcp import FastMCP
except ImportError:
    print("Please install mcp: pip install mcp")
    raise

import umbrust

mcp = FastMCP("Umbrust Scraping Engine")
engine = umbrust.Engine(browser_profile="chrome", _impersonate_tls=True)

@mcp.tool()
def fetch_markdown(url: str) -> str:
    """
    Fetch a website and convert directly into clean RAG/LLM markdown.
    Automatically strips scripts, styles, tracking tags, and navigation boilerplate.
    """
    res = engine.fetch(url)
    return res.to_markdown()

@mcp.tool()
def extract_elements(url: str, css_selector: str) -> list[str]:
    """
    Fetch a website and extract matching element text contents via zero-copy CSS selectors.
    """
    res = engine.fetch(url)
    doc = res.document()
    return doc.css(css_selector)

@mcp.tool()
def query_dom_html(raw_html: str, css_selector: str) -> list[str]:
    """
    Perform zero-copy CSS query against an in-memory HTML document.
    """
    doc = umbrust.Document(raw_html)
    return doc.css(css_selector)

if __name__ == "__main__":
    print("Starting Umbrust MCP Server over stdio...")
    mcp.run()
