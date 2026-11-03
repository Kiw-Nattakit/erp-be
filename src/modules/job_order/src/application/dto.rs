//! Data Transfer Objects

use chrono::NaiveDate;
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
    /// ผู้รับผิดชอบ (employees.id)
    #[serde(default)]
    pub assignee_id: Option<Uuid>,
    /// กำหนดเสร็จ (YYYY-MM-DD)
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
}

fn default_priority() -> i32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobOrderDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<i32>,
    #[serde(default)]
    pub assignee_id: Option<Uuid>,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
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
    /// `Issue` (เบิก) หรือ `Return` (คืน)
    pub transaction_type: String,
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
    pub assignee_id: Option<Uuid>,
    /// ชื่อผู้รับผิดชอบ (เติมจากตาราง employees)
    pub assignee_name: Option<String>,
    pub due_date: Option<String>,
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
            assignee_id: order.assignee_id,
            assignee_name: None,
            due_date: order.due_date.map(|date| date.to_string()),
            created_at: order.created_at.to_rfc3339(),
            updated_at: order.updated_at.to_rfc3339(),
        }
    }
}

/// พนักงานที่มอบหมายงานได้ (สำหรับ dropdown ในหน้า UI)
#[derive(Debug, Clone, Serialize)]
pub struct AssignableEmployeeResponse {
    pub id: Uuid,
    pub employee_number: String,
    pub full_name: String,
}

/// หนึ่งบรรทัดของใบคืนอะไหล่
#[derive(Debug, Clone, Deserialize)]
pub struct ReturnMaterialItemDto {
    pub sku_id: Uuid,
    pub quantity: f64,
}

/// `POST /api/modules/job-orders/:id/returns`
#[derive(Debug, Clone, Deserialize)]
pub struct ReturnMaterialsDto {
    pub warehouse_id: Uuid,
    pub items: Vec<ReturnMaterialItemDto>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

impl From<&CreateJobOrderDto> for Priority {
    fn from(dto: &CreateJobOrderDto) -> Self {
        Priority::from_i32(dto.priority)
    }
}
