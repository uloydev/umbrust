use std::time::Duration;
use umbrust_browser::pool::{
    evaluate_worker_health, RecycleReason, WorkerHealthAction, WorkerLimits,
};

#[test]
fn test_pure_worker_health_branches() {
    let limits = WorkerLimits {
        max_requests: 10,
        max_rss_bytes: 1000,
        process_ttl: Duration::from_secs(10),
    };

    let start = std::time::Instant::now();
    let now = start + Duration::from_secs(1);

    // Max requests branch
    let act1 = evaluate_worker_health(10, start, now, Some(500), &limits);
    assert!(matches!(
        act1,
        WorkerHealthAction::Recycle(RecycleReason::MaxRequestsExceeded { .. })
    ));

    // TTL branch
    let expired_now = start + Duration::from_secs(15);
    let act2 = evaluate_worker_health(5, start, expired_now, Some(500), &limits);
    assert!(matches!(
        act2,
        WorkerHealthAction::Recycle(RecycleReason::TtlExpired { .. })
    ));

    // RSS branch
    let act3 = evaluate_worker_health(5, start, now, Some(2000), &limits);
    assert!(matches!(
        act3,
        WorkerHealthAction::Recycle(RecycleReason::RssCeilingExceeded { .. })
    ));

    // Process terminated (None RSS)
    let act4 = evaluate_worker_health(5, start, now, None, &limits);
    assert!(matches!(
        act4,
        WorkerHealthAction::Recycle(RecycleReason::ProcessTerminated)
    ));

    // Healthy
    let act5 = evaluate_worker_health(5, start, now, Some(500), &limits);
    assert!(matches!(act5, WorkerHealthAction::Healthy));
}
