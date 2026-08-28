use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::Document;
use validator::Validate;

#[derive(serde::Deserialize, serde::Serialize, Validate, Debug, PartialEq)]
struct Product {
    #[validate(length(min = 1))]
    name: String,
    #[validate(range(min = 0.0))]
    price: f64,
}

impl SchemaContract for Product {}

#[test]
fn test_dom_full_suite() {
    let html = r#"
        <div class="container">
            <h1 class="header">Main Title</h1>
            <p class="desc">Some content paragraph</p>
            <div id="target" class="price-box">{"name": "Book", "price": 29.99}</div>
            <a href="/test">Link</a>
        </div>
    "#;

    let doc = Document::parse(html).unwrap();
    assert_eq!(doc.raw(), html);

    // CSS selectors
    let header = doc.css_first("h1.header").unwrap();
    assert_eq!(header, Some("Main Title".to_string()));
    assert_eq!(doc.css_first("nonexistent").unwrap(), None);

    // XPath conversion branches
    let by_id = doc.xpath("//div[@id='target']").unwrap();
    assert!(!by_id.is_empty());
    let text_nodes = doc.xpath("//h1/text()").unwrap();
    assert_eq!(text_nodes, vec!["Main Title"]);

    // Markdown extractor tests
    let markdown = MarkdownExtractor::to_markdown(html);
    assert!(markdown.contains("Main Title"));

    // Adaptive relocation
    let target_fp = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 2,
        sibling_index: 2,
        text_len: 33,
        attributes: vec!["id".to_string(), "class".to_string()],
    };

    let p: Product =
        RelocationEngine::relocate_and_parse(html.as_bytes(), &target_fp, 0.4).unwrap();
    assert_eq!(p.name, "Book");
    assert_eq!(p.price, 29.99);
}
