//! Purchase Commands

use chrono::NaiveDate;
use serde::Deserialize;
use uuid::Uuid;

/// Create PR Command
#[derive(Debug, Clone, Deserialize)]
pub struct CreatePRCommand {
    pub requester_id: String,
    pub requester_name: String,
    pub department: Option<String>,
    pub notes: Option<String>,
    pub line_items: Vec<PRLineItemInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PRLineItemInput {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub requested_quantity: i64,
    pub unit: Option<String>,
    pub notes: Option<String>,
}

/// Approve/Reject PR Command
#[derive(Debug, Clone, Deserialize)]
pub struct ApprovePRCommand {
    pub approver_id: String,
}

/// Create PO Command
#[derive(Debug, Clone, Deserialize)]
pub struct CreatePOCommand {
    pub pr_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: String,
    pub supplier_contact: Option<String>,
    pub warehouse_id: Uuid,
    pub order_date: NaiveDate,
    pub expected_delivery_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub line_items: Vec<POLineItemInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct POLineItemInput {
    pub sku_id: Uuid,
    pub ordered_quantity: i64,
    pub unit_price: i64,
    pub unit: Option<String>,
}

/// Update PO Status Command
#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePOStatusCommand {
    pub status: String,
}

/// Create GR Command
#[derive(Debug, Clone, Deserialize)]
pub struct CreateGRCommand {
    pub po_id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub received_by: String,
    pub notes: Option<String>,
    pub line_items: Vec<GRLineItemInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GRLineItemInput {
    pub sku_id: Uuid,
    pub received_quantity: i64,
    pub unit: Option<String>,
    pub condition_notes: Option<String>,
    /// SN ที่รับเข้าคลัง — ถ้าระบุ ต้องมีจำนวนเท่ากับ received_quantity
    #[serde(default)]
    pub serial_numbers: Vec<String>,
}
