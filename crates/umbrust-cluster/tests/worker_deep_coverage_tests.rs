use async_trait::async_trait;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use umbrust_cluster::worker::{AckPolicy, WorkerConfig, WorkerDaemon};
use umbrust_core::error::{TransportError, UmbrustError};
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

struct MockDaemonQueue {
    tasks: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
    acked: parking_lot::Mutex<Vec<String>>,
    dlq: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
    reclaim_calls: Arc<AtomicU32>,
}

#[async_trait]
impl ClusterQueue for MockDaemonQueue {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        if queue_name.contains("dlq") {
            self.dlq.lock().push(("dlq-1".to_string(), spec.clone()));
        } else {
            self.tasks.lock().push(("task-1".to_string(), spec.clone()));
        }
        Ok(())
    }

    async fn dequeue(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        let mut t = self.tasks.lock();
        Ok(t.pop())
    }

    async fn acknowledge(&self, _queue_name: &str, task_id: &str) -> Result<(), UmbrustError> {
        self.acked.lock().push(task_id.to_string());
        Ok(())
    }

    async fn claim_stale(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
        _min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        self.reclaim_calls.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }
}

struct FailingFetcher;

#[async_trait]
impl Fetcher for FailingFetcher {
    async fn fetch(&self, _spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        Err(UmbrustError::Transport(TransportError::Timeout(
            Duration::from_millis(10),
        )))
    }
}

#[tokio::test]
async fn test_worker_daemon_ack_policies_and_loop() {
    let reclaim_counter = Arc::new(AtomicU32::new(0));

    // 1. Test Always Ack on failure
    let q_always = Arc::new(MockDaemonQueue {
        tasks: parking_lot::Mutex::new(vec![(
            "task-f1".to_string(),
            RequestSpec::new("https://example.com/fail1"),
        )]),
        acked: parking_lot::Mutex::new(Vec::new()),
        dlq: parking_lot::Mutex::new(Vec::new()),
        reclaim_calls: reclaim_counter.clone(),
    });
    let daemon_always = WorkerDaemon::new(
        q_always.clone(),
        Arc::new(FailingFetcher),
        WorkerConfig::new("q", "c").with_ack_policy(AckPolicy::Always),
    );
    assert!(daemon_always.process_one().await.unwrap());
    assert_eq!(q_always.acked.lock().len(), 1);

    // 2. Test OnSuccessOnly (leaves in PEL)
    let q_success = Arc::new(MockDaemonQueue {
        tasks: parking_lot::Mutex::new(vec![(
            "task-f2".to_string(),
            RequestSpec::new("https://example.com/fail2"),
        )]),
        acked: parking_lot::Mutex::new(Vec::new()),
        dlq: parking_lot::Mutex::new(Vec::new()),
        reclaim_calls: reclaim_counter.clone(),
    });
    let daemon_success = WorkerDaemon::new(
        q_success.clone(),
        Arc::new(FailingFetcher),
        WorkerConfig::new("q", "c").with_ack_policy(AckPolicy::OnSuccessOnly),
    );
    assert!(daemon_success.process_one().await.unwrap());
    assert_eq!(q_success.acked.lock().len(), 0);

    // 3. Test DeadLetter routing
    let q_dlq = Arc::new(MockDaemonQueue {
        tasks: parking_lot::Mutex::new(vec![(
            "task-f3".to_string(),
            RequestSpec::new("https://example.com/fail3"),
        )]),
        acked: parking_lot::Mutex::new(Vec::new()),
        dlq: parking_lot::Mutex::new(Vec::new()),
        reclaim_calls: reclaim_counter.clone(),
    });
    let daemon_dlq = WorkerDaemon::new(
        q_dlq.clone(),
        Arc::new(FailingFetcher),
        WorkerConfig::new("q", "c").with_ack_policy(AckPolicy::DeadLetter {
            dlq_queue: "q:dlq".to_string(),
        }),
    );
    assert!(daemon_dlq.process_one().await.unwrap());
    assert_eq!(q_dlq.dlq.lock().len(), 1);
    assert_eq!(q_dlq.acked.lock().len(), 1);

    // 4. Test run loop with shutdown signal and stale claim check
    let (tx, rx) = tokio::sync::watch::channel(false);
    let cfg = WorkerConfig::new("q", "c")
        .with_poll_interval(Duration::from_millis(10))
        .with_stale_claim_interval(Some(Duration::from_millis(10)))
        .with_stale_min_idle(Duration::from_millis(5));

    let daemon_loop = WorkerDaemon::new(q_always.clone(), Arc::new(FailingFetcher), cfg);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let _ = tx.send(true);
    });

    let run_res = daemon_loop.run(rx).await;
    assert!(run_res.is_ok());
    assert!(reclaim_counter.load(Ordering::SeqCst) > 0);
}
