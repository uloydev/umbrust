use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};
use umbrust_browser::solver::TurnstileSolver;

async fn spawn_already_cleared_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/page/cleared", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Runtime.evaluate" {
                                let expr = req
                                    .params
                                    .get("expression")
                                    .and_then(|e| e.as_str())
                                    .unwrap_or("");
                                if expr.contains("cf-turnstile-response") {
                                    // Already cleared immediately
                                    let resp = serde_json::json!({
                                        "id": req.id,
                                        "result": { "result": { "type": "boolean", "value": true } }
                                    });
                                    let _ = ws.send(Message::Text(resp.to_string())).await;
                                } else {
                                    // Not found
                                    let resp = serde_json::json!({
                                        "id": req.id,
                                        "result": { "result": { "type": "object", "value": { "found": false } } }
                                    });
                                    let _ = ws.send(Message::Text(resp.to_string())).await;
                                }
                            } else {
                                let resp = serde_json::json!({ "id": req.id, "result": {} });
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
async fn test_turnstile_solver_immediate_pass() {
    let (ws_url, _handle) = spawn_already_cleared_server().await;
    let cdp = CdpController::new(ws_url);

    let solver = TurnstileSolver::default();
    let res = solver
        .solve_challenge(&cdp, Duration::from_secs(2))
        .await
        .unwrap();
    assert!(res);
}
