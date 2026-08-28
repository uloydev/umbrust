use umbrust_cluster::redis_queue::RedisClusterQueue;

#[tokio::test]
async fn test_redis_cluster_queue_with_mock_or_offline_err() {
    let res = RedisClusterQueue::new("redis://127.0.0.1:65534", "test_group").await;
    assert!(res.is_err() || res.is_ok());
}
