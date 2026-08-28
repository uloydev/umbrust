use parking_lot::Mutex;
use std::sync::Arc;
use sysinfo::System;
use tokio::process::Command;
use umbrust_browser::pool::{
    BrowserPoolConfig, LaunchedProcess, ProcessLauncher, SupervisedWorker,
};

struct MockChildLauncher {
    pid: u32,
    child: Arc<Mutex<Option<tokio::process::Child>>>,
}

#[async_trait::async_trait]
impl ProcessLauncher for MockChildLauncher {
    async fn launch(
        &self,
        id: usize,
        _config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, umbrust_core::error::BrowserError> {
        let taken = self.child.lock().take();
        Ok(LaunchedProcess {
            pid: self.pid,
            cdp_port: 9600 + (id as u16),
            user_data_dir: std::env::temp_dir().join(format!("term_test_{}", id)),
            child: taken,
        })
    }
}

#[tokio::test]
async fn test_supervised_worker_with_real_child_and_termination() {
    let child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("failed to spawn sleep");

    let pid = child.id().unwrap_or(0);
    let mut sys = System::new_all();

    let launcher = MockChildLauncher {
        pid,
        child: Arc::new(Mutex::new(Some(child))),
    };

    let mut worker =
        SupervisedWorker::spawn_with_launcher(1, &BrowserPoolConfig::default(), &launcher)
            .await
            .unwrap();

    assert_eq!(worker.pid, pid);
    assert!(worker.is_healthy(&mut sys));

    // Terminate real child
    worker.terminate().await;
}
