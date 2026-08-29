use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{error, info, warn};
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AckPolicy {
    /// Always acknowledge task upon completion, even if fetch fails, to prevent PEL leakage.
    #[default]
    Always,
    /// Acknowledge task only when fetch succeeds.
    OnSuccessOnly,
    /// Send failed task details to DLQ stream before acknowledging in active stream.
    DeadLetter { dlq_queue: String },
}

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub queue_name: String,
    pub consumer_id: String,
    pub poll_interval: Duration,
    pub stale_claim_interval: Option<Duration>,
    pub stale_min_idle: Duration,
    pub ack_policy: AckPolicy,
}

impl WorkerConfig {
    pub fn new(queue_name: impl Into<String>, consumer_id: impl Into<String>) -> Self {
        Self {
            queue_name: queue_name.into(),
            consumer_id: consumer_id.into(),
            poll_interval: Duration::from_millis(500),
            stale_claim_interval: Some(Duration::from_secs(10)),
            stale_min_idle: Duration::from_secs(30),
            ack_policy: AckPolicy::default(),
        }
    }

    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }

    pub fn with_stale_claim_interval(mut self, interval: Option<Duration>) -> Self {
        self.stale_claim_interval = interval;
        self
    }

    pub fn with_stale_min_idle(mut self, idle: Duration) -> Self {
        self.stale_min_idle = idle;
        self
    }

    pub fn with_ack_policy(mut self, policy: AckPolicy) -> Self {
        self.ack_policy = policy;
        self
    }
}

pub struct WorkerDaemon {
    queue: Arc<dyn ClusterQueue>,
    fetcher: Arc<dyn Fetcher>,
    config: WorkerConfig,
}

impl WorkerDaemon {
    pub fn new(
        queue: Arc<dyn ClusterQueue>,
        fetcher: Arc<dyn Fetcher>,
        config: WorkerConfig,
    ) -> Self {
        Self {
            queue,
            fetcher,
            config,
        }
    }

    pub fn config(&self) -> &WorkerConfig {
        &self.config
    }

    /// Process a single task from queue. Returns Ok(true) if a task was processed, Ok(false) if queue empty.
    pub async fn process_one(&self) -> Result<bool, UmbrustError> {
        let task_opt = self
            .queue
            .dequeue(&self.config.queue_name, &self.config.consumer_id)
            .await?;

        let (task_id, spec) = match task_opt {
            Some(t) => t,
            None => return Ok(false),
        };

        info!(
            task_id = %task_id,
            url = %spec.url,
            consumer = %self.config.consumer_id,
            "Claimed task for execution"
        );

        let fetch_res = self.fetcher.fetch(&spec).await;
        self.handle_task_result(&task_id, &spec, fetch_res).await?;

        Ok(true)
    }

    async fn handle_task_result(
        &self,
        task_id: &str,
        spec: &RequestSpec,
        fetch_res: Result<RawResponse, UmbrustError>,
    ) -> Result<(), UmbrustError> {
        match fetch_res {
            Ok(resp) => {
                info!(
                    task_id = %task_id,
                    status = resp.status,
                    latency_ms = resp.latency.as_millis(),
                    bytes = resp.body.len(),
                    "Task execution successful; acknowledging lease"
                );
                self.queue
                    .acknowledge(&self.config.queue_name, task_id)
                    .await?;
            }
            Err(e) => {
                error!(
                    task_id = %task_id,
                    url = %spec.url,
                    error = ?e,
                    "Task execution failed"
                );

                match &self.config.ack_policy {
                    AckPolicy::Always => {
                        warn!(
                            task_id = %task_id,
                            "Auto-acknowledging failed task to prevent Redis PEL leakage (AckPolicy::Always)"
                        );
                        self.queue
                            .acknowledge(&self.config.queue_name, task_id)
                            .await?;
                    }
                    AckPolicy::OnSuccessOnly => {
                        warn!(
                            task_id = %task_id,
                            "Leaving failed task in PEL for redelivery (AckPolicy::OnSuccessOnly)"
                        );
                    }
                    AckPolicy::DeadLetter { dlq_queue } => {
                        error!(
                            task_id = %task_id,
                            dlq = %dlq_queue,
                            "Routing failed task to DLQ and acknowledging"
                        );
                        let mut dlq_spec = spec.clone();
                        dlq_spec
                            .headers
                            .insert("x-umbrust-error".to_string(), e.to_string());

                        match self.queue.enqueue(dlq_queue, &dlq_spec).await {
                            Ok(_) => {
                                self.queue
                                    .acknowledge(&self.config.queue_name, task_id)
                                    .await?;
                            }
                            Err(dlq_err) => {
                                error!(
                                    task_id = %task_id,
                                    dlq = %dlq_queue,
                                    error = ?dlq_err,
                                    "Failed to enqueue to DLQ; skipping acknowledgment to prevent silent task loss"
                                );
                                return Err(dlq_err);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Run the worker daemon loop until shutdown signal is received.
    pub async fn run(&self, mut shutdown: watch::Receiver<bool>) -> Result<(), UmbrustError> {
        info!(
            queue = %self.config.queue_name,
            consumer = %self.config.consumer_id,
            "Worker daemon started"
        );

        let mut last_claim = Instant::now();

        loop {
            if *shutdown.borrow() {
                info!("Shutdown signal received; stopping worker daemon");
                break;
            }

            // Periodic stale claim tick
            if let Some(claim_interval) = self.config.stale_claim_interval {
                if last_claim.elapsed() >= claim_interval {
                    last_claim = Instant::now();
                    match self
                        .queue
                        .claim_stale(
                            &self.config.queue_name,
                            &self.config.consumer_id,
                            self.config.stale_min_idle,
                        )
                        .await
                    {
                        Ok(stale_tasks) => {
                            for (task_id, spec) in stale_tasks {
                                info!(task_id = %task_id, "Processing reclaimed stale task");
                                let fetch_res = self.fetcher.fetch(&spec).await;
                                let _ = self.handle_task_result(&task_id, &spec, fetch_res).await;
                            }
                        }
                        Err(e) => {
                            warn!(error = ?e, "Stale task claim check encountered error");
                        }
                    }
                }
            }

            match self.process_one().await {
                Ok(true) => {
                    // Immediate poll if tasks are actively flowing
                    continue;
                }
                Ok(false) => {
                    // Queue idle: wait for poll interval or shutdown
                    tokio::select! {
                        _ = tokio::time::sleep(self.config.poll_interval) => {}
                        _ = shutdown.changed() => {
                            if *shutdown.borrow() {
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    error!(error = ?e, "Worker loop error occurred");
                    tokio::select! {
                        _ = tokio::time::sleep(self.config.poll_interval) => {}
                        _ = shutdown.changed() => {
                            if *shutdown.borrow() {
                                break;
                            }
                        }
                    }
                }
            }
        }

        info!("Worker daemon exited cleanly");
        Ok(())
    }
}
