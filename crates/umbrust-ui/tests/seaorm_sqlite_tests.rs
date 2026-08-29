use umbrust_ui::auth::AuthManager;
use umbrust_ui::storage::{SeaOrmStorage, StudioStorage, UserRole};

#[tokio::test]
async fn test_seaorm_sqlite_storage_integration() {
    let db_url = "sqlite::memory:";
    let storage = SeaOrmStorage::connect(db_url)
        .await
        .expect("Failed to connect to in-memory SQLite via SeaORM");

    // 1. Verify default seeded admin account
    let admin = storage
        .get_user_by_email("admin@umbrust.io")
        .await
        .expect("Query failed")
        .expect("Admin should be seeded");
    assert_eq!(admin.role, UserRole::Admin);

    // 2. Create operator account
    let pass_hash = AuthManager::hash_password("operatorPass123").unwrap();
    let operator = storage
        .create_user("operator@test.com", &pass_hash, UserRole::Operator)
        .await
        .expect("Create operator failed");
    assert_eq!(operator.email, "operator@test.com");
    assert_eq!(operator.role, UserRole::Operator);

    // 3. Update user role
    storage
        .update_user_role(operator.id, UserRole::Viewer)
        .await
        .expect("Update role failed");
    let updated = storage
        .get_user_by_email("operator@test.com")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.role, UserRole::Viewer);

    // 4. List all users
    let all_users = storage.list_users().await.expect("List users failed");
    assert!(all_users.len() >= 2);

    // 5. Spiders CRUD
    let spider = storage
        .save_spider("Custom Spider", "version: 1", admin.id)
        .await
        .expect("Save spider failed");
    assert_eq!(spider.name, "Custom Spider");

    let loaded = storage
        .get_spider(spider.id)
        .await
        .expect("Get spider failed")
        .expect("Spider exists");
    assert_eq!(loaded.name, "Custom Spider");

    let spiders = storage.list_spiders().await.expect("List spiders failed");
    assert!(spiders.iter().any(|s| s.id == spider.id));

    // 6. Crawl Runs lifecycle
    let run = storage
        .record_run_start(spider.id)
        .await
        .expect("Start run failed");
    assert_eq!(run.status, "running");

    storage
        .record_run_end(run.id, 100, 0)
        .await
        .expect("End run failed");
    let runs = storage
        .list_runs(Some(spider.id))
        .await
        .expect("List runs failed");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].status, "completed");
    assert_eq!(runs[0].items_count, 100);

    // 7. Delete spider
    storage
        .delete_spider(spider.id)
        .await
        .expect("Delete spider failed");
    assert!(storage.get_spider(spider.id).await.unwrap().is_none());
}
