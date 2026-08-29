use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct RobotsPolicy {
    pub allowed_paths: Vec<String>,
    pub disallowed_paths: Vec<String>,
    pub crawl_delay: Option<Duration>,
}

#[derive(Clone, Default)]
pub struct RobotsComplianceEngine {
    cache: Arc<RwLock<HashMap<String, RobotsPolicy>>>,
}

impl RobotsComplianceEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn parse_and_cache(&self, domain: &str, robots_txt_content: &str) {
        let mut allowed = Vec::new();
        let mut disallowed = Vec::new();
        let mut delay_sec: Option<f64> = None;

        for line in robots_txt_content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }

            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().to_lowercase();
                let val = v.trim();

                if key == "allow" && !val.is_empty() {
                    allowed.push(val.to_string());
                } else if key == "disallow" && !val.is_empty() {
                    disallowed.push(val.to_string());
                } else if key == "crawl-delay" {
                    if let Ok(d) = val.parse::<f64>() {
                        delay_sec = Some(d);
                    }
                }
            }
        }

        // Sort by path length descending so most specific match wins (RFC 9309)
        allowed.sort_by_key(|a| std::cmp::Reverse(a.len()));
        disallowed.sort_by_key(|a| std::cmp::Reverse(a.len()));

        let policy = RobotsPolicy {
            allowed_paths: allowed,
            disallowed_paths: disallowed,
            crawl_delay: delay_sec.map(Duration::from_secs_f64),
        };

        let mut write_lock = self.cache.write();
        write_lock.insert(domain.to_string(), policy);
    }

    pub fn is_allowed(&self, url_str: &str) -> bool {
        let parsed = match Url::parse(url_str) {
            Ok(u) => u,
            Err(_) => return true,
        };

        let domain = match parsed.domain() {
            Some(d) => d,
            None => return true,
        };

        let read_lock = self.cache.read();
        if let Some(policy) = read_lock.get(domain) {
            let path = parsed.path();

            let allow_match = policy
                .allowed_paths
                .iter()
                .find(|allow| path.starts_with(*allow));
            let disallow_match = policy
                .disallowed_paths
                .iter()
                .find(|dis| path.starts_with(*dis));

            match (allow_match, disallow_match) {
                (Some(a), Some(d)) => {
                    // Longest match takes precedence
                    return a.len() >= d.len();
                }
                (Some(_), None) => return true,
                (None, Some(_)) => return false,
                (None, None) => return true,
            }
        }

        true
    }

    pub fn get_crawl_delay(&self, domain: &str) -> Option<Duration> {
        let read_lock = self.cache.read();
        read_lock.get(domain).and_then(|p| p.crawl_delay)
    }
}
