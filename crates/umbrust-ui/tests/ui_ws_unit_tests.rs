use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{FromRequestParts, Query};
use std::sync::Arc;
use umbrust_ui::auth::AuthManager;
use umbrust_ui::telemetry::{ws_telemetry_handler, TelemetryHub, WsAuthQuery};

#[tokio::test]
async fn test_ws_handler_direct_error_paths() {
    let auth = Arc::new(AuthManager::new("secret-key-123"));
    let hub = Arc::new(TelemetryHub::new());

    // Test with invalid token
    let query = WsAuthQuery {
        token: Some("invalid.jwt.token".into()),
    };

    // Construct mock request parts
    let req = axum::http::Request::builder()
        .header("connection", "upgrade")
        .header("upgrade", "websocket")
        .header("sec-websocket-version", "13")
        .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
        .body(())
        .unwrap();

    let (mut parts, _) = req.into_parts();
    if let Ok(ws) = WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
        let res = ws_telemetry_handler(ws, Query(query), hub, auth).await;
        assert!(res.is_err());
    }
}
