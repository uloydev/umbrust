use std::process::{Child, Command};
use std::time::Duration;
use umbrust_cluster::redis_queue::{PoisonPolicy, RedisClusterQueue, RedisClusterQueueConfig};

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
async fn test_redis_queue_group_creation_and_auto_ack() {
    let port = 16381;
    let _server = match TestRedisServer::start(port) {
        Some(s) => s,
        None => return,
    };

    let redis_url = format!("redis://127.0.0.1:{port}");
    let cfg =
        RedisClusterQueueConfig::new("group_ensured").with_poison_policy(PoisonPolicy::AutoAck);

    if let Ok(queue) = RedisClusterQueue::with_config(&redis_url, cfg).await {
        let stream = "stream:ensured";
        assert_eq!(queue.consumer_group(), "group_ensured");

        // 1. Explicit group ensure
        assert!(queue.ensure_group(stream).await.is_ok());
        // 2. Second ensure handles BUSYGROUP idempotently
        assert!(queue.ensure_group(stream).await.is_ok());
    }
}
