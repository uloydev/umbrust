use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::Query;
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::auth::AuthManager;
use crate::error::StudioError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryEvent {
    pub timestamp: String,
    pub node_id: String,
    pub rss_mb: f64,
    pub active_tabs: usize,
    pub qps: f64,
    pub active_proxies: usize,
    pub quarantined_proxies: usize,
    pub redis_lag: usize,
    pub bloom_saturation_pct: f64,
}

#[derive(Deserialize)]
pub struct WsAuthQuery {
    pub token: Option<String>,
}

#[derive(Clone)]
pub struct TelemetryHub {
    tx: broadcast::Sender<TelemetryEvent>,
}

impl Default for TelemetryHub {
    fn default() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }
}

impl TelemetryHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn broadcast(&self, event: TelemetryEvent) {
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TelemetryEvent> {
        self.tx.subscribe()
    }
}

pub async fn ws_telemetry_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<WsAuthQuery>,
    hub: Arc<TelemetryHub>,
    auth_mgr: Arc<AuthManager>,
) -> Result<impl IntoResponse, StudioError> {
    if let Some(token) = query.token {
        auth_mgr.decode_jwt(&token)?;
    }
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, hub)))
}

async fn handle_socket(socket: WebSocket, hub: Arc<TelemetryHub>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = hub.subscribe();

    // Task to forward broadcast events to websocket client
    let mut send_task = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if let Ok(msg_json) = serde_json::to_string(&event) {
                        if sender.send(Message::Text(msg_json)).await.is_err() {
                            break;
                        }
                    }
                }
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    tracing::warn!(
                        "WebSocket telemetry stream lagged by {} frames, skipping...",
                        missed
                    );
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => {
                    break;
                }
            }
        }
    });

    // Task to receive client pings
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Close(_) = msg {
                break;
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };
}
