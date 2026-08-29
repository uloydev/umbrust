use async_trait::async_trait;
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, System};
use tokio::process::{Child, Command};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tracing::{error, info, warn};
use umbrust_core::error::BrowserError;

#[derive(Debug, Clone)]
pub struct BrowserPoolConfig {
    pub max_instances: usize,
    pub max_requests_per_process: usize,
    pub max_rss_bytes: u64,
    pub process_ttl: Duration,
    pub executable_path: String,
}

impl Default for BrowserPoolConfig {
    fn default() -> Self {
        Self {
            max_instances: 4,
            max_requests_per_process: 500,
            max_rss_bytes: 750 * 1024 * 1024, // 750 MB per ADR-0002
            process_ttl: Duration::from_secs(3600),
            executable_path: "chromium".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecycleReason {
    MaxRequestsExceeded { handled: usize, limit: usize },
    TtlExpired { elapsed: Duration, limit: Duration },
    RssCeilingExceeded { rss_bytes: u64, limit_bytes: u64 },
    ProcessTerminated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerHealthAction {
    Healthy,
    Recycle(RecycleReason),
}

#[derive(Debug, Clone)]
pub struct WorkerLimits {
    pub max_requests: usize,
    pub max_rss_bytes: u64,
    pub process_ttl: Duration,
}

impl WorkerLimits {
    pub fn from_config(config: &BrowserPoolConfig) -> Self {
        Self {
            max_requests: config.max_requests_per_process,
            max_rss_bytes: config.max_rss_bytes,
            process_ttl: config.process_ttl,
        }
    }
}

/// Pure evaluation of ADR-0002 worker recycling rules.
pub fn evaluate_worker_health(
    requests_handled: usize,
    created_at: Instant,
    now: Instant,
    rss_bytes: Option<u64>,
    limits: &WorkerLimits,
) -> WorkerHealthAction {
    if requests_handled >= limits.max_requests {
        return WorkerHealthAction::Recycle(RecycleReason::MaxRequestsExceeded {
            handled: requests_handled,
            limit: limits.max_requests,
        });
    }

    let elapsed = now.saturating_duration_since(created_at);
    if elapsed >= limits.process_ttl {
        return WorkerHealthAction::Recycle(RecycleReason::TtlExpired {
            elapsed,
            limit: limits.process_ttl,
        });
    }

    match rss_bytes {
        Some(rss) if rss > limits.max_rss_bytes => {
            WorkerHealthAction::Recycle(RecycleReason::RssCeilingExceeded {
                rss_bytes: rss,
                limit_bytes: limits.max_rss_bytes,
            })
        }
        Some(_) => WorkerHealthAction::Healthy,
        None => WorkerHealthAction::Recycle(RecycleReason::ProcessTerminated),
    }
}

pub struct LaunchedProcess {
    pub pid: u32,
    pub cdp_port: u16,
    pub user_data_dir: PathBuf,
    pub child: Option<Child>,
}

#[async_trait]
pub trait ProcessLauncher: Send + Sync {
    async fn launch(
        &self,
        id: usize,
        config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, BrowserError>;
}

pub struct ChromiumLauncher;

#[async_trait]
impl ProcessLauncher for ChromiumLauncher {
    async fn launch(
        &self,
        id: usize,
        config: &BrowserPoolConfig,
    ) -> Result<LaunchedProcess, BrowserError> {
        // Bind to ephemeral port to eliminate port collisions
        let listener = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|e| BrowserError::LaunchFailed(format!("Failed to bind free port: {e}")))?;
        let cdp_port = listener
            .local_addr()
            .map_err(|e| BrowserError::LaunchFailed(e.to_string()))?
            .port();
        drop(listener);

        let user_data_dir = std::env::temp_dir().join(format!(
            "umbrust-chrome-worker-{}-{}",
            id,
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&user_data_dir);

        let child = Command::new(&config.executable_path)
            .arg("--headless=new")
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg(format!(
                "--user-data-dir={}",
                user_data_dir.to_string_lossy()
            ))
            .arg(format!("--remote-debugging-port={cdp_port}"))
            .spawn()
            .map_err(|e| {
                BrowserError::LaunchFailed(format!(
                    "Failed to spawn {}: {e}",
                    config.executable_path
                ))
            })?;

        let pid = child.id().unwrap_or(0);
        info!(
            worker_id = id,
            pid = pid,
            port = cdp_port,
            "Supervised browser worker spawned"
        );

        let ready_deadline = Instant::now() + Duration::from_secs(5);
        let check_url = format!("http://127.0.0.1:{cdp_port}/json/version");
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(200))
            .build()
            .unwrap_or_default();

        while Instant::now() < ready_deadline {
            if client.get(&check_url).send().await.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        Ok(LaunchedProcess {
            pid,
            cdp_port,
            user_data_dir,
            child: Some(child),
        })
    }
}

pub struct SupervisedWorker {
    pub id: usize,
    child: Option<Child>,
    pub pid: u32,
    pub requests_handled: usize,
    created_at: Instant,
    limits: WorkerLimits,
    pub cdp_port: u16,
    user_data_dir: PathBuf,
}

impl SupervisedWorker {
    pub async fn spawn_with_launcher<L: ProcessLauncher + ?Sized>(
        id: usize,
        config: &BrowserPoolConfig,
        launcher: &L,
    ) -> Result<Self, BrowserError> {
        let launched = launcher.launch(id, config).await?;
        Ok(Self {
            id,
            child: launched.child,
            pid: launched.pid,
            requests_handled: 0,
            created_at: Instant::now(),
            limits: WorkerLimits::from_config(config),
            cdp_port: launched.cdp_port,
            user_data_dir: launched.user_data_dir,
        })
    }

    pub fn is_healthy(&self, sys: &mut System) -> bool {
        let rss_bytes = if self.pid == 0 {
            // Mock or remote worker without local OS process
            Some(0)
        } else {
            let pid_val = Pid::from(self.pid as usize);
            sys.refresh_processes_specifics(ProcessRefreshKind::new().with_memory());
            sys.process(pid_val).map(|p| p.memory())
        };

        match evaluate_worker_health(
            self.requests_handled,
            self.created_at,
            Instant::now(),
            rss_bytes,
            &self.limits,
        ) {
            WorkerHealthAction::Healthy => true,
            WorkerHealthAction::Recycle(reason) => {
                warn!(
                    worker_id = self.id,
                    pid = self.pid,
                    reason = ?reason,
                    "Recycling supervised worker"
                );
                false
            }
        }
    }

    pub async fn terminate(&mut self) {
        if let Some(mut child) = self.child.take() {
            info!(pid = self.pid, "Terminating supervised worker process");
            if let Err(e) = child.kill().await {
                error!(pid = self.pid, error = ?e, "Failed to kill browser process");
            }
            let _ = child.wait().await;
        }
        let _ = std::fs::remove_dir_all(&self.user_data_dir);
    }
}

pub struct BrowserPool {
    config: BrowserPoolConfig,
    workers: Mutex<Vec<SupervisedWorker>>,
    semaphore: Arc<Semaphore>,
    sys: Mutex<System>,
    launcher: Arc<dyn ProcessLauncher>,
    next_worker_id: AtomicUsize,
}

impl BrowserPool {
    pub fn new(config: BrowserPoolConfig) -> Self {
        Self::with_launcher(config, Arc::new(ChromiumLauncher))
    }

    pub fn with_launcher(config: BrowserPoolConfig, launcher: Arc<dyn ProcessLauncher>) -> Self {
        let permits = config.max_instances;
        Self {
            config,
            workers: Mutex::new(Vec::new()),
            semaphore: Arc::new(Semaphore::new(permits)),
            sys: Mutex::new(System::new_all()),
            launcher,
            next_worker_id: AtomicUsize::new(1),
        }
    }

    pub async fn acquire(&self) -> Result<BrowserLease<'_>, BrowserError> {
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| BrowserError::PoolExhausted)?;

        // Lock ordering: workers then sys
        let (worker_opt, discarded) = {
            let mut workers = self.workers.lock();
            let mut sys = self.sys.lock();
            let mut healthy = Vec::new();
            let mut unhealthy = Vec::new();

            while let Some(w) = workers.pop() {
                if w.is_healthy(&mut sys) {
                    healthy.push(w);
                } else {
                    unhealthy.push(w);
                }
            }
            *workers = healthy;
            let chosen = workers.pop();
            (chosen, unhealthy)
        };

        if !discarded.is_empty() {
            tokio::spawn(async move {
                for mut w in discarded {
                    w.terminate().await;
                }
            });
        }

        let worker = match worker_opt {
            Some(w) => w,
            None => {
                let id = self.next_worker_id.fetch_add(1, Ordering::Relaxed);
                SupervisedWorker::spawn_with_launcher(id, &self.config, self.launcher.as_ref())
                    .await?
            }
        };

        Ok(BrowserLease {
            worker: Some(worker),
            pool: self,
            _permit: permit,
        })
    }
}

pub struct BrowserLease<'a> {
    worker: Option<SupervisedWorker>,
    pool: &'a BrowserPool,
    _permit: OwnedSemaphorePermit,
}

impl<'a> BrowserLease<'a> {
    pub fn cdp_port(&self) -> u16 {
        self.worker.as_ref().map(|w| w.cdp_port).unwrap_or(9222)
    }

    pub fn cdp_ws_url(&self) -> String {
        format!("ws://127.0.0.1:{}/devtools/browser", self.cdp_port())
    }

    pub fn worker_id(&self) -> usize {
        self.worker.as_ref().map(|w| w.id).unwrap_or(0)
    }
}

impl<'a> Drop for BrowserLease<'a> {
    fn drop(&mut self) {
        if let Some(mut worker) = self.worker.take() {
            worker.requests_handled += 1;
            // Lock ordering: workers then sys
            let mut workers = self.pool.workers.lock();
            let mut sys = self.pool.sys.lock();
            if worker.is_healthy(&mut sys) {
                workers.push(worker);
            } else {
                if let Some(mut child) = worker.child.take() {
                    let _ = child.start_kill();
                }
                let udir = worker.user_data_dir.clone();
                tokio::spawn(async move {
                    let _ = std::fs::remove_dir_all(&udir);
                });
            }
        }
    }
}

impl Drop for BrowserPool {
    fn drop(&mut self) {
        let mut workers = self.workers.lock();
        while let Some(mut w) = workers.pop() {
            if let Some(mut child) = w.child.take() {
                let _ = child.start_kill();
            }
            let _ = std::fs::remove_dir_all(&w.user_data_dir);
        }
    }
}
