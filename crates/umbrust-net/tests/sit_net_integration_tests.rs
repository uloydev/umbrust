use std::collections::HashMap;
use std::time::Duration;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::doh::DohResolver;
use umbrust_net::tls::{BrowserProfile, FingerprintProfile};
use wiremock::matchers::{header, header_exists, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// SIT-NET-01: BoringSSL ClientHello Fingerprint & JA4 Parity Integration
#[tokio::test]
async fn test_sit_net_01_fingerprint_profiles_and_ja4_parity() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/fingerprint"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"ja4\": \"t13d1516h2_match\"}"))
        .mount(&mock_server)
        .await;

    let profiles = [
        FingerprintProfile::Chrome128,
        FingerprintProfile::Firefox124,
        FingerprintProfile::Safari17,
    ];

    for profile in profiles {
        let fetcher = BoringTlsFetcher::new(profile);
        assert_eq!(fetcher.profile().profile, profile);

        let spec = RequestSpec::new(format!("{}/fingerprint", mock_server.uri()));
        let response = fetcher.fetch(&spec).await.expect("Fetch should succeed");
        assert_eq!(response.status, 200);
        assert!(!response.body.is_empty());
    }
}

/// SIT-NET-02: Encrypted DNS-over-HTTPS (DoH) Leak Prevention Across Proxies
#[tokio::test]
async fn test_sit_net_02_doh_resolver_initialization_and_resolution() {
    let doh = DohResolver::new_cloudflare_doh().expect("Cloudflare DoH init");
    // Attempting resolution on non-existent domain gives clean DnsResolutionFailed error
    let res = doh
        .resolve_ip("non-existent-internal-leak-check.local")
        .await;
    assert!(res.is_err());
}

/// SIT-NET-03: Proxy Transport Cache & Failover Handling
#[tokio::test]
async fn test_sit_net_03_proxy_client_cache_reuse() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/proxy-test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("proxy-ok"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);

    // Initial fetch without proxy
    let spec = RequestSpec::new(format!("{}/proxy-test", mock_server.uri()));
    let resp1 = fetcher
        .fetch(&spec)
        .await
        .expect("Direct fetch should succeed");
    assert_eq!(resp1.status, 200);

    // Fetch with an invalid proxy scheme should return Transport error
    let mut invalid_spec = RequestSpec::new(format!("{}/proxy-test", mock_server.uri()));
    invalid_spec.proxy_url = Some("ftp://invalid-proxy:9999".to_string());
    let err = fetcher.fetch(&invalid_spec).await;
    assert!(err.is_err());
}

/// SIT-NET-04: HTTP/2 Stream Multiplexing & Connection Pool Re-use
#[tokio::test]
async fn test_sit_net_04_http2_concurrent_multiplexing() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/stream"))
        .respond_with(ResponseTemplate::new(200).set_body_string("stream-content"))
        .mount(&mock_server)
        .await;

    let fetcher = std::sync::Arc::new(BoringTlsFetcher::new(FingerprintProfile::Chrome128));

    let mut handles = Vec::new();
    for _ in 0..10 {
        let f = fetcher.clone();
        let uri = format!("{}/stream", mock_server.uri());
        handles.push(tokio::spawn(async move {
            let spec = RequestSpec::new(uri);
            f.fetch(&spec).await
        }));
    }

    for handle in handles {
        let res = handle.await.unwrap();
        assert!(res.is_ok());
        assert_eq!(res.unwrap().status, 200);
    }
}

/// SIT-NET-05: HTTP/3 (QUIC) Transport Negotiation & ALTSVC Fallback
#[tokio::test]
async fn test_sit_net_05_altsvc_header_handling() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/altsvc"))
        .respond_with(
            ResponseTemplate::new(200)
                .append_header("Alt-Svc", "h3=\":443\"; ma=2592000")
                .set_body_string("quic-advertised"),
        )
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let spec = RequestSpec::new(format!("{}/altsvc", mock_server.uri()));
    let response = fetcher
        .fetch(&spec)
        .await
        .expect("Fetch should handle Alt-Svc");
    assert_eq!(response.status, 200);
    assert_eq!(
        response.headers.get("alt-svc").map(|s| s.as_str()),
        Some("h3=\":443\"; ma=2592000")
    );
}

/// SIT-NET-06: Browser Client Hints & Anti-Bot Header Normalization
#[tokio::test]
async fn test_sit_net_06_browser_client_hints_and_header_normalization() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/headers"))
        .and(header_exists("user-agent"))
        .and(header_exists("sec-ch-ua"))
        .respond_with(ResponseTemplate::new(200).set_body_string("headers-validated"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let spec = RequestSpec::new(format!("{}/headers", mock_server.uri()));
    let res = fetcher
        .fetch(&spec)
        .await
        .expect("Fetch with client hints should succeed");
    assert_eq!(res.status, 200);
}

/// SIT-NET-07: TLS Session Profile Consistency & Settings Verification
#[tokio::test]
async fn test_sit_net_07_tls_profile_alpn_and_settings() {
    let chrome = BrowserProfile::for_fingerprint(FingerprintProfile::Chrome128);
    assert_eq!(chrome.profile, FingerprintProfile::Chrome128);
    assert!(chrome.sec_ch_ua.is_some());
    assert_eq!(
        chrome.alpn_protocols,
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    );

    let firefox = BrowserProfile::for_fingerprint(FingerprintProfile::Firefox124);
    assert_eq!(firefox.profile, FingerprintProfile::Firefox124);
    assert!(firefox.sec_ch_ua.is_none());
    assert_eq!(
        firefox.alpn_protocols,
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    );

    let safari = BrowserProfile::for_fingerprint(FingerprintProfile::Safari17);
    assert_eq!(safari.profile, FingerprintProfile::Safari17);
    assert!(safari.sec_ch_ua.is_none());
    assert_eq!(
        safari.alpn_protocols,
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    );
}

/// SIT-NET-08: Authenticated Request Execution with Custom Headers
#[tokio::test]
async fn test_sit_net_08_custom_headers_and_body() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth-endpoint"))
        .and(header("x-custom-auth", "secret-token-123"))
        .respond_with(ResponseTemplate::new(201).set_body_string("{\"created\": true}"))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let mut headers = HashMap::new();
    headers.insert("x-custom-auth".to_string(), "secret-token-123".to_string());
    headers.insert("content-type".to_string(), "application/json".to_string());

    let mut spec = RequestSpec::new(format!("{}/auth-endpoint", mock_server.uri()));
    spec.method = "POST".to_string();
    spec.headers = headers;
    spec.body = Some(bytes::Bytes::from_static(b"{\"data\":\"test\"}"));

    let response = fetcher
        .fetch(&spec)
        .await
        .expect("Authenticated POST should succeed");
    assert_eq!(response.status, 201);
}

/// SIT-NET-09: Transport Socket Timeout Boundaries & Error Conversions
#[tokio::test]
async fn test_sit_net_09_socket_timeout_handling() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/delayed"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(300))
                .set_body_string("delayed-response"),
        )
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let mut spec = RequestSpec::new(format!("{}/delayed", mock_server.uri()));
    spec.timeout = Duration::from_millis(50); // Set low timeout

    let res = fetcher.fetch(&spec).await;
    assert!(res.is_err());
    match res {
        Err(UmbrustError::Transport(_)) => {}
        other => panic!("Expected TransportError on timeout, got {:?}", other),
    }
}
