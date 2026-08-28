use umbrust_cluster::redis_queue::{PoisonPolicy, RedisClusterQueueConfig};

#[test]
fn test_redis_cluster_queue_config_accessors() {
    let cfg = RedisClusterQueueConfig::new("test_cg");
    assert_eq!(cfg.consumer_group, "test_cg");
    assert_eq!(cfg.poison_policy, PoisonPolicy::AutoAck);

    let cfg_dlq = cfg.with_poison_policy(PoisonPolicy::DeadLetter {
        dlq_queue: "dlq:stream".to_string(),
    });
    assert_eq!(
        cfg_dlq.poison_policy,
        PoisonPolicy::DeadLetter {
            dlq_queue: "dlq:stream".to_string(),
        }
    );
}
