use umbrust_cluster::bloom::DistributedBloomFilter;

#[tokio::test]
async fn test_bloom_filter_saturation_and_config() {
    let filter = DistributedBloomFilter::new(5000, 0.005);
    let (items, rate) = filter.config();
    assert_eq!(items, 5000);
    assert!((rate - 0.005).abs() < f64::EPSILON);

    for i in 0..50 {
        let u = format!("https://example.com/unique-{}", i);
        assert!(!filter.contains_or_insert(&u).await);
        assert!(filter.contains_or_insert(&u).await);
    }
    assert_eq!(filter.count(), 50);
}
