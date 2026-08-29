use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

use umbrust_ui::auth::AuthManager;
use umbrust_ui::routes::{create_api_router, AppState};
use umbrust_ui::storage::{InMemoryStorage, StudioStorage, UserRole};
use umbrust_ui::telemetry::TelemetryHub;

#[tokio::test]
async fn test_auth_and_rbac_permissions() {
    let storage = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("test-secret-key-123456789"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage: storage.clone(),
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let app = create_api_router(state);

    // 1. Register Admin and Viewer
    let admin = storage
        .create_user(
            "admin@umbrust.io",
            &AuthManager::hash_password("admin123").unwrap(),
            UserRole::Admin,
        )
        .await
        .unwrap();

    let viewer = storage
        .create_user(
            "viewer@umbrust.io",
            &AuthManager::hash_password("viewer123").unwrap(),
            UserRole::Viewer,
        )
        .await
        .unwrap();

    let admin_jwt = auth_mgr
        .create_jwt(admin.id, &admin.email, UserRole::Admin)
        .unwrap();
    let viewer_jwt = auth_mgr
        .create_jwt(viewer.id, &viewer.email, UserRole::Viewer)
        .unwrap();

    // 2. Viewer attempts to create a spider -> MUST BE FORBIDDEN (403)
    let spider_payload = json!({
        "name": "E-Commerce Scraper",
        "config_yaml": "concurrency: 4\nstart_urls: [https://store.example.com]"
    });

    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", viewer_jwt))
        .extension(auth_mgr.clone())
        .body(Body::from(serde_json::to_vec(&spider_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 3. Admin creates a spider -> SUCCESS (200)
    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", admin_jwt))
        .extension(auth_mgr.clone())
        .body(Body::from(serde_json::to_vec(&spider_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 4. Viewer lists spiders -> SUCCESS (200)
    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("GET")
        .header("Authorization", format!("Bearer {}", viewer_jwt))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_telemetry_and_cluster_routes() {
    let storage = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("test-secret-key-123456789"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage,
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let app = create_api_router(state);

    let token = auth_mgr
        .create_jwt(Uuid::new_v4(), "user@umbrust.io", UserRole::Viewer)
        .unwrap();

    let req = Request::builder()
        .uri("/api/v1/cluster/overview")
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr)
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
