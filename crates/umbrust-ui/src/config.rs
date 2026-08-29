use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioConfig {
    pub host: String,
    pub port: u16,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    pub jwt_secret: String,
    pub allow_anonymous_localhost: bool,
}

impl Default for StudioConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            database_url: None,
            redis_url: None,
            jwt_secret: "umbrust-default-dev-secret-key-do-not-use-in-prod".to_string(),
            allow_anonymous_localhost: true,
        }
    }
}
