//! Warehouse Data Transfer Objects

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::domain::Warehouse;

/// Response DTO for warehouse data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Warehouse> for WarehouseResponse {
    fn from(warehouse: Warehouse) -> Self {
        Self {
            id: warehouse.id,
            code: warehouse.code,
            name: warehouse.name,
            address: warehouse.address,
            is_active: warehouse.is_active,
            created_at: warehouse.created_at,
            updated_at: warehouse.updated_at,
        }
    }
}

/// Response DTO for paginated warehouse list
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedWarehouseResponse {
    pub data: Vec<WarehouseResponse>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl PaginatedWarehouseResponse {
    pub fn new(data: Vec<Warehouse>, total: i64, page: u32, page_size: u32) -> Self {
        let total_pages = if page_size > 0 {
            ((total as f64) / (page_size as f64)).ceil() as u32
        } else {
            0
        };
        
        Self {
            data: data.into_iter().map(WarehouseResponse::from).collect(),
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

/// Response for warehouse creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWarehouseResponse {
    pub warehouse: WarehouseResponse,
    pub message: String,
}

/// Response for warehouse update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWarehouseResponse {
    pub warehouse: WarehouseResponse,
    pub message: String,
}

/// Response for warehouse deletion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteWarehouseResponse {
    pub id: Uuid,
    pub message: String,
}
