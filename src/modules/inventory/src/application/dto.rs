//! Data Transfer Objects

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::InventoryItem;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateItemDto {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub quantity: i32,
    pub location: String,
    pub warehouse_id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateItemDto {
    pub name: String,
    pub description: Option<String>,
    pub location: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemResponse {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub quantity: i32,
    pub location: String,
    pub warehouse_id: Uuid,
}

impl From<&InventoryItem> for ItemResponse {
    fn from(item: &InventoryItem) -> Self {
        Self {
            id: item.id,
            sku: item.sku.value().to_string(),
            name: item.name.clone(),
            description: item.description.clone(),
            quantity: item.quantity.value(),
            location: item.location.clone(),
            warehouse_id: item.warehouse_id,
        }
    }
}
