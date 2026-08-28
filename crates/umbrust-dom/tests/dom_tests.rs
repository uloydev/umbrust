use serde::{Deserialize, Serialize};
use umbrust_core::error::ExtractionError;
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, Serialize, PartialEq)]
struct TestProduct {
    #[validate(length(min = 2))]
    title: String,
    #[validate(range(min = 1.0, max = 10000.0))]
    price: f64,
}

impl SchemaContract for TestProduct {}

#[test]
fn test_adaptive_relocation_success() {
    let html = br#"
        <div>
            <span>{"title": "Industrial Lathe", "price": 4999.0}</span>
        </div>
    "#;

    let target_fp = ElementFingerprint {
        tag: "span".to_string(),
        path_depth: 3,
        sibling_index: 0,
        text_len: 40,
        attributes: vec![],
    };

    let result: Result<TestProduct, ExtractionError> =
        RelocationEngine::relocate_and_parse(html, &target_fp, 0.6);

    assert!(result.is_ok());
    let product = result.unwrap();
    assert_eq!(product.title, "Industrial Lathe");
    assert_eq!(product.price, 4999.0);
}

#[test]
fn test_schema_guard_prevents_poisoning() {
    // Price violates validation range (< 1.0)
    let corrupted_html = br#"
        <div>
            <span>{"title": "Corrupt Item", "price": 0.05}</span>
        </div>
    "#;

    let target_fp = ElementFingerprint {
        tag: "span".to_string(),
        path_depth: 3,
        sibling_index: 0,
        text_len: 40,
        attributes: vec![],
    };

    let result: Result<TestProduct, ExtractionError> =
        RelocationEngine::relocate_and_parse(corrupted_html, &target_fp, 0.6);

    assert!(result.is_err());
    match result.unwrap_err() {
        ExtractionError::SchemaInvariantViolated(_) => {}
        other => panic!("Expected SchemaInvariantViolated, got {:?}", other),
    }
}

#[test]
fn test_markdown_extraction_sanitization() {
    let raw_html = "<html><body><h1>Main Header</h1><script>alert('xss')</script><p>Text paragraph</p></body></html>";
    let md = MarkdownExtractor::to_markdown(raw_html);
    assert!(!md.contains("alert"));
    assert!(md.contains("# Main Header"));
    assert!(md.contains("Text paragraph"));
}

#[test]
fn test_css_selector_extraction() {
    let raw_html = "<html><body><div class='item'>Product A</div><div class='item'>Product B</div></body></html>";
    let doc = Document::parse(raw_html).unwrap();
    let items = doc.css(".item").unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0], "Product A");
    assert_eq!(items[1], "Product B");
}
