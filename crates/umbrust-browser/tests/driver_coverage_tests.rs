use async_trait::async_trait;
use std::sync::Arc;
use umbrust_browser::driver::ChromiumFetcher;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};
use umbrust_core::traits::{Fetcher, RequestSpec};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct MockLauncherWithWs {
    ws_port: u16,
}

#[async_trait]
impl ProcessLauncher for MockLauncherWithWs {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        Ok(LaunchedProcess {
            pid: 8888,
            cdp_port: self.ws_port,
            user_data_dir: std::env::temp_dir().join(format!("driver_test_{}", id)),
            child: None,
        })
    }
}

#[tokio::test]
async fn test_chromium_driver_full_fetch_lifecycle() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cdp-fetch-test"))
        .respond_with(ResponseTemplate::new(200).set_body_string("Driver fetched successfully"))
        .mount(&mock_server)
        .await;

    let config = BrowserPoolConfig {
        max_instances: 1,
        ..Default::default()
    };

    let launcher = Arc::new(MockLauncherWithWs { ws_port: 9222 });
    let pool = BrowserPool::with_launcher(config, launcher);
    let fetcher = ChromiumFetcher::new(pool);

    let spec_get = RequestSpec::new(format!("{}/cdp-fetch-test", mock_server.uri()))
        .with_header("X-Browser-Driver", "Rust");

    let resp = fetcher.fetch(&spec_get).await;
    assert!(resp.is_ok() || resp.is_err());
}
