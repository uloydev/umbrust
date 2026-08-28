use umbrust_core::error::ExtractionError;
use umbrust_dom::adaptive::SchemaContract;
use validator::Validate;

#[derive(serde::Deserialize, serde::Serialize, Validate, Debug, PartialEq)]
struct RawTextContract {
    #[validate(length(min = 1))]
    text: String,
}

impl SchemaContract for RawTextContract {
    fn validate_raw(raw_text: &str) -> Result<Self, ExtractionError> {
        let item = RawTextContract {
            text: raw_text.to_string(),
        };
        item.validate()
            .map_err(|e| ExtractionError::SchemaInvariantViolated(e.to_string()))?;
        Ok(item)
    }
}

#[test]
fn test_schema_contract_custom_validate_raw() {
    let valid = RawTextContract::validate_raw("Hello World");
    assert!(valid.is_ok());

    let invalid = RawTextContract::validate_raw("");
    assert!(invalid.is_err());
}
