import pytest
import umbrust

def test_sit_ext_06_pydocument_css_xpath_and_markdown():
    html = """
    <html>
        <head><title>Umbrust Python API</title></head>
        <body>
            <h1 class="main-title">High Speed Scraping</h1>
            <ul>
                <li class="item">Item 1</li>
                <li class="item">Item 2</li>
            </ul>
        </body>
    </html>
    """
    doc = umbrust.Document(html)
    assert doc.css_first("h1.main-title") == "High Speed Scraping"
    
    items = doc.css(".item")
    assert len(items) == 2
    assert items[0] == "Item 1"
    assert items[1] == "Item 2"

    xpath_items = doc.xpath("//li")
    assert len(xpath_items) == 2

    md = doc.to_markdown()
    assert "# High Speed Scraping" in md
    assert "Item 1" in md

def test_sit_ext_07_pyresponse_and_document_conversion():
    resp = umbrust.Response(
        url="https://example.com/item",
        status=200,
        headers={"content-type": "text/html"},
        text="<article><h2>Article Title</h2><p>Article body content.</p></article>"
    )
    assert resp.status == 200
    assert resp.url == "https://example.com/item"
    
    doc = resp.document()
    assert doc.css_first("h2") == "Article Title"
    
    md = resp.to_markdown()
    assert "## Article Title" in md

def test_sit_ext_08_invalid_html_error_handling():
    with pytest.raises(ValueError):
        doc = umbrust.Document("<div><span class='test'>Content</span></div>")
        doc.css(":::invalid-css-selector:::")
