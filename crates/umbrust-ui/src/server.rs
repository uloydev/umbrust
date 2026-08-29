use axum::Extension;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::auth::AuthManager;
use crate::config::StudioConfig;
use crate::error::StudioError;
use crate::routes::{create_api_router, AppState};
use crate::static_embed::static_asset_handler;
use crate::storage::{InMemoryStorage, SeaOrmStorage, StudioStorage};
use crate::telemetry::TelemetryHub;

pub async fn start_studio_server(
    config: StudioConfig,
    storage: Option<Arc<dyn StudioStorage>>,
) -> Result<(), StudioError> {
    config
        .validate()
        .map_err(|e| StudioError::Internal(format!("Configuration error: {}", e)))?;

    let storage: Arc<dyn StudioStorage> = match storage {
        Some(s) => s,
        None => {
            if let Some(db_url) = &config.database_url {
                tracing::info!("Connecting Umbrust Studio to SeaORM storage");
                Arc::new(SeaOrmStorage::connect(db_url).await?)
            } else {
                let mem = Arc::new(InMemoryStorage::new());
                let _ = mem.seed_defaults().await;
                mem
            }
        }
    };
    let auth_mgr = Arc::new(AuthManager::new(&config.jwt_secret));
    let telemetry_hub = Arc::new(TelemetryHub::new());

    let state = AppState {
        storage,
        auth_mgr: auth_mgr.clone(),
        telemetry_hub,
    };

    let mut cors = CorsLayer::new().allow_methods(Any).allow_headers(Any);

    if config.cors_allowed_origins.is_empty() {
        cors = cors.allow_origin(Any);
    } else {
        let mut origins = Vec::new();
        for o in &config.cors_allowed_origins {
            if let Ok(header_val) = o.parse() {
                origins.push(header_val);
            }
        }
        if !origins.is_empty() {
            cors = cors.allow_origin(origins);
        } else {
            cors = cors.allow_origin(Any);
        }
    }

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
