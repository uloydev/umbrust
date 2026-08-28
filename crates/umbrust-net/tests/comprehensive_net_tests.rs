use std::time::Duration;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::doh::DohResolver;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_net_client_and_doh_coverage() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/net-test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("OK net"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Firefox124);

    let spec = RequestSpec::new(format!("{}/net-test", mock_server.uri()))
        .with_header("X-Custom", "Val")
        .with_timeout(Duration::from_secs(5));

    let resp = fetcher.fetch(&spec).await.unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.text_lossy(), "OK net");

    // Test DohResolver
    if let Ok(doh) = DohResolver::new_cloudflare_doh() {
        let res = doh.resolve_ip("127.0.0.1").await;
        assert!(res.is_ok());
    }
}
