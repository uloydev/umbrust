use umbrust_cluster::bloom::DistributedBloomFilter;

#[tokio::test]
async fn test_bloom_default_and_hash() {
    let bloom = DistributedBloomFilter::default();
    let (exp, fp) = bloom.config();
    assert_eq!(exp, 1_000_000);
    assert!((fp - 0.001).abs() < f64::EPSILON);

    let h1 = DistributedBloomFilter::hash_key("https://example.com/1");
    let h2 = DistributedBloomFilter::hash_key("https://example.com/1");
    let h3 = DistributedBloomFilter::hash_key("https://example.com/2");
    assert_eq!(h1, h2);
    assert_ne!(h1, h3);
}
