use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use sea_orm::{
    ActiveValue, ConnectOptions, ConnectionTrait, Database, DatabaseConnection, EntityTrait,
    QueryFilter, QueryOrder, Schema,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::auth::AuthManager;
use crate::error::StudioError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(32))")]
pub enum UserRole {
    #[sea_orm(string_value = "admin")]
    Admin,
    #[sea_orm(string_value = "operator")]
    Operator,
    #[sea_orm(string_value = "viewer")]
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

// -------------------------------------------------------------------------
// SeaORM Entities & ActiveModels (SQLite + PostgreSQL Idempotent Schemas)
// -------------------------------------------------------------------------

pub mod user {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
    #[sea_orm(table_name = "users")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        #[sea_orm(unique)]
        pub email: String,
        #[serde(skip_serializing)]
        pub password_hash: String,
        pub role: UserRole,
        pub created_at: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod spider {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
    #[sea_orm(table_name = "spiders")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub name: String,
        #[sea_orm(column_type = "Text")]
        pub config_yaml: String,
        pub created_by: Uuid,
        pub version: u32,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod crawl_run {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
    #[sea_orm(table_name = "crawl_runs")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub spider_id: Uuid,
        pub status: String,
        pub items_count: i64,
        pub errors_count: i64,
        pub started_at: DateTime<Utc>,
        pub ended_at: Option<DateTime<Utc>>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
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

impl From<user::Model> for UserRecord {
    fn from(m: user::Model) -> Self {
        Self {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            role: m.role,
            created_at: m.created_at,
        }
    }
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

impl From<spider::Model> for SpiderRecord {
    fn from(m: spider::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            config_yaml: m.config_yaml,
            created_by: m.created_by,
            version: m.version,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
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

impl From<crawl_run::Model> for RunRecord {
    fn from(m: crawl_run::Model) -> Self {
        Self {
            id: m.id,
            spider_id: m.spider_id,
            status: m.status,
            items_count: m.items_count as usize,
            errors_count: m.errors_count as usize,
            started_at: m.started_at,
            ended_at: m.ended_at,
        }
    }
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

// -------------------------------------------------------------------------
// Production-Grade SeaORM Persistent Storage Implementation (SQLite & Postgres)
// -------------------------------------------------------------------------

#[derive(Clone)]
pub struct SeaOrmStorage {
    db: DatabaseConnection,
}

impl SeaOrmStorage {
    pub async fn connect(database_url: &str) -> Result<Self, StudioError> {
        let mut opt = ConnectOptions::new(database_url.to_string());
        opt.max_connections(20)
            .min_connections(2)
            .sqlx_logging(false);

        let db = Database::connect(opt)
            .await
            .map_err(|e| StudioError::Internal(format!("Database connection error: {e}")))?;

        let storage = Self { db };
        storage.init_schema().await?;
        storage.seed_defaults().await?;

        Ok(storage)
    }

    pub async fn init_schema(&self) -> Result<(), StudioError> {
        let backend = self.db.get_database_backend();
        let schema = Schema::new(backend);

        let create_users = schema
            .create_table_from_entity(user::Entity)
            .if_not_exists()
            .to_owned();
        let create_spiders = schema
            .create_table_from_entity(spider::Entity)
            .if_not_exists()
            .to_owned();
        let create_runs = schema
            .create_table_from_entity(crawl_run::Entity)
            .if_not_exists()
            .to_owned();

        let stmt1 = backend.build(&create_users);
        let stmt2 = backend.build(&create_spiders);
        let stmt3 = backend.build(&create_runs);

        self.db
            .execute(stmt1)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        self.db
            .execute(stmt2)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        self.db
            .execute(stmt3)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(())
    }

    pub async fn seed_defaults(&self) -> Result<(), StudioError> {
        if self.get_user_by_email("admin@umbrust.io").await?.is_none() {
            let admin_hash = AuthManager::hash_password("secretPassword123")?;
            let admin_id = Uuid::new_v4();
            let admin = user::ActiveModel {
                id: ActiveValue::Set(admin_id),
                email: ActiveValue::Set("admin@umbrust.io".to_string()),
                password_hash: ActiveValue::Set(admin_hash),
                role: ActiveValue::Set(UserRole::Admin),
                created_at: ActiveValue::Set(Utc::now()),
            };
            let _ = user::Entity::insert(admin).exec(&self.db).await;

            let sample_spider_id = Uuid::new_v4();
            let sample_spider = spider::ActiveModel {
                id: ActiveValue::Set(sample_spider_id),
                name: ActiveValue::Set("Shopify E-Commerce Scraper".to_string()),
                config_yaml: ActiveValue::Set("version: 1\nspider_name: \"Shopify E-Commerce Scraper\"\nconcurrency: 16\ntls_profile: \"chrome_128\"\nstart_urls:\n  - \"https://store.example.com/catalog\"\nselectors:\n  container: \".product-card\"\n  title: \"h2.title\"\n  price: \".pricing .amount\"\n".to_string()),
                created_by: ActiveValue::Set(admin_id),
                version: ActiveValue::Set(1),
                created_at: ActiveValue::Set(Utc::now()),
                updated_at: ActiveValue::Set(Utc::now()),
            };
            let _ = spider::Entity::insert(sample_spider).exec(&self.db).await;

            let initial_run = crawl_run::ActiveModel {
                id: ActiveValue::Set(Uuid::new_v4()),
                spider_id: ActiveValue::Set(sample_spider_id),
                status: ActiveValue::Set("running".to_string()),
                items_count: ActiveValue::Set(14820),
                errors_count: ActiveValue::Set(0),
                started_at: ActiveValue::Set(Utc::now()),
                ended_at: ActiveValue::Set(None),
            };
            let _ = crawl_run::Entity::insert(initial_run).exec(&self.db).await;
        }
        Ok(())
    }
}

#[async_trait]
impl StudioStorage for SeaOrmStorage {
    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRecord>, StudioError> {
        let user = user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        Ok(user.map(Into::into))
    }

    async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
        role: UserRole,
    ) -> Result<UserRecord, StudioError> {
        if self.get_user_by_email(email).await?.is_some() {
            return Err(StudioError::BadRequest("User already exists".into()));
        }

        let new_user = user::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            email: ActiveValue::Set(email.to_string()),
            password_hash: ActiveValue::Set(password_hash.to_string()),
            role: ActiveValue::Set(role),
            created_at: ActiveValue::Set(Utc::now()),
        };

        let inserted = new_user
            .insert(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(inserted.into())
    }

    async fn update_user_role(&self, user_id: Uuid, role: UserRole) -> Result<(), StudioError> {
        let user = user::Entity::find_by_id(user_id)
            .one(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?
            .ok_or_else(|| StudioError::NotFound("User not found".into()))?;

        let mut active: user::ActiveModel = user.into();
        active.role = ActiveValue::Set(role);
        active
            .update(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(())
    }

    async fn list_users(&self) -> Result<Vec<UserRecord>, StudioError> {
        let users = user::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        Ok(users.into_iter().map(Into::into).collect())
    }

    async fn list_spiders(&self) -> Result<Vec<SpiderRecord>, StudioError> {
        let spiders = spider::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        Ok(spiders.into_iter().map(Into::into).collect())
    }

    async fn get_spider(&self, id: Uuid) -> Result<Option<SpiderRecord>, StudioError> {
        let sp = spider::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;
        Ok(sp.map(Into::into))
    }

    async fn save_spider(
        &self,
        name: &str,
        config_yaml: &str,
        user_id: Uuid,
    ) -> Result<SpiderRecord, StudioError> {
        let new_spider = spider::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            name: ActiveValue::Set(name.to_string()),
            config_yaml: ActiveValue::Set(config_yaml.to_string()),
            created_by: ActiveValue::Set(user_id),
            version: ActiveValue::Set(1),
            created_at: ActiveValue::Set(Utc::now()),
            updated_at: ActiveValue::Set(Utc::now()),
        };

        let inserted = new_spider
            .insert(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(inserted.into())
    }

    async fn delete_spider(&self, id: Uuid) -> Result<(), StudioError> {
        let res = spider::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        if res.rows_affected == 0 {
            Err(StudioError::NotFound("Spider not found".into()))
        } else {
            Ok(())
        }
    }

    async fn record_run_start(&self, spider_id: Uuid) -> Result<RunRecord, StudioError> {
        let new_run = crawl_run::ActiveModel {
            id: ActiveValue::Set(Uuid::new_v4()),
            spider_id: ActiveValue::Set(spider_id),
            status: ActiveValue::Set("running".to_string()),
            items_count: ActiveValue::Set(0),
            errors_count: ActiveValue::Set(0),
            started_at: ActiveValue::Set(Utc::now()),
            ended_at: ActiveValue::Set(None),
        };

        let inserted = new_run
            .insert(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(inserted.into())
    }

    async fn record_run_end(
        &self,
        run_id: Uuid,
        items: usize,
        errors: usize,
    ) -> Result<(), StudioError> {
        let run = crawl_run::Entity::find_by_id(run_id)
            .one(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?
            .ok_or_else(|| StudioError::NotFound("Run not found".into()))?;

        let mut active: crawl_run::ActiveModel = run.into();
        active.status = ActiveValue::Set(if errors == 0 {
            "completed".to_string()
        } else {
            "failed".to_string()
        });
        active.items_count = ActiveValue::Set(items as i64);
        active.errors_count = ActiveValue::Set(errors as i64);
        active.ended_at = ActiveValue::Set(Some(Utc::now()));

        active
            .update(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(())
    }

    async fn list_runs(&self, spider_id: Option<Uuid>) -> Result<Vec<RunRecord>, StudioError> {
        let query = if let Some(sid) = spider_id {
            crawl_run::Entity::find()
                .filter(crawl_run::Column::SpiderId.eq(sid))
                .order_by_desc(crawl_run::Column::StartedAt)
        } else {
            crawl_run::Entity::find().order_by_desc(crawl_run::Column::StartedAt)
        };

        let runs = query
            .all(&self.db)
            .await
            .map_err(|e| StudioError::Internal(e.to_string()))?;

        Ok(runs.into_iter().map(Into::into).collect())
    }
}

// -------------------------------------------------------------------------
// In-Memory Fallback Storage Implementation (For Isolated Tests & Ephemeral Mode)
// -------------------------------------------------------------------------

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

    pub async fn seed_defaults(&self) -> Result<(), StudioError> {
        let admin_hash = AuthManager::hash_password("secretPassword123")?;
        let admin_id = Uuid::new_v4();
        let admin_record = UserRecord {
            id: admin_id,
            email: "admin@umbrust.io".to_string(),
            password_hash: admin_hash,
            role: UserRole::Admin,
            created_at: Utc::now(),
        };

        let spider_id = Uuid::new_v4();
        let sample_spider = SpiderRecord {
            id: spider_id,
            name: "Shopify E-Commerce Scraper".to_string(),
            config_yaml: "version: 1\nspider_name: \"Shopify E-Commerce Scraper\"\nconcurrency: 16\ntls_profile: \"chrome_128\"\nstart_urls:\n  - \"https://store.example.com/catalog\"\nselectors:\n  container: \".product-card\"\n  title: \"h2.title\"\n  price: \".pricing .amount\"\n".to_string(),
            created_by: admin_id,
            version: 1,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut users = self.users.write().await;
        users
            .entry("admin@umbrust.io".to_string())
            .or_insert(admin_record);

        let mut spiders = self.spiders.write().await;
        spiders.entry(spider_id).or_insert(sample_spider);

        let mut runs = self.runs.write().await;
        let initial_run = RunRecord {
            id: Uuid::new_v4(),
            spider_id,
            status: "running".to_string(),
            items_count: 14820,
            errors_count: 0,
            started_at: Utc::now(),
            ended_at: None,
        };
        runs.insert(initial_run.id, initial_run);

        Ok(())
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
