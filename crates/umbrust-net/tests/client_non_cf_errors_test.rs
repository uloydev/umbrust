use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_boring_fetcher_non_cf_403_and_503() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/normal-403"))
        .respond_with(ResponseTemplate::new(403).set_body_string("Standard Forbidden"))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/normal-503"))
        .respond_with(ResponseTemplate::new(503).set_body_string("Standard Maintenance"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);

    // 1. Normal 403 (does not trigger ChallengeTriggered error)
    let spec_403 = RequestSpec::new(format!("{}/normal-403", mock_server.uri()));
    let res_403 = fetcher.fetch(&spec_403).await.unwrap();
    assert_eq!(res_403.status, 403);
    assert_eq!(res_403.text_lossy(), "Standard Forbidden");

    // 2. Normal 503 (does not trigger ChallengeTriggered error)
    let spec_503 = RequestSpec::new(format!("{}/normal-503", mock_server.uri()));
    let res_503 = fetcher.fetch(&spec_503).await.unwrap();
    assert_eq!(res_503.status, 503);
    assert_eq!(res_503.text_lossy(), "Standard Maintenance");
}
