use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::CdpRequest;
use umbrust_browser::driver::ChromiumFetcher;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};
use umbrust_core::traits::{Fetcher, RequestSpec};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct MultiHeaderLauncher {
    ws_port: u16,
}

#[async_trait]
impl ProcessLauncher for MultiHeaderLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        Ok(LaunchedProcess {
            pid: 9800 + (id as u32),
            cdp_port: self.ws_port,
            user_data_dir: std::env::temp_dir().join(format!("driver_multi_hdr_{}", id)),
            child: None,
        })
    }
}

async fn start_mock_cdp_with_multi_headers() -> (u16, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Page.navigate" {
                                let _ = ws
                                    .send(Message::Text(
                                        serde_json::json!({
                                            "method": "Page.loadEventFired",
                                            "params": {}
                                        })
                                        .to_string(),
                                    ))
                                    .await;
                            }
                            let _ = ws
                                .send(Message::Text(
                                    serde_json::json!({ "id": req.id, "result": {} }).to_string(),
                                ))
                                .await;
                        }
                    }
                }
            }
        }
    });

    (port, handle)
}

#[tokio::test]
async fn test_chromium_driver_repeated_headers() {
    let (cdp_port, _handle) = start_mock_cdp_with_multi_headers().await;
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/multi-header"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Multi", "Val1")
                .append_header("X-Multi", "Val2")
                .set_body_string("OK Multi"),
        )
        .mount(&mock_server)
        .await;

    let config = BrowserPoolConfig {
        max_instances: 1,
        ..Default::default()
    };
    let launcher = Arc::new(MultiHeaderLauncher { ws_port: cdp_port });
    let pool = BrowserPool::with_launcher(config, launcher);
    let fetcher = ChromiumFetcher::new(pool);

    let spec = RequestSpec::new(format!("{}/multi-header", mock_server.uri()));
    let res = fetcher.fetch(&spec).await.unwrap();
    assert_eq!(res.status, 200);
    assert!(res.headers.contains_key("x-multi") || res.headers.contains_key("X-Multi"));
}
