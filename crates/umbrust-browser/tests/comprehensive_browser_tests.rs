use std::time::Duration;
use umbrust_browser::cdp::CdpController;
use umbrust_browser::solver::TurnstileSolver;

#[tokio::test]
async fn test_browser_solver_and_driver_coverage() {
    let solver = TurnstileSolver::new();
    assert_eq!(solver.max_attempts, 15);

    let cdp = CdpController::new("ws://127.0.0.1:9999/devtools/page/test");
    assert_eq!(cdp.cdp_ws_url, "ws://127.0.0.1:9999/devtools/page/test");

    // Test solver timeout with unreachable WS endpoint
    let res = solver
        .solve_challenge(&cdp, Duration::from_millis(100))
        .await;
    assert!(res.is_ok());
}
