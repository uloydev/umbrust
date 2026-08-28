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

struct WorkingCdpLauncher {
    ws_port: u16,
}

#[async_trait]
impl ProcessLauncher for WorkingCdpLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        Ok(LaunchedProcess {
            pid: 9500 + (id as u32),
            cdp_port: self.ws_port,
            user_data_dir: std::env::temp_dir().join(format!("driver_full_{}", id)),
            child: None,
        })
    }
}

async fn start_mock_cdp_daemon() -> (u16, tokio::task::JoinHandle<()>) {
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
async fn test_chromium_fetcher_all_methods_and_proxies() {
    let (cdp_port, _handle) = start_mock_cdp_daemon().await;
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/item"))
        .respond_with(ResponseTemplate::new(201).set_body_string("Created Item"))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/item"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Custom", "Val")
                .set_body_string("Got Item"),
        )
        .mount(&mock_server)
        .await;

    let config = BrowserPoolConfig {
        max_instances: 2,
        ..Default::default()
    };
    let launcher = Arc::new(WorkingCdpLauncher { ws_port: cdp_port });
    let pool = BrowserPool::with_launcher(config, launcher);
    let fetcher = ChromiumFetcher::new(pool);

    // 1. GET with headers
    let spec_get =
        RequestSpec::new(format!("{}/api/item", mock_server.uri())).with_header("X-Test", "123");
    let res_get = fetcher.fetch(&spec_get).await.unwrap();
    assert_eq!(res_get.status, 200);
    assert_eq!(res_get.text_lossy(), "Got Item");

    // 2. POST with body
    let mut spec_post = RequestSpec::new(format!("{}/api/item", mock_server.uri()));
    spec_post.method = "POST".to_string();
    spec_post.body = Some(bytes::Bytes::from("test payload"));
    let res_post = fetcher.fetch(&spec_post).await.unwrap();
    assert_eq!(res_post.status, 201);

    // 3. Proxy handling branch
    let spec_proxy = RequestSpec::new(format!("{}/api/item", mock_server.uri()))
        .with_proxy("http://127.0.0.1:65530");
    let _ = fetcher.fetch(&spec_proxy).await;
}
