use std::collections::HashMap;
use std::time::Duration;
use umbrust_core::error::{BrowserError, ExtractionError, TransportError, UmbrustError};
use umbrust_core::traits::{CapturedNetworkPayload, RawResponse, RequestSpec};

#[test]
fn test_core_traits_and_errors_full_coverage() {
    let err_transport = UmbrustError::Transport(TransportError::Timeout(Duration::from_secs(1)));
    assert!(format!("{err_transport}").contains("timed out"));

    let err_extract =
        UmbrustError::Extraction(ExtractionError::NodeNotFound("div.test".to_string()));
    assert!(format!("{err_extract}").contains("did not match"));

    let err_browser = UmbrustError::Browser(BrowserError::CdpTimeout {
        method: "Page.navigate".to_string(),
    });
    assert!(format!("{err_browser}").contains("timed out"));

    // RequestSpec builders
    let spec = RequestSpec::new("https://example.com")
        .with_header("User-Agent", "UmbrustBot")
        .with_proxy("http://127.0.0.1:8080")
        .with_timeout(Duration::from_secs(10))
        .with_session_id("sess-1");

    assert_eq!(
        spec.headers.get("User-Agent"),
        Some(&"UmbrustBot".to_string())
    );
    assert_eq!(spec.proxy_url, Some("http://127.0.0.1:8080".to_string()));
    assert_eq!(spec.session_id, Some("sess-1".to_string()));

    // RawResponse text conversion
    let raw = RawResponse {
        status: 200,
        headers: HashMap::new(),
        body: bytes::Bytes::from("hello utf8"),
        latency: Duration::from_millis(50),
        final_url: "https://example.com".to_string(),
        captured_xhr: vec![CapturedNetworkPayload {
            url: "https://example.com/api".to_string(),
            method: "GET".to_string(),
            status: 200,
            headers: HashMap::new(),
            body: "{}".to_string(),
            timestamp: chrono::Utc::now(),
        }],
    };

    assert_eq!(raw.text().unwrap(), "hello utf8");
    assert_eq!(raw.text_lossy(), "hello utf8");
    assert_eq!(raw.captured_xhr.len(), 1);
}
