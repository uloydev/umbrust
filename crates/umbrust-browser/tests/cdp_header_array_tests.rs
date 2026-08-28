use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_header_array_cdp_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/headers", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Page.navigate" {
                                let ev = serde_json::json!({
                                    "method": "Network.responseReceived",
                                    "params": {
                                        "response": {
                                            "url": "https://example.com/api/data",
                                            "status": 200,
                                            "mimeType": "application/json",
                                            "headers": {
                                                "x-test": "123",
                                                "x-non-str": 456
                                            }
                                        }
                                    }
                                });
                                let _ = ws.send(Message::Text(ev.to_string())).await;
                                let load = serde_json::json!({
                                    "method": "Page.loadEventFired",
                                    "params": {}
                                });
                                let _ = ws.send(Message::Text(load.to_string())).await;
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

    (ws_url, handle)
}

#[tokio::test]
async fn test_cdp_header_array_and_object_parsing() {
    let (ws_url, _handle) = spawn_header_array_cdp_server().await;
    let controller = CdpController::new(ws_url);

    let res = controller
        .execute_navigation_session("https://example.com", Duration::from_secs(2))
        .await;
    assert!(res.is_ok());

    let captured = controller.captured_xhr.lock().await;
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].headers.get("x-test"), Some(&"123".to_string()));
}
