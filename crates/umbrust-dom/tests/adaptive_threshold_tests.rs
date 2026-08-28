use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use validator::Validate;

#[derive(serde::Deserialize, serde::Serialize, Validate, Debug, PartialEq)]
struct SimpleItem {
    #[validate(length(min = 2))]
    title: String,
}
impl SchemaContract for SimpleItem {}

#[test]
fn test_adaptive_threshold_unmet_and_invalid_utf8() {
    let target_fp = ElementFingerprint {
        tag: "article".to_string(),
        path_depth: 10,
        sibling_index: 8,
        text_len: 500,
        attributes: vec!["data-custom".to_string()],
    };

    let simple_html = b"<div><p>Short</p></div>";

    // 1. Threshold unmet error
    let res: Result<SimpleItem, _> =
        RelocationEngine::relocate_and_parse(simple_html, &target_fp, 0.99);
    assert!(res.is_err());

    // 2. Invalid UTF-8 error
    let invalid_utf8 = vec![0xFF, 0xFE, 0xFD];
    let res_utf8: Result<SimpleItem, _> =
        RelocationEngine::relocate_and_parse(&invalid_utf8, &target_fp, 0.5);
    assert!(res_utf8.is_err());
}
