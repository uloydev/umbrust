use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use umbrust_core::error::{ExtractionError, TransportError, UmbrustError};
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};
use umbrust_spider::checkpoint::CrawlCheckpoint;
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::templates::{CrawlEngine, CrawlPipelineConfig, Spider};
use umbrust_spider::throttle::AutoThrottleEngine;

struct DynamicTestSpider {
    name: String,
    urls: Vec<String>,
}

#[async_trait]
impl Spider for DynamicTestSpider {
    fn name(&self) -> &str {
        &self.name
    }
    fn start_urls(&self) -> Vec<String> {
        self.urls.clone()
    }
    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        if response.status >= 400 {
            return Err(UmbrustError::Extraction(ExtractionError::ParseFailed(
                "Failed status".to_string(),
            )));
        }
        Ok(vec![serde_json::json!({"url": response.final_url})])
    }
}

struct MultiStatusFetcher;

#[async_trait]
impl Fetcher for MultiStatusFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        if spec.url.contains("500") {
            Ok(RawResponse {
                status: 500,
                headers: Default::default(),
                body: bytes::Bytes::from("Internal Error"),
                latency: Duration::from_millis(5),
                final_url: spec.url.clone(),
                captured_xhr: Vec::new(),
            })
        } else if spec.url.contains("error") {
            Err(UmbrustError::Transport(TransportError::Timeout(
                Duration::from_millis(10),
            )))
        } else {
            Ok(RawResponse {
                status: 200,
                headers: Default::default(),
                body: bytes::Bytes::from("OK"),
                latency: Duration::from_millis(5),
                final_url: spec.url.clone(),
                captured_xhr: Vec::new(),
            })
        }
    }
}

#[tokio::test]
async fn test_crawl_engine_error_and_proxy_feedback_branches() {
    let fetcher = Arc::new(MultiStatusFetcher);

    let throttle = AutoThrottleEngine::new(
        Duration::from_millis(50),
        Duration::from_millis(10),
        Duration::from_millis(200),
    );

    let proxy_pool = ProxyPool::new(
        vec![
            "http://1.1.1.1:8080".to_string(),
            "http://2.2.2.2:8080".to_string(),
        ],
        Duration::from_secs(60),
    );

    let mut cp = CrawlCheckpoint::new("dyn_spider");
    cp.pending_urls
        .push("https://example.com/200-ok".to_string());
    cp.pending_urls
        .push("https://example.com/500-err".to_string());
    cp.pending_urls
        .push("https://example.com/network-error".to_string());
    cp.visited_urls
        .insert("https://example.com/already-visited".to_string());

    let cp_path = std::env::temp_dir().join(format!("dyn_cp_{}.json", std::process::id()));

    let cfg = CrawlPipelineConfig::new()
        .with_concurrency(2)
        .with_throttle(throttle)
        .with_proxy_pool(proxy_pool)
        .with_checkpoint(cp, cp_path.clone())
        .with_dedup(true);

    let engine = CrawlEngine::with_config(fetcher, cfg);

    let spider = DynamicTestSpider {
        name: "dyn_spider".to_string(),
        urls: vec![
            "https://example.com/200-ok".to_string(),
            "https://example.com/already-visited".to_string(),
        ],
    };

    let items = engine.run(&spider).await.unwrap();
    assert!(!items.is_empty());

    let _ = std::fs::remove_file(cp_path);
}
