//! Data Transfer Objects

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entity::{JobOrder, Priority};

#[derive(Debug, Clone, Deserialize)]
pub struct CreateJobOrderDto {
    pub order_number: String,
    pub title: String,
    pub description: Option<String>,
    /// 0 = Low, 1 = Normal, 2 = High, 3 = Critical
    #[serde(default = "default_priority")]
    pub priority: i32,
}

fn default_priority() -> i32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobOrderDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobOrderStatusDto {
    pub status: String,
}

/// หนึ่งบรรทัดของใบเบิกอะไหล่
#[derive(Debug, Clone, Deserialize)]
pub struct IssueMaterialItemDto {
    pub sku_id: Uuid,
    pub quantity: f64,
}

/// `POST /api/modules/job-orders/:id/issues`
#[derive(Debug, Clone, Deserialize)]
pub struct IssueMaterialsDto {
    pub warehouse_id: Uuid,
    pub items: Vec<IssueMaterialItemDto>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

/// ผลลัพธ์การเบิก: ยอดคงเหลือหลังตัดของแต่ละ SKU
#[derive(Debug, Clone, Serialize)]
pub struct IssuedMaterialResponse {
    pub sku_id: Uuid,
    pub sku_code: String,
    pub sku_name: String,
    pub warehouse_code: String,
    pub quantity_after: f64,
}

/// รายการที่เบิกไปแล้วของใบสั่งงาน (อ่านจาก ledger)
#[derive(Debug, Clone, Serialize)]
pub struct MaterialIssueResponse {
    pub transaction_id: Uuid,
    pub transaction_number: String,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: f64,
    pub notes: Option<String>,
    pub created_by: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobOrderResponse {
    pub id: Uuid,
    pub order_number: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&JobOrder> for JobOrderResponse {
    fn from(order: &JobOrder) -> Self {
        Self {
            id: order.id,
            order_number: order.order_number.clone(),
            title: order.title.clone(),
            description: order.description.clone(),
            status: order.status.as_str().to_string(),
            priority: order.priority.as_i32(),
            created_at: order.created_at.to_rfc3339(),
            updated_at: order.updated_at.to_rfc3339(),
        }
    }
}

impl From<&CreateJobOrderDto> for Priority {
    fn from(dto: &CreateJobOrderDto) -> Self {
        Priority::from_i32(dto.priority)
    }
}
