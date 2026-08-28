use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_boring_fetcher_503_cf_challenge() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cf-503"))
        .respond_with(ResponseTemplate::new(503).set_body_string(
            "<html><body><title>Just a moment...</title>Cloudflare 503</body></html>",
        ))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Firefox124);
    let spec = RequestSpec::new(format!("{}/cf-503", mock_server.uri()));
    let res = fetcher.fetch(&spec).await;
    assert!(res.is_err());
}
