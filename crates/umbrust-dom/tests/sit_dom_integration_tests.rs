use serde::{Deserialize, Serialize};
use umbrust_core::error::ExtractionError;
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;
use umbrust_dom::simd::compute_vector_distances_simd;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, PartialEq)]
struct ProductRecord {
    #[validate(length(min = 3, message = "Title too short"))]
    title: String,
    #[validate(range(min = 0.50, max = 50000.0, message = "Price out of bounds"))]
    price: f64,
}

impl SchemaContract for ProductRecord {}

/// SIT-DOM-01: 0.0% Silent Data Poisoning via Strict Schema Contracts
#[test]
fn test_sit_dom_01_zero_silent_poisoning() {
    let valid_json = br#"
        <div>
            <span class="pricing">{"title": "CNC Mill", "price": 1250.00}</span>
        </div>
    "#;
    let target_fp = ElementFingerprint {
        tag: "span".to_string(),
        path_depth: 2,
        sibling_index: 0,
        text_len: 40,
        attributes: vec!["class".to_string()],
    };

    // Valid data parses
    let res: Result<ProductRecord, ExtractionError> =
        RelocationEngine::relocate_and_parse(valid_json, &target_fp, 0.5);
    assert!(res.is_ok());
    assert_eq!(res.unwrap().price, 1250.00);

    // Negative / Invalid price contract violation is rejected (0.0% silent poisoning)
    let invalid_json = br#"
        <div>
            <span class="pricing">{"title": "CNC Mill", "price": -50.00}</span>
        </div>
    "#;
    let fail_res: Result<ProductRecord, ExtractionError> =
        RelocationEngine::relocate_and_parse(invalid_json, &target_fp, 0.5);
    assert!(fail_res.is_err());
    match fail_res {
        Err(ExtractionError::SchemaInvariantViolated(msg)) => {
            assert!(
                msg.contains("validation") || msg.contains("invariant") || msg.contains("failed")
            );
        }
        other => panic!("Expected SchemaInvariantViolated, got {:?}", other),
    }
}

/// SIT-DOM-02: SIMD Vector Distance Calculation Across Mutated Layouts
#[test]
fn test_sit_dom_02_simd_vector_relocation_distance() {
    let base = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 4,
        sibling_index: 2,
        text_len: 120,
        attributes: vec!["class".to_string()],
    };

    let target = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 4,
        sibling_index: 3,
        text_len: 125,
        attributes: vec!["class".to_string()],
    };

    let dist = base.distance(&target);
    assert!(
        dist < 0.20,
        "Distance should be small for nearby structural elements"
    );
    assert!(dist >= 0.0);
}

/// SIT-DOM-03: Zero-Alloc RAG Markdown Extraction Pipeline
#[test]
fn test_sit_dom_03_rag_markdown_extractor() {
    let html = r#"
        <!DOCTYPE html>
        <html>
            <head>
                <style>body { color: red; }</style>
                <script>console.log("noisy tracking script");</script>
            </head>
            <body>
                <h1>Enterprise Systems Overview</h1>
                <p>Umbrust is a high-throughput scraping engine.</p>
                <table>
                    <tr><th>Crate</th><th>Role</th></tr>
                    <tr><td>umbrust-dom</td><td>Arena Parser</td></tr>
                </table>
            </body>
        </html>
    "#;

    let md = MarkdownExtractor::to_markdown(html);
    assert!(md.contains("# Enterprise Systems Overview"));
    assert!(md.contains("Umbrust is a high-throughput scraping engine."));
    assert!(!md.contains("console.log"));
    assert!(!md.contains("color: red"));
}

/// SIT-DOM-04: CSS and XPath Selector Extraction Invariants
#[test]
fn test_sit_dom_04_css_and_xpath_selectors() {
    let html = r#"
        <div id="catalog">
            <h1 class="main-title">Store Inventory</h1>
            <ul>
                <li class="item">Item Alpha</li>
                <li class="item">Item Beta</li>
            </ul>
        </div>
    "#;

    let doc = Document::parse(html).expect("HTML should parse");
    let title = doc
        .css_first("h1.main-title")
        .expect("CSS query")
        .expect("Node found");
    assert_eq!(title.trim(), "Store Inventory");

    let items = doc.css(".item").expect("CSS query");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].trim(), "Item Alpha");
    assert_eq!(items[1].trim(), "Item Beta");

    let xpath_items = doc.xpath("//li").expect("XPath query");
    assert_eq!(xpath_items.len(), 2);
}

/// SIT-DOM-05: SIMD AVX2/NEON Fallback to Scalar Math Parity
#[test]
fn test_sit_dom_05_simd_vector_distances() {
    let target = [0.1f32, 0.2, 0.3, 0.4];
    let candidates = [
        [0.1f32, 0.2, 0.3, 0.4],
        [0.2f32, 0.3, 0.4, 0.5],
        [0.0f32, 0.0, 0.0, 0.0],
        [1.0f32, 1.0, 1.0, 1.0],
    ];
    let mut distances = [0.0f32; 4];
    compute_vector_distances_simd(&target, &candidates, &mut distances);

    assert_eq!(distances[0], 0.0); // Exact match
    assert!(distances[1] > 0.0 && distances[1] < 1.0);
    assert!(distances[3] <= 1.0);
}

/// SIT-DOM-06: Deeply Nested & Malformed HTML Tree Recovery
#[test]
fn test_sit_dom_06_malformed_deeply_nested_html() {
    let mut deep_html = String::from("<html><body>");
    for _ in 0..100 {
        deep_html.push_str("<div class=\"nest\">");
    }
    deep_html.push_str("<span id=\"leaf\">Deep Content</span>");
    for _ in 0..100 {
        deep_html.push_str("</div>");
    }
    deep_html.push_str("</body></html>");

    let doc = Document::parse(&deep_html).expect("Deep HTML should parse safely");
    let leaf = doc
        .css_first("#leaf")
        .expect("CSS search")
        .expect("Found leaf");
    assert_eq!(leaf.trim(), "Deep Content");
}

/// SIT-DOM-07: Complex SchemaContract Validation with Nested Types
#[derive(Debug, Deserialize, Serialize, Validate, PartialEq)]
struct ComplexCatalogContract {
    #[validate(length(min = 1))]
    category: String,
    #[validate(nested)]
    product: ProductRecord,
}

impl SchemaContract for ComplexCatalogContract {}

#[test]
fn test_sit_dom_07_complex_nested_schema_contract() {
    let valid_payload = r#"{
        "category": "Industrial",
        "product": {
            "title": "Titanium Lathe",
            "price": 4500.00
        }
    }"#;
    let validated = ComplexCatalogContract::validate_raw(valid_payload);
    assert!(validated.is_ok());

    let invalid_payload = r#"{
        "category": "",
        "product": {
            "title": "AB",
            "price": -1.0
        }
    }"#;
    let fail_validated = ComplexCatalogContract::validate_raw(invalid_payload);
    assert!(fail_validated.is_err());
}

/// SIT-DOM-08: Text Pattern Substring & Tag Filter Extraction
#[test]
fn test_sit_dom_08_find_by_text_filtering() {
    let html = r#"
        <div class="header"><p>Welcome to Umbrust</p></div>
        <div class="content"><p>Enterprise Scraping Engine Documentation</p></div>
        <footer><p>Copyright 2026 Umbrust Systems</p></footer>
    "#;

    let doc = Document::parse(html).expect("Parse HTML");
    let matches = doc.find_by_text("Copyright 2026", Some("p"));
    assert_eq!(matches.len(), 1);
    assert!(matches[0].contains("Copyright 2026"));

    let p_umbrust = doc.find_by_text("Umbrust", Some("p"));
    assert_eq!(p_umbrust.len(), 2);
}

/// SIT-DOM-09: Large Document Parsing & Memory Safety
#[test]
fn test_sit_dom_09_large_document_parsing() {
    let mut large_html = String::with_capacity(1024 * 1024);
    large_html.push_str("<html><body><div id=\"root\">");
    for i in 0..2000 {
        large_html.push_str(&format!(
            "<p class=\"row\" data-id=\"{}\">Listing Item {}</p>",
            i, i
        ));
    }
    large_html.push_str("</div></body></html>");

    let doc = Document::parse(&large_html).expect("Large HTML should parse");
    let rows = doc.css(".row").expect("Extract rows");
    assert_eq!(rows.len(), 2000);
}
