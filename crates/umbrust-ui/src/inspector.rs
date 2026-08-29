use serde::{Deserialize, Serialize};
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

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
    pub sample_nodes: Vec<DomNodeInfo>,
}

pub struct DomInspector;

impl DomInspector {
    pub async fn inspect_url(req: &InspectDomRequest) -> Result<InspectDomResponse, StudioError> {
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
            sample_nodes,
        })
    }
}
