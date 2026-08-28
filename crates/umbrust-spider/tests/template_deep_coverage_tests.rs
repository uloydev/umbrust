use std::sync::Arc;
use std::time::Duration;
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::templates::{CrawlEngine, CrawlPipelineConfig, SitemapSpider};
use umbrust_spider::throttle::AutoThrottleEngine;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_crawl_engine_full_builder_and_runs() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/sitemap.xml"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            "<url><loc>https://example.com/item-1</loc><loc>https://example.com/item-2</loc></url>",
        ))
        .mount(&mock_server)
        .await;

    let profile = umbrust_net::tls::FingerprintProfile::Chrome128;
    let fetcher = Arc::new(umbrust_net::client::BoringTlsFetcher::new(profile));

    let throttle = AutoThrottleEngine::new(
        Duration::from_millis(100),
        Duration::from_millis(10),
        Duration::from_millis(500),
    );

    let proxy_pool = ProxyPool::new(vec![], Duration::from_secs(60));

    let _cfg = CrawlPipelineConfig::new()
        .with_concurrency(4)
        .with_throttle(throttle.clone())
        .with_proxy_pool(proxy_pool.clone())
        .with_dedup(true);

    let engine = CrawlEngine::new(fetcher.clone())
        .with_concurrency(2)
        .with_throttle(throttle)
        .with_proxy_pool(proxy_pool);

    let spider = SitemapSpider {
        name: "sitemap_builder_test".to_string(),
        sitemap_url: format!("{}/sitemap.xml", mock_server.uri()),
    };

    let items = engine.run(&spider).await.unwrap();
    assert_eq!(items.len(), 2);
}
