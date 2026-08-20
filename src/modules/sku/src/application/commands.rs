//! SKU Commands (Input DTOs for write operations)

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Command to create a new SKU
#[derive(Debug, Clone, Deserialize)]
pub struct CreateSkuCommand {
    pub sku_code: String,
    pub name: String,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub category: Option<String>,
    pub reorder_point: Option<i64>,
    pub safety_stock: Option<i64>,
}

impl CreateSkuCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.sku_code.trim().is_empty() {
            return Err("SKU code is required".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("SKU name is required".to_string());
        }
        Ok(())
    }
}

/// Command to update an existing SKU
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSkuCommand {
    pub name: Option<String>,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub category: Option<String>,
    pub reorder_point: Option<i64>,
    pub safety_stock: Option<i64>,
}

impl UpdateSkuCommand {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(name) = &self.name {
            if name.trim().is_empty() {
                return Err("SKU name cannot be empty".to_string());
            }
        }
        Ok(())
    }
}

/// Command to delete (deactivate) a SKU
#[derive(Debug, Clone, Deserialize)]
pub struct DeleteSkuCommand {
    pub id: Uuid,
    pub force: bool,
}
