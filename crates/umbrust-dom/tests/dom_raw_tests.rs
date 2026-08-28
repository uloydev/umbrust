use umbrust_dom::Document;

#[test]
fn test_dom_raw_and_whitespace_text() {
    let raw_html = "   <div><p>   Multiple   Whitespace   Text  </p></div>  ";
    let doc = Document::parse(raw_html).unwrap();
    assert_eq!(doc.raw(), raw_html);

    let text = doc.css("p").unwrap();
    assert_eq!(text, vec!["Multiple   Whitespace   Text"]);

    let by_text = doc.find_by_text("Multiple", None);
    assert!(!by_text.is_empty());
}
