use crate::tls::{ensure_crypto_provider, BrowserProfile, FingerprintProfile};
use async_trait::async_trait;
use bytes::Bytes;
use parking_lot::RwLock;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Instant;
use umbrust_core::error::{TransportError, UmbrustError};
use umbrust_core::traits::{Fetcher, RawResponse, RequestSpec};

pub struct BoringTlsFetcher {
    profile: BrowserProfile,
    client: reqwest::Client,
    proxy_clients: Arc<RwLock<HashMap<String, reqwest::Client>>>,
}

impl BoringTlsFetcher {
    pub fn new(profile_type: FingerprintProfile) -> Self {
        ensure_crypto_provider();
        let profile = BrowserProfile::for_fingerprint(profile_type);
        let mut builder = reqwest::Client::builder()
            .pool_max_idle_per_host(32)
            .tcp_nodelay(true);

        if let Ok(tls_config) = profile.build_tls_client_config() {
            builder = builder.use_preconfigured_tls(tls_config);
        }

        let client = builder.build().unwrap_or_default();

        Self {
            profile,
            client,
            proxy_clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn profile(&self) -> &BrowserProfile {
        &self.profile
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
        let mut builder = reqwest::Client::builder()
            .proxy(proxy)
            .timeout(timeout)
            .pool_max_idle_per_host(16)
            .tcp_nodelay(true);

        if let Ok(tls_config) = self.profile.build_tls_client_config() {
            builder = builder.use_preconfigured_tls(tls_config);
        }

        let new_client = builder
            .build()
            .map_err(|e| TransportError::RequestFailed(e.to_string()))?;

        let mut write_cache = self.proxy_clients.write();
        write_cache.insert(proxy_str.to_string(), new_client.clone());
        Ok(new_client)
    }
}

#[async_trait]
impl Fetcher for BoringTlsFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        let start = Instant::now();

        let req_client = if let Some(ref proxy_str) = spec.proxy_url {
            self.get_or_create_proxy_client(proxy_str, spec.timeout)?
        } else {
            self.client.clone()
        };

        let mut headers = HeaderMap::new();
        self.profile.apply_headers(&mut headers);

        for (k, v) in &spec.headers {
            if let (Ok(name), Ok(val)) = (HeaderName::from_str(k), HeaderValue::from_str(v)) {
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

        let mut req = req_client
            .request(method, &spec.url)
            .timeout(spec.timeout)
            .headers(headers);

        if let Some(ref body_bytes) = spec.body {
            req = req.body(body_bytes.clone());
        }

        let resp = req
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

        let body_bytes: Bytes = resp
            .bytes()
            .await
            .map_err(|e| TransportError::RequestFailed(e.to_string()))?;

        let latency = start.elapsed();

        if status == 403 || status == 503 {
            let prefix_len = body_bytes.len().min(4096);
            let body_sample = String::from_utf8_lossy(&body_bytes[..prefix_len]);
            if body_sample.contains("Cloudflare") || body_sample.contains("Just a moment") {
                return Err(TransportError::ChallengeTriggered(status).into());
            }
        }

        Ok(RawResponse {
            status,
            headers: resp_headers,
            body: body_bytes,
            latency,
            final_url,
            captured_xhr: Vec::new(),
        })
    }
}
