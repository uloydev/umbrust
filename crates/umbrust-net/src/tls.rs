use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, USER_AGENT};
use rustls::{ClientConfig, RootCertStore};
use std::str::FromStr;
use std::sync::{Arc, Once};
use umbrust_core::error::TransportError;

static CRYPTO_INIT: Once = Once::new();

pub fn ensure_crypto_provider() {
    CRYPTO_INIT.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerprintProfile {
    Chrome128,
    Firefox124,
    Safari17,
}

#[derive(Debug, Clone)]
pub struct BrowserProfile {
    pub profile: FingerprintProfile,
    pub user_agent: &'static str,
    pub sec_ch_ua: Option<&'static str>,
    pub accept: &'static str,
    pub accept_language: &'static str,
    pub alpn_protocols: Vec<Vec<u8>>,
}

impl BrowserProfile {
    pub fn for_fingerprint(profile: FingerprintProfile) -> Self {
        match profile {
            FingerprintProfile::Chrome128 => Self {
                profile,
                user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36",
                sec_ch_ua: Some(r#""Chromium";v="128", "Not;A=Brand";v="24", "Google Chrome";v="128""#),
                accept: "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8",
                accept_language: "en-US,en;q=0.9",
                alpn_protocols: vec![b"h2".to_vec(), b"http/1.1".to_vec()],
            },
            FingerprintProfile::Firefox124 => Self {
                profile,
                user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:124.0) Gecko/20100101 Firefox/124.0",
                sec_ch_ua: None,
                accept: "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
                accept_language: "en-US,en;q=0.5",
                alpn_protocols: vec![b"h2".to_vec(), b"http/1.1".to_vec()],
            },
            FingerprintProfile::Safari17 => Self {
                profile,
                user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_4_1) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4.1 Safari/605.1.15",
                sec_ch_ua: None,
                accept: "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
                accept_language: "en-US,en;q=0.9",
                alpn_protocols: vec![b"h2".to_vec(), b"http/1.1".to_vec()],
            },
        }
    }

    pub fn apply_headers(&self, headers: &mut HeaderMap) {
        if let Ok(ua_val) = HeaderValue::from_str(self.user_agent) {
            headers.insert(USER_AGENT, ua_val);
        }
        if let Some(sec_ch) = self.sec_ch_ua {
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_str("sec-ch-ua"),
                HeaderValue::from_str(sec_ch),
            ) {
                headers.insert(name, val);
            }
        }
        if let Ok(accept_val) = HeaderValue::from_str(self.accept) {
            headers.insert(ACCEPT, accept_val);
        }
        if let Ok(lang_val) = HeaderValue::from_str(self.accept_language) {
            headers.insert(ACCEPT_LANGUAGE, lang_val);
        }
    }

    pub fn build_tls_client_config(&self) -> Result<Arc<ClientConfig>, TransportError> {
        ensure_crypto_provider();
        let mut root_store = RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

        let mut config = ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        config.alpn_protocols = self.alpn_protocols.clone();

        Ok(Arc::new(config))
    }
}

/// Backwards-compatible alias for existing call sites.
pub type TlsProfile = BrowserProfile;

impl TlsProfile {
    pub fn new(profile: FingerprintProfile) -> Self {
        Self::for_fingerprint(profile)
    }
}
