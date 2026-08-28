use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use umbrust_cluster::worker::{AckPolicy, WorkerConfig, WorkerDaemon};
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

struct MockQueue {
    tasks: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
    acks: parking_lot::Mutex<Vec<String>>,
    reclaimed: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
}

#[async_trait]
impl ClusterQueue for MockQueue {
    async fn enqueue(&self, _queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        self.tasks.lock().push(("task-1".to_string(), spec.clone()));
        Ok(())
    }

    async fn dequeue(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        let mut lock = self.tasks.lock();
        Ok(lock.pop())
    }

    async fn acknowledge(&self, _queue_name: &str, task_id: &str) -> Result<(), UmbrustError> {
        self.acks.lock().push(task_id.to_string());
        Ok(())
    }

    async fn claim_stale(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
        _min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        let mut lock = self.reclaimed.lock();
        Ok(std::mem::take(&mut *lock))
    }
}

struct DummyFetcher;

#[async_trait]
impl Fetcher for DummyFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        Ok(RawResponse {
            status: 200,
            headers: HashMap::new(),
            body: bytes::Bytes::from("OK"),
            latency: Duration::from_millis(5),
            final_url: spec.url.clone(),
            captured_xhr: Vec::new(),
        })
    }
}

#[tokio::test]
async fn test_worker_daemon_full_cycle() {
    let queue = Arc::new(MockQueue {
        tasks: parking_lot::Mutex::new(vec![(
            "task-1".to_string(),
            RequestSpec::new("https://example.com/1"),
        )]),
        acks: parking_lot::Mutex::new(Vec::new()),
        reclaimed: parking_lot::Mutex::new(Vec::new()),
    });

    let fetcher = Arc::new(DummyFetcher);
    let config =
        WorkerConfig::new("test_queue", "test_worker").with_ack_policy(AckPolicy::OnSuccessOnly);

    let daemon = WorkerDaemon::new(queue.clone(), fetcher, config);
    let has_more = daemon.process_one().await.unwrap();
    assert!(has_more);

    assert_eq!(queue.acks.lock().len(), 1);
}
