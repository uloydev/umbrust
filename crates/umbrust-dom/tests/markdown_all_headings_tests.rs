use umbrust_dom::markdown::MarkdownExtractor;

#[test]
fn test_markdown_all_headers_and_blocks() {
    let html = r#"
        <article>
            <h1>Heading 1</h1>
            <h2>Heading 2</h2>
            <h3>Heading 3</h3>
            <h4>Heading 4</h4>
            <h5>Heading 5</h5>
            <h6>Heading 6</h6>
            <section>
                <ul>
                    <li>List item 1</li>
                    <li>List item 2</li>
                </ul>
                <table>
                    <tr><td>Row cell</td></tr>
                </table>
            </section>
            <script>console.log("ignore")</script>
            <style>.ignore { color: red; }</style>
            <svg><path d="M0 0"/></svg>
            <noscript>No script</noscript>
            <iframe>frame content</iframe>
        </article>
    "#;

    let md = MarkdownExtractor::to_markdown(html);
    assert!(md.contains("# Heading 1"));
    assert!(md.contains("## Heading 2"));
    assert!(md.contains("### Heading 3"));
    assert!(md.contains("#### Heading 4"));
    assert!(md.contains("##### Heading 5"));
    assert!(md.contains("###### Heading 6"));
    assert!(md.contains("- List item 1"));
    assert!(md.contains("Row cell"));
    assert!(!md.contains("console.log"));
    assert!(!md.contains(".ignore"));
}
