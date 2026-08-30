use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use url::Url;

use crate::error::StudioError;

#[derive(Debug, Serialize, Deserialize)]
pub struct InspectDomRequest {
    pub url: String,
    pub profile: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DomNodeInfo {
    pub tag: String,
    pub class: Option<String>,
    pub id: Option<String>,
    pub text_preview: String,
    pub suggested_css: String,
    pub suggested_xpath: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InspectDomResponse {
    pub url: String,
    pub status: u16,
    pub title: Option<String>,
    pub clean_markdown: String,
    pub raw_html: Option<String>,
    pub sample_nodes: Vec<DomNodeInfo>,
}

pub struct DomInspector;

impl DomInspector {
    pub fn validate_url_safety(url_str: &str, allow_localhost: bool) -> Result<Url, StudioError> {
        let parsed = Url::parse(url_str)
            .map_err(|e| StudioError::BadRequest(format!("Invalid URL format: {}", e)))?;

        let scheme = parsed.scheme();
        if scheme != "http" && scheme != "https" {
            return Err(StudioError::BadRequest(format!(
                "Unsupported URL scheme '{}'. Only HTTP and HTTPS are permitted.",
                scheme
            )));
        }

        let host_str = parsed
            .host_str()
            .ok_or_else(|| StudioError::BadRequest("URL must contain a valid host".into()))?;

        // Check if host is direct IP or brackets-enclosed IPv6
        let raw_host = host_str.trim_start_matches('[').trim_end_matches(']');
        if let Ok(ip) = raw_host.parse::<IpAddr>() {
            Self::check_ip_safety(ip, allow_localhost)?;
        } else if host_str.eq_ignore_ascii_case("localhost") && !allow_localhost {
            return Err(StudioError::BadRequest(
                "Access to localhost is restricted".into(),
            ));
        }

        Ok(parsed)
    }

    fn check_ip_safety(ip: IpAddr, allow_localhost: bool) -> Result<(), StudioError> {
        match ip {
            IpAddr::V4(ipv4) => {
                if ipv4.is_loopback() {
                    if !allow_localhost {
                        return Err(StudioError::BadRequest(
                            "Access to loopback addresses is forbidden".into(),
                        ));
                    }
                } else if ipv4.is_link_local() {
                    return Err(StudioError::BadRequest(
                        "Access to link-local/cloud metadata addresses is forbidden".into(),
                    ));
                } else if ipv4.is_unspecified() || ipv4.is_broadcast() {
                    return Err(StudioError::BadRequest(
                        "Access to broadcast or unspecified addresses is forbidden".into(),
                    ));
                }
            }
            IpAddr::V6(ipv6) => {
                if ipv6.is_loopback() {
                    if !allow_localhost {
                        return Err(StudioError::BadRequest(
                            "Access to loopback addresses is forbidden".into(),
                        ));
                    }
                } else if ipv6.is_unspecified() {
                    return Err(StudioError::BadRequest(
                        "Access to unspecified addresses is forbidden".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    pub async fn inspect_url(req: &InspectDomRequest) -> Result<InspectDomResponse, StudioError> {
        Self::validate_url_safety(&req.url, true)?;

        let profile = match req.profile.as_deref() {
            Some("firefox") => FingerprintProfile::Firefox124,
            Some("safari") => FingerprintProfile::Safari17,
            _ => FingerprintProfile::Chrome128,
        };

        let fetcher = BoringTlsFetcher::new(profile);
        let spec = RequestSpec::new(&req.url);

        let response = fetcher
            .fetch(&spec)
            .await
            .map_err(|e| StudioError::BadRequest(format!("Fetch failed: {}", e)))?;

        let body_str = response.text_lossy();
        let doc = Document::parse(&body_str)
            .map_err(|e| StudioError::Internal(format!("DOM parse error: {}", e)))?;

        let title = doc.css_first("title").ok().flatten();
        let clean_markdown = umbrust_dom::markdown::MarkdownExtractor::to_markdown(&body_str);

        // Derive sample interactive DOM nodes for visual selector generator
        let mut sample_nodes = Vec::new();
        if let Ok(headings) = doc.css("h1, h2, h3, article, .title, .price, .product") {
            for (idx, text) in headings.into_iter().take(20).enumerate() {
                sample_nodes.push(DomNodeInfo {
                    tag: "element".to_string(),
                    class: Some("sample-node".to_string()),
                    id: Some(format!("node-{}", idx)),
                    text_preview: text.chars().take(80).collect(),
                    suggested_css: format!(".item:nth-child({})", idx + 1),
                    suggested_xpath: format!("//div[{}]", idx + 1),
                });
            }
        }

        Ok(InspectDomResponse {
            url: response.final_url,
            status: response.status,
            title,
            clean_markdown,
            raw_html: Some(body_str),
            sample_nodes,
        })
    }
}
