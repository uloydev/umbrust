use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::auth::{AuthManager, AuthUser};
use crate::error::StudioError;
use crate::inspector::{DomInspector, InspectDomRequest, InspectDomResponse};
use crate::storage::{SpiderRecord, StudioStorage, UserRecord, UserRole};
use crate::telemetry::{ws_telemetry_handler, TelemetryHub};

#[derive(Clone)]
pub struct AppState {
    pub storage: Arc<dyn StudioStorage>,
    pub auth_mgr: Arc<AuthManager>,
    pub telemetry_hub: Arc<TelemetryHub>,
}

pub fn create_api_router(state: AppState) -> Router {
    Router::new()
        // Auth endpoints
        .route("/api/v1/auth/login", post(login_handler))
        .route("/api/v1/auth/register", post(register_handler))
        .route("/api/v1/auth/me", get(me_handler))
        // Spiders endpoints
        .route(
            "/api/v1/spiders",
            get(list_spiders_handler).post(create_spider_handler),
        )
        .route(
            "/api/v1/spiders/:id",
            get(get_spider_handler).delete(delete_spider_handler),
        )
        .route("/api/v1/spiders/:id/start", post(start_spider_handler))
        .route("/api/v1/spiders/:id/runs", get(list_spider_runs_handler))
        // Live DOM Inspector
        .route("/api/v1/inspect/dom", post(inspect_dom_handler))
        // Cluster & Telemetry
        .route("/api/v1/cluster/overview", get(cluster_overview_handler))
        .route(
            "/ws/telemetry",
            get({
                let hub = state.telemetry_hub.clone();
                let auth = state.auth_mgr.clone();
                move |ws, query| ws_telemetry_handler(ws, query, hub, auth)
            }),
        )
        // User management (Admin)
        .route("/api/v1/users", get(list_users_handler))
        .route("/api/v1/users/:id/role", put(update_user_role_handler))
        .with_state(state)
}

// ---------------- Handlers ----------------

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserRecord,
}

async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<AuthResponse>, StudioError> {
    let user = state
        .storage
        .get_user_by_email(&payload.email)
        .await?
        .ok_or_else(|| StudioError::Auth("Invalid credentials".into()))?;

    if !AuthManager::verify_password(&user.password_hash, &payload.password) {
        return Err(StudioError::Auth("Invalid credentials".into()));
    }

    let token = state.auth_mgr.create_jwt(user.id, &user.email, user.role)?;
    Ok(Json(AuthResponse { token, user }))
}

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub email: String,
    pub password: String,
}

async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<AuthResponse>, StudioError> {
    let hash = AuthManager::hash_password(&payload.password)?;
    let role = UserRole::Viewer;

    let user = state
        .storage
        .create_user(&payload.email, &hash, role)
        .await?;
    let token = state.auth_mgr.create_jwt(user.id, &user.email, user.role)?;
    Ok(Json(AuthResponse { token, user }))
}

#[derive(Serialize)]
pub struct UserProfileResponse {
    pub id: Uuid,
    pub email: String,
    pub role: UserRole,
}

async fn me_handler(
    State(_state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UserProfileResponse>, StudioError> {
    Ok(Json(UserProfileResponse {
        id: auth.id,
        email: auth.email,
        role: auth.role,
    }))
}

async fn list_spiders_handler(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<Vec<SpiderRecord>>, StudioError> {
    let spiders = state.storage.list_spiders().await?;
    Ok(Json(spiders))
}

#[derive(Deserialize)]
pub struct CreateSpiderPayload {
    pub name: String,
    pub config_yaml: String,
}

async fn create_spider_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateSpiderPayload>,
) -> Result<Json<SpiderRecord>, StudioError> {
    if !auth.role.can_write_spiders() {
        return Err(StudioError::Forbidden(
            "Insufficient permissions to create spider".into(),
        ));
    }

    let spider = state
        .storage
        .save_spider(&payload.name, &payload.config_yaml, auth.id)
        .await?;
    Ok(Json(spider))
}

async fn get_spider_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _auth: AuthUser,
) -> Result<Json<SpiderRecord>, StudioError> {
    let spider = state
        .storage
        .get_spider(id)
        .await?
        .ok_or_else(|| StudioError::NotFound("Spider not found".into()))?;
    Ok(Json(spider))
}

async fn delete_spider_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
) -> Result<Json<serde_json::Value>, StudioError> {
    if !auth.role.can_write_spiders() {
        return Err(StudioError::Forbidden(
            "Insufficient permissions to delete spider".into(),
        ));
    }
    state.storage.delete_spider(id).await?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

async fn start_spider_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
) -> Result<Json<serde_json::Value>, StudioError> {
    if !auth.role.can_execute_spiders() {
        return Err(StudioError::Forbidden(
            "Insufficient permissions to start spider run".into(),
        ));
    }
    let spider = state
        .storage
        .get_spider(id)
        .await?
        .ok_or_else(|| StudioError::NotFound("Spider not found".into()))?;

    let run = state.storage.record_run_start(spider.id).await?;
    Ok(Json(serde_json::json!({
        "status": "started",
        "run_id": run.id,
        "spider_id": spider.id,
    })))
}

async fn list_spider_runs_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _auth: AuthUser,
) -> Result<Json<Vec<crate::storage::RunRecord>>, StudioError> {
    let runs = state.storage.list_runs(Some(id)).await?;
    Ok(Json(runs))
}

async fn inspect_dom_handler(
    State(_state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<InspectDomRequest>,
) -> Result<Json<InspectDomResponse>, StudioError> {
    if !auth.role.can_execute_spiders() {
        return Err(StudioError::Forbidden(
            "Insufficient permissions to inspect DOM".into(),
        ));
    }
    let res = DomInspector::inspect_url(&req).await?;
    Ok(Json(res))
}

async fn cluster_overview_handler(
    State(_state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<serde_json::Value>, StudioError> {
    Ok(Json(serde_json::json!({
        "cluster_name": "umbrust-prod-us-east4",
        "active_nodes": 4,
        "total_qps": 842.5,
        "redis_streams_lag": 12,
        "bloom_saturation_pct": 14.8,
        "healthy_proxies": 48,
        "quarantined_proxies": 2,
    })))
}

async fn list_users_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<UserRecord>>, StudioError> {
    if !auth.role.can_manage_users() {
        return Err(StudioError::Forbidden(
            "Admin privileges required to list users".into(),
        ));
    }
    let users = state.storage.list_users().await?;
    Ok(Json(users))
}

#[derive(Deserialize)]
pub struct UpdateRolePayload {
    pub role: UserRole,
}

async fn update_user_role_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
    Json(payload): Json<UpdateRolePayload>,
) -> Result<Json<serde_json::Value>, StudioError> {
    if !auth.role.can_manage_users() {
        return Err(StudioError::Forbidden(
            "Admin privileges required to update user roles".into(),
        ));
    }
    state.storage.update_user_role(id, payload.role).await?;
    Ok(Json(serde_json::json!({ "updated": true })))
}
