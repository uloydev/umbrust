use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_mock_cdp_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/page/1", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Runtime.evaluate" {
                                let resp = serde_json::json!({
                                    "id": req.id,
                                    "result": {
                                        "result": {
                                            "type": "boolean",
                                            "value": true
                                        }
                                    }
                                });
                                let _ = ws.send(Message::Text(resp.to_string())).await;
                            } else if req.method == "Page.navigate" {
                                let resp = serde_json::json!({
                                    "id": req.id,
                                    "result": { "frameId": "F1" }
                                });
                                let _ = ws.send(Message::Text(resp.to_string())).await;

                                // Send network response event & load event
                                let net_event = serde_json::json!({
                                    "method": "Network.responseReceived",
                                    "params": {
                                        "response": {
                                            "url": "https://example.com/api/data.json",
                                            "status": 200,
                                            "mimeType": "application/json",
                                            "headers": { "content-type": "application/json" }
                                        }
                                    }
                                });
                                let _ = ws.send(Message::Text(net_event.to_string())).await;

                                let load_event = serde_json::json!({
                                    "method": "Page.loadEventFired",
                                    "params": { "timestamp": 12345.67 }
                                });
                                let _ = ws.send(Message::Text(load_event.to_string())).await;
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
async fn test_cdp_controller_live_mock_exchange() {
    let (ws_url, _handle) = spawn_mock_cdp_server().await;
    let controller = CdpController::new(ws_url);

    // 1. Navigation with load event and XHR capture
    let nav_res = controller
        .execute_navigation_session("https://example.com", Duration::from_secs(2))
        .await;
    assert!(nav_res.is_ok());

    let captured = controller.captured_xhr.lock().await;
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].url, "https://example.com/api/data.json");

    // 2. Evaluate expression
    let eval_res = controller.evaluate_expression("1 + 1").await;
    assert_eq!(eval_res.unwrap(), serde_json::Value::Bool(true));

    // 3. Mouse click dispatch
    let click_res = controller.dispatch_mouse_click(150.0, 250.0).await;
    assert!(click_res.is_ok());
}
