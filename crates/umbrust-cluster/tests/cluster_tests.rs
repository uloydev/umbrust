use async_trait::async_trait;
use bytes::Bytes;
use parking_lot::Mutex;
use redis::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use umbrust_cluster::bloom::DistributedBloomFilter;
use umbrust_cluster::redis_queue::{parse_stream_payload, parse_xautoclaim_response};
use umbrust_cluster::worker::{AckPolicy, WorkerConfig, WorkerDaemon};
use umbrust_core::error::{TransportError, UmbrustError};
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

#[tokio::test]
async fn test_distributed_bloom_filter_basic() {
    let bloom = DistributedBloomFilter::new(1000, 0.01);
    assert!(!bloom.contains_or_insert("https://example.com/1").await);
    assert!(bloom.contains_or_insert("https://example.com/1").await);
    assert!(!bloom.contains_or_insert("https://example.com/2").await);
    assert_eq!(bloom.count(), 2);
}

#[test]
fn test_pure_stream_parser() {
    // 1. Valid RequestSpec JSON
    let spec = RequestSpec::new("https://example.com/test").with_header("User-Agent", "Umbrust");
    let json_bytes = serde_json::to_vec(&spec).unwrap();
    let parsed = parse_stream_payload(&json_bytes).unwrap();
    assert_eq!(parsed.url, "https://example.com/test");

    // 2. Corrupted JSON payload
    let bad_bytes = b"{ invalid json payload ";
    assert!(parse_stream_payload(bad_bytes).is_err());

    // 3. XAUTOCLAIM response parsing
    let claim_value = Value::Bulk(vec![
        Value::Data(b"0-0".to_vec()),
        Value::Bulk(vec![
            // Entry 1: Valid payload
            Value::Bulk(vec![
                Value::Data(b"1700000000000-0".to_vec()),
                Value::Bulk(vec![
                    Value::Data(b"payload".to_vec()),
                    Value::Data(json_bytes.clone()),
                ]),
            ]),
            // Entry 2: Corrupted payload
            Value::Bulk(vec![
                Value::Data(b"1700000000001-0".to_vec()),
                Value::Bulk(vec![
                    Value::Data(b"payload".to_vec()),
                    Value::Data(bad_bytes.to_vec()),
                ]),
            ]),
        ]),
    ]);

    let parsed_items = parse_xautoclaim_response(&claim_value);
    assert_eq!(parsed_items.len(), 2);

    assert_eq!(parsed_items[0].task_id, "1700000000000-0");
    assert!(parsed_items[0].result.is_ok());

    assert_eq!(parsed_items[1].task_id, "1700000000001-0");
    assert!(parsed_items[1].result.is_err());
}

struct MockClusterQueue {
    tasks: Mutex<Vec<(String, RequestSpec)>>,
    acked: Mutex<Vec<String>>,
    enqueued: Mutex<Vec<(String, RequestSpec)>>,
}

impl MockClusterQueue {
    fn new(initial_tasks: Vec<(String, RequestSpec)>) -> Self {
        Self {
            tasks: Mutex::new(initial_tasks),
            acked: Mutex::new(Vec::new()),
            enqueued: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl ClusterQueue for MockClusterQueue {
    async fn enqueue(&self, queue_name: &str, spec: &RequestSpec) -> Result<(), UmbrustError> {
        self.enqueued
            .lock()
            .push((queue_name.to_string(), spec.clone()));
        Ok(())
    }

    async fn dequeue(
        &self,
        _queue_name: &str,
        _consumer_id: &str,
    ) -> Result<Option<(String, RequestSpec)>, UmbrustError> {
        Ok(self.tasks.lock().pop())
    }

    async fn acknowledge(&self, _queue_name: &str, task_id: &str) -> Result<(), UmbrustError> {
        self.acked.lock().push(task_id.to_string());
        Ok(())
    }
}

struct MockFetcher {
    should_fail: bool,
}

#[async_trait]
impl Fetcher for MockFetcher {
    async fn fetch(&self, spec: &RequestSpec) -> Result<RawResponse, UmbrustError> {
        if self.should_fail {
            Err(TransportError::RequestFailed("Simulated network failure".to_string()).into())
        } else {
            Ok(RawResponse {
                status: 200,
                headers: HashMap::new(),
                body: Bytes::from_static(b"OK"),
                latency: Duration::from_millis(10),
                final_url: spec.url.clone(),
                captured_xhr: Vec::new(),
            })
        }
    }
}

#[tokio::test]
async fn test_worker_daemon_success_path() {
    let mock_queue = Arc::new(MockClusterQueue::new(vec![(
        "task-1".to_string(),
        RequestSpec::new("https://example.com/1"),
    )]));
    let mock_fetcher = Arc::new(MockFetcher { should_fail: false });

    let config = WorkerConfig::new("test_queue", "consumer-1");
    let daemon = WorkerDaemon::new(mock_queue.clone(), mock_fetcher, config);

    let processed = daemon.process_one().await.unwrap();
    assert!(processed);

    assert_eq!(mock_queue.acked.lock().as_slice(), &["task-1"]);
}

#[tokio::test]
async fn test_worker_daemon_failure_auto_ack_policy() {
    let mock_queue = Arc::new(MockClusterQueue::new(vec![(
        "task-fail".to_string(),
        RequestSpec::new("https://example.com/fail"),
    )]));
    let mock_fetcher = Arc::new(MockFetcher { should_fail: true });

    let config = WorkerConfig::new("test_queue", "consumer-1").with_ack_policy(AckPolicy::Always);
    let daemon = WorkerDaemon::new(mock_queue.clone(), mock_fetcher, config);

    let processed = daemon.process_one().await.unwrap();
    assert!(processed);

    // Auto-ack policy acknowledges to prevent PEL leak
    assert_eq!(mock_queue.acked.lock().as_slice(), &["task-fail"]);
}

#[tokio::test]
async fn test_worker_daemon_failure_dead_letter_policy() {
    let mock_queue = Arc::new(MockClusterQueue::new(vec![(
        "task-dlq".to_string(),
        RequestSpec::new("https://example.com/dlq"),
    )]));
    let mock_fetcher = Arc::new(MockFetcher { should_fail: true });

    let config =
        WorkerConfig::new("test_queue", "consumer-1").with_ack_policy(AckPolicy::DeadLetter {
            dlq_queue: "test_queue:dlq".to_string(),
        });
    let daemon = WorkerDaemon::new(mock_queue.clone(), mock_fetcher, config);

    let processed = daemon.process_one().await.unwrap();
    assert!(processed);

    assert_eq!(mock_queue.acked.lock().as_slice(), &["task-dlq"]);
    assert_eq!(mock_queue.enqueued.lock().len(), 1);
    assert_eq!(mock_queue.enqueued.lock()[0].0, "test_queue:dlq");
}
