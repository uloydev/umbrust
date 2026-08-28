use crate::error::UmbrustError;
use async_trait::async_trait;
use bytes::Bytes;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestSpec {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: Option<Bytes>,
    pub timeout: Duration,
    pub proxy_url: Option<String>,
    pub follow_redirects: bool,
    pub session_id: Option<String>,
}

impl Default for RequestSpec {
    fn default() -> Self {
        Self {
            url: String::new(),
            method: "GET".to_string(),
            headers: HashMap::new(),
            body: None,
            timeout: Duration::from_secs(15),
            proxy_url: None,
            follow_redirects: true,
            session_id: None,
        }
    }
}

impl RequestSpec {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Default::default()
        }
    }

    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    pub fn with_proxy(mut self, proxy_url: impl Into<String>) -> Self {
        self.proxy_url = Some(proxy_url.into());
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_session_id(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedNetworkPayload {
    pub url: String,
    pub method: String,
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Bytes,
    pub latency: Duration,
    pub final_url: String,
    pub captured_xhr: Vec<CapturedNetworkPayload>,
}

impl RawResponse {
    pub fn text(&self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.body.to_vec())
    }

    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

#[async_trait]
pub trait Fetcher: Send + Sync {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError>;
}

#[async_trait]
pub trait ClusterQueue: Send + Sync {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError>;
    async fn dequeue(
        &self,
        queue_name: &str,
        consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError>;
    async fn acknowledge(&self, queue_name: &str, task_id: &str) -> Result<(), UmbrustError>;
    async fn claim_stale(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
        _min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        Ok(Vec::new())
    }
}
