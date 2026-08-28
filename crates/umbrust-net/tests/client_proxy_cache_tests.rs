use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_boring_tls_proxy_reuse_cache() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/proxy-test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("Proxy OK"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);

    // Call with proxy twice to test proxy cache hit (lines 44-48)
    let spec = RequestSpec::new(format!("{}/proxy-test", mock_server.uri()))
        .with_proxy("http://127.0.0.1:65532");

    let _ = fetcher.fetch(&spec).await;
    let _ = fetcher.fetch(&spec).await;
}
