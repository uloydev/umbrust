use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::{CdpController, CdpRequest};

async fn spawn_mouse_dispatch_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/devtools/mouse", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Text(txt) = msg {
                        if let Ok(req) = serde_json::from_str::<CdpRequest>(&txt) {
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
async fn test_cdp_dispatch_mouse_click_live() {
    let (ws_url, _handle) = spawn_mouse_dispatch_server().await;
    let controller = CdpController::new(ws_url);

    let res = controller.dispatch_mouse_click(123.45, 678.90).await;
    assert!(res.is_ok());
}
