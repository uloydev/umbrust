use std::time::Duration;
use umbrust_spider::proxy::ProxyPool;
use umbrust_spider::throttle::AutoThrottleEngine;

#[tokio::test]
async fn test_spider_edge_cases_coverage() {
    // ProxyPool quarantine and transition
    let pool = ProxyPool::new(
        vec!["http://1.1.1.1:8080".to_string()],
        Duration::from_secs(60),
    );
    assert!(pool.acquire_healthy_proxy().is_some());
    // Trigger quarantine threshold (3 failures)
    pool.record_proxy_failure("http://1.1.1.1:8080");
    pool.record_proxy_failure("http://1.1.1.1:8080");
    pool.record_proxy_failure("http://1.1.1.1:8080");
    // After 3 failures, proxy is quarantined
    assert_eq!(pool.acquire_healthy_proxy(), None);

    // AutoThrottle backoff
    let throttle = AutoThrottleEngine::new(
        Duration::from_millis(250),
        Duration::from_millis(50),
        Duration::from_secs(5),
    );
    throttle.acquire_slot("example.com").await;
    throttle.record_response("example.com", Duration::from_millis(100), 429);
    assert!(throttle.get_domain_ema("example.com").is_some());
}
