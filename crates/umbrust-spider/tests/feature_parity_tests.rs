use umbrust_dom::Document;
use umbrust_spider::export::{ExportFormat, ItemExporter};
use umbrust_spider::link_extractor::LinkExtractor;
use umbrust_spider::robots::RobotsComplianceEngine;

#[test]
fn test_link_extractor_and_filtering() {
    let extractor = LinkExtractor::new().allow_domain("example.com");

    let html = r#"
        <html>
            <body>
                <a href="/products/item-1">Item 1</a>
                <a href="https://example.com/products/item-2">Item 2</a>
                <a href="https://other.com/external">External</a>
                <a href="/image.png">Image</a>
            </body>
        </html>
    "#;

    let links = extractor.extract_links("https://example.com/page", html);
    assert_eq!(links.len(), 2);
    assert!(links.contains(&"https://example.com/products/item-1".to_string()));
    assert!(links.contains(&"https://example.com/products/item-2".to_string()));
}

#[test]
fn test_robots_txt_compliance() {
    let robots = RobotsComplianceEngine::new();
    let robots_txt = r#"
        User-agent: *
        Disallow: /admin
        Disallow: /private/
        Crawl-delay: 2.5
    "#;

    robots.parse_and_cache("example.com", robots_txt);

    assert!(!robots.is_allowed("https://example.com/admin/dashboard"));
    assert!(!robots.is_allowed("https://example.com/private/data"));
    assert!(robots.is_allowed("https://example.com/public/data"));
    assert_eq!(
        robots.get_crawl_delay("example.com"),
        Some(std::time::Duration::from_millis(2500))
    );
}

#[test]
fn test_dom_xpath_and_text_search() {
    let html = r#"
        <div class="product-card">
            <h1>Rust Book</h1>
            <span class="price">$49.99</span>
        </div>
    "#;

    let doc = Document::parse(html).unwrap();
    let prices = doc.xpath("//span[@class='price']").unwrap();
    assert_eq!(prices, vec!["$49.99"]);

    let text_matches = doc.find_by_text("Rust Book", Some("h1"));
    assert_eq!(text_matches, vec!["Rust Book"]);
}

#[test]
fn test_item_exporter() {
    let items = vec![
        serde_json::json!({ "title": "Book 1", "price": "10.00" }),
        serde_json::json!({ "title": "Book 2", "price": "20.00" }),
    ];

    let temp_dir = std::env::temp_dir();
    let json_path = temp_dir.join("export_test.json");
    let csv_path = temp_dir.join("export_test.csv");

    ItemExporter::export_to_file(&items, &json_path, ExportFormat::Json).unwrap();
    ItemExporter::export_to_file(&items, &csv_path, ExportFormat::Csv).unwrap();

    assert!(json_path.exists());
    assert!(csv_path.exists());

    let _ = std::fs::remove_file(json_path);
    let _ = std::fs::remove_file(csv_path);
}
