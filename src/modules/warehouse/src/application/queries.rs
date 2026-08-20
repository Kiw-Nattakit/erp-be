//! Warehouse Queries (Input DTOs for read operations)

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Query to get a single warehouse by ID
#[derive(Debug, Clone, Deserialize)]
pub struct GetWarehouseQuery {
    pub id: Uuid,
}

impl GetWarehouseQuery {
    pub fn validate(&self) -> Result<(), String> {
        if self.id == Uuid::nil() {
            return Err("Invalid warehouse ID".to_string());
        }
        Ok(())
    }
}

/// Query to get a single warehouse by code
#[derive(Debug, Clone, Deserialize)]
pub struct GetWarehouseByCodeQuery {
    pub code: String,
}

impl GetWarehouseByCodeQuery {
    pub fn validate(&self) -> Result<(), String> {
        if self.code.trim().is_empty() {
            return Err("Warehouse code is required".to_string());
        }
        Ok(())
    }
}

/// Query to list all warehouses
#[derive(Debug, Clone, Deserialize)]
pub struct ListWarehousesQuery {
    pub active_only: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl Default for ListWarehousesQuery {
    fn default() -> Self {
        Self {
            active_only: Some(true),
            page: Some(1),
            page_size: Some(100),
        }
    }
}
