use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};
use umbrust_browser::solver::TurnstileSolver;

async fn spawn_challenge_mock_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/page/solver", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                let mut solve_state = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Runtime.evaluate" {
                                let expr = req
                                    .params
                                    .get("expression")
                                    .and_then(|e| e.as_str())
                                    .unwrap_or("");
                                if expr.contains("cf-turnstile")
                                    && expr.contains("type: 'container'")
                                {
                                    // Detection script call
                                    let resp = serde_json::json!({
                                        "id": req.id,
                                        "result": {
                                            "result": {
                                                "type": "object",
                                                "value": { "found": true, "x": 120.0, "y": 240.0, "type": "container" }
                                            }
                                        }
                                    });
                                    let _ = ws.send(Message::Text(resp.to_string())).await;
                                } else if expr.contains("cf-turnstile-response") {
                                    // Verification script call
                                    solve_state += 1;
                                    let is_cleared = solve_state >= 1;
                                    let resp = serde_json::json!({
                                        "id": req.id,
                                        "result": {
                                            "result": {
                                                "type": "boolean",
                                                "value": is_cleared
                                            }
                                        }
                                    });
                                    let _ = ws.send(Message::Text(resp.to_string())).await;
                                } else {
                                    let resp = serde_json::json!({
                                        "id": req.id,
                                        "result": {
                                            "result": {
                                                "type": "object",
                                                "value": { "found": false }
                                            }
                                        }
                                    });
                                    let _ = ws.send(Message::Text(resp.to_string())).await;
                                }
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
async fn test_turnstile_solver_success_flow() {
    let (ws_url, _handle) = spawn_challenge_mock_server().await;
    let cdp = CdpController::new(ws_url);

    let solver = TurnstileSolver {
        max_attempts: 5,
        poll_interval: Duration::from_millis(50),
    };

    let solved = solver
        .solve_challenge(&cdp, Duration::from_secs(3))
        .await
        .unwrap();
    assert!(solved);
}
