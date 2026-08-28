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

struct MultiMethodLauncher {
    ws_port: u16,
}

#[async_trait]
impl ProcessLauncher for MultiMethodLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        Ok(LaunchedProcess {
            pid: 9700 + (id as u32),
            cdp_port: self.ws_port,
            user_data_dir: std::env::temp_dir().join(format!("driver_methods_{}", id)),
            child: None,
        })
    }
}

async fn start_mock_cdp_server_fast() -> (u16, tokio::task::JoinHandle<()>) {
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
async fn test_chromium_driver_put_delete_head_methods() {
    let (cdp_port, _handle) = start_mock_cdp_server_fast().await;
    let mock_server = MockServer::start().await;

    Mock::given(method("PUT"))
        .and(path("/res"))
        .respond_with(ResponseTemplate::new(200).set_body_string("PUT OK"))
        .mount(&mock_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/res"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    Mock::given(method("HEAD"))
        .and(path("/res"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&mock_server)
        .await;

    let config = BrowserPoolConfig {
        max_instances: 1,
        ..Default::default()
    };
    let launcher = Arc::new(MultiMethodLauncher { ws_port: cdp_port });
    let pool = BrowserPool::with_launcher(config, launcher);
    let fetcher = ChromiumFetcher::new(pool);

    // 1. PUT
    let mut put_spec = RequestSpec::new(format!("{}/res", mock_server.uri()));
    put_spec.method = "PUT".to_string();
    put_spec.body = Some(bytes::Bytes::from("put data"));
    let res_put = fetcher.fetch(&put_spec).await.unwrap();
    assert_eq!(res_put.status, 200);

    // 2. DELETE
    let mut del_spec = RequestSpec::new(format!("{}/res", mock_server.uri()));
    del_spec.method = "DELETE".to_string();
    let res_del = fetcher.fetch(&del_spec).await.unwrap();
    assert_eq!(res_del.status, 204);

    // 3. HEAD
    let mut head_spec = RequestSpec::new(format!("{}/res", mock_server.uri()));
    head_spec.method = "HEAD".to_string();
    let res_head = fetcher.fetch(&head_spec).await.unwrap();
    assert_eq!(res_head.status, 200);
}
