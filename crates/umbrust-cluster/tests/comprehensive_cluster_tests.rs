use umbrust_cluster::bloom::DistributedBloomFilter;

#[tokio::test]
async fn test_cluster_bloom_coverage() {
    let bloom = DistributedBloomFilter::new(1000, 0.01);
    let (expected, fp) = bloom.config();
    assert_eq!(expected, 1000);
    assert!((fp - 0.01).abs() < f64::EPSILON);

    assert!(!bloom.contains_or_insert("https://example.com/item1").await);
    assert!(bloom.contains_or_insert("https://example.com/item1").await);
    assert_eq!(bloom.count(), 1);
}
