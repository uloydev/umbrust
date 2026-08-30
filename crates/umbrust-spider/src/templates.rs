use crate::checkpoint::CrawlCheckpoint;
use crate::proxy::ProxyPool;
use crate::throttle::AutoThrottleEngine;
use async_trait::async_trait;
use fastbloom::BloomFilter;
use futures_util::stream::StreamExt;
use parking_lot::RwLock;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tracing::{error, info};
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};
use umbrust_dom::selector::Document;
use url::Url;

#[async_trait]
pub trait Spider: Send + Sync {
    fn name(&self) -> &str;
    fn start_urls(&self) -> Vec<String>;
    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError>;
}

#[derive(Debug, serde::Deserialize)]
pub struct SpiderConfigSchema {
    pub version: Option<u32>,
    pub spider_name: Option<String>,
    pub concurrency: Option<usize>,
    pub tls_profile: Option<String>,
    pub start_urls: Option<Vec<String>>,
    pub selectors: Option<std::collections::HashMap<String, String>>,
}

pub struct ConfigurableSpider {
    pub name: String,
    pub start_urls: Vec<String>,
    pub selectors: std::collections::HashMap<String, String>,
}

impl ConfigurableSpider {
    pub fn from_yaml_or_json(content: &str) -> Result<Self, UmbrustError> {
        let mut name = "Dynamic Spider".to_string();
        let mut start_urls = Vec::new();
        let mut selectors = std::collections::HashMap::new();

        // Simple line parser for key-value YAML format
        let lines: Vec<&str> = content.lines().collect();
        let mut in_start_urls = false;
        let mut in_selectors = false;

        for line in lines {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if trimmed.starts_with("spider_name:") {
                let val = trimmed
                    .trim_start_matches("spider_name:")
                    .trim()
                    .trim_matches('"');
                name = val.to_string();
                in_start_urls = false;
                in_selectors = false;
            } else if trimmed.starts_with("start_urls:") {
                in_start_urls = true;
                in_selectors = false;
            } else if trimmed.starts_with("selectors:") {
                in_selectors = true;
                in_start_urls = false;
            } else if in_start_urls && trimmed.starts_with('-') {
                let url = trimmed.trim_start_matches('-').trim().trim_matches('"');
                start_urls.push(url.to_string());
            } else if in_selectors && trimmed.contains(':') {
                let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
                if parts.len() == 2 {
                    let k = parts[0].trim().to_string();
                    let v = parts[1].trim().trim_matches('"').to_string();
                    selectors.insert(k, v);
                }
            }
        }

        if start_urls.is_empty() {
            start_urls.push("https://quotes.toscrape.com".to_string());
        }

        Ok(Self {
            name,
            start_urls,
            selectors,
        })
    }
}

#[async_trait]
impl Spider for ConfigurableSpider {
    fn name(&self) -> &str {
        &self.name
    }

    fn start_urls(&self) -> Vec<String> {
        self.start_urls.clone()
    }

    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        let text = response.text_lossy();
        let mut item = serde_json::Map::new();
        item.insert("url".to_string(), Value::String(response.final_url));
        item.insert("status".to_string(), Value::Number(response.status.into()));

        if let Ok(doc) = Document::parse(&text) {
            for (key, selector) in &self.selectors {
                if let Ok(Some(v)) = doc.css_first(selector) {
                    item.insert(key.clone(), Value::String(v));
                }
            }
        }

        Ok(vec![Value::Object(item)])
    }
}

#[derive(Clone)]
pub struct CrawlPipelineConfig {
    pub concurrency: usize,
    pub throttle: Option<AutoThrottleEngine>,
    pub proxy_pool: Option<ProxyPool>,
    pub checkpoint: Option<CrawlCheckpoint>,
    pub checkpoint_path: Option<PathBuf>,
    pub checkpoint_interval: usize,
    pub dedup_enabled: bool,
}

impl Default for CrawlPipelineConfig {
    fn default() -> Self {
        Self {
            concurrency: 8,
            throttle: None,
            proxy_pool: None,
            checkpoint: None,
            checkpoint_path: None,
            checkpoint_interval: 50,
            dedup_enabled: true,
        }
    }
}

impl CrawlPipelineConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency;
        self
    }

    pub fn with_throttle(mut self, throttle: AutoThrottleEngine) -> Self {
        self.throttle = Some(throttle);
        self
    }

    pub fn with_proxy_pool(mut self, proxy_pool: ProxyPool) -> Self {
        self.proxy_pool = Some(proxy_pool);
        self
    }

    pub fn with_checkpoint(mut self, checkpoint: CrawlCheckpoint, path: PathBuf) -> Self {
        self.checkpoint = Some(checkpoint);
        self.checkpoint_path = Some(path);
        self
    }

    pub fn with_dedup(mut self, enabled: bool) -> Self {
        self.dedup_enabled = enabled;
        self
    }
}

pub struct CrawlEngine {
    fetcher: Arc<dyn Fetcher>,
    config: CrawlPipelineConfig,
}

impl CrawlEngine {
    pub fn new(fetcher: Arc<dyn Fetcher>) -> Self {
        Self {
            fetcher,
            config: CrawlPipelineConfig::default(),
        }
    }

    pub fn with_config(fetcher: Arc<dyn Fetcher>, config: CrawlPipelineConfig) -> Self {
        Self { fetcher, config }
    }

    pub fn with_concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency;
        self
    }

    pub fn with_throttle(mut self, throttle: AutoThrottleEngine) -> Self {
        self.config.throttle = Some(throttle);
        self
    }

    pub fn with_proxy_pool(mut self, proxy_pool: ProxyPool) -> Self {
        self.config.proxy_pool = Some(proxy_pool);
        self
    }

    pub async fn run<S: Spider>(&self, spider: &S) -> Result<Vec<Value>, UmbrustError> {
        let mut initial_urls = spider.start_urls();

        // Restore pending URLs from checkpoint if available
        if let Some(ref cp) = self.config.checkpoint {
            if !cp.pending_urls.is_empty() {
                initial_urls = cp.pending_urls.clone();
            }
        }

        let fetcher = self.fetcher.clone();
        let throttle = self.config.throttle.clone();
        let proxy_pool = self.config.proxy_pool.clone();

        // FastBloom in-memory URL dedup
        let num_items = initial_urls.len().max(10_000);
        let mut filter_inst = BloomFilter::with_false_pos(0.001).expected_items(num_items);

        // Pre-populate filter with existing visited URLs from checkpoint
        if let Some(ref cp) = self.config.checkpoint {
            for visited in &cp.visited_urls {
                filter_inst.insert(visited);
            }
        }

        let bloom_filter = Arc::new(RwLock::new(filter_inst));
        let dedup_active = self.config.dedup_enabled;

        // Dynamic work queue for recursive crawling
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        for url in initial_urls {
            if dedup_active {
                let mut filter = bloom_filter.write();
                if !filter.contains(&url) {
                    filter.insert(&url);
                    let _ = tx.send(url);
                }
            } else {
                let _ = tx.send(url);
            }
        }

        let mut results = Vec::new();
        let mut checkpoint = self
            .config
            .checkpoint
            .clone()
            .unwrap_or_else(|| CrawlCheckpoint::new(spider.name()));
        let mut items_since_checkpoint = 0;

        let mut active_tasks = 0usize;
        let mut in_flight_futures = futures_util::stream::FuturesUnordered::new();

        loop {
            // Fill available concurrency slots from channel
            while active_tasks < self.config.concurrency {
                match rx.try_recv() {
                    Ok(url) => {
                        let f = fetcher.clone();
                        let th = throttle.clone();
                        let pp = proxy_pool.clone();

                        active_tasks += 1;
                        in_flight_futures.push(async move {
                            // Extract domain for AutoThrottle
                            let domain = Url::parse(&url)
                                .ok()
                                .and_then(|u| u.domain().map(|d| d.to_string()))
                                .unwrap_or_else(|| "default".to_string());

                            // Proxy selection
                            let proxy = pp.as_ref().and_then(|p| p.acquire_healthy_proxy());

                            // Rate-limit wait
                            if let Some(ref t) = th {
                                t.acquire_slot(&domain).await;
                            }

                            // Construct request
                            let mut spec = RequestSpec::new(&url);
                            if let Some(ref p_url) = proxy {
                                spec = spec.with_proxy(p_url);
                            }

                            // Fetch execution and latency feedback
                            let start = Instant::now();
                            let fetch_res = f.fetch(&spec).await;
                            let latency = start.elapsed();

                            match &fetch_res {
                                Ok(resp) => {
                                    if let Some(ref t) = th {
                                        t.record_response(&domain, latency, resp.status);
                                    }
                                    if let (Some(ref p_pool), Some(ref p_url)) = (&pp, &proxy) {
                                        if resp.status < 500 && resp.status != 429 {
                                            p_pool.record_proxy_success(p_url);
                                        } else {
                                            p_pool.record_proxy_failure(p_url);
                                        }
                                    }
                                }
                                Err(_) => {
                                    if let Some(ref t) = th {
                                        t.record_response(&domain, latency, 500);
                                    }
                                    if let (Some(ref p_pool), Some(ref p_url)) = (&pp, &proxy) {
                                        p_pool.record_proxy_failure(p_url);
                                    }
                                }
                            }

                            (url, fetch_res)
                        });
                    }
                    Err(tokio::sync::mpsc::error::TryRecvError::Empty) => {
                        break;
                    }
                    Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                        break;
                    }
                }
            }

            if active_tasks == 0 {
                // All tasks complete and channel empty
                break;
            }

            // Await next completed fetch
            if let Some((url, fetch_res)) = in_flight_futures.next().await {
                active_tasks -= 1;
                checkpoint.visited_urls.insert(url.clone());
                checkpoint.pending_urls.retain(|u| u != &url);

                match fetch_res {
                    Ok(resp) => match spider.parse(resp).await {
                        Ok(mut items) => {
                            for item in &items {
                                // Feed discovered recursive links back into queue
                                if let Some(follow_url) =
                                    item.get("_follow").and_then(|v| v.as_str())
                                {
                                    let follow_str = follow_url.to_string();
                                    let should_crawl = if dedup_active {
                                        let mut filter = bloom_filter.write();
                                        if !filter.contains(&follow_str) {
                                            filter.insert(&follow_str);
                                            true
                                        } else {
                                            false
                                        }
                                    } else {
                                        true
                                    };

                                    if should_crawl {
                                        let _ = tx.send(follow_str);
                                    }
                                }
                            }

                            checkpoint.items_scraped += items.len();
                            results.append(&mut items);
                        }
                        Err(e) => {
                            error!(error = ?e, url = %url, "Spider parsing failed for response");
                        }
                    },
                    Err(e) => {
                        error!(error = ?e, url = %url, "Spider fetch failed for request");
                    }
                }

                items_since_checkpoint += 1;
                if items_since_checkpoint >= self.config.checkpoint_interval {
                    if let Some(ref path) = self.config.checkpoint_path {
                        let _ = checkpoint.save_to_file_async(path.clone()).await;
                    }
                    items_since_checkpoint = 0;
                }
            }
        }

        if let Some(ref path) = self.config.checkpoint_path {
            let _ = checkpoint.save_to_file_async(path.clone()).await;
        }

        info!(
            spider = spider.name(),
            total_items = results.len(),
            "Crawl pipeline finished"
        );
        Ok(results)
    }
}

pub struct SitemapSpider {
    pub name: String,
    pub sitemap_url: String,
}

#[async_trait]
impl Spider for SitemapSpider {
    fn name(&self) -> &str {
        &self.name
    }

    fn start_urls(&self) -> Vec<String> {
        vec![self.sitemap_url.clone()]
    }

    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        let text = response.text_lossy();
        let doc = Document::parse(&text).map_err(|e| UmbrustError::Spider(e.to_string()))?;
        let locs = doc.css("loc").unwrap_or_default();

        let items = locs
            .into_iter()
            .map(|url| serde_json::json!({ "url": url }))
            .collect();

        Ok(items)
    }
}

pub struct ShopifySpider {
    pub name: String,
    pub domain: String,
}

#[async_trait]
impl Spider for ShopifySpider {
    fn name(&self) -> &str {
        &self.name
    }

    fn start_urls(&self) -> Vec<String> {
        vec![format!("https://{}/products.json?limit=250", self.domain)]
    }

    async fn parse(&self, response: RawResponse) -> Result<Vec<Value>, UmbrustError> {
        let text = response.text_lossy();
        let parsed: Value = serde_json::from_str(&text)
            .map_err(|e| UmbrustError::Spider(format!("Shopify JSON parse error: {e}")))?;

        if let Some(products) = parsed.get("products").and_then(|p| p.as_array()) {
            Ok(products.clone())
        } else {
            Ok(Vec::new())
        }
    }
}
