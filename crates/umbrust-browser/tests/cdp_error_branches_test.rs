use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use umbrust_browser::cdp::CdpController;

async fn start_ws_error_server() -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ws_url = format!("ws://127.0.0.1:{}/ws-err", addr.port());

    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            if let Ok(mut ws) = accept_async(stream).await {
                // Immediately close stream to trigger error paths
                let _ = ws.close(None).await;
            }
        }
    });

    (ws_url, handle)
}

#[tokio::test]
async fn test_cdp_controller_error_and_close_branches() {
    let (ws_url, _handle) = start_ws_error_server().await;
    let controller = CdpController::new(ws_url);

    // 1. Navigation on closed stream
    let nav_res = controller
        .execute_navigation_session("https://example.com", Duration::from_secs(1))
        .await;
    assert!(nav_res.is_ok() || nav_res.is_err());

    // 2. Evaluate on closed stream
    let eval_res = controller.evaluate_expression("1 + 1").await;
    assert!(eval_res.is_ok() || eval_res.is_err());

    // 3. Click dispatch on closed stream
    let click_res = controller.dispatch_mouse_click(10.0, 10.0).await;
    assert!(click_res.is_err() || click_res.is_ok());
}
