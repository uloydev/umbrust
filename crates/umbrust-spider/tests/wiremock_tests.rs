use std::time::Duration;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::tls::FingerprintProfile;
use umbrust_net::BoringTlsFetcher;
use umbrust_spider::throttle::AutoThrottleEngine;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_offline_wiremock_integration() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/products"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(r#"{"items": ["item1", "item2"]}"#),
        )
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/rate-limited"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let throttler = AutoThrottleEngine::new(
        Duration::from_millis(100),
        Duration::from_millis(20),
        Duration::from_millis(1000),
    );

    // 1. Successful request
    let success_url = format!("{}/api/products", mock_server.uri());
    let spec = RequestSpec::new(&success_url);
    let resp = fetcher.fetch(&spec).await.unwrap();
    assert_eq!(resp.status, 200);
    assert!(resp.text_lossy().contains("item1"));
    throttler.record_response("mock-domain", resp.latency, 200);

    // 2. 429 Rate limited response
    let rate_url = format!("{}/rate-limited", mock_server.uri());
    let rate_spec = RequestSpec::new(&rate_url);
    let rate_resp = fetcher.fetch(&rate_spec).await.unwrap();
    assert_eq!(rate_resp.status, 429);
    throttler.record_response("mock-domain", rate_resp.latency, 429);
}
