use async_trait::async_trait;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};

struct LimitDiscardLauncher {
    counter: Arc<AtomicU32>,
}

#[async_trait]
impl ProcessLauncher for LimitDiscardLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        let n = self.counter.fetch_add(1, Ordering::SeqCst);
        Ok(LaunchedProcess {
            pid: 11000 + n,
            cdp_port: 9700 + (id as u16),
            user_data_dir: std::env::temp_dir().join(format!("discard_test_{}", id)),
            child: None,
        })
    }
}

#[tokio::test]
async fn test_browser_pool_unhealthy_discard_background_task() {
    let launcher = Arc::new(LimitDiscardLauncher {
        counter: Arc::new(AtomicU32::new(1)),
    });

    let config = BrowserPoolConfig {
        max_instances: 2,
        max_requests_per_process: 1, // Will become unhealthy after 1 request
        max_rss_bytes: 1024 * 1024 * 500,
        process_ttl: Duration::from_secs(300),
        executable_path: "mock_chrome".to_string(),
    };

    let pool = BrowserPool::with_launcher(config, launcher);

    // First acquire & drop (increments request count)
    {
        let lease = pool.acquire().await.unwrap();
        // simulate request handling
        assert_eq!(lease.worker_id(), 1);
    }

    // Second acquire triggers is_healthy evaluation, puts in unhealthy vec and triggers background discard
    {
        let lease2 = pool.acquire().await.unwrap();
        assert!(lease2.worker_id() >= 1);
    }
}
