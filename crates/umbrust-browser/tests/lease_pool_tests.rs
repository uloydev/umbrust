use async_trait::async_trait;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};

struct MultiSpawnLauncher {
    counter: Arc<AtomicU32>,
}

#[async_trait]
impl ProcessLauncher for MultiSpawnLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        let n = self.counter.fetch_add(1, Ordering::SeqCst);
        Ok(LaunchedProcess {
            pid: 10000 + n,
            cdp_port: 9300 + (id as u16),
            user_data_dir: std::env::temp_dir().join(format!("lease_test_{}", id)),
            child: None,
        })
    }
}

#[tokio::test]
async fn test_browser_pool_lease_methods_and_recycling() {
    let launcher = Arc::new(MultiSpawnLauncher {
        counter: Arc::new(AtomicU32::new(1)),
    });

    let config = BrowserPoolConfig {
        max_instances: 2,
        max_requests_per_process: 2,
        max_rss_bytes: 1024 * 1024 * 500,
        process_ttl: Duration::from_secs(300),
        executable_path: "mock_chrome".to_string(),
    };

    let pool = BrowserPool::with_launcher(config, launcher);

    // Acquire and inspect lease
    {
        let lease = pool.acquire().await.unwrap();
        assert_eq!(lease.worker_id(), 1);
        assert_eq!(lease.cdp_port(), 9301);
        assert_eq!(lease.cdp_ws_url(), "ws://127.0.0.1:9301/devtools/browser");
    }

    // Acquire second lease to trigger worker reuse / health check
    {
        let lease2 = pool.acquire().await.unwrap();
        assert!(lease2.worker_id() >= 1);
    }
}
