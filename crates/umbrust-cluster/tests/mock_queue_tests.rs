use std::time::Duration;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{ClusterQueue, RequestSpec};

pub struct MockRedisQueue {
    pub stream_name: String,
    pub consumer_group: String,
    pub items: parking_lot::Mutex<Vec<(String, RequestSpec)>>,
    pub acked: parking_lot::Mutex<Vec<String>>,
}

impl MockRedisQueue {
    pub fn new(stream_name: impl Into<String>, consumer_group: impl Into<String>) -> Self {
        Self {
            stream_name: stream_name.into(),
            consumer_group: consumer_group.into(),
            items: parking_lot::Mutex::new(Vec::new()),
            acked: parking_lot::Mutex::new(Vec::new()),
        }
    }
}

#[async_trait::async_trait]
impl ClusterQueue for MockRedisQueue {
    async fn enqueue(&self, _queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        let mut items = self.items.lock();
        items.push(("1000-0".to_string(), spec.clone()));
        Ok(())
    }

    async fn dequeue(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        let mut items = self.items.lock();
        Ok(items.pop())
    }

    async fn acknowledge(&self, _queue_name: &str, task_id: &str) -> Result<(), UmbrustError> {
        let mut acked = self.acked.lock();
        acked.push(task_id.to_string());
        Ok(())
    }

    async fn claim_stale(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
        _min_idle_time: Duration,
    ) -> Result<Vec<(String, RequestSpec)>, UmbrustError> {
        Ok(Vec::new())
    }
}

#[tokio::test]
async fn test_mock_redis_queue_flow() {
    let q = MockRedisQueue::new("stream1", "group1");
    let spec = RequestSpec::new("https://example.com/test");

    q.enqueue("stream1", &spec).await.unwrap();
    let dequeued = q.dequeue("stream1", "c1").await.unwrap();
    assert!(dequeued.is_some());

    let (task_id, _) = dequeued.unwrap();
    q.acknowledge("stream1", &task_id).await.unwrap();
    assert_eq!(q.acked.lock().len(), 1);
}
