use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use umbrust_ui::inspector::{DomInspector, InspectDomRequest};

#[tokio::test]
async fn test_dom_inspector_live_mock() {
    let mock_server = MockServer::start().await;

    let html_body = r#"
    <!DOCTYPE html>
    <html>
    <head><title>Mocked E-Commerce</title></head>
    <body>
        <h1>Product Catalog</h1>
        <div class="product">
            <span class="title">Laptop 15</span>
            <span class="price">$1,299.00</span>
        </div>
    </body>
    </html>
    "#;

    Mock::given(method("GET"))
        .and(path("/catalog"))
        .respond_with(ResponseTemplate::new(200).set_body_string(html_body))
        .mount(&mock_server)
        .await;

    let target_url = format!("{}/catalog", mock_server.uri());

    let req = InspectDomRequest {
        url: target_url,
        profile: Some("chrome".into()),
    };

    let res = DomInspector::inspect_url(&req).await;
    assert!(res.is_ok());
    let data = res.unwrap();
    assert_eq!(data.title.unwrap(), "Mocked E-Commerce");
    assert!(!data.clean_markdown.is_empty());
    assert!(!data.sample_nodes.is_empty());
}
