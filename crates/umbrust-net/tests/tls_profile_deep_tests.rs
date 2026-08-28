use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::{BrowserProfile, FingerprintProfile};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_tls_browser_profiles_and_headers() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/profile-headers"))
        .respond_with(ResponseTemplate::new(200).set_body_string("OK Profile"))
        .mount(&mock_server)
        .await;

    for fp in [
        FingerprintProfile::Chrome128,
        FingerprintProfile::Firefox124,
        FingerprintProfile::Safari17,
    ] {
        let profile = BrowserProfile::for_fingerprint(fp);
        assert_eq!(profile.profile, fp);
        assert!(!profile.user_agent.is_empty());

        let fetcher = BoringTlsFetcher::new(fp);
        let spec = RequestSpec::new(format!("{}/profile-headers", mock_server.uri()));
        let res = fetcher.fetch(&spec).await.unwrap();
        assert_eq!(res.status, 200);
    }
}
