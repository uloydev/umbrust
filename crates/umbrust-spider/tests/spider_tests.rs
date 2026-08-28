use async_trait::async_trait;
use bytes::Bytes;
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::templates::{CrawlEngine, CrawlPipelineConfig, Spider};
use umbrust_spider::throttle::AutoThrottleEngine;

#[tokio::test]
async fn test_autothrottle_mathematical_ema_and_penalty() {
    let throttler = AutoThrottleEngine::new(
        Duration::from_millis(100), // target latency: 100ms
        Duration::from_millis(10),
        Duration::from_millis(2000),
    );

    let domain = "api.stats.test";
    throttler.acquire_slot(domain).await;

    // Step 0: Initial EMA is target latency (100ms)
    assert_eq!(
        throttler.get_domain_ema(domain),
        Some(Duration::from_millis(100))
    );

    // Step 1: Normal 200 OK with 200ms latency
    // Formula: 0.25 * 200ms + 0.75 * 100ms = 50ms + 75ms = 125ms
    throttler.record_response(domain, Duration::from_millis(200), 200);
    let ema1 = throttler.get_domain_ema(domain).unwrap();
    assert_eq!(ema1.as_millis(), 125);

    // Step 2: Rate-limit 429 with 100ms latency (3x multiplier = 300ms sample)
    // Formula: 0.25 * 300ms + 0.75 * 125ms = 75ms + 93.75ms = 168.75ms -> ~168ms
    throttler.record_response(domain, Duration::from_millis(100), 429);
    let ema2 = throttler.get_domain_ema(domain).unwrap();
    assert!((ema2.as_millis() as i64 - 168).abs() <= 1);

    // Step 3: Server error 503 with 200ms latency (3x multiplier = 600ms sample)
    // Formula: 0.25 * 600ms + 0.75 * 168.75ms = 150ms + 126.56ms = 276.56ms -> ~276ms
    throttler.record_response(domain, Duration::from_millis(200), 503);
    let ema3 = throttler.get_domain_ema(domain).unwrap();
    assert!((ema3.as_millis() as i64 - 276).abs() <= 1);
}

#[tokio::test]
async fn test_autothrottle_concurrent_slots() {
    let throttler = AutoThrottleEngine::new(
        Duration::from_millis(50),
        Duration::from_millis(10),
        Duration::from_millis(500),
    );

    let mut handles = Vec::new();
    for _ in 0..10 {
        let t = throttler.clone();
        handles.push(tokio::spawn(async move {
            t.acquire_slot("api.concurrent-test.internal").await;
        }));
    }

    for h in handles {
        h.await.unwrap();
    }
}

#[test]
fn test_proxy_pool_round_robin_and_quarantine() {
    let pool = ProxyPool::new(
        vec![
            "http://proxy1.internal:8080".to_string(),
            "http://proxy2.internal:8080".to_string(),
            "http://proxy3.internal:8080".to_string(),
        ],
        Duration::from_secs(60),
    );

    // Assert round-robin rotation across nodes
    let p1 = pool.acquire_healthy_proxy().unwrap();
    let p2 = pool.acquire_healthy_proxy().unwrap();
    let p3 = pool.acquire_healthy_proxy().unwrap();
    assert_ne!(p1, p2);
    assert_ne!(p2, p3);

    // Failure on p1 triggers quarantine; p2 and p3 continue cycling
    pool.record_proxy_failure(&p1);

    for _ in 0..4 {
        let current = pool.acquire_healthy_proxy().unwrap();
        assert_ne!(current, p1);
        assert!(current == p2 || current == p3);
    }
}

struct TestSpider {
    urls: Vec<String>,
}

#[async_trait]
impl Spider for TestSpider {
    fn name(&self) -> &str {
        "test_spider"
    }

    fn start_urls(&self) -> Vec<String> {
        self.urls.clone()
    }

    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        Ok(vec![serde_json::json!({ "url": response.final_url })])
    }
}

struct MockFetcher {
    fetch_count: Arc<AtomicUsize>,
    fetched_urls: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl Fetcher for MockFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        self.fetch_count.fetch_add(1, Ordering::Relaxed);
        self.fetched_urls.lock().push(spec.url.clone());
        Ok(RawResponse {
            status: 200,
            headers: HashMap::new(),
            body: Bytes::from_static(b"<html><loc>https://example.com/item</loc></html>"),
            latency: Duration::from_millis(5),
            final_url: spec.url.clone(),
            captured_xhr: Vec::new(),
        })
    }
}

#[tokio::test]
async fn test_crawl_pipeline_dedup_and_throttle() {
    let fetch_count = Arc::new(AtomicUsize::new(0));
    let fetched_urls = Arc::new(Mutex::new(Vec::new()));

    let fetcher = Arc::new(MockFetcher {
        fetch_count: fetch_count.clone(),
        fetched_urls: fetched_urls.clone(),
    });

    let throttle = AutoThrottleEngine::new(
        Duration::from_millis(10),
        Duration::from_millis(1),
        Duration::from_millis(50),
    );

    let pipeline_config = CrawlPipelineConfig::new()
        .with_concurrency(4)
        .with_throttle(throttle)
        .with_dedup(true);

    let engine = CrawlEngine::with_config(fetcher, pipeline_config);

    // Provide 5 URLs with 2 duplicates
    let spider = TestSpider {
        urls: vec![
            "https://example.com/page1".to_string(),
            "https://example.com/page2".to_string(),
            "https://example.com/page1".to_string(), // duplicate
            "https://example.com/page3".to_string(),
            "https://example.com/page2".to_string(), // duplicate
        ],
    };

    let items = engine.run(&spider).await.unwrap();

    // Exactly 3 unique URLs should be fetched
    assert_eq!(items.len(), 3);
    assert_eq!(fetch_count.load(Ordering::Relaxed), 3);
}
