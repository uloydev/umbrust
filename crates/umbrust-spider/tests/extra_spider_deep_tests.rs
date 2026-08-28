use serde_json::Value;
use umbrust_spider::checkpoint::CrawlCheckpoint;
use umbrust_spider::export::{ExportFormat, ItemExporter};
use umbrust_spider::link_extractor::LinkExtractor;

#[tokio::test]
async fn test_export_and_checkpoint_comprehensive() {
    // 1. Export CSV with empty items / non-string fields
    let items = vec![
        serde_json::json!({ "title": "Item 1", "count": 10, "active": true }),
        serde_json::json!({ "title": "Item 2", "count": 20, "active": false }),
    ];

    let temp_csv = std::env::temp_dir().join(format!("exp_{}.csv", std::process::id()));
    ItemExporter::export_to_file(&items, &temp_csv, ExportFormat::Csv).unwrap();
    assert!(temp_csv.exists());
    let _ = std::fs::remove_file(temp_csv);

    // Export empty items list
    let empty_items: Vec<Value> = Vec::new();
    let temp_empty_json =
        std::env::temp_dir().join(format!("exp_empty_{}.json", std::process::id()));
    ItemExporter::export_to_file(&empty_items, &temp_empty_json, ExportFormat::Json).unwrap();
    assert!(temp_empty_json.exists());
    let _ = std::fs::remove_file(temp_empty_json);

    // 2. CrawlCheckpoint defaults and methods
    let cp = CrawlCheckpoint::new("cp_test");
    assert_eq!(cp.spider_name, "cp_test");
    assert_eq!(cp.items_scraped, 0);

    let temp_cp = std::env::temp_dir().join(format!("cp_file_{}.json", std::process::id()));
    cp.save_to_file(&temp_cp).unwrap();
    let loaded = CrawlCheckpoint::load_from_file(&temp_cp).unwrap();
    assert_eq!(loaded.spider_name, "cp_test");
    let _ = std::fs::remove_file(temp_cp);

    // 3. LinkExtractor allow/deny patterns check
    let le = LinkExtractor::new()
        .allow_pattern(r"^https://.*")
        .unwrap()
        .deny_pattern(r".*deny.*")
        .unwrap();

    let html = "<html><body><a href=\"https://example.com/ok\">OK</a><a href=\"https://example.com/deny-this\">Deny</a><a href=\"#test-hash\">Hash</a><a href=\"mailto:info@example.com\">Mail</a><a href=\"javascript:void(0)\">JS</a></body></html>";
    let links = le.extract_links("https://example.com", html);
    assert_eq!(links, vec!["https://example.com/ok"]);
}
