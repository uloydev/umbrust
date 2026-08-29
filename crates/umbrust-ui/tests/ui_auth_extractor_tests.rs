use axum::extract::FromRequestParts;
use axum::http::Request;
use std::sync::Arc;
use uuid::Uuid;

use umbrust_ui::auth::{AuthManager, AuthUser};
use umbrust_ui::storage::UserRole;

#[tokio::test]
async fn test_auth_user_extractor_branches() {
    let auth_mgr = Arc::new(AuthManager::new("secret-key-123"));
    let user_id = Uuid::new_v4();
    let token = auth_mgr
        .create_jwt(user_id, "extractor@umbrust.io", UserRole::Admin)
        .unwrap();

    // 1. Missing header
    let (mut parts, _) = Request::builder().body(()).unwrap().into_parts();
    parts.extensions.insert(auth_mgr.clone());
    let res = AuthUser::from_request_parts(&mut parts, &()).await;
    assert!(res.is_err());

    // 2. Invalid prefix
    let (mut parts, _) = Request::builder()
        .header("Authorization", format!("Basic {}", token))
        .body(())
        .unwrap()
        .into_parts();
    parts.extensions.insert(auth_mgr.clone());
    let res = AuthUser::from_request_parts(&mut parts, &()).await;
    assert!(res.is_err());

    // 3. Valid Bearer
    let (mut parts, _) = Request::builder()
        .header("Authorization", format!("Bearer {}", token))
        .body(())
        .unwrap()
        .into_parts();
    parts.extensions.insert(auth_mgr.clone());
    let res = AuthUser::from_request_parts(&mut parts, &()).await;
    assert!(res.is_ok());
    let auth_user = res.unwrap();
    assert_eq!(auth_user.id, user_id);
    assert_eq!(auth_user.email, "extractor@umbrust.io");
}
