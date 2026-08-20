//! Common types used across all modules.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Application UUID type.
pub type AppUuid = Uuid;

/// Application DateTime type.
pub type AppDateTime = DateTime<Utc>;

/// Generate a new UUID.
pub fn new_uuid() -> AppUuid {
    Uuid::new_v4()
}

/// Convert a string to UUID.
pub fn parse_uuid(s: &str) -> Result<AppUuid, uuid::Error> {
    Uuid::parse_str(s)
}

/// DTO for returning entity IDs in API responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityIdResponse {
    pub id: AppUuid,
}

impl EntityIdResponse {
    pub fn new(id: AppUuid) -> Self {
        Self { id }
    }
}
