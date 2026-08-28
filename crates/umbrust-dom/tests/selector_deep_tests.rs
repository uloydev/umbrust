use umbrust_dom::selector::Document;

#[test]
fn test_dom_selector_invalid_and_first() {
    let html = "<div><span>Text</span></div>";
    let doc = Document::parse(html).unwrap();

    // Invalid selector syntax
    let err_res = doc.css("::invalid:::css::");
    assert!(err_res.is_err());

    let err_first = doc.css_first("::invalid:::css::");
    assert!(err_first.is_err());

    // css_first match
    let first = doc.css_first("span").unwrap();
    assert_eq!(first, Some("Text".to_string()));

    // xpath without slash fallback
    let plain_xpath = doc.xpath("span").unwrap();
    assert_eq!(plain_xpath, vec!["Text"]);
}
