//! Warehouse Commands (Input DTOs for write operations)

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Command to create a new warehouse
#[derive(Debug, Clone, Deserialize)]
pub struct CreateWarehouseCommand {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

impl CreateWarehouseCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.code.trim().is_empty() {
            return Err("Warehouse code is required".to_string());
        }
        if self.code.len() < 2 || self.code.len() > 50 {
            return Err("Warehouse code must be between 2 and 50 characters".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("Warehouse name is required".to_string());
        }
        Ok(())
    }
}

/// Command to update an existing warehouse
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateWarehouseCommand {
    pub name: String,
    pub address: Option<String>,
}

impl UpdateWarehouseCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Warehouse name is required".to_string());
        }
        Ok(())
    }
}

/// Command to delete (deactivate) a warehouse
#[derive(Debug, Clone, Deserialize)]
pub struct DeleteWarehouseCommand {
    pub id: Uuid,
    pub force: bool, // If true, force delete even with inventory
}

impl DeleteWarehouseCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.id == Uuid::nil() {
            return Err("Invalid warehouse ID".to_string());
        }
        Ok(())
    }
}
