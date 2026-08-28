use parking_lot::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ProxyNode {
    pub url: String,
    pub success_count: usize,
    pub failure_count: usize,
    pub quarantined_until: Option<Instant>,
}

#[derive(Clone)]
pub struct ProxyPool {
    proxies: Arc<RwLock<Vec<ProxyNode>>>,
    quarantine_duration: Duration,
    cursor: Arc<AtomicUsize>,
}

impl ProxyPool {
    pub fn new(urls: Vec<String>, quarantine_duration: Duration) -> Self {
        let nodes = urls
            .into_iter()
            .map(|url| ProxyNode {
                url,
                success_count: 0,
                failure_count: 0,
                quarantined_until: None,
            })
            .collect();

        Self {
            proxies: Arc::new(RwLock::new(nodes)),
            quarantine_duration,
            cursor: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn acquire_healthy_proxy(&self) -> Option<String> {
        let now = Instant::now();
        let proxies = self.proxies.read();

        let healthy_candidates: Vec<String> = proxies
            .iter()
            .filter(|p| {
                if let Some(until) = p.quarantined_until {
                    now >= until
                } else {
                    true
                }
            })
            .map(|p| p.url.clone())
            .collect();

        if healthy_candidates.is_empty() {
            return None;
        }

        // Round-robin selection across healthy candidates
        let idx = self.cursor.fetch_add(1, Ordering::Relaxed) % healthy_candidates.len();
        Some(healthy_candidates[idx].clone())
    }

    pub fn record_proxy_success(&self, url: &str) {
        let mut proxies = self.proxies.write();
        if let Some(p) = proxies.iter_mut().find(|p| p.url == url) {
            p.success_count += 1;
            p.quarantined_until = None;
        }
    }

    pub fn record_proxy_failure(&self, url: &str) {
        let mut proxies = self.proxies.write();
        if let Some(p) = proxies.iter_mut().find(|p| p.url == url) {
            p.failure_count += 1;
            p.quarantined_until = Some(Instant::now() + self.quarantine_duration);
        }
    }
}
