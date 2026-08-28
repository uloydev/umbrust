use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use umbrust_browser::cdp::CdpController;
use umbrust_browser::pool::{
    evaluate_worker_health, BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher,
    RecycleReason, WorkerHealthAction, WorkerLimits,
};
use umbrust_core::error::BrowserError;

struct MockLauncher {
    spawn_count: Arc<AtomicUsize>,
}

#[async_trait]
impl ProcessLauncher for MockLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, BrowserError> {
        self.spawn_count.fetch_add(1, Ordering::Relaxed);
        let user_data_dir = std::env::temp_dir().join(format!("umbrust-mock-worker-{}", id));
        let _ = std::fs::create_dir_all(&user_data_dir);
        Ok(LaunchedProcess {
            pid: 0, // Mock worker
            cdp_port: 9222 + (id as u16),
            user_data_dir,
            child: None,
        })
    }
}

#[test]
fn test_pure_health_evaluation_adr0002() {
    let limits = WorkerLimits {
        max_requests: 500,
        max_rss_bytes: 750 * 1024 * 1024,
        process_ttl: Duration::from_secs(3600),
    };

    let start = Instant::now();

    // 1. Healthy worker
    let res = evaluate_worker_health(
        10,
        start,
        start + Duration::from_secs(60),
        Some(100 * 1024 * 1024),
        &limits,
    );
    assert_eq!(res, WorkerHealthAction::Healthy);

    // 2. Request ceiling reached (500)
    let res = evaluate_worker_health(
        500,
        start,
        start + Duration::from_secs(60),
        Some(100 * 1024 * 1024),
        &limits,
    );
    assert_eq!(
        res,
        WorkerHealthAction::Recycle(RecycleReason::MaxRequestsExceeded {
            handled: 500,
            limit: 500,
        })
    );

    // 3. TTL expired (3601s)
    let res = evaluate_worker_health(
        10,
        start,
        start + Duration::from_secs(3601),
        Some(100 * 1024 * 1024),
        &limits,
    );
    match res {
        WorkerHealthAction::Recycle(RecycleReason::TtlExpired { elapsed, limit }) => {
            assert!(elapsed >= limit);
        }
        _ => panic!("Expected TtlExpired"),
    }

    // 4. RSS ceiling exceeded (>750MB)
    let res = evaluate_worker_health(
        10,
        start,
        start + Duration::from_secs(60),
        Some(800 * 1024 * 1024),
        &limits,
    );
    assert_eq!(
        res,
        WorkerHealthAction::Recycle(RecycleReason::RssCeilingExceeded {
            rss_bytes: 800 * 1024 * 1024,
            limit_bytes: 750 * 1024 * 1024,
        })
    );

    // 5. Process missing
    let res = evaluate_worker_health(10, start, start + Duration::from_secs(60), None, &limits);
    assert_eq!(
        res,
        WorkerHealthAction::Recycle(RecycleReason::ProcessTerminated)
    );
}

#[tokio::test]
async fn test_browser_pool_with_mock_launcher() {
    let spawn_count = Arc::new(AtomicUsize::new(0));
    let launcher = Arc::new(MockLauncher {
        spawn_count: spawn_count.clone(),
    });

    let config = BrowserPoolConfig {
        max_instances: 2,
        max_requests_per_process: 2, // recycle after 2 uses
        max_rss_bytes: 750 * 1024 * 1024,
        process_ttl: Duration::from_secs(60),
        executable_path: "mock".to_string(),
    };

    let pool = BrowserPool::with_launcher(config, launcher);

    // First acquire
    {
        let lease1 = pool.acquire().await.unwrap();
        assert_eq!(lease1.worker_id(), 1);
        assert_eq!(lease1.cdp_port(), 9223);
        assert_eq!(spawn_count.load(Ordering::Relaxed), 1);
    } // drop lease1 -> requests_handled = 1, recycled back to pool

    // Second acquire -> reuses existing worker
    {
        let lease2 = pool.acquire().await.unwrap();
        assert_eq!(lease2.worker_id(), 1);
        assert_eq!(spawn_count.load(Ordering::Relaxed), 1);
    } // drop lease2 -> requests_handled = 2 -> reaches max_requests -> worker discarded

    // Third acquire -> spawns worker 2
    {
        let lease3 = pool.acquire().await.unwrap();
        assert_eq!(lease3.worker_id(), 2);
        assert_eq!(spawn_count.load(Ordering::Relaxed), 2);
    }
}

#[tokio::test]
async fn test_cdp_controller_navigation_and_xhr_capture() {
    // 1. Start local mock CDP WebSocket server
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server_handle = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let ws_stream = accept_async(stream).await.unwrap();
        let (mut write, mut read) = ws_stream.split();

        // Read 5 initial commands (Page.enable, Network.enable, Page.addScriptToEvaluateOnNewDocument, Network.setBlockedURLs, Page.navigate)
        let mut msg_count = 0;
        while let Some(Ok(msg)) = read.next().await {
            if let Message::Text(_) = msg {
                msg_count += 1;
                if msg_count == 5 {
                    break;
                }
            }
        }

        // Send simulated background Network.responseReceived event for an API endpoint
        let network_event = serde_json::json!({
            "method": "Network.responseReceived",
            "params": {
                "response": {
                    "url": "https://example.com/api/v1/products.json",
                    "status": 200,
                    "mimeType": "application/json",
                    "headers": {
                        "content-type": "application/json",
                        "x-custom-api": "true"
                    }
                }
            }
        });
        write
            .send(Message::Text(network_event.to_string()))
            .await
            .unwrap();

        // Send Page.loadEventFired to complete navigation
        let load_event = serde_json::json!({
            "method": "Page.loadEventFired",
            "params": {
                "timestamp": 123456.78
            }
        });
        write
            .send(Message::Text(load_event.to_string()))
            .await
            .unwrap();
    });

    let ws_url = format!("ws://127.0.0.1:{}/devtools/browser", addr.port());
    let cdp = CdpController::new(ws_url);

    let res = cdp
        .execute_navigation_session("https://example.com", Duration::from_secs(5))
        .await;
    assert!(res.is_ok());

    let captured = cdp.captured_xhr.lock().await;
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].url, "https://example.com/api/v1/products.json");
    assert_eq!(captured[0].status, 200);
    assert_eq!(
        captured[0].headers.get("content-type").map(String::as_str),
        Some("application/json")
    );

    server_handle.await.unwrap();
}
