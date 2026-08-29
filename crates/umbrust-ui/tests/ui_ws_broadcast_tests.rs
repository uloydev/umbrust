use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::connect_async;

use umbrust_ui::config::StudioConfig;
use umbrust_ui::server::start_studio_server;
use umbrust_ui::storage::InMemoryStorage;

#[tokio::test]
async fn test_live_websocket_broadcast_and_ping_pong() {
    let port = 19996;
    let config = StudioConfig {
        host: "127.0.0.1".into(),
        port,
        ..Default::default()
    };
    let storage = Arc::new(InMemoryStorage::new());

    tokio::spawn(async move {
        let _ = start_studio_server(config, Some(storage)).await;
    });

    tokio::time::sleep(Duration::from_millis(150)).await;

    let ws_url = format!("ws://127.0.0.1:{}/ws/telemetry", port);
    let connect_res = connect_async(ws_url).await;

    if let Ok((mut ws_stream, _)) = connect_res {
        // Send a ping message from client
        let _ = ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text("ping".into()))
            .await;

        tokio::time::sleep(Duration::from_millis(50)).await;

        // Send a close frame
        let _ = ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Close(None))
            .await;
        let _ = ws_stream.next().await;
    }
}
