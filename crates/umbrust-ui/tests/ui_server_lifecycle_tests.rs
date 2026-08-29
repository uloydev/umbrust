use std::sync::Arc;
use std::time::Duration;
use umbrust_ui::config::StudioConfig;
use umbrust_ui::server::start_studio_server;
use umbrust_ui::storage::InMemoryStorage;

#[tokio::test]
async fn test_server_bind_and_connect() {
    let port = 18991;
    let config = StudioConfig {
        host: "127.0.0.1".into(),
        port,
        ..Default::default()
    };
    let storage = Arc::new(InMemoryStorage::new());

    tokio::spawn(async move {
        let _ = start_studio_server(config, Some(storage)).await;
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect via reqwest to verify server responds
    let client = reqwest::Client::new();
    let res = client
        .get(format!("http://127.0.0.1:{}/", port))
        .send()
        .await;

    assert!(res.is_ok());
    let resp = res.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
}
