use scraper::{ElementRef, Html, Selector};
use umbrust_core::error::ExtractionError;

pub struct Document {
    html: Html,
    raw_html: String,
}

impl Document {
    pub fn parse(html_str: &str) -> Result<Self, ExtractionError> {
        let html = Html::parse_document(html_str);
        Ok(Self {
            html,
            raw_html: html_str.to_string(),
        })
    }

    pub fn css(&self, selector_str: &str) -> Result<Vec<String>, ExtractionError> {
        let selector = Selector::parse(selector_str)
            .map_err(|e| ExtractionError::NodeNotFound(format!("Invalid CSS selector: {e:?}")))?;

        let results = self
            .html
            .select(&selector)
            .map(|element| {
                element
                    .text()
                    .map(|t| t.trim())
                    .filter(|t| !t.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();

        Ok(results)
    }

    pub fn css_first(&self, selector_str: &str) -> Result<Option<String>, ExtractionError> {
        let selector = Selector::parse(selector_str)
            .map_err(|e| ExtractionError::NodeNotFound(format!("Invalid CSS selector: {e:?}")))?;

        if let Some(element) = self.html.select(&selector).next() {
            let text = element
                .text()
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            Ok(Some(text))
        } else {
            Ok(None)
        }
    }

    /// Find elements by exact or substring text content
    pub fn find_by_text(&self, text_pattern: &str, tag_filter: Option<&str>) -> Vec<String> {
        let root = self.html.root_element();
        let mut matches = Vec::new();

        for edge in root.descendants() {
            if let Some(elem) = ElementRef::wrap(edge) {
                if let Some(tag) = tag_filter {
                    if !elem.value().name().eq_ignore_ascii_case(tag) {
                        continue;
                    }
                }
                let text = elem
                    .text()
                    .map(|t| t.trim())
                    .filter(|t| !t.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ");

                if text.contains(text_pattern) {
                    matches.push(text);
                }
            }
        }

        matches
    }

    /// Evaluates basic XPath-like expressions (e.g. //div[@class='...'] or //h1/text())
    pub fn xpath(&self, xpath_expr: &str) -> Result<Vec<String>, ExtractionError> {
        let trimmed = xpath_expr.trim();

        // Convert common simple xpath patterns to CSS selector
        let css_equivalent = if let Some(without_slash) = trimmed.strip_prefix("//") {
            if let Some((tag, rest)) = without_slash.split_once("[@class='") {
                if let Some((class_name, _)) = rest.split_once("']") {
                    format!("{tag}.{}", class_name.replace(' ', "."))
                } else {
                    without_slash.to_string()
                }
            } else if let Some((tag, rest)) = without_slash.split_once("[@id='") {
                if let Some((id_name, _)) = rest.split_once("']") {
                    format!("{tag}#{id_name}")
                } else {
                    without_slash.to_string()
                }
            } else if without_slash.ends_with("/text()") {
                without_slash.trim_end_matches("/text()").to_string()
            } else {
                without_slash.replace('/', " > ")
            }
        } else {
            trimmed.to_string()
        };

        self.css(&css_equivalent)
    }

    pub fn raw(&self) -> &str {
        &self.raw_html
    }
}
