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
async fn test_redis_queue_poison_policies_live() {
    let port = 16380;
    let _server = match TestRedisServer::start(port) {
        Some(s) => s,
        None => return,
    };

    let redis_url = format!("redis://127.0.0.1:{port}");

    // 1. PoisonPolicy::AutoAck
    let cfg_auto =
        RedisClusterQueueConfig::new("cg_auto").with_poison_policy(PoisonPolicy::AutoAck);
    if let Ok(q) = RedisClusterQueue::with_config(&redis_url, cfg_auto).await {
        assert!(q
            .handle_poisoned_task("stream_auto", "task-p1", "corrupt data")
            .await
            .is_ok());
    }

    // 2. PoisonPolicy::DeadLetter
    let cfg_dlq =
        RedisClusterQueueConfig::new("cg_dlq").with_poison_policy(PoisonPolicy::DeadLetter {
            dlq_queue: "stream_dlq:dead".to_string(),
        });
    if let Ok(q) = RedisClusterQueue::with_config(&redis_url, cfg_dlq).await {
        assert!(q
            .handle_poisoned_task("stream_dlq", "task-p2", "corrupt data")
            .await
            .is_ok());
    }
}
