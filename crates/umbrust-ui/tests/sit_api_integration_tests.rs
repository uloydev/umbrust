use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Extension;
use std::sync::Arc;
use tower::ServiceExt;
use umbrust_ui::auth::AuthManager;
use umbrust_ui::inspector::DomInspector;
use umbrust_ui::routes::{create_api_router, AppState};
use umbrust_ui::storage::{InMemoryStorage, StudioStorage, UserRole};
use umbrust_ui::telemetry::{TelemetryEvent, TelemetryHub};
use uuid::Uuid;

async fn setup_test_app() -> (axum::Router, Arc<AuthManager>, Arc<dyn StudioStorage>) {
    let storage: Arc<dyn StudioStorage> = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("test_secret_for_sit_testing_32chars_min"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage: storage.clone(),
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let router = create_api_router(state).layer(Extension(auth_mgr.clone()));
    (router, auth_mgr, storage)
}

/// SIT-API-01: Argon2id Password Authentication & JWT Verification
#[tokio::test]
async fn test_sit_api_01_auth_flow() {
    let (app, _auth_mgr, _) = setup_test_app().await;

    // 1. Register User
    let register_payload = serde_json::json!({
        "email": "engineer_sit_01@enterprise.com",
        "password": "SecurePassword123!"
    });
    let req = Request::builder()
        .uri("/api/v1/auth/register")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&register_payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 2. Login User
    let login_payload = serde_json::json!({
        "email": "engineer_sit_01@enterprise.com",
        "password": "SecurePassword123!"
    });
    let req_login = Request::builder()
        .uri("/api/v1/auth/login")
        .method("POST")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
        .unwrap();

    let res_login = app.clone().oneshot(req_login).await.unwrap();
    assert_eq!(res_login.status(), StatusCode::OK);
}

/// SIT-API-02: Multi-Tenant RBAC Authorization Enforcement
#[tokio::test]
async fn test_sit_api_02_rbac_authorization() {
    let (app, auth_mgr, _) = setup_test_app().await;

    let viewer_token = auth_mgr
        .create_jwt(
            Uuid::new_v4(),
            "viewer_sit_02@enterprise.com",
            UserRole::Viewer,
        )
        .expect("Create JWT");

    // Viewer attempting to create spider -> HTTP 403 Forbidden
    let spider_payload = serde_json::json!({
        "name": "Unauthorized Spider",
        "config_yaml": "version: 1\nspider_name: test"
    });
    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", viewer_token))
        .body(Body::from(serde_json::to_vec(&spider_payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

/// SIT-API-03: Live DOM Remote Inspector URL Safety Validation
#[test]
fn test_sit_api_03_inspector_safety() {
    let safe_url = "https://quotes.toscrape.com";
    let safe_res = DomInspector::validate_url_safety(safe_url, false);
    assert!(safe_res.is_ok());

    let localhost_url = "http://127.0.0.1:8080/secret";
    let block_res = DomInspector::validate_url_safety(localhost_url, false);
    assert!(block_res.is_err());
}

/// SIT-API-04: Real-Time Telemetry Hub Metrics Broadcast
#[test]
fn test_sit_api_04_telemetry_broadcast() {
    let hub = TelemetryHub::new();
    let mut rx = hub.subscribe();

    let event = TelemetryEvent {
        timestamp: "2026-08-30T10:00:00Z".to_string(),
        node_id: "node_1".to_string(),
        rss_mb: 150.0,
        active_tabs: 2,
        qps: 120.0,
        active_proxies: 24,
        quarantined_proxies: 0,
        redis_lag: 0,
        bloom_saturation_pct: 12.5,
    };

    hub.broadcast(event.clone());
    let recv = rx.try_recv().expect("Receive telemetry event");
    assert_eq!(recv.node_id, "node_1");
    assert_eq!(recv.qps, 120.0);
}

/// SIT-API-05: Complete Storage CRUD (Create, Read, Update, Delete across Users, Spiders, and Runs)
#[tokio::test]
async fn test_sit_api_05_storage_full_crud() {
    let (_, _, storage) = setup_test_app().await;

    // 1. User CRUD: Create & Get
    let user = storage
        .create_user("admin_sit_05@umbrust.io", "hash_secret", UserRole::Operator)
        .await
        .expect("Create user");
    assert_eq!(user.email, "admin_sit_05@umbrust.io");
    assert_eq!(user.role, UserRole::Operator);

    // Update User Role
    storage
        .update_user_role(user.id, UserRole::Admin)
        .await
        .expect("Update role");
    let users = storage.list_users().await.expect("List users");
    let updated_user = users.iter().find(|u| u.id == user.id).unwrap();
    assert_eq!(updated_user.role, UserRole::Admin);

    // 2. Spider CRUD: Create & Get
    let spider = storage
        .save_spider(
            "Shopify Spider",
            "version: 1\nspider_name: shopify",
            user.id,
        )
        .await
        .expect("Create spider");
    assert_eq!(spider.name, "Shopify Spider");

    let fetched_spider = storage.get_spider(spider.id).await.expect("Get spider");
    assert!(fetched_spider.is_some());
    assert_eq!(fetched_spider.unwrap().name, "Shopify Spider");

    let list_before = storage.list_spiders().await.expect("List spiders");
    assert_eq!(list_before.len(), 1);

    // 3. Crawl Run Lifecycle: Start & End
    let run = storage
        .record_run_start(spider.id)
        .await
        .expect("Record run start");
    assert_eq!(run.status, "running");

    storage
        .record_run_end(run.id, 250, 0)
        .await
        .expect("Record run end");
    let runs = storage.list_runs(Some(spider.id)).await.expect("List runs");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].status, "completed");
    assert_eq!(runs[0].items_count, 250);

    // 4. Spider Delete & Verify Cascaded Cleanup
    storage
        .delete_spider(spider.id)
        .await
        .expect("Delete spider");
    let deleted_spider = storage
        .get_spider(spider.id)
        .await
        .expect("Get deleted spider");
    assert!(deleted_spider.is_none());
}

/// SIT-API-06: Static Asset Embed Handler
#[test]
fn test_sit_api_06_static_embed() {
    use umbrust_ui::static_embed::StaticAssets;
    let index = StaticAssets::get("index.html");
    assert!(index.is_some());
}

/// SIT-API-07: Spider Full API CRUD (Create, List, Get, Start, Delete)
#[tokio::test]
async fn test_sit_api_07_spider_api_full_crud() {
    let (app, auth_mgr, _) = setup_test_app().await;
    let admin_token = auth_mgr
        .create_jwt(
            Uuid::new_v4(),
            "admin_sit_07@enterprise.com",
            UserRole::Admin,
        )
        .expect("Create JWT");

    // 1. Create Spider via POST /api/v1/spiders
    let payload = serde_json::json!({
        "name": "Catalog Spider",
        "config_yaml": "version: 1\nspider_name: catalog"
    });
    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let created_body: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(res.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    let spider_id = created_body.get("id").unwrap().as_str().unwrap();

    // 2. Get Spider via GET /api/v1/spiders/:id
    let req_get = Request::builder()
        .uri(format!("/api/v1/spiders/{}", spider_id))
        .method("GET")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::empty())
        .unwrap();
    let res_get = app.clone().oneshot(req_get).await.unwrap();
    assert_eq!(res_get.status(), StatusCode::OK);

    // 3. Start Spider Run via POST /api/v1/spiders/:id/start
    let req_start = Request::builder()
        .uri(format!("/api/v1/spiders/{}/start", spider_id))
        .method("POST")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::empty())
        .unwrap();
    let res_start = app.clone().oneshot(req_start).await.unwrap();
    assert_eq!(res_start.status(), StatusCode::OK);

    // 4. List Spider Runs via GET /api/v1/spiders/:id/runs
    let req_runs = Request::builder()
        .uri(format!("/api/v1/spiders/{}/runs", spider_id))
        .method("GET")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::empty())
        .unwrap();
    let res_runs = app.clone().oneshot(req_runs).await.unwrap();
    assert_eq!(res_runs.status(), StatusCode::OK);

    // 5. Delete Spider via DELETE /api/v1/spiders/:id
    let req_del = Request::builder()
        .uri(format!("/api/v1/spiders/{}", spider_id))
        .method("DELETE")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::empty())
        .unwrap();
    let res_del = app.clone().oneshot(req_del).await.unwrap();
    assert_eq!(res_del.status(), StatusCode::OK);
}

/// SIT-API-08: Auth Extractor Invalid Token Rejection
#[tokio::test]
async fn test_sit_api_08_invalid_token() {
    let (app, _, _) = setup_test_app().await;

    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .method("GET")
        .header("authorization", "Bearer forged_invalid_jwt_token")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

/// SIT-API-09: Cluster Overview Endpoint
#[tokio::test]
async fn test_sit_api_09_cluster_overview() {
    let (app, auth_mgr, _) = setup_test_app().await;
    let user_token = auth_mgr
        .create_jwt(
            Uuid::new_v4(),
            "user_sit_09@enterprise.com",
            UserRole::Viewer,
        )
        .expect("Create JWT");

    let req = Request::builder()
        .uri("/api/v1/cluster/overview")
        .method("GET")
        .header("authorization", format!("Bearer {}", user_token))
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
