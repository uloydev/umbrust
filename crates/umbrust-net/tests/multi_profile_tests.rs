use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_net_all_profiles_and_methods() {
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/post-test"))
        .respond_with(ResponseTemplate::new(201).set_body_string("Created"))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/chrome-test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("OK Chrome"))
        .mount(&mock_server)
        .await;

    // Test Chrome profile
    let chrome_fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let spec_get = RequestSpec::new(format!("{}/chrome-test", mock_server.uri()))
        .with_header("Accept", "text/html");
    let resp1 = chrome_fetcher.fetch(&spec_get).await.unwrap();
    assert_eq!(resp1.status, 200);

    // Test Safari profile
    let safari_fetcher = BoringTlsFetcher::new(FingerprintProfile::Safari17);
    let mut spec_post = RequestSpec::new(format!("{}/post-test", mock_server.uri()));
    spec_post.method = "POST".to_string();
    spec_post.body = Some(bytes::Bytes::from("hello"));
    let resp2 = safari_fetcher.fetch(&spec_post).await.unwrap();
    assert_eq!(resp2.status, 201);
}
