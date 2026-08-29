use std::sync::Arc;
use umbrust_ui::telemetry::{TelemetryEvent, TelemetryHub};

#[tokio::test]
async fn test_telemetry_hub_coverage() {
    let hub = Arc::new(TelemetryHub::new());
    let mut rx1 = hub.subscribe();
    let mut rx2 = hub.subscribe();

    let event = TelemetryEvent {
        timestamp: "2026-08-29T12:00:00Z".into(),
        node_id: "worker-02".into(),
        rss_mb: 256.4,
        active_tabs: 8,
        qps: 540.2,
        active_proxies: 30,
        quarantined_proxies: 0,
        redis_lag: 0,
        bloom_saturation_pct: 5.1,
    };

    hub.broadcast(event.clone());

    let rec1 = rx1.recv().await.unwrap();
    let rec2 = rx2.recv().await.unwrap();

    assert_eq!(rec1.node_id, "worker-02");
    assert_eq!(rec2.node_id, "worker-02");
    assert_eq!(rec1.qps, 540.2);
}
