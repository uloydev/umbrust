use std::sync::Arc;
use std::time::Duration;
use umbrust_cluster::bloom::DistributedBloomFilter;
use umbrust_cluster::redis_queue::{
    parse_stream_payload, parse_xautoclaim_response, PoisonPolicy, RedisClusterQueueConfig,
};
use umbrust_cluster::worker::{AckPolicy, WorkerConfig, WorkerDaemon};
use umbrust_core::traits::{ClusterQueue, Fetcher, RawResponse, RequestSpec};

/// SIT-CLS-01: Redis Streams Task Serialization and Payload Parsing
#[test]
fn test_sit_cls_01_payload_serialization() {
    let spec = RequestSpec::new("https://example.com/target-sku");
    let json_bytes = serde_json::to_vec(&spec).expect("Serialize RequestSpec");

    let parsed = parse_stream_payload(&json_bytes).expect("Parse payload");
    assert_eq!(parsed.url, "https://example.com/target-sku");
    assert_eq!(parsed.method, "GET");
}

/// SIT-CLS-02: Stale Task Recovery Parsing via XAUTOCLAIM
#[test]
fn test_sit_cls_02_parse_xautoclaim() {
    let raw_spec = RequestSpec::new("https://example.com/reclaimed-task");
    let payload = serde_json::to_vec(&raw_spec).unwrap();

    let claim_value = redis::Value::Bulk(vec![
        redis::Value::Data(b"0-0".to_vec()),
        redis::Value::Bulk(vec![redis::Value::Bulk(vec![
            redis::Value::Data(b"1700000000000-0".to_vec()),
            redis::Value::Bulk(vec![
                redis::Value::Data(b"payload".to_vec()),
                redis::Value::Data(payload),
            ]),
        ])]),
    ]);

    let items = parse_xautoclaim_response(&claim_value);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].task_id, "1700000000000-0");
    assert!(items[0].result.is_ok());
    assert_eq!(
        items[0].result.as_ref().unwrap().url,
        "https://example.com/reclaimed-task"
    );
}

/// SIT-CLS-03: Two-Tier Bloom Filter In-Memory Pre-filter
#[tokio::test]
async fn test_sit_cls_03_bloom_filter_prefilter() {
    let bloom = DistributedBloomFilter::new(1000, 0.001);
    let first_insert = bloom
        .contains_or_insert("https://example.com/item/100")
        .await;
    assert!(!first_insert); // was not present, inserted

    let second_check = bloom
        .contains_or_insert("https://example.com/item/100")
        .await;
    assert!(second_check); // now present
}

/// SIT-CLS-04: Poison Message Quarantine Handling
#[test]
fn test_sit_cls_04_poison_payload_handling() {
    let bad_payload = b"{ invalid_json: true ";
    let res = parse_stream_payload(bad_payload);
    assert!(res.is_err());

    let policy = PoisonPolicy::DeadLetter {
        dlq_queue: "umbrust:jobs:dlq".to_string(),
    };
    let config = RedisClusterQueueConfig::new("workers_group").with_poison_policy(policy);
    assert_eq!(
        config.poison_policy,
        PoisonPolicy::DeadLetter {
            dlq_queue: "umbrust:jobs:dlq".to_string()
        }
    );
}

/// SIT-CLS-05: WorkerConfig Defaults and Builder Pattern
#[test]
fn test_sit_cls_05_worker_config_builder() {
    let config = WorkerConfig::new("queue_alpha", "consumer_node_1")
        .with_poll_interval(Duration::from_millis(250))
        .with_stale_claim_interval(Some(Duration::from_secs(5)))
        .with_stale_min_idle(Duration::from_secs(15))
        .with_ack_policy(AckPolicy::Always);

    assert_eq!(config.queue_name, "queue_alpha");
    assert_eq!(config.consumer_id, "consumer_node_1");
    assert_eq!(config.poll_interval, Duration::from_millis(250));
    assert_eq!(config.stale_min_idle, Duration::from_secs(15));
    assert_eq!(config.ack_policy, AckPolicy::Always);
}

/// SIT-CLS-06: AckPolicy DeadLetter Routing Configuration
#[test]
fn test_sit_cls_06_ack_policy_dlq() {
    let dlq_policy = AckPolicy::DeadLetter {
        dlq_queue: "umbrust:jobs:dlq".to_string(),
    };
    let config =
        WorkerConfig::new("queue_alpha", "worker_node_1").with_ack_policy(dlq_policy.clone());

    assert_eq!(config.ack_policy, dlq_policy);
}

/// SIT-CLS-07: XAUTOCLAIM Missing Payload Error Handling
#[test]
fn test_sit_cls_07_xautoclaim_corrupted_fields() {
    let claim_value = redis::Value::Bulk(vec![
        redis::Value::Data(b"0-0".to_vec()),
        redis::Value::Bulk(vec![redis::Value::Bulk(vec![
            redis::Value::Data(b"1700000000000-1".to_vec()),
            redis::Value::Bulk(vec![
                redis::Value::Data(b"not_payload".to_vec()),
                redis::Value::Data(b"value".to_vec()),
            ]),
        ])]),
    ]);

    let items = parse_xautoclaim_response(&claim_value);
    assert_eq!(items.len(), 1);
    assert!(items[0].result.is_err());
}

/// SIT-CLS-08: Bloom Filter Scaling and Capacity
#[tokio::test]
async fn test_sit_cls_08_bloom_filter_scaling() {
    let bloom = DistributedBloomFilter::new(50_000, 0.001);
    for i in 0..1_000 {
        bloom
            .contains_or_insert(&format!("https://example.com/page/{}", i))
            .await;
    }

    assert!(
        bloom
            .contains_or_insert("https://example.com/page/500")
            .await
    );
    assert!(
        !bloom
            .contains_or_insert("https://example.com/page/99999")
            .await
    );
}

/// SIT-CLS-09: Worker Daemon Instantiation Invariants
struct MockQueue;
#[async_trait::async_trait]
impl ClusterQueue for MockQueue {
    async fn enqueue(
        &self,
        _queue: &str,
        _spec: &RequestSpec,
    ) -> Result<(), umbrust_core::error::UmbrustError> {
        Ok(())
    }
    async fn dequeue(
        &self,
        _queue: &str,
        _consumer: &str,
    ) -> Result<Option<(String, RequestSpec)>, umbrust_core::error::UmbrustError> {
        Ok(None)
    }
    async fn acknowledge(
        &self,
        _queue: &str,
        _task_id: &str,
    ) -> Result<(), umbrust_core::error::UmbrustError> {
        Ok(())
    }
}

struct MockFetcher;
#[async_trait::async_trait]
impl Fetcher for MockFetcher {
    async fn fetch(
        &self,
        _spec: &RequestSpec,
    ) -> Result<RawResponse, umbrust_core::error::UmbrustError> {
        Ok(RawResponse {
            status: 200,
            headers: std::collections::HashMap::new(),
            body: bytes::Bytes::new(),
            latency: Duration::from_millis(10),
            final_url: "https://example.com".to_string(),
            captured_xhr: Vec::new(),
        })
    }
}

#[tokio::test]
async fn test_sit_cls_09_worker_daemon_empty_dequeue() {
    let queue = Arc::new(MockQueue);
    let fetcher = Arc::new(MockFetcher);
    let config = WorkerConfig::new("test_queue", "worker_1");

    let daemon = WorkerDaemon::new(queue, fetcher, config);
    let processed = daemon
        .process_one()
        .await
        .expect("Process one from empty queue");
    assert!(!processed);
}
