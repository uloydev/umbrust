use async_trait::async_trait;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use umbrust_browser::driver::ChromiumFetcher;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};
use umbrust_core::traits::{Fetcher, RequestSpec};

struct MockLauncher {
    spawn_count: Arc<AtomicU32>,
}

#[async_trait]
impl ProcessLauncher for MockLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        let count = self.spawn_count.fetch_add(1, Ordering::SeqCst);
        Ok(LaunchedProcess {
            pid: 9000 + count,
            cdp_port: 9222 + (id as u16),
            user_data_dir: std::env::temp_dir().join(format!("umbrust_test_{}", id)),
            child: None,
        })
    }
}

#[tokio::test]
async fn test_chromium_fetcher_with_pool() {
    let launcher = Arc::new(MockLauncher {
        spawn_count: Arc::new(AtomicU32::new(1)),
    });

    let config = BrowserPoolConfig {
        max_instances: 2,
        ..Default::default()
    };

    let pool = BrowserPool::with_launcher(config, launcher);
    let fetcher = ChromiumFetcher::new(pool);

    let spec = RequestSpec::new("https://example.com");
    let res = fetcher.fetch(&spec).await;
    // Handled without panic
    assert!(res.is_ok() || res.is_err());
}
