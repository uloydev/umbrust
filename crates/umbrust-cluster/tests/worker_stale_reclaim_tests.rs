use std::sync::Arc;
use std::time::Duration;
use umbrust_cluster::worker::{WorkerConfig, WorkerDaemon};
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

struct MockQueueWithStale {
    tasks: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
    stale_tasks: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
}

#[async_trait::async_trait]
impl ClusterQueue for MockQueueWithStale {
    async fn enqueue(&self, _queue: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        self.tasks.lock().push(("1".to_string(), spec.clone()));
        Ok(())
    }
    async fn dequeue(
        &self,
        _queue: &str,
        _consumer: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        Ok(self.tasks.lock().pop())
    }
    async fn acknowledge(&self, _queue: &str, _id: &str) -> Result<(), UmbrustError> {
        Ok(())
    }
    async fn claim_stale(
        &self,
        _queue: &str,
        _consumer: &str,
        _idle: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        let mut st = self.stale_tasks.lock();
        Ok(std::mem::take(&mut *st))
    }
}

struct SuccessFetcher;

#[async_trait::async_trait]
impl Fetcher for SuccessFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        Ok(RawResponse {
            status: 200,
            headers: Default::default(),
            body: bytes::Bytes::from("hello"),
            latency: Duration::from_millis(5),
            final_url: spec.url.clone(),
            captured_xhr: Vec::new(),
        })
    }
}

#[tokio::test]
async fn test_worker_daemon_stale_claim_and_accessors() {
    let q = Arc::new(MockQueueWithStale {
        tasks: parking_lot::Mutex::new(Vec::new()),
        stale_tasks: parking_lot::Mutex::new(vec![(
            "stale-1".to_string(),
            RequestSpec::new("https://example.com/stale"),
        )]),
    });

    let fetcher = Arc::new(SuccessFetcher);
    let cfg = WorkerConfig::new("queue", "worker-1")
        .with_poll_interval(Duration::from_millis(10))
        .with_stale_claim_interval(Some(Duration::from_millis(10)))
        .with_stale_min_idle(Duration::from_millis(5));

    let daemon = WorkerDaemon::new(q.clone(), fetcher, cfg);
    assert_eq!(daemon.config().queue_name, "queue");
    assert_eq!(daemon.config().consumer_id, "worker-1");

    let (tx, rx) = tokio::sync::watch::channel(false);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(30)).await;
        let _ = tx.send(true);
    });

    let run_res = daemon.run(rx).await;
    assert!(run_res.is_ok());
}
