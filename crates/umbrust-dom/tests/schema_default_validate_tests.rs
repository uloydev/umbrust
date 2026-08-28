use umbrust_dom::adaptive::SchemaContract;
use validator::Validate;

#[derive(serde::Deserialize, serde::Serialize, Validate, Debug, PartialEq)]
struct RawJsonDirect {
    #[validate(length(min = 2))]
    title: String,
}
impl SchemaContract for RawJsonDirect {}

#[test]
fn test_default_validate_raw_implementation() {
    let valid_json = "{\"title\": \"Valid\"}";
    let res = RawJsonDirect::validate_raw(valid_json);
    assert!(res.is_ok());

    let invalid_json = "{not_json}";
    let err_res = RawJsonDirect::validate_raw(invalid_json);
    assert!(err_res.is_err());
}
