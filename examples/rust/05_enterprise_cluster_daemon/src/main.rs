use anyhow::Result;
use umbrust_cluster::bloom::DistributedBloomFilter;
use umbrust_cluster::redis_queue::{PoisonPolicy, RedisClusterQueueConfig};

#[tokio::main]
async fn main() -> Result<()> {
    println!("=== Example 5: Enterprise Distributed Scraping Node & Bloom Dedup ===\n");

    // 1. Two-Tier Distributed Bloom Filter for billion-scale URL deduplication
    println!("Initializing Distributed Bloom Filter (100k items, 0.001 false-positive rate)...");
    let bloom = DistributedBloomFilter::new(100_000, 0.001);

    let test_urls = vec![
        "https://enterprise-store.com/sku/1001",
        "https://enterprise-store.com/sku/1002",
        "https://enterprise-store.com/sku/1001", // Duplicate
    ];

    println!("\nExecuting distributed URL deduplication check:");
    for url in &test_urls {
        let is_duplicate = bloom.contains_or_insert(url).await;
        if is_duplicate {
            println!("  [DUPLICATE SKIPPED] URL already scraped: {}", url);
        } else {
            println!("  [NEW TASK QUEUED] Queuing fresh target: {}", url);
        }
    }

    println!("\nBloom Filter Estimated Items: {}", bloom.count());

    // 2. Production Redis Streams Queue Configuration (KEDA + Dead Letter Queue + XCLAIM)
    let queue_config = RedisClusterQueueConfig::new("k8s-worker-pool").with_poison_policy(
        PoisonPolicy::DeadLetter {
            dlq_queue: "scraping:dead-letter:tasks".into(),
        },
    );

    println!("\nEnterprise Redis Streams Cluster Worker Configured:");
    println!("  Consumer Group: {}", queue_config.consumer_group);
    println!("  Poison Policy: {:?}", queue_config.poison_policy);
    println!("  Dead Letter Queue: scraping:dead-letter:tasks");

    println!("\nNode ready for horizontal Kubernetes / KEDA autoscaling.");

    Ok(())
}
