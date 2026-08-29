use axum::Extension;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::auth::AuthManager;
use crate::config::StudioConfig;
use crate::error::StudioError;
use crate::routes::{create_api_router, AppState};
use crate::static_embed::static_asset_handler;
use crate::storage::{InMemoryStorage, StudioStorage};
use crate::telemetry::TelemetryHub;

pub async fn start_studio_server(
    config: StudioConfig,
    storage: Option<Arc<dyn StudioStorage>>,
) -> Result<(), StudioError> {
    let storage = storage.unwrap_or_else(|| Arc::new(InMemoryStorage::new()));
    let auth_mgr = Arc::new(AuthManager::new(&config.jwt_secret));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage,
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_router = create_api_router(state);

    let app = api_router
        .fallback(static_asset_handler)
        .layer(Extension(auth_mgr))
        .layer(cors);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .map_err(|e| StudioError::Internal(format!("Invalid socket addr: {}", e)))?;

    tracing::info!("Umbrust Web Studio listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| StudioError::Internal(format!("TCP bind failed: {}", e)))?;

    axum::serve(listener, app)
        .await
        .map_err(|e| StudioError::Internal(format!("Server error: {}", e)))?;

    Ok(())
}
