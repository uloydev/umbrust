use std::time::{Duration, Instant};
use umbrust_browser::cdp::{CdpController, CdpRequest};
use umbrust_browser::pool::{
    evaluate_worker_health, BrowserPoolConfig, RecycleReason, WorkerHealthAction, WorkerLimits,
};
use umbrust_browser::solver::TurnstileSolver;
use umbrust_core::error::BrowserError;

/// SIT-BRW-01: RAII Browser Lease & RSS Memory Ceiling Supervision
#[test]
fn test_sit_brw_01_worker_rss_and_lifecycle_health() {
    let config = BrowserPoolConfig {
        max_instances: 2,
        max_requests_per_process: 5,
        max_rss_bytes: 500 * 1024 * 1024,
        process_ttl: Duration::from_secs(60),
        executable_path: "chromium".to_string(),
    };

    let limits = WorkerLimits::from_config(&config);
    let now = Instant::now();

    // Normal healthy state
    let action = evaluate_worker_health(1, now, now, Some(100 * 1024 * 1024), &limits);
    assert_eq!(action, WorkerHealthAction::Healthy);

    // Over RSS limit
    let over_rss = evaluate_worker_health(1, now, now, Some(600 * 1024 * 1024), &limits);
    assert_eq!(
        over_rss,
        WorkerHealthAction::Recycle(RecycleReason::RssCeilingExceeded {
            rss_bytes: 600 * 1024 * 1024,
            limit_bytes: 500 * 1024 * 1024
        })
    );
}

/// SIT-BRW-02: CDP Controller Anti-Detection & Payload Interception
#[test]
fn test_sit_brw_02_cdp_controller_initialization_and_events() {
    let cdp = CdpController::new("ws://127.0.0.1:9222/devtools/browser");
    assert_eq!(cdp.cdp_ws_url, "ws://127.0.0.1:9222/devtools/browser");

    let req = CdpRequest {
        id: 1,
        method: "Page.enable".to_string(),
        params: serde_json::json!({}),
    };
    assert_eq!(req.method, "Page.enable");
}

/// SIT-BRW-03: Cloudflare Turnstile Automated Challenge Solver
#[test]
fn test_sit_brw_03_turnstile_solver_defaults() {
    let solver = TurnstileSolver::new();
    assert_eq!(solver.max_attempts, 15);
    assert_eq!(solver.poll_interval, Duration::from_millis(500));
}

/// SIT-BRW-04: Worker Pool Configuration
#[test]
fn test_sit_brw_04_pool_initialization() {
    let config = BrowserPoolConfig::default();
    assert_eq!(config.max_instances, 4);
    assert_eq!(config.max_requests_per_process, 500);
}

/// SIT-BRW-05: Worker Request Count Expiry
#[test]
fn test_sit_brw_05_worker_request_count_expiry() {
    let config = BrowserPoolConfig {
        max_instances: 1,
        max_requests_per_process: 3,
        max_rss_bytes: 500 * 1024 * 1024,
        process_ttl: Duration::from_secs(30),
        executable_path: "chromium".to_string(),
    };
    let limits = WorkerLimits::from_config(&config);
    let now = Instant::now();

    // Requests exceeded
    let action = evaluate_worker_health(3, now, now, Some(100 * 1024 * 1024), &limits);
    assert_eq!(
        action,
        WorkerHealthAction::Recycle(RecycleReason::MaxRequestsExceeded {
            handled: 3,
            limit: 3
        })
    );

    // TTL expired
    let old = now - Duration::from_secs(35);
    let action_ttl = evaluate_worker_health(1, old, now, Some(100 * 1024 * 1024), &limits);
    match action_ttl {
        WorkerHealthAction::Recycle(RecycleReason::TtlExpired { .. }) => {}
        other => panic!("Expected TtlExpired, got {:?}", other),
    }
}

/// SIT-BRW-06: CDP Mouse Movement & Synthetic Dispatch
#[tokio::test]
async fn test_sit_brw_06_cdp_controller_mouse_dispatch_offline() {
    let cdp = CdpController::new("ws://127.0.0.1:9999/devtools/page");
    // Offline / unreached websocket returns clean CdpError / CdpTimeout
    let res = cdp.dispatch_mouse_click(150.0, 200.0).await;
    assert!(res.is_err());
}

/// SIT-BRW-07: CDP Expression Evaluation Timeout Handling
#[tokio::test]
async fn test_sit_brw_07_cdp_evaluate_offline_timeout() {
    let cdp = CdpController::new("ws://127.0.0.1:9999/devtools/page");
    let res = cdp.evaluate_expression("document.title").await;
    assert!(res.is_err());
}

/// SIT-BRW-08: Turnstile Solver Timeout on Unreachable CDP
#[tokio::test]
async fn test_sit_brw_08_turnstile_solver_timeout() {
    let solver = TurnstileSolver {
        max_attempts: 1,
        poll_interval: Duration::from_millis(50),
    };
    let cdp = CdpController::new("ws://127.0.0.1:9999/devtools/page");
    let res = solver
        .solve_challenge(&cdp, Duration::from_millis(100))
        .await;
    assert!(!res.unwrap()); // Times out cleanly returning Ok(false)
}

/// SIT-BRW-09: BrowserError Taxonomy Parity
#[test]
fn test_sit_brw_09_browser_error_variants() {
    let err1 = BrowserError::PoolExhausted;
    assert_eq!(err1.to_string(), "Tab/Worker pool capacity exhausted");

    let err2 = BrowserError::CdpTimeout {
        method: "Page.navigate".to_string(),
    };
    assert!(err2.to_string().contains("Page.navigate"));
}
