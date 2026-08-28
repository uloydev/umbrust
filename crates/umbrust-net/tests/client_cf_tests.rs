use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_boring_fetcher_cloudflare_challenge_detection() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cf-challenge"))
        .respond_with(ResponseTemplate::new(403).set_body_string(
            "<html><body><title>Just a moment...</title>Cloudflare ray ID</body></html>",
        ))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    assert_eq!(fetcher.profile().profile, FingerprintProfile::Chrome128);

    let spec = RequestSpec::new(format!("{}/cf-challenge", mock_server.uri()));
    let res = fetcher.fetch(&spec).await;
    assert!(res.is_err());
}
