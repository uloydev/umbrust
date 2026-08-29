use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};
use tracing::{error, info};
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

#[derive(Debug, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
}

pub struct McpServer {
    fetcher: std::sync::Arc<BoringTlsFetcher>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            fetcher: std::sync::Arc::new(BoringTlsFetcher::new(FingerprintProfile::Chrome128)),
        }
    }

    pub async fn run_stdio(&self) -> Result<(), UmbrustError> {
        info!("Starting Umbrust Model Context Protocol (MCP) Server over stdio");

        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(100);

        // Read lines in blocking thread to keep async runtime Send-friendly
        std::thread::spawn(move || {
            let stdin = std::io::stdin();
            for line in stdin.lock().lines().map_while(Result::ok) {
                if tx.blocking_send(line).is_err() {
                    break;
                }
            }
        });

        let mut stdout = std::io::stdout();

        while let Some(line) = rx.recv().await {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let resp = self.handle_request(trimmed).await;
                if let Some(res_json) = resp {
                    let mut out = serde_json::to_string(&res_json).unwrap_or_default();
                    out.push('\n');
                    let _ = stdout.write_all(out.as_bytes());
                    let _ = stdout.flush();
                }
            }
        }

        Ok(())
    }

    pub async fn handle_request(&self, line: &str) -> Option<JsonRpcResponse> {
        let req: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                error!("Invalid JSON-RPC payload: {}", e);
                return Some(JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: None,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32700,
                        message: format!("Parse error: {e}"),
                    }),
                });
            }
        };

        let id = req.id.clone();

        match req.method.as_str() {
            "initialize" => Some(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!({
                    "protocolVersion": "2024-11-05",
                    "serverInfo": {
                        "name": "umbrust-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    },
                    "capabilities": {
                        "tools": {}
                    }
                })),
                error: None,
            }),
            "notifications/initialized" => None,
            "tools/list" => Some(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!({
                    "tools": [
                        {
                            "name": "fetch_markdown",
                            "description": "Fetch website with low-level TLS/JA4 browser impersonation and convert directly to clean RAG Markdown for LLMs",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "url": { "type": "string", "description": "Target website URL" },
                                    "profile": { "type": "string", "enum": ["chrome", "firefox", "safari"], "default": "chrome" }
                                },
                                "required": ["url"]
                            }
                        },
                        {
                            "name": "extract_elements",
                            "description": "Extract text content from HTML using high-speed zero-copy CSS selectors",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "url": { "type": "string", "description": "Target website URL" },
                                    "selector": { "type": "string", "description": "CSS selector path" }
                                },
                                "required": ["url", "selector"]
                            }
                        }
                    ]
                })),
                error: None,
            }),
            "tools/call" => {
                let params = req.params.unwrap_or_default();
                let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or(serde_json::json!({}));

                match tool_name {
                    "fetch_markdown" => {
                        let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        if url.is_empty() {
                            return Some(JsonRpcResponse {
                                jsonrpc: "2.0".to_string(),
                                id,
                                result: None,
                                error: Some(JsonRpcError {
                                    code: -32602,
                                    message: "Missing 'url' parameter".into(),
                                }),
                            });
                        }

                        let spec = RequestSpec::new(url);
                        match self.fetcher.fetch(&spec).await {
                            Ok(resp) => {
                                let md = MarkdownExtractor::to_markdown(&resp.text_lossy());
                                Some(JsonRpcResponse {
                                    jsonrpc: "2.0".to_string(),
                                    id,
                                    result: Some(serde_json::json!({
                                        "content": [
                                            { "type": "text", "text": md }
                                        ]
                                    })),
                                    error: None,
                                })
                            }
                            Err(e) => Some(JsonRpcResponse {
                                jsonrpc: "2.0".to_string(),
                                id,
                                result: None,
                                error: Some(JsonRpcError {
                                    code: -32000,
                                    message: format!("Fetch error: {e}"),
                                }),
                            }),
                        }
                    }
                    "extract_elements" => {
                        let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let selector = args.get("selector").and_then(|v| v.as_str()).unwrap_or("");
                        if url.is_empty() || selector.is_empty() {
                            return Some(JsonRpcResponse {
                                jsonrpc: "2.0".to_string(),
                                id,
                                result: None,
                                error: Some(JsonRpcError {
                                    code: -32602,
                                    message: "Missing 'url' or 'selector' parameter".into(),
                                }),
                            });
                        }

                        let spec = RequestSpec::new(url);
                        match self.fetcher.fetch(&spec).await {
                            Ok(resp) => match Document::parse(&resp.text_lossy()) {
                                Ok(doc) => match doc.css(selector) {
                                    Ok(items) => Some(JsonRpcResponse {
                                        jsonrpc: "2.0".to_string(),
                                        id,
                                        result: Some(serde_json::json!({
                                            "content": [
                                                { "type": "text", "text": serde_json::to_string_pretty(&items).unwrap_or_default() }
                                            ]
                                        })),
                                        error: None,
                                    }),
                                    Err(e) => Some(JsonRpcResponse {
                                        jsonrpc: "2.0".to_string(),
                                        id,
                                        result: None,
                                        error: Some(JsonRpcError {
                                            code: -32000,
                                            message: format!("Selector query error: {e}"),
                                        }),
                                    }),
                                },
                                Err(e) => Some(JsonRpcResponse {
                                    jsonrpc: "2.0".to_string(),
                                    id,
                                    result: None,
                                    error: Some(JsonRpcError {
                                        code: -32000,
                                        message: format!("DOM parsing error: {e}"),
                                    }),
                                }),
                            },
                            Err(e) => Some(JsonRpcResponse {
                                jsonrpc: "2.0".to_string(),
                                id,
                                result: None,
                                error: Some(JsonRpcError {
                                    code: -32000,
                                    message: format!("Fetch error: {e}"),
                                }),
                            }),
                        }
                    }
                    _ => Some(JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: None,
                        error: Some(JsonRpcError {
                            code: -32601,
                            message: format!("Method/tool '{tool_name}' not found"),
                        }),
                    }),
                }
            }
            _ => Some(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: format!("Unknown method '{}'", req.method),
                }),
            }),
        }
    }
}
