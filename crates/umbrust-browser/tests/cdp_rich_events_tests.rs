use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_rich_event_cdp_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/page/rich", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Page.navigate" {
                                // 1. Non-json, non-api response
                                let img_event = serde_json::json!({
                                    "method": "Network.responseReceived",
                                    "params": {
                                        "response": {
                                            "url": "https://example.com/logo.png",
                                            "status": 200,
                                            "mimeType": "image/png",
                                            "headers": {}
                                        }
                                    }
                                });
                                let _ = ws.send(Message::Text(img_event.to_string())).await;

                                // 2. API response with string headers
                                let api_event = serde_json::json!({
                                    "method": "Network.responseReceived",
                                    "params": {
                                        "response": {
                                            "url": "https://example.com/api/v1/users",
                                            "status": 200,
                                            "mimeType": "application/json",
                                            "headers": {
                                                "x-rate-limit": "100",
                                                "cache-control": "no-cache"
                                            }
                                        }
                                    }
                                });
                                let _ = ws.send(Message::Text(api_event.to_string())).await;

                                // 3. Page load event
                                let load_event = serde_json::json!({
                                    "method": "Page.loadEventFired",
                                    "params": {}
                                });
                                let _ = ws.send(Message::Text(load_event.to_string())).await;
                            }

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
    });

    (ws_url, handle)
}

#[tokio::test]
async fn test_cdp_rich_network_event_processing() {
    let (ws_url, _handle) = spawn_rich_event_cdp_server().await;
    let controller = CdpController::new(ws_url);

    let nav = controller
        .execute_navigation_session("https://example.com", Duration::from_secs(2))
        .await;
    assert!(nav.is_ok());

    let captured = controller.captured_xhr.lock().await;
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].url, "https://example.com/api/v1/users");
    assert_eq!(
        captured[0].headers.get("x-rate-limit"),
        Some(&"100".to_string())
    );
}
