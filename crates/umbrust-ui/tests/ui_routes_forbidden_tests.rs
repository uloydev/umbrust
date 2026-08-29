use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

use umbrust_ui::auth::AuthManager;
use umbrust_ui::routes::{create_api_router, AppState};
use umbrust_ui::storage::{InMemoryStorage, UserRole};
use umbrust_ui::telemetry::TelemetryHub;

#[tokio::test]
async fn test_routes_forbidden_and_not_found_branches() {
    let storage = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("secret-key-12345"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage: storage.clone(),
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let app = create_api_router(state);

    let viewer_id = Uuid::new_v4();
    let viewer_token = auth_mgr
        .create_jwt(viewer_id, "viewer@umbrust.io", UserRole::Viewer)
        .unwrap();

    // 1. POST /api/v1/inspect/dom with Viewer role -> Forbidden (403)
    let inspect_payload = json!({
        "url": "https://example.com"
    });
    let req = Request::builder()
        .uri("/api/v1/inspect/dom")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", viewer_token))
        .extension(auth_mgr.clone())
        .body(Body::from(serde_json::to_vec(&inspect_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 2. POST /api/v1/spiders/:id/start with Viewer role -> Forbidden (403)
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}/start", Uuid::new_v4()))
        .method("POST")
        .header("Authorization", format!("Bearer {}", viewer_token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 3. DELETE /api/v1/spiders/:id with Viewer role -> Forbidden (403)
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}", Uuid::new_v4()))
        .method("DELETE")
        .header("Authorization", format!("Bearer {}", viewer_token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 4. PUT /api/v1/users/:id/role with Viewer role -> Forbidden (403)
    let update_role_payload = json!({ "role": "admin" });
    let req = Request::builder()
        .uri(format!("/api/v1/users/{}/role", viewer_id))
        .method("PUT")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", viewer_token))
        .extension(auth_mgr.clone())
        .body(Body::from(
            serde_json::to_vec(&update_role_payload).unwrap(),
        ))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
