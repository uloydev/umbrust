use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Extension;
use std::sync::Arc;
use tower::ServiceExt;
use umbrust_ui::auth::AuthManager;
use umbrust_ui::routes::{create_api_router, AppState};
use umbrust_ui::storage::{InMemoryStorage, StudioStorage, UserRole};
use umbrust_ui::telemetry::TelemetryHub;
use uuid::Uuid;

async fn setup_gui_backend() -> (axum::Router, Arc<AuthManager>, Arc<dyn StudioStorage>) {
    let storage: Arc<dyn StudioStorage> = Arc::new(InMemoryStorage::new());
    let auth_mgr = Arc::new(AuthManager::new("test_secret_for_gui_integration_32chars"));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage: storage.clone(),
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let router = create_api_router(state).layer(Extension(auth_mgr.clone()));
    (router, auth_mgr, storage)
}

/// SIT-GUI-01: Navigation & Views Health Check
#[tokio::test]
async fn test_sit_gui_01_navigation_endpoints() {
    let (app, auth_mgr, _) = setup_gui_backend().await;
    let token = auth_mgr
        .create_jwt(Uuid::new_v4(), "admin@umbrust.io", UserRole::Admin)
        .unwrap();

    let endpoints = [
        "/api/v1/cluster/overview",
        "/api/v1/spiders",
        "/api/v1/users",
    ];

    for ep in endpoints {
        let req = Request::builder()
            .uri(ep)
            .method("GET")
            .header("authorization", format!("Bearer {}", token))
            .body(Body::empty())
            .unwrap();

        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }
}

/// SIT-GUI-02: Studio Flow Save & AST Sync
#[tokio::test]
async fn test_sit_gui_02_studio_flow_sync() {
    let (app, auth_mgr, _) = setup_gui_backend().await;
    let token = auth_mgr
        .create_jwt(Uuid::new_v4(), "operator@umbrust.io", UserRole::Operator)
        .unwrap();

    let yaml_payload = serde_json::json!({
        "name": "E-Commerce Pipeline",
        "config_yaml": "version: 1\nspider_name: shopify\nconcurrency: 16"
    });

    let req = Request::builder()
        .uri("/api/v1/spiders")
        .method("POST")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", token))
        .body(Body::from(serde_json::to_vec(&yaml_payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

/// SIT-GUI-03: DOM Inspector URL Safety Validation
#[test]
fn test_sit_gui_03_inspector_safety_check() {
    use umbrust_ui::inspector::DomInspector;
    let safe_res = DomInspector::validate_url_safety("https://quotes.toscrape.com", false);
    assert!(safe_res.is_ok());

    let localhost_res = DomInspector::validate_url_safety("http://127.0.0.1:8080/admin", false);
    assert!(localhost_res.is_err());
}

/// SIT-GUI-04: User Management Role Transition
#[tokio::test]
async fn test_sit_gui_04_user_role_transition() {
    let (app, auth_mgr, storage) = setup_gui_backend().await;
    let admin_token = auth_mgr
        .create_jwt(Uuid::new_v4(), "admin@umbrust.io", UserRole::Admin)
        .unwrap();

    let target_user = storage
        .create_user("operator@umbrust.io", "password_hash", UserRole::Operator)
        .await
        .unwrap();

    let update_payload = serde_json::json!({
        "role": "admin"
    });

    let req = Request::builder()
        .uri(format!("/api/v1/users/{}/role", target_user.id))
        .method("PUT")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", admin_token))
        .body(Body::from(serde_json::to_vec(&update_payload).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}
