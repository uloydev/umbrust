use anyhow::Result;
use std::time::Duration;
use umbrust_spider::checkpoint::CrawlCheckpoint;
use umbrust_spider::export::{ExportFormat, ItemExporter};
use umbrust_spider::link_extractor::LinkExtractor;
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::robots::RobotsComplianceEngine;
use umbrust_spider::templates::CrawlPipelineConfig;
use umbrust_spider::throttle::AutoThrottleEngine;

#[tokio::main]
async fn main() -> Result<()> {
    println!("=== Example 4: Tokio Crawl Engine, AutoThrottle & Export Pipeline ===\n");

    // 1. Robots.txt Compliance Engine
    let robots_txt = r#"
    User-agent: *
    Disallow: /admin/
    Disallow: /checkout/
    Allow: /catalog/
    Crawl-delay: 2
    "#;
    let robots = RobotsComplianceEngine::new();
    robots.parse_and_cache("store.example.com", robots_txt);
    println!(
        "Robots check (https://store.example.com/catalog/item-1): Allowed = {}",
        robots.is_allowed("https://store.example.com/catalog/item-1")
    );
    println!(
        "Robots check (https://store.example.com/checkout/pay): Allowed = {}",
        robots.is_allowed("https://store.example.com/checkout/pay")
    );

    // 2. EMA AutoThrottle Engine (Adapts delay dynamically using Exponential Moving Average)
    let throttle = AutoThrottleEngine::new(
        Duration::from_millis(500), // target latency
        Duration::from_millis(100), // min delay
        Duration::from_secs(3),     // max delay
    );
    throttle.acquire_slot("store.example.com").await;
    println!("\nAutoThrottle slot acquired for domain: store.example.com");

    // 3. Proxy Quarantine Pool with automatic health recovery
    let proxy_pool = ProxyPool::new(
        vec![
            "http://proxy-us.example.com:8080".into(),
            "http://proxy-eu.example.com:8080".into(),
        ],
        Duration::from_secs(60), // quarantine duration
    );
    if let Some(proxy) = proxy_pool.acquire_healthy_proxy() {
        println!("Selected active proxy: {}", proxy);
    }

    // 4. Link Extractor with pattern filtering and domain isolation
    let sample_html = r#"
    <div>
        <a href="/products/laptop">Laptop</a>
        <a href="/products/phone">Phone</a>
        <a href="/admin/secrets">Admin</a>
        <a href="https://external.com/ad">Ad</a>
    </div>
    "#;
    let extractor = LinkExtractor::new().allow_pattern(r"^/products/.*")?;
    let links = extractor.extract_links(sample_html, "https://store.example.com");
    println!("\nFiltered internal links extracted: {:?}", links);

    // 5. Item Exporter (Streaming JSON / JSONL / CSV)
    let items = vec![
        serde_json::json!({
            "url": "https://store.example.com/products/laptop",
            "title": "Industrial Laptop",
            "price": 1299.99
        }),
        serde_json::json!({
            "url": "https://store.example.com/products/phone",
            "title": "Rugged Phone",
            "price": 699.00
        }),
    ];
    let export_path = std::env::temp_dir().join("umbrust_demo_export.jsonl");
    ItemExporter::export_to_file(&items, &export_path, ExportFormat::JsonLines)?;
    println!("\nExported pipeline items to file: {:?}", export_path);
    let exported_content = std::fs::read_to_string(&export_path)?;
    println!("Export Content Preview:\n{}", exported_content.trim());

    // 6. Crawl Pipeline Configuration with Checkpointing
    let checkpoint = CrawlCheckpoint::new("demo_spider");
    let config = CrawlPipelineConfig {
        concurrency: 8,
        throttle: Some(throttle),
        proxy_pool: Some(proxy_pool),
        checkpoint: Some(checkpoint),
        checkpoint_path: Some(std::env::temp_dir().join("crawl_checkpoint.json")),
        checkpoint_interval: 100,
        dedup_enabled: true,
    };
    println!(
        "\nCrawl Pipeline Configured: Concurrency = {}, Dedup = {}",
        config.concurrency, config.dedup_enabled
    );

    Ok(())
}
