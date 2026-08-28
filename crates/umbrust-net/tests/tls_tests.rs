use reqwest::header::HeaderMap;
use reqwest::header::{ACCEPT, ACCEPT_LANGUAGE, USER_AGENT};
use umbrust_net::tls::{BrowserProfile, FingerprintProfile, TlsProfile};

#[test]
fn test_browser_profile_construction_and_headers() {
    let chrome = BrowserProfile::for_fingerprint(FingerprintProfile::Chrome128);
    assert_eq!(chrome.profile, FingerprintProfile::Chrome128);
    assert!(chrome.sec_ch_ua.is_some());

    let mut headers = HeaderMap::new();
    chrome.apply_headers(&mut headers);
    assert!(headers.contains_key(USER_AGENT));
    assert!(headers.contains_key(ACCEPT));
    assert!(headers.contains_key(ACCEPT_LANGUAGE));
    assert!(headers.contains_key("sec-ch-ua"));

    let config = chrome.build_tls_client_config();
    assert!(config.is_ok());

    let firefox = TlsProfile::new(FingerprintProfile::Firefox124);
    assert_eq!(firefox.profile, FingerprintProfile::Firefox124);
    assert!(firefox.sec_ch_ua.is_none());
    let mut ff_headers = HeaderMap::new();
    firefox.apply_headers(&mut ff_headers);
    assert!(ff_headers.contains_key(USER_AGENT));
    assert!(!ff_headers.contains_key("sec-ch-ua"));

    let ff_config = firefox.build_tls_client_config();
    assert!(ff_config.is_ok());
}
