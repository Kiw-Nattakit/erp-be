//! SKU Data Transfer Objects

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::domain::{Sku, Quantity};

/// Response DTO for SKU data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkuResponse {
    pub id: Uuid,
    pub sku_code: String,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub category: Option<String>,
    pub reorder_point: i64,
    pub safety_stock: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Sku> for SkuResponse {
    fn from(sku: Sku) -> Self {
        Self {
            id: sku.id,
            sku_code: sku.sku_code.value().to_string(),
            name: sku.name,
            description: sku.description,
            unit: sku.unit,
            category: sku.category,
            reorder_point: sku.reorder_point.value(),
            safety_stock: sku.safety_stock.value(),
            is_active: sku.is_active,
            created_at: sku.created_at,
            updated_at: sku.updated_at,
        }
    }
}

/// Response DTO for paginated SKU list
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedSkuResponse {
    pub data: Vec<SkuResponse>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl PaginatedSkuResponse {
    pub fn new(data: Vec<Sku>, total: i64, page: u32, page_size: u32) -> Self {
        let total_pages = if page_size > 0 {
            ((total as f64) / (page_size as f64)).ceil() as u32
        } else {
            0
        };
        
        Self {
            data: data.into_iter().map(SkuResponse::from).collect(),
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

/// Response for SKU creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSkuResponse {
    pub sku: SkuResponse,
    pub message: String,
}

/// Response for SKU update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSkuResponse {
    pub sku: SkuResponse,
    pub message: String,
}

/// Response for SKU deletion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteSkuResponse {
    pub id: Uuid,
    pub message: String,
}
