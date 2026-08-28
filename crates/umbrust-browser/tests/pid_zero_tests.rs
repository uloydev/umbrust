use async_trait::async_trait;
use std::sync::Arc;
use umbrust_browser::pool::{BrowserPool, BrowserPoolConfig, LaunchedProcess, ProcessLauncher};

struct PidZeroLauncher;

#[async_trait]
impl ProcessLauncher for PidZeroLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        Ok(LaunchedProcess {
            pid: 0, // tests pid == 0 branch in SupervisedWorker::is_healthy
            cdp_port: 9400 + (id as u16),
            user_data_dir: std::env::temp_dir().join(format!("pid0_test_{}", id)),
            child: None,
        })
    }
}

#[tokio::test]
async fn test_supervised_worker_pid_zero_and_defaults() {
    let cfg = BrowserPoolConfig::default();
    assert_eq!(cfg.max_instances, 4);
    assert_eq!(cfg.max_requests_per_process, 500);
    assert_eq!(cfg.max_rss_bytes, 750 * 1024 * 1024);

    let pool = BrowserPool::with_launcher(cfg, Arc::new(PidZeroLauncher));
    let lease = pool.acquire().await.unwrap();
    assert_eq!(lease.cdp_port(), 9401);
    drop(lease);

    // Re-acquire from pool to exercise is_healthy with pid == 0
    let lease2 = pool.acquire().await.unwrap();
    assert_eq!(lease2.worker_id(), 1);
}
