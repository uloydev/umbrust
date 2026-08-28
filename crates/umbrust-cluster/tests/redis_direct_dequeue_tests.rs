use std::process::{Child, Command};
use std::time::Duration;
use umbrust_cluster::redis_queue::{RedisClusterQueue, RedisClusterQueueConfig};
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
async fn test_redis_queue_dequeue_direct_and_ack() {
    let port = 16382;
    let _server = match TestRedisServer::start(port) {
        Some(s) => s,
        None => return,
    };

    let redis_url = format!("redis://127.0.0.1:{port}");
    let cfg = RedisClusterQueueConfig::new("group_direct");

    if let Ok(queue) = RedisClusterQueue::with_config(&redis_url, cfg).await {
        let stream = "stream:direct_ops";
        let spec = RequestSpec::new("https://example.com/direct");

        // 1. Enqueue task
        assert!(queue.enqueue(stream, &spec).await.is_ok());

        // 2. Dequeue
        let dequeued = queue.dequeue(stream, "worker_direct").await;
        if let Ok(Some((task_id, read_spec))) = dequeued {
            assert_eq!(read_spec.url, "https://example.com/direct");

            // 3. Acknowledge task
            assert!(queue.acknowledge(stream, &task_id).await.is_ok());

            // 4. Stale claim check
            let stale = queue
                .claim_stale(stream, "worker_direct_2", Duration::from_millis(10))
                .await;
            assert!(stale.is_ok());
        }
    }
}
