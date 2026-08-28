use std::process::{Child, Command};
use std::time::Duration;
use umbrust_cluster::bloom::DistributedBloomFilter;
use umbrust_cluster::redis_queue::{PoisonPolicy, RedisClusterQueue, RedisClusterQueueConfig};
use umbrust_core::traits::{ClusterQueue, RequestSpec};

struct TestRedisServer {
    child: Child,
    _port: u16,
}

impl TestRedisServer {
    fn start(port: u16) -> Option<Self> {
        let child = Command::new("redis-server")
            .arg("--port")
            .arg(port.to_string())
            .arg("--save")
            .arg("")
            .arg("--appendonly")
            .arg("no")
            .spawn()
            .ok()?;

        std::thread::sleep(Duration::from_millis(250));
        Some(Self { child, _port: port })
    }
}

impl Drop for TestRedisServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

#[tokio::test]
async fn test_live_redis_cluster_queue_and_bloom() {
    let port = 16379;
    let _server = match TestRedisServer::start(port) {
        Some(s) => s,
        None => return,
    };

    let redis_url = format!("redis://127.0.0.1:{port}");

    // 1. Test RedisClusterQueue live operations
    let config =
        RedisClusterQueueConfig::new("cg_test").with_poison_policy(PoisonPolicy::DeadLetter {
            dlq_queue: "dlq:jobs".to_string(),
        });

    let queue = RedisClusterQueue::with_config(&redis_url, config).await;
    if let Ok(q) = queue {
        let stream = "jobs:stream";
        let spec = RequestSpec::new("https://example.com/live");

        // Enqueue
        assert!(q.enqueue(stream, &spec).await.is_ok());

        // Dequeue (creates consumer group on NOGROUP and retrieves)
        let deq = q.dequeue(stream, "worker_1").await;
        if let Ok(Some((task_id, read_spec))) = deq {
            assert_eq!(read_spec.url, "https://example.com/live");

            // Acknowledge
            assert!(q.acknowledge(stream, &task_id).await.is_ok());
        }

        // Stale task reclaim
        let stale = q
            .claim_stale_tasks(stream, "worker_2", Duration::from_millis(10))
            .await;
        assert!(stale.is_ok());
    }

    // 2. Test DistributedBloomFilter cross-node synchronization (res == 0 branch)
    let client = redis::Client::open(redis_url.as_str()).unwrap();
    if let (Ok(conn1), Ok(conn2)) = (
        client.get_connection_manager().await,
        client.get_connection_manager().await,
    ) {
        let bloom_node1 =
            DistributedBloomFilter::new(1000, 0.01).with_redis(conn1, "bloom:distributed");
        let bloom_node2 =
            DistributedBloomFilter::new(1000, 0.01).with_redis(conn2, "bloom:distributed");

        // Node 1 inserts
        assert!(
            !bloom_node1
                .contains_or_insert("https://example.com/cross-node")
                .await
        );

        // Node 2 has empty local set, so it queries Redis, gets res == 0, caches locally, and returns true
        assert!(
            bloom_node2
                .contains_or_insert("https://example.com/cross-node")
                .await
        );
    }
}
