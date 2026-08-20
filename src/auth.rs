//! Authentication Module - JWT
//!
//! JWT authentication for the API with configurable secret.

use serde::{Deserialize, Serialize};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid token")]
    InvalidToken,
    #[error("Token expired")]
    ExpiredToken,
    #[error("Token creation failed")]
    TokenCreationFailed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub role: String,
    pub modules: Vec<String>,
    pub warehouse_access: Vec<String>,
}

impl Claims {
    pub fn new(user_id: &str, role: &str, modules: Vec<String>, warehouse_access: Vec<String>, expiration_hours: i64) -> Self {
        let now = Utc::now();
        Self {
            sub: user_id.to_string(),
            exp: (now + Duration::hours(expiration_hours)).timestamp(),
            iat: now.timestamp(),
            role: role.to_string(),
            modules,
            warehouse_access,
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn can_access(&self, module: &str) -> bool {
        self.is_admin() || self.modules.contains(&module.to_string())
    }

    pub fn can_access_warehouse(&self, warehouse_id: &str) -> bool {
        self.is_admin() || self.warehouse_access.contains(&warehouse_id.to_string())
    }
}

/// Create JWT token with configurable secret
pub fn create_token(user_id: &str, role: &str, modules: Vec<String>, warehouse_access: Vec<String>, secret: &str, expiration_hours: i64) -> Result<String, AuthError> {
    let claims = Claims::new(user_id, role, modules, warehouse_access, expiration_hours);
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|_| AuthError::TokenCreationFailed)
}

/// Validate JWT token with configurable secret
pub fn validate_token(token: &str, secret: &str) -> Result<Claims, AuthError> {
    decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &Validation::default())
        .map(|data| data.claims)
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::ExpiredToken,
            _ => AuthError::InvalidToken,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET: &str = "test_secret_key_for_unit_tests_only";

    #[test]
    fn test_token_roundtrip() {
        let token = create_token("user1", "admin", vec!["inventory".to_string()], vec![], TEST_SECRET, 24).unwrap();
        let claims = validate_token(&token, TEST_SECRET).unwrap();
        assert_eq!(claims.sub, "user1");
        assert!(claims.is_admin());
    }

    #[test]
    fn test_module_access() {
        let claims = Claims::new("user1", "user", vec!["inventory".to_string()], vec![], 24);
        assert!(claims.can_access("inventory"));
        assert!(!claims.can_access("hrm"));
    }

    #[test]
    fn test_warehouse_access() {
        let claims = Claims::new("user1", "user", vec![], vec!["wh-001".to_string(), "wh-002".to_string()], 24);
        assert!(claims.can_access_warehouse("wh-001"));
        assert!(!claims.can_access_warehouse("wh-003"));
    }
}
