use crate::link_extractor::LinkExtractor;
use crate::templates::Spider;
use async_trait::async_trait;
use serde_json::Value;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::RawResponse;
use umbrust_dom::selector::Document;

pub struct CrawlRule {
    pub link_extractor: LinkExtractor,
    pub follow: bool,
    pub session_id: Option<String>,
}

pub struct CrawlSpider {
    pub name: String,
    pub start_urls: Vec<String>,
    pub rules: Vec<CrawlRule>,
}

impl CrawlSpider {
    pub fn new(name: impl Into<String>, start_urls: Vec<String>) -> Self {
        Self {
            name: name.into(),
            start_urls,
            rules: Vec::new(),
        }
    }

    pub fn add_rule(mut self, rule: CrawlRule) -> Self {
        self.rules.push(rule);
        self
    }
}

#[async_trait]
impl Spider for CrawlSpider {
    fn name(&self) -> &str {
        &self.name
    }

    fn start_urls(&self) -> Vec<String> {
        self.start_urls.clone()
    }

    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        let text = response.text_lossy();
        let mut items = Vec::new();

        // Extract title and text
        if let Ok(doc) = Document::parse(&text) {
            let titles = doc.css("title").unwrap_or_default();
            let title = titles.first().cloned().unwrap_or_default();

            items.push(serde_json::json!({
                "url": response.final_url,
                "title": title,
                "status": response.status,
            }));
        }

        // Apply crawl rules to extract followed links
        for rule in &self.rules {
            let links = rule
                .link_extractor
                .extract_links(&response.final_url, &text);
            for link in links {
                items.push(serde_json::json!({
                    "_follow": link,
                    "_session": rule.session_id.clone()
                }));
            }
        }

        Ok(items)
    }
}
