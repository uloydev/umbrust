use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

use umbrust_ui::auth::AuthManager;
use umbrust_ui::inspector::InspectDomRequest;
use umbrust_ui::routes::{create_api_router, AppState};
use umbrust_ui::storage::{InMemoryStorage, StudioStorage, UserRole};
use umbrust_ui::telemetry::TelemetryHub;

#[tokio::test]
async fn test_routes_full_coverage() {
    let storage = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("test-secret-key-123456789"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage: storage.clone(),
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let app = create_api_router(state);

    // 1. Register Admin (will be assigned Viewer by default on public register)
    let reg_payload = json!({
        "email": "owner@umbrust.io",
        "password": "adminpassword"
    });
    let req = Request::builder()
        .uri("/api/v1/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&reg_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Promote to Admin directly via storage for testing admin routes
    let registered_user = storage
        .get_user_by_email("owner@umbrust.io")
        .await
        .unwrap()
        .unwrap();
    storage
        .update_user_role(registered_user.id, UserRole::Admin)
        .await
        .unwrap();

    // 1b. Duplicate Registration -> 400 Bad Request
    let req = Request::builder()
        .uri("/api/v1/auth/register")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&reg_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 2. Login valid
    let login_payload = json!({
        "email": "owner@umbrust.io",
        "password": "adminpassword"
    });
    let req = Request::builder()
        .uri("/api/v1/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&login_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 2b. Login wrong password -> 401
    let wrong_pass_payload = json!({
        "email": "owner@umbrust.io",
        "password": "wrongpassword"
    });
    let req = Request::builder()
        .uri("/api/v1/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&wrong_pass_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // 2c. Login unknown user -> 401
    let unknown_user_payload = json!({
        "email": "unknown@umbrust.io",
        "password": "somepassword"
    });
    let req = Request::builder()
        .uri("/api/v1/auth/login")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&unknown_user_payload).unwrap(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let _ = body_bytes;

    let admin_user = storage
        .get_user_by_email("owner@umbrust.io")
        .await
        .unwrap()
        .unwrap();
    let token = auth_mgr
        .create_jwt(admin_user.id, &admin_user.email, UserRole::Admin)
        .unwrap();

    // 3. GET /api/v1/auth/me
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 4. Create Spider
    let spider_payload = json!({
        "name": "Full Coverage Spider",
        "config_yaml": "start_urls: [https://quotes.toscrape.com]"
    });
    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::from(serde_json::to_vec(&spider_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let spider: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let spider_id = spider["id"].as_str().unwrap();

    // 5. GET /api/v1/spiders/:id
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}", spider_id))
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 5b. GET /api/v1/spiders/:id for non-existent id -> 404
    let fake_id = Uuid::new_v4();
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}", fake_id))
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // 6. POST /api/v1/spiders/:id/start
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}/start", spider_id))
        .method("POST")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 6b. POST /api/v1/spiders/:id/start for fake id -> 404
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}/start", fake_id))
        .method("POST")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // 7. GET /api/v1/spiders/:id/runs
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}/runs", spider_id))
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 8. User Management (Admin)
    let req = Request::builder()
        .uri("/api/v1/users")
        .method("GET")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let update_role_payload = json!({ "role": "operator" });
    let req = Request::builder()
        .uri(format!("/api/v1/users/{}/role", admin_user.id))
        .method("PUT")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::from(
            serde_json::to_vec(&update_role_payload).unwrap(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 8b. Update role on non-existent user -> 404
    let req = Request::builder()
        .uri(format!("/api/v1/users/{}/role", fake_id))
        .method("PUT")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::from(
            serde_json::to_vec(&update_role_payload).unwrap(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // 9. DELETE /api/v1/spiders/:id
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}", spider_id))
        .method("DELETE")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 9b. DELETE /api/v1/spiders/:id non-existent -> 404
    let req = Request::builder()
        .uri(format!("/api/v1/spiders/{}", fake_id))
        .method("DELETE")
        .header("Authorization", format!("Bearer {}", token))
        .extension(auth_mgr.clone())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_inspector_profiles() {
    let safari_req = InspectDomRequest {
        url: "https://example.com".into(),
        profile: Some("safari".into()),
    };
    assert_eq!(safari_req.profile.unwrap(), "safari");

    let chrome_req = InspectDomRequest {
        url: "https://example.com".into(),
        profile: None,
    };
    assert!(chrome_req.profile.is_none());
}
