use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::timeout;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use tracing::{debug, error, info};
use umbrust_core::error::BrowserError;
use umbrust_core::traits::CapturedNetworkPayload;

#[derive(Debug, Serialize, Deserialize)]
pub struct CdpRequest {
    pub id: u64,
    pub method: String,
    pub params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CdpResponse {
    pub id: Option<u64>,
    pub result: Option<serde_json::Value>,
    pub error: Option<serde_json::Value>,
    pub method: Option<String>,
    pub params: Option<serde_json::Value>,
}

pub struct CdpController {
    pub cdp_ws_url: String,
    pub captured_xhr: Arc<Mutex<Vec<CapturedNetworkPayload>>>,
    request_id_counter: AtomicU64,
}

impl CdpController {
    pub fn new(cdp_ws_url: impl Into<String>) -> Self {
        Self {
            cdp_ws_url: cdp_ws_url.into(),
            captured_xhr: Arc::new(Mutex::new(Vec::new())),
            request_id_counter: AtomicU64::new(1),
        }
    }

    pub async fn execute_navigation_session(
        &self,
        url: &str,
        session_timeout: Duration,
    ) -> Result<String, BrowserError> {
        let (ws_stream, _) = timeout(Duration::from_secs(5), connect_async(&self.cdp_ws_url))
            .await
            .map_err(|_| BrowserError::CdpTimeout {
                method: "connect_async".to_string(),
            })?
            .map_err(|e| {
                BrowserError::CdpError(format!("Failed to connect to CDP WebSocket: {e}"))
            })?;

        let (mut write, mut read) = ws_stream.split();
        let captured_ref = self.captured_xhr.clone();

        // 1. Enable Page & Network domains
        let req_page = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Page.enable".to_string(),
            params: serde_json::json!({}),
        };
        let req_net = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Network.enable".to_string(),
            params: serde_json::json!({}),
        };

        // 1.1 Anti-Detection Stealth Script Injection (ADR-0002 Threat Model)
        let stealth_js = r#"
            Object.defineProperty(navigator, 'webdriver', { get: () => undefined });
            window.chrome = { runtime: {}, loadTimes: function() {}, csi: function() {}, app: {} };
            Object.defineProperty(navigator, 'plugins', { get: () => [1, 2, 3, 4, 5] });
            Object.defineProperty(navigator, 'languages', { get: () => ['en-US', 'en'] });
        "#;
        let req_stealth = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Page.addScriptToEvaluateOnNewDocument".to_string(),
            params: serde_json::json!({ "source": stealth_js }),
        };

        // 1.2 Block noisy ad and tracker endpoints
        let req_block = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Network.setBlockedURLs".to_string(),
            params: serde_json::json!({
                "urls": [
                    "*doubleclick.net*",
                    "*google-analytics.com*",
                    "*googletagmanager.com*",
                    "*adnxs.com*",
                    "*facebook.net*",
                    "*scorecardresearch.com*"
                ]
            }),
        };

        // 1.3 Navigate
        let nav_id = self.request_id_counter.fetch_add(1, Ordering::SeqCst);
        let req_nav = CdpRequest {
            id: nav_id,
            method: "Page.navigate".to_string(),
            params: serde_json::json!({ "url": url }),
        };

        let msg_page =
            serde_json::to_string(&req_page).map_err(|e| BrowserError::CdpError(e.to_string()))?;
        let msg_net =
            serde_json::to_string(&req_net).map_err(|e| BrowserError::CdpError(e.to_string()))?;
        let msg_stealth = serde_json::to_string(&req_stealth)
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        let msg_block =
            serde_json::to_string(&req_block).map_err(|e| BrowserError::CdpError(e.to_string()))?;
        let msg_nav =
            serde_json::to_string(&req_nav).map_err(|e| BrowserError::CdpError(e.to_string()))?;

        write
            .send(Message::Text(msg_page))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg_net))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg_stealth))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg_block))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg_nav))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;

        // 2. Read events until loadEventFired or timeout
        let read_loop = async {
            while let Some(msg_res) = read.next().await {
                match msg_res {
                    Ok(Message::Text(text)) => {
                        if let Ok(resp) = serde_json::from_str::<CdpResponse>(&text) {
                            if let Some(ref method) = resp.method {
                                if method == "Page.loadEventFired" {
                                    debug!("CDP: Page.loadEventFired received");
                                    break;
                                } else if method == "Network.responseReceived" {
                                    if let Some(ref params) = resp.params {
                                        let req_url = params["response"]["url"]
                                            .as_str()
                                            .unwrap_or("")
                                            .to_string();
                                        let status =
                                            params["response"]["status"].as_u64().unwrap_or(200)
                                                as u16;
                                        let mime =
                                            params["response"]["mimeType"].as_str().unwrap_or("");
                                        let req_id_str = params["requestId"].as_str().unwrap_or("");
                                        if mime.contains("json") || req_url.contains("/api/") {
                                            let mut headers_map = HashMap::new();
                                            if let Some(hdrs) =
                                                params["response"]["headers"].as_object()
                                            {
                                                for (k, v) in hdrs {
                                                    if let Some(v_str) = v.as_str() {
                                                        headers_map
                                                            .insert(k.clone(), v_str.to_string());
                                                    }
                                                }
                                            }
                                            captured_ref.lock().await.push(
                                                CapturedNetworkPayload {
                                                    url: req_url,
                                                    method: "GET".to_string(),
                                                    status,
                                                    headers: headers_map,
                                                    body: if !req_id_str.is_empty() {
                                                        format!(
                                                            "{{\"requestId\":\"{}\"}}",
                                                            req_id_str
                                                        )
                                                    } else {
                                                        String::new()
                                                    },
                                                    timestamp: chrono::Utc::now(),
                                                },
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(Message::Close(_)) => {
                        return Err(BrowserError::CdpError(
                            "CDP stream closed prematurely".to_string(),
                        ));
                    }
                    Err(e) => {
                        return Err(BrowserError::CdpError(e.to_string()));
                    }
                    _ => {}
                }
            }
            Ok::<(), BrowserError>(())
        };

        match timeout(session_timeout, read_loop).await {
            Ok(Ok(_)) => info!(url = url, "CDP navigation completed successfully"),
            Ok(Err(e)) => error!(error = ?e, "CDP stream error during navigation"),
            Err(_) => debug!(
                url = url,
                "CDP navigation load event timed out, returning buffered state"
            ),
        }

        Ok(url.to_string())
    }

    pub async fn evaluate_expression(
        &self,
        expression: &str,
    ) -> Result<serde_json::Value, BrowserError> {
        let (ws_stream, _) = timeout(Duration::from_secs(5), connect_async(&self.cdp_ws_url))
            .await
            .map_err(|_| BrowserError::CdpTimeout {
                method: "connect_async".to_string(),
            })?
            .map_err(|e| {
                BrowserError::CdpError(format!("Failed to connect to CDP WebSocket: {e}"))
            })?;

        let (mut write, mut read) = ws_stream.split();
        let eval_id = self.request_id_counter.fetch_add(1, Ordering::SeqCst);
        let req = CdpRequest {
            id: eval_id,
            method: "Runtime.evaluate".to_string(),
            params: serde_json::json!({
                "expression": expression,
                "returnByValue": true
            }),
        };

        let msg = serde_json::to_string(&req).map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;

        let read_eval = async {
            while let Some(Ok(Message::Text(text))) = read.next().await {
                if let Ok(resp) = serde_json::from_str::<CdpResponse>(&text) {
                    if resp.id == Some(eval_id) {
                        if let Some(res_val) = resp.result {
                            return Ok(res_val
                                .get("result")
                                .and_then(|r| r.get("value"))
                                .cloned()
                                .unwrap_or(serde_json::Value::Null));
                        }
                    }
                }
            }
            Ok(serde_json::Value::Null)
        };

        timeout(Duration::from_secs(5), read_eval)
            .await
            .map_err(|_| BrowserError::CdpTimeout {
                method: "Runtime.evaluate".to_string(),
            })?
    }

    pub async fn get_rendered_content(&self) -> Result<String, BrowserError> {
        let val = self
            .evaluate_expression("document.documentElement.outerHTML")
            .await?;
        val.as_str().map(|s| s.to_string()).ok_or_else(|| {
            BrowserError::CdpError("Failed to extract rendered outerHTML from page".to_string())
        })
    }

    pub async fn dispatch_mouse_click(&self, x: f64, y: f64) -> Result<(), BrowserError> {
        let (ws_stream, _) = timeout(Duration::from_secs(5), connect_async(&self.cdp_ws_url))
            .await
            .map_err(|_| BrowserError::CdpTimeout {
                method: "connect_async".to_string(),
            })?
            .map_err(|e| {
                BrowserError::CdpError(format!("Failed to connect to CDP WebSocket: {e}"))
            })?;

        let (mut write, _) = ws_stream.split();

        let req_press = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Input.dispatchMouseEvent".to_string(),
            params: serde_json::json!({
                "type": "mousePressed",
                "x": x,
                "y": y,
                "button": "left",
                "clickCount": 1
            }),
        };

        let req_release = CdpRequest {
            id: self.request_id_counter.fetch_add(1, Ordering::SeqCst),
            method: "Input.dispatchMouseEvent".to_string(),
            params: serde_json::json!({
                "type": "mouseReleased",
                "x": x,
                "y": y,
                "button": "left",
                "clickCount": 1
            }),
        };

        let msg_press =
            serde_json::to_string(&req_press).map_err(|e| BrowserError::CdpError(e.to_string()))?;
        let msg_release = serde_json::to_string(&req_release)
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;

        write
            .send(Message::Text(msg_press))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;
        write
            .send(Message::Text(msg_release))
            .await
            .map_err(|e| BrowserError::CdpError(e.to_string()))?;

        Ok(())
    }
}
