use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use umbrust_core::error::ExtractionError;
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use validator::Validate;

#[derive(Debug, Deserialize, Validate, Serialize, PartialEq)]
struct StrictRecord {
    #[validate(length(min = 5, max = 50))]
    pub title: String,
    #[validate(range(min = 10.0, max = 1000.0))]
    pub price: f64,
}

impl SchemaContract for StrictRecord {}

proptest! {
    #[test]
    fn proptest_arbitrary_html_never_poisons(
        random_tag in "[a-z]{1,6}",
        random_text in ".*",
        random_depth in 0usize..20,
    ) {
        let html = format!("<{}>{}</{}>", random_tag, random_text, random_tag);
        let target_fp = ElementFingerprint {
            tag: "span".to_string(),
            path_depth: random_depth,
            sibling_index: 0,
            text_len: 30,
            attributes: vec![],
        };

        let result: Result<StrictRecord, ExtractionError> =
            RelocationEngine::relocate_and_parse(html.as_bytes(), &target_fp, 0.5);

        // Core Invariant: Result is either a strictly valid struct OR an error.
        // It can NEVER produce an invalid struct.
        if let Ok(record) = result {
            prop_assert!(record.title.len() >= 5 && record.title.len() <= 50);
            prop_assert!(record.price >= 10.0 && record.price <= 1000.0);
        }
    }
}
