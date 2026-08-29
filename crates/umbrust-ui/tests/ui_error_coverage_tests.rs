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
    assert!(cfg.validate().is_ok());

    let invalid_cfg = StudioConfig {
        jwt_secret: "short".to_string(),
        ..Default::default()
    };
    assert!(invalid_cfg.validate().is_err());

    std::env::set_var("UMBRUST_STUDIO_HOST", "0.0.0.0");
    std::env::set_var("UMBRUST_STUDIO_PORT", "9090");
    std::env::set_var("UMBRUST_STUDIO_DATABASE_URL", "sqlite::memory:");
    std::env::set_var("UMBRUST_STUDIO_REDIS_URL", "redis://127.0.0.1:6379");
    std::env::set_var(
        "UMBRUST_STUDIO_JWT_SECRET",
        "custom-long-secret-key-123456789",
    );
    std::env::set_var(
        "UMBRUST_STUDIO_CORS_ORIGINS",
        "http://app.example.com, http://admin.example.com",
    );

    let env_cfg = StudioConfig::from_env();
    assert_eq!(env_cfg.host, "0.0.0.0");
    assert_eq!(env_cfg.port, 9090);
    assert_eq!(env_cfg.database_url, Some("sqlite::memory:".to_string()));
    assert_eq!(
        env_cfg.redis_url,
        Some("redis://127.0.0.1:6379".to_string())
    );
    assert_eq!(env_cfg.cors_allowed_origins.len(), 2);

    assert!(UserRole::Admin.can_manage_users());
    assert!(!UserRole::Operator.can_manage_users());
    assert!(!UserRole::Viewer.can_manage_users());

    assert!(UserRole::Admin.can_execute_spiders());
    assert!(UserRole::Operator.can_execute_spiders());
    assert!(!UserRole::Viewer.can_execute_spiders());

    // Test SSRF Inspector validation branches
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://example.com", false)
            .is_ok()
    );
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("ftp://example.com", false)
            .is_err()
    );
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://127.0.0.1", false)
            .is_err()
    );
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://127.0.0.1", true).is_ok()
    );
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://localhost", false)
            .is_err()
    );
    assert!(umbrust_ui::inspector::DomInspector::validate_url_safety(
        "http://169.254.169.254",
        false
    )
    .is_err());
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://0.0.0.0", false).is_err()
    );
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://[::1]", false).is_err()
    );
    assert!(umbrust_ui::inspector::DomInspector::validate_url_safety("http://[::1]", true).is_ok());
    assert!(
        umbrust_ui::inspector::DomInspector::validate_url_safety("http://[::]", false).is_err()
    );
}
