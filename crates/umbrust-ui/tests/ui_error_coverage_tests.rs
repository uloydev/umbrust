use umbrust_ui::config::StudioConfig;
use umbrust_ui::error::StudioError;
use umbrust_ui::storage::UserRole;

#[tokio::test]
async fn test_error_into_response_and_coverage() {
    let e1 = StudioError::Auth("bad auth".into());
    let e2 = StudioError::Forbidden("no perms".into());
    let e3 = StudioError::NotFound("missing".into());
    let e4 = StudioError::BadRequest("bad input".into());
    let e5 = StudioError::Database("db fail".into());
    let e6 = StudioError::Internal("crash".into());

    assert_eq!(e1.to_string(), "Authentication error: bad auth");
    assert_eq!(e2.to_string(), "Forbidden: no perms");
    assert_eq!(e3.to_string(), "Not found: missing");
    assert_eq!(e4.to_string(), "Bad request: bad input");
    assert_eq!(e5.to_string(), "Database error: db fail");
    assert_eq!(e6.to_string(), "Internal server error: crash");

    use axum::response::IntoResponse;
    assert_eq!(
        e1.into_response().status(),
        axum::http::StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        e2.into_response().status(),
        axum::http::StatusCode::FORBIDDEN
    );
    assert_eq!(
        e3.into_response().status(),
        axum::http::StatusCode::NOT_FOUND
    );
    assert_eq!(
        e4.into_response().status(),
        axum::http::StatusCode::BAD_REQUEST
    );
    assert_eq!(
        e5.into_response().status(),
        axum::http::StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(
        e6.into_response().status(),
        axum::http::StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[tokio::test]
async fn test_config_and_roles() {
    let cfg = StudioConfig::default();
    assert_eq!(cfg.port, 8080);
    assert_eq!(cfg.host, "127.0.0.1");

    assert!(UserRole::Admin.can_manage_users());
    assert!(!UserRole::Operator.can_manage_users());
    assert!(!UserRole::Viewer.can_manage_users());

    assert!(UserRole::Admin.can_execute_spiders());
    assert!(UserRole::Operator.can_execute_spiders());
    assert!(!UserRole::Viewer.can_execute_spiders());
}
