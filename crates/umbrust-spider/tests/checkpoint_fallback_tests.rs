use umbrust_spider::checkpoint::CrawlCheckpoint;

#[tokio::test]
async fn test_checkpoint_rename_fallback_and_invalid_load() {
    let cp = CrawlCheckpoint::new("cp_fallback");
    let dest_dir = std::env::temp_dir().join(format!("cp_sub_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dest_dir);
    let target_file = dest_dir.join("checkpoint.json");

    // Save async and sync
    assert!(cp.save_to_file(&target_file).is_ok());
    assert!(cp.save_to_file_async(target_file.clone()).await.is_ok());

    // Load valid
    assert!(CrawlCheckpoint::load_from_file(&target_file).is_ok());

    // Load invalid JSON
    let invalid_file = dest_dir.join("invalid.json");
    std::fs::write(&invalid_file, b"not json").unwrap();
    assert!(CrawlCheckpoint::load_from_file(&invalid_file).is_err());

    // Clean up
    let _ = std::fs::remove_dir_all(&dest_dir);
}
