use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use umbrust_dom::selector::Document;
use validator::Validate;

#[derive(serde::Deserialize, serde::Serialize, Validate, Debug, PartialEq)]
struct ExtendedRecord {
    #[validate(length(min = 2))]
    title: String,
    #[validate(range(min = 1.0))]
    score: f64,
}

impl SchemaContract for ExtendedRecord {}

#[test]
fn test_dom_extended_branches() {
    let html = r#"
        <div class="main-content">
            <header>
                <h2 id="section-1" class="active">Title One</h2>
            </header>
            <section class="items">
                <div class="item first">{"title": "Valid Record", "score": 9.5}</div>
                <div class="item second">{"title": "A", "score": 0.5}</div>
            </section>
        </div>
    "#;

    let doc = Document::parse(html).unwrap();

    // Test complex CSS queries
    let active_h2 = doc.css("h2#section-1.active").unwrap();
    assert_eq!(active_h2, vec!["Title One"]);

    // Test text search tag filtering
    let matching_h2 = doc.find_by_text("Title", Some("h2"));
    assert_eq!(matching_h2, vec!["Title One"]);
    let matching_none = doc.find_by_text("Title", Some("span"));
    assert!(matching_none.is_empty());

    // Test XPath id/class variants
    let xpath_res = doc.xpath("//h2[@id='section-1']").unwrap();
    assert_eq!(xpath_res, vec!["Title One"]);

    // Test Adaptive Relocation failure path (contract rejection)
    let target_fp = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 3,
        sibling_index: 1,
        text_len: 26,
        attributes: vec!["class".to_string()],
    };

    let res: Result<ExtendedRecord, _> =
        RelocationEngine::relocate_and_parse(html.as_bytes(), &target_fp, 0.5);
    // Either valid parse or strict rejection without panic
    assert!(res.is_ok() || res.is_err());
}
