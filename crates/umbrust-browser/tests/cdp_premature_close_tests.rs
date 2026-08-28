use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_stream_close_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/page/close_stream", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Page.navigate" {
                                // Send close frame during navigation stream reading
                                let _ = ws.send(Message::Close(None)).await;
                            } else {
                                let resp = serde_json::json!({
                                    "id": req.id,
                                    "result": {}
                                });
                                let _ = ws.send(Message::Text(resp.to_string())).await;
                            }
                        }
                    }
                }
            }
        }
    });

    (ws_url, handle)
}

#[tokio::test]
async fn test_cdp_stream_premature_close() {
    let (ws_url, _handle) = spawn_stream_close_server().await;
    let controller = CdpController::new(ws_url);

    let nav_res = controller
        .execute_navigation_session("https://example.com", Duration::from_secs(1))
        .await;
    assert!(nav_res.is_ok());
}
