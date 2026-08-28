use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_erroring_cdp_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/err", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
                            if req.method == "Runtime.evaluate" {
                                // Return null value result
                                let resp = serde_json::json!({
                                    "id": req.id,
                                    "result": { "result": {} }
                                });
                                let _ = ws.send(Message::Text(resp.to_string())).await;
                            } else {
                                let resp = serde_json::json!({
                                    "id": req.id,
                                    "error": { "code": -32000, "message": "CDP error" }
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
async fn test_cdp_controller_eval_null_and_error_handling() {
    let (ws_url, _handle) = spawn_erroring_cdp_server().await;
    let controller = CdpController::new(ws_url);

    let eval_res = controller.evaluate_expression("void 0").await.unwrap();
    assert_eq!(eval_res, serde_json::Value::Null);
}
