use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;
use url::Url;

static HREF_REGEX: OnceLock<Regex> = OnceLock::new();

fn get_href_regex() -> &'static Regex {
    HREF_REGEX.get_or_init(|| Regex::new(r#"href\s*=\s*["']([^"']+)["']"#).unwrap())
}

#[derive(Clone)]
pub struct LinkExtractor {
    pub allow_patterns: Vec<Regex>,
    pub deny_patterns: Vec<Regex>,
    pub allow_domains: HashSet<String>,
    pub deny_extensions: HashSet<String>,
    pub canonicalize: bool,
}

impl Default for LinkExtractor {
    fn default() -> Self {
        let mut deny_ext = HashSet::new();
        for ext in &[
            "png", "jpg", "jpeg", "gif", "svg", "webp", "pdf", "zip", "tar", "gz", "mp4", "mp3",
            "css", "js", "woff", "woff2", "ttf", "ico",
        ] {
            deny_ext.insert(ext.to_string());
        }

        Self {
            allow_patterns: Vec::new(),
            deny_patterns: Vec::new(),
            allow_domains: HashSet::new(),
            deny_extensions: deny_ext,
            canonicalize: true,
        }
    }
}

impl LinkExtractor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allow_pattern(mut self, pattern: &str) -> Result<Self, regex::Error> {
        self.allow_patterns.push(Regex::new(pattern)?);
        Ok(self)
    }

    pub fn deny_pattern(mut self, pattern: &str) -> Result<Self, regex::Error> {
        self.deny_patterns.push(Regex::new(pattern)?);
        Ok(self)
    }

    pub fn allow_domain(mut self, domain: impl Into<String>) -> Self {
        self.allow_domains.insert(domain.into());
        self
    }

    pub fn extract_links(&self, base_url: &str, html_body: &str) -> Vec<String> {
        let base = match Url::parse(base_url) {
            Ok(u) => u,
            Err(_) => return Vec::new(),
        };

        let mut extracted = Vec::new();
        let href_re = get_href_regex();

        for cap in href_re.captures_iter(html_body) {
            if let Some(href_match) = cap.get(1) {
                let raw_href = href_match.as_str().trim();
                if raw_href.starts_with('#')
                    || raw_href.starts_with("javascript:")
                    || raw_href.starts_with("mailto:")
                {
                    continue;
                }

                if let Ok(mut resolved) = base.join(raw_href) {
                    if self.canonicalize {
                        resolved.set_fragment(None);
                    }

                    let url_str = resolved.to_string();

                    // Domain filter
                    if !self.allow_domains.is_empty() {
                        if let Some(host) = resolved.host_str() {
                            if !self.allow_domains.contains(host) {
                                continue;
                            }
                        } else {
                            continue;
                        }
                    }

                    // Extension filter
                    if let Some(path_seg) = resolved.path_segments().and_then(|mut s| s.next_back())
                    {
                        if let Some(ext) = path_seg.split('.').next_back() {
                            if self.deny_extensions.contains(&ext.to_lowercase()) {
                                continue;
                            }
                        }
                    }

                    // Deny patterns
                    if self.deny_patterns.iter().any(|re| re.is_match(&url_str)) {
                        continue;
                    }

                    // Allow patterns
                    if !self.allow_patterns.is_empty()
                        && !self.allow_patterns.iter().any(|re| re.is_match(&url_str))
                    {
                        continue;
                    }

                    extracted.push(url_str);
                }
            }
        }

        extracted
    }
}
