use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};
use umbrust_spider::checkpoint::CrawlCheckpoint;
use umbrust_spider::crawl_spider::{CrawlRule, CrawlSpider};
use umbrust_spider::export::{ExportFormat, ItemExporter};
use umbrust_spider::link_extractor::LinkExtractor;
use umbrust_spider::session::SessionManager;
use umbrust_spider::templates::{CrawlEngine, ShopifySpider, SitemapSpider};

struct TestMockFetcher;

#[async_trait]
impl Fetcher for TestMockFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        let body = if spec.url.contains("sitemap") {
            "<url><loc>https://example.com/item1</loc></url>"
                .as_bytes()
                .to_vec()
        } else if spec.url.contains("products.json") {
            r#"{"products":[{"id":1,"title":"Sample"}]}"#.as_bytes().to_vec()
        } else {
            r#"<html><head><title>Test Page</title></head><body><a href="/link1">Link 1</a></body></html>"#.as_bytes().to_vec()
        };

        Ok(RawResponse {
            status: 200,
            headers: Default::default(),
            body: body.into(),
            latency: Duration::from_millis(10),
            final_url: spec.url.clone(),
            captured_xhr: Vec::new(),
        })
    }
}

#[tokio::test]
async fn test_spider_full_coverage() {
    let fetcher = Arc::new(TestMockFetcher);

    // 1. SessionManager
    let session_mgr = SessionManager::new("default", fetcher.clone());
    session_mgr.register_session("alt", fetcher.clone());
    assert!(session_mgr.get_fetcher(Some("alt")).is_ok());
    assert!(session_mgr.get_fetcher(None).is_ok());
    assert!(session_mgr.get_fetcher(Some("missing")).is_err());

    // 2. Checkpoint async save and load
    let mut cp = CrawlCheckpoint::new("test_spider");
    cp.visited_urls.insert("https://example.com/1".to_string());
    cp.pending_urls.push("https://example.com/2".to_string());
    cp.items_scraped = 42;

    let temp_file = std::env::temp_dir().join(format!("cp_test_{}.json", std::process::id()));
    cp.save_to_file_async(temp_file.clone()).await.unwrap();
    let loaded = CrawlCheckpoint::load_from_file(temp_file.clone()).unwrap();
    assert_eq!(loaded.items_scraped, 42);
    assert_eq!(loaded.visited_urls.len(), 1);
    let _ = std::fs::remove_file(temp_file);

    // 3. SitemapSpider & ShopifySpider
    let sitemap_spider = SitemapSpider {
        name: "sitemap_test".to_string(),
        sitemap_url: "https://example.com/sitemap.xml".to_string(),
    };
    let shopify_spider = ShopifySpider {
        name: "shopify_test".to_string(),
        domain: "mystore.myshopify.com".to_string(),
    };

    let engine = CrawlEngine::new(fetcher.clone());
    let sitemap_res = engine.run(&sitemap_spider).await.unwrap();
    assert_eq!(sitemap_res.len(), 1);

    let shopify_res = engine.run(&shopify_spider).await.unwrap();
    assert_eq!(shopify_res.len(), 1);

    // 4. CrawlSpider
    let mut crawl_spider =
        CrawlSpider::new("crawl_test", vec!["https://example.com/start".to_string()]);
    let le = LinkExtractor::new()
        .allow_pattern(r"/link.*")
        .unwrap()
        .deny_pattern(r"/admin.*")
        .unwrap();
    crawl_spider = crawl_spider.add_rule(CrawlRule {
        link_extractor: le,
        follow: true,
        session_id: Some("default".to_string()),
    });

    let crawl_res = engine.run(&crawl_spider).await.unwrap();
    assert!(crawl_res.len() >= 2); // Extracted page title + followed link

    // 5. XML exporter format
    let items = vec![serde_json::json!({"id": "1", "name": "Item"})];
    let xml_file = std::env::temp_dir().join(format!("exp_{}.xml", std::process::id()));
    let jsonl_file = std::env::temp_dir().join(format!("exp_{}.jsonl", std::process::id()));
    ItemExporter::export_to_file(&items, &xml_file, ExportFormat::Xml).unwrap();
    ItemExporter::export_to_file(&items, &jsonl_file, ExportFormat::JsonLines).unwrap();
    assert!(xml_file.exists());
    assert!(jsonl_file.exists());
    let _ = std::fs::remove_file(xml_file);
    let _ = std::fs::remove_file(jsonl_file);
}
