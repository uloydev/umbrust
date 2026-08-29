use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::error::StudioError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Operator,
    Viewer,
}

impl UserRole {
    pub fn can_write_spiders(&self) -> bool {
        matches!(self, UserRole::Admin | UserRole::Operator)
    }

    pub fn can_execute_spiders(&self) -> bool {
        matches!(self, UserRole::Admin | UserRole::Operator)
    }

    pub fn can_manage_users(&self) -> bool {
        matches!(self, UserRole::Admin)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub id: Uuid,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiderRecord {
    pub id: Uuid,
    pub name: String,
    pub config_yaml: String,
    pub created_by: Uuid,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: Uuid,
    pub spider_id: Uuid,
    pub status: String,
    pub items_count: usize,
    pub errors_count: usize,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[async_trait]
pub trait StudioStorage: Send + Sync {
    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRecord>, StudioError>;
    async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
        role: UserRole,
    ) -> Result<UserRecord, StudioError>;
    async fn update_user_role(&self, user_id: Uuid, role: UserRole) -> Result<(), StudioError>;
    async fn list_users(&self) -> Result<Vec<UserRecord>, StudioError>;

    async fn list_spiders(&self) -> Result<Vec<SpiderRecord>, StudioError>;
    async fn get_spider(&self, id: Uuid) -> Result<Option<SpiderRecord>, StudioError>;
    async fn save_spider(
        &self,
        name: &str,
        config_yaml: &str,
        user_id: Uuid,
    ) -> Result<SpiderRecord, StudioError>;
    async fn delete_spider(&self, id: Uuid) -> Result<(), StudioError>;

    async fn record_run_start(&self, spider_id: Uuid) -> Result<RunRecord, StudioError>;
    async fn record_run_end(
        &self,
        run_id: Uuid,
        items: usize,
        errors: usize,
    ) -> Result<(), StudioError>;
    async fn list_runs(&self, spider_id: Option<Uuid>) -> Result<Vec<RunRecord>, StudioError>;
}

/// In-Memory Thread-Safe Storage for Zero-Config Local Development & Unit Tests
#[derive(Default, Clone)]
pub struct InMemoryStorage {
    users: Arc<RwLock<HashMap<String, UserRecord>>>,
    spiders: Arc<RwLock<HashMap<Uuid, SpiderRecord>>>,
    runs: Arc<RwLock<HashMap<Uuid, RunRecord>>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl StudioStorage for InMemoryStorage {
    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRecord>, StudioError> {
        let users = self.users.read().await;
        Ok(users.get(email).cloned())
    }

    async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
        role: UserRole,
    ) -> Result<UserRecord, StudioError> {
        let mut users = self.users.write().await;
        if users.contains_key(email) {
            return Err(StudioError::BadRequest("User already exists".into()));
        }

        let record = UserRecord {
            id: Uuid::new_v4(),
            email: email.to_string(),
            password_hash: password_hash.to_string(),
            role,
            created_at: Utc::now(),
        };

        users.insert(email.to_string(), record.clone());
        Ok(record)
    }

    async fn update_user_role(&self, user_id: Uuid, role: UserRole) -> Result<(), StudioError> {
        let mut users = self.users.write().await;
        for user in users.values_mut() {
            if user.id == user_id {
                user.role = role;
                return Ok(());
            }
        }
        Err(StudioError::NotFound("User not found".into()))
    }

    async fn list_users(&self) -> Result<Vec<UserRecord>, StudioError> {
        let users = self.users.read().await;
        Ok(users.values().cloned().collect())
    }

    async fn list_spiders(&self) -> Result<Vec<SpiderRecord>, StudioError> {
        let spiders = self.spiders.read().await;
        Ok(spiders.values().cloned().collect())
    }

    async fn get_spider(&self, id: Uuid) -> Result<Option<SpiderRecord>, StudioError> {
        let spiders = self.spiders.read().await;
        Ok(spiders.get(&id).cloned())
    }

    async fn save_spider(
        &self,
        name: &str,
        config_yaml: &str,
        user_id: Uuid,
    ) -> Result<SpiderRecord, StudioError> {
        let mut spiders = self.spiders.write().await;
        let id = Uuid::new_v4();
        let record = SpiderRecord {
            id,
            name: name.to_string(),
            config_yaml: config_yaml.to_string(),
            created_by: user_id,
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        spiders.insert(id, record.clone());
        Ok(record)
    }

    async fn delete_spider(&self, id: Uuid) -> Result<(), StudioError> {
        let mut spiders = self.spiders.write().await;
        spiders
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| StudioError::NotFound("Spider not found".into()))
    }

    async fn record_run_start(&self, spider_id: Uuid) -> Result<RunRecord, StudioError> {
        let mut runs = self.runs.write().await;
        let id = Uuid::new_v4();
        let record = RunRecord {
            id,
            spider_id,
            status: "running".to_string(),
            items_count: 0,
            errors_count: 0,
            started_at: Utc::now(),
            ended_at: None,
        };
        runs.insert(id, record.clone());
        Ok(record)
    }

    async fn record_run_end(
        &self,
        run_id: Uuid,
        items: usize,
        errors: usize,
    ) -> Result<(), StudioError> {
        let mut runs = self.runs.write().await;
        if let Some(run) = runs.get_mut(&run_id) {
            run.status = if errors == 0 {
                "completed".into()
            } else {
                "failed".into()
            };
            run.items_count = items;
            run.errors_count = errors;
            run.ended_at = Some(Utc::now());
            Ok(())
        } else {
            Err(StudioError::NotFound("Run not found".into()))
        }
    }

    async fn list_runs(&self, spider_id: Option<Uuid>) -> Result<Vec<RunRecord>, StudioError> {
        let runs = self.runs.read().await;
        let mut res: Vec<RunRecord> = runs
            .values()
            .filter(|r| spider_id.map_or(true, |sid| r.spider_id == sid))
            .cloned()
            .collect();
        res.sort_by_key(|r| std::cmp::Reverse(r.started_at));
        Ok(res)
    }
}
