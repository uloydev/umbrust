use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::StudioError;
use crate::storage::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // User ID (Uuid string)
    pub email: String,
    pub role: UserRole,
    pub iss: String,
    pub aud: String,
    pub exp: usize,
}

pub struct AuthManager {
    jwt_secret: String,
}

impl AuthManager {
    pub fn new(secret: &str) -> Self {
        Self {
            jwt_secret: secret.to_string(),
        }
    }

    pub fn hash_password(password: &str) -> Result<String, StudioError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| StudioError::Internal(format!("Failed to hash password: {}", e)))
    }

    pub fn verify_password(hash: &str, password: &str) -> bool {
        let parsed_hash = match PasswordHash::new(hash) {
            Ok(h) => h,
            Err(_) => return false,
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok()
    }

    pub fn create_jwt(
        &self,
        user_id: Uuid,
        email: &str,
        role: UserRole,
    ) -> Result<String, StudioError> {
        let exp = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role,
            iss: "umbrust-studio".to_string(),
            aud: "umbrust-users".to_string(),
            exp,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| StudioError::Internal(format!("JWT encoding error: {}", e)))
    }

    pub fn decode_jwt(&self, token: &str) -> Result<Claims, StudioError> {
        let mut validation = Validation::default();
        validation.set_issuer(&["umbrust-studio"]);
        validation.set_audience(&["umbrust-users"]);

        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(|_| StudioError::Auth("Invalid or expired token".into()))
    }
}

/// Extractor for authenticated requests
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: UserRole,
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = StudioError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let headers: &HeaderMap = &parts.headers;
        let auth_header = headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| StudioError::Auth("Missing Authorization header".into()))?;

        if !auth_header.starts_with("Bearer ") {
            return Err(StudioError::Auth("Invalid Bearer token prefix".into()));
        }

        let token = &auth_header[7..];

        // Retrieve AuthManager from extension or fallback
        let auth_mgr = parts
            .extensions
            .get::<std::sync::Arc<AuthManager>>()
            .cloned()
            .ok_or_else(|| StudioError::Internal("AuthManager extension missing".into()))?;

        let claims = auth_mgr.decode_jwt(token)?;
        let id = Uuid::parse_str(&claims.sub)
            .map_err(|_| StudioError::Auth("Malformed user id in token".into()))?;

        Ok(AuthUser {
            id,
            email: claims.email,
            role: claims.role,
        })
    }
}
