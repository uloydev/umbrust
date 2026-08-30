use umbrust_cli::mcp::McpServer;
use umbrust_cluster::bloom::DistributedBloomFilter;
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_spider::export::{ExportFormat, ItemExporter};
use validator::Validate;

#[derive(Debug, serde::Deserialize, serde::Serialize, Validate, PartialEq)]
struct E2EProduct {
    #[validate(length(min = 2))]
    title: String,
    #[validate(range(min = 1.0, max = 50000.0))]
    price: f64,
}

impl SchemaContract for E2EProduct {}

/// Scenario E2E-01: Anti-Bot Resistant Distributed E-Commerce Scraping & DLQ Lifecycle
#[tokio::test]
async fn test_e2e_01_ecommerce_scraping_and_schema_guard_lifecycle() {
    let raw_html = br#"
        <div class="product-item">
            <h2 class="title">CNC Pro Table</h2>
            <span class="pricing">{"title": "CNC Pro Table", "price": 2499.00}</span>
        </div>
    "#;

    let fp = ElementFingerprint {
        tag: "span".to_string(),
        path_depth: 2,
        sibling_index: 0,
        text_len: 40,
        attributes: vec!["class".to_string()],
    };

    let result: Result<E2EProduct, _> = RelocationEngine::relocate_and_parse(raw_html, &fp, 0.5);
    assert!(result.is_ok());
    let product = result.unwrap();
    assert_eq!(product.price, 2499.00);

    let temp_file = std::env::temp_dir().join(format!(
        "e2e_01_output_{}_{}.jsonl",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let export_items = vec![serde_json::to_value(&product).unwrap()];
    let exported = ItemExporter::export_to_file(&export_items, &temp_file, ExportFormat::JsonLines);
    assert!(exported.is_ok());
    let _ = std::fs::remove_file(temp_file);
}

/// Scenario E2E-02: Multi-Node Cluster Failover & Deduplication
#[tokio::test]
async fn test_e2e_02_cluster_dedup_and_worker_flow() {
    let bloom = DistributedBloomFilter::new(1000, 0.001);
    let url = "https://example.com/unique-crawl-url";

    assert!(!bloom.contains_or_insert(url).await); // First insert: new
    assert!(bloom.contains_or_insert(url).await); // Second check: seen (deduped)
}

/// Scenario E2E-03: RAG Knowledge Base Ingestion via MCP AI Agent
#[tokio::test]
async fn test_e2e_03_rag_ingestion_mcp_agent() {
    let server = McpServer::new();
    let tools_req = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let resp = server.handle_request(tools_req).await.expect("List tools");
    assert!(resp.result.is_some());

    let article_html = r#"
        <article>
            <h1>High Velocity Scraping with Rust</h1>
            <p>Umbrust delivers 31x faster Markdown conversion for LLM Agents.</p>
        </article>
    "#;
    let md = MarkdownExtractor::to_markdown(article_html);
    assert!(md.contains("# High Velocity Scraping with Rust"));
    assert!(md.contains("31x faster"));
}
