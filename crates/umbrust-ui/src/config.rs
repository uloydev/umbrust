use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioConfig {
    pub host: String,
    pub port: u16,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    pub jwt_secret: String,
    pub allow_anonymous_localhost: bool,
    pub cors_allowed_origins: Vec<String>,
}

impl StudioConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(host) = std::env::var("UMBRUST_STUDIO_HOST") {
            config.host = host;
        }
        if let Ok(port_str) = std::env::var("UMBRUST_STUDIO_PORT") {
            if let Ok(port) = port_str.parse::<u16>() {
                config.port = port;
            }
        }
        if let Ok(db) = std::env::var("UMBRUST_STUDIO_DATABASE_URL") {
            if !db.trim().is_empty() {
                config.database_url = Some(db);
            }
        }
        if let Ok(redis) = std::env::var("UMBRUST_STUDIO_REDIS_URL") {
            if !redis.trim().is_empty() {
                config.redis_url = Some(redis);
            }
        }
        if let Ok(secret) = std::env::var("UMBRUST_STUDIO_JWT_SECRET") {
            if !secret.trim().is_empty() {
                config.jwt_secret = secret;
            }
        }
        if let Ok(origins) = std::env::var("UMBRUST_STUDIO_CORS_ORIGINS") {
            config.cors_allowed_origins = origins
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        config
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.jwt_secret.trim().len() < 16 {
            return Err("JWT secret must be at least 16 characters long for security.".to_string());
        }
        Ok(())
    }
}

impl Default for StudioConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            database_url: None,
            redis_url: None,
            jwt_secret: "umbrust-default-dev-secret-key-32-chars-long!".to_string(),
            allow_anonymous_localhost: true,
            cors_allowed_origins: vec![
                "http://localhost:8080".to_string(),
                "http://127.0.0.1:8080".to_string(),
            ],
        }
    }
}
