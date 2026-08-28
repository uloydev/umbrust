import asyncio
from typing import Any, Dict, List, Optional
try:
    from ._umbrust import Document, Response, Engine, __version__
except ImportError:
    from umbrust import Document, Response, Engine, __version__  # type: ignore

__all__ = ["Document", "Response", "Engine", "AsyncEngine", "UmbrustLoader", "__version__"]

class AsyncEngine:
    """Asyncio wrapper around the high-performance Umbrust native engine."""
    def __init__(self, browser_profile: str = "chrome", impersonate_tls: bool = True):
        self._engine = Engine(browser_profile, impersonate_tls)

    async def fetch(
        self,
        url: str,
        headers: Optional[Dict[str, str]] = None,
        timeout_secs: int = 30
    ) -> Response:
        """Asynchronously fetch a URL in an executor thread without blocking the event loop."""
        loop = asyncio.get_running_loop()
        return await loop.run_in_executor(
            None,
            self._engine.fetch,
            url,
            headers,
            timeout_secs
        )

    async def fetch_batch(
        self,
        urls: List[str],
        concurrency: int = 8
    ) -> List[Response]:
        """Asynchronously fetch multiple URLs in batch using Tokio worker pool."""
        loop = asyncio.get_running_loop()
        return await loop.run_in_executor(
            None,
            self._engine.fetch_batch,
            urls,
            concurrency
        )


class UmbrustLoader:
    """LangChain-compatible Document Loader powered by zero-poisoning Umbrust markdown extraction."""
    def __init__(self, urls: List[str], browser_profile: str = "chrome"):
        self.urls = urls
        self.engine = Engine(browser_profile, True)

    def load(self) -> List[Dict[str, Any]]:
        """Load and extract clean RAG markdown documents."""
        docs = []
        responses = self.engine.fetch_batch(self.urls, concurrency=min(len(self.urls), 8))
        for res in responses:
            docs.append({
                "page_content": res.to_markdown(),
                "metadata": {
                    "source": res.url,
                    "status": res.status,
                    "headers": res.headers,
                }
            })
        return docs

    async def aload(self) -> List[Dict[str, Any]]:
        """Async load method for LangChain agents and pipelines."""
        loop = asyncio.get_running_loop()
        return await loop.run_in_executor(None, self.load)
