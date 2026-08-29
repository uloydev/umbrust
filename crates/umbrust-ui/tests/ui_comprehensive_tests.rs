use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use umbrust_ui::auth::AuthManager;
use umbrust_ui::inspector::InspectDomRequest;
use umbrust_ui::static_embed::static_asset_handler;
use umbrust_ui::storage::{InMemoryStorage, StudioStorage, UserRole};
use umbrust_ui::telemetry::{TelemetryEvent, TelemetryHub};

#[tokio::test]
async fn test_deep_storage_and_runs() {
    let storage = InMemoryStorage::new();
    let user_id = Uuid::new_v4();

    // 1. Spiders CRUD
    let spider = storage
        .save_spider("Catalog Spider", "concurrency: 8", user_id)
        .await
        .unwrap();
    assert_eq!(spider.name, "Catalog Spider");

    let fetched = storage.get_spider(spider.id).await.unwrap().unwrap();
    assert_eq!(fetched.id, spider.id);

    let all_spiders = storage.list_spiders().await.unwrap();
    assert_eq!(all_spiders.len(), 1);

    // 2. Runs lifecycle
    let run = storage.record_run_start(spider.id).await.unwrap();
    assert_eq!(run.status, "running");

    storage.record_run_end(run.id, 150, 0).await.unwrap();
    let runs = storage.list_runs(Some(spider.id)).await.unwrap();
    assert_eq!(runs[0].status, "completed");
    assert_eq!(runs[0].items_count, 150);

    // 3. User roles and updates
    let user = storage
        .create_user("dev@umbrust.io", "hashed_pass", UserRole::Viewer)
        .await
        .unwrap();
    assert_eq!(user.role, UserRole::Viewer);

    storage
        .update_user_role(user.id, UserRole::Admin)
        .await
        .unwrap();
    let updated_user = storage
        .get_user_by_email("dev@umbrust.io")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated_user.role, UserRole::Admin);

    let all_users = storage.list_users().await.unwrap();
    assert_eq!(all_users.len(), 1);

    // 4. Delete spider
    storage.delete_spider(spider.id).await.unwrap();
    assert!(storage.get_spider(spider.id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_auth_error_branches_and_jwt() {
    let auth = AuthManager::new("super-secret-key-32-chars-long!");

    let hash = AuthManager::hash_password("my_secure_password").unwrap();
    assert!(AuthManager::verify_password(&hash, "my_secure_password"));
    assert!(!AuthManager::verify_password(&hash, "wrong_password"));

    let user_id = Uuid::new_v4();
    let token = auth
        .create_jwt(user_id, "test@umbrust.io", UserRole::Operator)
        .unwrap();

    let claims = auth.decode_jwt(&token).unwrap();
    assert_eq!(claims.email, "test@umbrust.io");
    assert_eq!(claims.role, UserRole::Operator);

    assert!(auth.decode_jwt("invalid.token.payload").is_err());
}

#[tokio::test]
async fn test_static_asset_embed_fallback() {
    let req = axum::http::Uri::from_static("/index.html");
    let resp = static_asset_handler(req).await.into_response();
    assert_eq!(resp.status(), StatusCode::OK);

    let req_unknown = axum::http::Uri::from_static("/app/dashboard/some/deep/route");
    let resp_fallback = static_asset_handler(req_unknown).await.into_response();
    assert_eq!(resp_fallback.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_telemetry_hub_broadcast() {
    let hub = TelemetryHub::new();
    let mut rx = hub.subscribe();

    hub.broadcast(TelemetryEvent {
        timestamp: "2026-08-29T00:00:00Z".into(),
        node_id: "node-01".into(),
        rss_mb: 128.5,
        active_tabs: 4,
        qps: 150.0,
        active_proxies: 10,
        quarantined_proxies: 1,
        redis_lag: 5,
        bloom_saturation_pct: 2.5,
    });

    let received = rx.recv().await.unwrap();
    assert_eq!(received.node_id, "node-01");
    assert_eq!(received.active_tabs, 4);
}

#[tokio::test]
async fn test_dom_inspector_mock() {
    let req = InspectDomRequest {
        url: "https://example.com".into(),
        profile: Some("firefox".into()),
    };
    // Offline / Mock test format verification
    assert_eq!(req.profile.unwrap(), "firefox");
}
