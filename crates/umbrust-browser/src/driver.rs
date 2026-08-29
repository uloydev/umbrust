use crate::cdp::CdpController;
use crate::pool::BrowserPool;
use async_trait::async_trait;
use parking_lot::RwLock;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Instant;
use umbrust_core::error::{TransportError, UmbrustError};
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};

pub struct ChromiumFetcher {
    pool: BrowserPool,
    client: reqwest::Client,
    proxy_clients: Arc<RwLock<HashMap<String, reqwest::Client>>>,
}

impl ChromiumFetcher {
    pub fn new(pool: BrowserPool) -> Self {
        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(16)
            .tcp_nodelay(true)
            .build()
            .unwrap_or_default();

        Self {
            pool,
            client,
            proxy_clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn get_or_create_proxy_client(
        &self,
        proxy_str: &str,
        timeout: std::time::Duration,
    ) -> Result<reqwest::Client, TransportError> {
        {
            let read_cache = self.proxy_clients.read();
            if let Some(c) = read_cache.get(proxy_str) {
                return Ok(c.clone());
            }
        }

        let proxy = reqwest::Proxy::all(proxy_str)
            .map_err(|e| TransportError::RequestFailed(format!("Invalid proxy: {e}")))?;
        let new_client = reqwest::Client::builder()
            .proxy(proxy)
            .timeout(timeout)
            .pool_max_idle_per_host(16)
            .tcp_nodelay(true)
            .build()
            .map_err(|e| TransportError::RequestFailed(e.to_string()))?;

        let mut write_cache = self.proxy_clients.write();
        write_cache.insert(proxy_str.to_string(), new_client.clone());
        Ok(new_client)
    }
}

#[async_trait]
impl Fetcher for ChromiumFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        let start = Instant::now();
        let lease = self.pool.acquire().await?;

        let cdp = CdpController::new(lease.cdp_ws_url());

        // Execute CDP navigation session
        cdp.execute_navigation_session(&spec.url, spec.timeout)
            .await?;

        // Extract rendered HTML or perform HTTP request with correct headers/method
        let (rendered_body, status, resp_headers, final_url) =
            match cdp.get_rendered_content().await {
                Ok(html) => (
                    bytes::Bytes::from(html),
                    200,
                    HashMap::new(),
                    spec.url.clone(),
                ),
                Err(_) => {
                    // Fallback to proxy-aware client
                    let req_client = if let Some(ref proxy_str) = spec.proxy_url {
                        self.get_or_create_proxy_client(proxy_str, spec.timeout)?
                    } else {
                        self.client.clone()
                    };

                    let mut headers = HeaderMap::new();
                    for (k, v) in &spec.headers {
                        if let (Ok(name), Ok(val)) =
                            (HeaderName::from_str(k), HeaderValue::from_str(v))
                        {
                            headers.insert(name, val);
                        }
                    }

                    let method = match spec.method.to_uppercase().as_str() {
                        "POST" => reqwest::Method::POST,
                        "PUT" => reqwest::Method::PUT,
                        "DELETE" => reqwest::Method::DELETE,
                        "HEAD" => reqwest::Method::HEAD,
                        _ => reqwest::Method::GET,
                    };

                    let mut req_builder = req_client
                        .request(method, &spec.url)
                        .timeout(spec.timeout)
                        .headers(headers);

                    if let Some(ref body_bytes) = spec.body {
                        req_builder = req_builder.body(body_bytes.clone());
                    }

                    let resp = req_builder
                        .send()
                        .await
                        .map_err(|e| TransportError::RequestFailed(e.to_string()))?;

                    let status = resp.status().as_u16();
                    let final_url = resp.url().to_string();

                    let mut resp_headers = HashMap::new();
                    for (k, v) in resp.headers() {
                        if let Ok(val) = v.to_str() {
                            resp_headers
                                .entry(k.to_string())
                                .and_modify(|existing: &mut String| {
                                    existing.push_str(", ");
                                    existing.push_str(val);
                                })
                                .or_insert_with(|| val.to_string());
                        }
                    }

                    let body_bytes = resp
                        .bytes()
                        .await
                        .map_err(|e| TransportError::RequestFailed(e.to_string()))?;

                    (body_bytes, status, resp_headers, final_url)
                }
            };

        let captured = {
            let list = cdp.captured_xhr.lock().await;
            list.clone()
        };

        Ok(RawResponse {
            status,
            headers: resp_headers,
            body: rendered_body,
            latency: start.elapsed(),
            final_url,
            captured_xhr: captured,
        })
    }
}
