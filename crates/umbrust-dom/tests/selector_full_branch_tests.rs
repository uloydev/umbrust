use umbrust_dom::selector::Document;

#[test]
fn test_selector_raw_and_coverage() {
    let doc = Document::parse("<div id='id1' class='c1 c2'><span>Hello</span></div>").unwrap();
    assert_eq!(
        doc.raw(),
        "<div id='id1' class='c1 c2'><span>Hello</span></div>"
    );

    let id_match = doc.xpath("//div[@id='id1']").unwrap();
    assert_eq!(id_match, vec!["Hello"]);

    let class_match = doc.xpath("//div[@class='c1 c2']").unwrap();
    assert_eq!(class_match, vec!["Hello"]);

    // Test slash-to-child selector path
    let child_path = doc.xpath("//div/span").unwrap();
    assert_eq!(child_path, vec!["Hello"]);
}
