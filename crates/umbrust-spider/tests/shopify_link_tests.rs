use umbrust_spider::link_extractor::LinkExtractor;
use umbrust_spider::templates::ShopifySpider;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_shopify_spider_pagination_and_link_extractor_rules() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/products.json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"products":[{"id":101,"title":"T-Shirt","variants":[{"price":"25.00"}]}]}"#,
        ))
        .mount(&mock_server)
        .await;

    let response = umbrust_core::traits::RawResponse {
        status: 200,
        headers: Default::default(),
        body: bytes::Bytes::from(r#"{"products":[{"id":101,"title":"T-Shirt"}]}"#),
        latency: std::time::Duration::from_millis(5),
        final_url: "https://myshop.myshopify.com/products.json".to_string(),
        captured_xhr: Vec::new(),
    };

    let spider = ShopifySpider {
        name: "shopify_page_test".to_string(),
        domain: "myshop.myshopify.com".to_string(),
    };
    assert_eq!(
        spider.start_urls(),
        vec!["https://myshop.myshopify.com/products.json?limit=250"]
    );

    use umbrust_spider::templates::Spider;
    let items = spider.parse(response).await.unwrap();
    assert_eq!(items.len(), 1);

    // LinkExtractor edge cases
    let mut le = LinkExtractor::new();
    le.canonicalize = false;
    let html = r#"<a href="/relative/path#frag">Path</a>"#;
    let links = le.extract_links("https://example.com/base", html);
    assert_eq!(links, vec!["https://example.com/relative/path#frag"]);
}
