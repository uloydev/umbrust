use std::sync::Arc;
use std::time::Duration;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use umbrust_spider::checkpoint::CrawlCheckpoint;
use umbrust_spider::crawl_spider::{CrawlRule, CrawlSpider};
use umbrust_spider::export::{ExportFormat, ItemExporter};
use umbrust_spider::link_extractor::LinkExtractor;
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::robots::RobotsComplianceEngine;
use umbrust_spider::session::SessionManager;
use umbrust_spider::templates::{CrawlPipelineConfig, Spider};
use umbrust_spider::throttle::AutoThrottleEngine;

/// SIT-SPD-01: EMA AutoThrottle Dynamic Convergence & 3x Backoff
#[tokio::test]
async fn test_sit_spd_01_autothrottle_ema_convergence() {
    let throttler = AutoThrottleEngine::new(
        Duration::from_millis(200),
        Duration::from_millis(50),
        Duration::from_secs(5),
    );

    let domain = "target.market";
    throttler.acquire_slot(domain).await;

    throttler.record_response(domain, Duration::from_millis(200), 200);
    let initial_ema = throttler
        .get_domain_ema(domain)
        .expect("Initial EMA exists");

    // Record HTTP 429 response: should escalate latency delay 3x
    throttler.record_response(domain, Duration::from_millis(200), 429);
    let escalated_ema = throttler
        .get_domain_ema(domain)
        .expect("Escalated EMA exists");

    assert!(escalated_ema > initial_ema);
}

/// SIT-SPD-02: Adaptive Proxy Quarantine Pool Recovery Cycle
#[test]
fn test_sit_spd_02_proxy_quarantine_cycle() {
    let urls = vec![
        "http://proxy1.internal:8080".to_string(),
        "http://proxy2.internal:8080".to_string(),
    ];
    let pool = ProxyPool::new(urls, Duration::from_secs(60));

    let p = pool.acquire_healthy_proxy().expect("Get active proxy");
    assert!(p.starts_with("http://proxy"));

    // Report failure to trigger quarantine on p
    pool.record_proxy_failure(&p);

    // Subsequent acquire returns the alternative proxy
    let next_p = pool.acquire_healthy_proxy().expect("Get next proxy");
    assert_ne!(next_p, p);
}

/// SIT-SPD-03: Spider Crash-Recovery State Checkpointing
#[test]
fn test_sit_spd_03_checkpoint_serialize_and_restore() {
    let mut cp = CrawlCheckpoint::new("test_spider");
    cp.visited_urls
        .insert("https://example.com/page1".to_string());
    cp.visited_urls
        .insert("https://example.com/page2".to_string());
    cp.items_scraped = 2;

    assert!(cp.visited_urls.contains("https://example.com/page1"));
    assert!(!cp.visited_urls.contains("https://example.com/page3"));

    let json = serde_json::to_string(&cp).expect("Serialize checkpoint");
    let restored: CrawlCheckpoint = serde_json::from_str(&json).expect("Deserialize checkpoint");
    assert_eq!(restored.spider_name, "test_spider");
    assert!(restored.visited_urls.contains("https://example.com/page2"));
    assert_eq!(restored.items_scraped, 2);
}

/// SIT-SPD-04: Robots.txt Compliance Engine & Crawl-Delay Adherence
#[test]
fn test_sit_spd_04_robots_compliance() {
    let robots_txt = "User-agent: *\nDisallow: /admin/\nCrawl-delay: 2\n";
    let compliance = RobotsComplianceEngine::new();
    compliance.parse_and_cache("example.com", robots_txt);

    assert!(!compliance.is_allowed("https://example.com/admin/settings"));
    assert!(compliance.is_allowed("https://example.com/products/item-1"));
    assert_eq!(
        compliance.get_crawl_delay("example.com"),
        Some(Duration::from_secs(2))
    );
}

/// SIT-SPD-05: Link Extractor Regex Rule Filtering & Canonical URL Normalization
#[test]
fn test_sit_spd_05_link_extractor_rules() {
    let extractor = LinkExtractor::new()
        .allow_pattern(r"/product/.*")
        .expect("Valid allow regex")
        .deny_pattern(r"/product/out-of-stock.*")
        .expect("Valid deny regex");

    let html = r#"
        <a href="/product/item-100?utm_source=feed#reviews">Item 100</a>
        <a href="/product/out-of-stock-99">Sold Out</a>
        <a href="/about-us">About</a>
    "#;

    let links = extractor.extract_links("https://example.com", html);
    assert_eq!(links.len(), 1);
    assert_eq!(
        links[0],
        "https://example.com/product/item-100?utm_source=feed"
    );
}

/// SIT-SPD-06: Session Manager Session Resolution
#[test]
fn test_sit_spd_06_session_manager_resolution() {
    let default_fetcher = Arc::new(BoringTlsFetcher::new(FingerprintProfile::Chrome128));
    let custom_fetcher = Arc::new(BoringTlsFetcher::new(FingerprintProfile::Firefox124));

    let manager = SessionManager::new("default", default_fetcher);
    manager.register_session("custom_session", custom_fetcher);

    let def = manager.get_fetcher(None);
    assert!(def.is_ok());

    let cust = manager.get_fetcher(Some("custom_session"));
    assert!(cust.is_ok());

    let non_existent = manager.get_fetcher(Some("ghost"));
    assert!(non_existent.is_err());
}

/// SIT-SPD-07: Spider Templates Integration (CrawlSpider & CrawlRule)
#[tokio::test]
async fn test_sit_spd_07_spider_templates() {
    let mut crawl_spider = CrawlSpider::new("test_crawl", vec!["https://example.com".to_string()]);
    let rule = CrawlRule {
        link_extractor: LinkExtractor::new(),
        follow: true,
        session_id: None,
    };
    crawl_spider = crawl_spider.add_rule(rule);

    assert_eq!(crawl_spider.name(), "test_crawl");
    assert_eq!(crawl_spider.start_urls().len(), 1);
    assert_eq!(crawl_spider.rules.len(), 1);
}

/// SIT-SPD-08: Multi-Format Item Exporter File Generation
#[test]
fn test_sit_spd_08_item_exporter() {
    let file_path = std::env::temp_dir().join(format!(
        "umbrust_test_items_{}_{}.jsonl",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));

    let items = vec![serde_json::json!({
        "title": "Industrial CNC",
        "price": 3200.00
    })];

    let res = ItemExporter::export_to_file(&items, &file_path, ExportFormat::JsonLines);
    assert!(res.is_ok());
    assert!(file_path.exists());
    let _ = std::fs::remove_file(file_path);
}

/// SIT-SPD-09: Crawl Pipeline Config & Concurrency Configuration
#[test]
fn test_sit_spd_09_crawl_pipeline_config() {
    let config = CrawlPipelineConfig::new()
        .with_concurrency(32)
        .with_dedup(true);

    assert_eq!(config.concurrency, 32);
    assert!(config.dedup_enabled);
}
