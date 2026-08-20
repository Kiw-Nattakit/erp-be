//! SKU Queries (Input DTOs for read operations)

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Query to get a single SKU by ID
#[derive(Debug, Clone, Deserialize)]
pub struct GetSkuQuery {
    pub id: Uuid,
}

/// Query to get a single SKU by code
#[derive(Debug, Clone, Deserialize)]
pub struct GetSkuByCodeQuery {
    pub code: String,
}

/// Query to list all SKUs
#[derive(Debug, Clone, Deserialize)]
pub struct ListSkusQuery {
    pub active_only: Option<bool>,
    pub category: Option<String>,
    pub search: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl Default for ListSkusQuery {
    fn default() -> Self {
        Self {
            active_only: Some(true),
            category: None,
            search: None,
            page: Some(1),
            page_size: Some(100),
        }
    }
}
