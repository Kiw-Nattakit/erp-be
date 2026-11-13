//! Purchase DTOs

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::domain::{
    GRLineItem, GoodsReceipt, POLineItem, PRLineItem, PurchaseOrder, PurchaseRequisition,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PRLineItemResponse {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub requested_quantity: i64,
    pub unit: String,
    pub notes: Option<String>,
}

impl From<PRLineItem> for PRLineItemResponse {
    fn from(item: PRLineItem) -> Self {
        Self {
            id: item.id,
            sku_id: item.sku_id,
            warehouse_id: item.warehouse_id,
            requested_quantity: item.requested_quantity.value(),
            unit: item.unit,
            notes: item.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRequisitionResponse {
    pub id: Uuid,
    pub pr_number: String,
    pub requester_id: String,
    pub requester_name: String,
    pub department: Option<String>,
    pub status: String,
    pub line_items: Vec<PRLineItemResponse>,
    pub requested_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,
    pub notes: Option<String>,
}

impl From<PurchaseRequisition> for PurchaseRequisitionResponse {
    fn from(pr: PurchaseRequisition) -> Self {
        Self {
            id: pr.id,
            pr_number: pr.pr_number,
            requester_id: pr.requester_id,
            requester_name: pr.requester_name,
            department: pr.department,
            status: pr.status.as_str().to_string(),
            line_items: pr
                .line_items
                .into_iter()
                .map(PRLineItemResponse::from)
                .collect(),
            requested_at: pr.requested_at,
            approved_at: pr.approved_at,
            approved_by: pr.approved_by,
            notes: pr.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct POLineItemResponse {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub ordered_quantity: i64,
    pub received_quantity: i64,
    pub unit_price: i64,
    pub unit: String,
}

impl From<POLineItem> for POLineItemResponse {
    fn from(item: POLineItem) -> Self {
        Self {
            id: item.id,
            sku_id: item.sku_id,
            ordered_quantity: item.ordered_quantity.value(),
            received_quantity: item.received_quantity.value(),
            unit_price: item.unit_price,
            unit: item.unit,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderResponse {
    pub id: Uuid,
    pub po_number: String,
    pub pr_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: String,
    pub supplier_contact: Option<String>,
    pub warehouse_id: Uuid,
    pub status: String,
    pub order_date: NaiveDate,
    pub expected_delivery_date: Option<NaiveDate>,
    pub received_at: Option<DateTime<Utc>>,
    pub line_items: Vec<POLineItemResponse>,
    pub total_amount: i64,
    pub notes: Option<String>,
}

impl From<PurchaseOrder> for PurchaseOrderResponse {
    fn from(po: PurchaseOrder) -> Self {
        let total = po.total_amount();
        let line_items: Vec<POLineItemResponse> = po
            .line_items
            .into_iter()
            .map(POLineItemResponse::from)
            .collect();
        Self {
            id: po.id,
            po_number: po.po_number,
            pr_id: po.pr_id,
            supplier_id: po.supplier_id,
            supplier_name: po.supplier_name,
            supplier_contact: po.supplier_contact,
            warehouse_id: po.warehouse_id,
            status: po.status.as_str().to_string(),
            order_date: po.order_date,
            expected_delivery_date: po.expected_delivery_date,
            received_at: po.received_at,
            line_items,
            total_amount: total,
            notes: po.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GRLineItemResponse {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub received_quantity: i64,
    pub unit: String,
    pub condition_notes: Option<String>,
    pub serial_numbers: Vec<String>,
}

impl From<GRLineItem> for GRLineItemResponse {
    fn from(item: GRLineItem) -> Self {
        Self {
            id: item.id,
            sku_id: item.sku_id,
            received_quantity: item.received_quantity.value(),
            unit: item.unit,
            condition_notes: item.condition_notes,
            serial_numbers: item.serial_numbers,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsReceiptResponse {
    pub id: Uuid,
    pub gr_number: String,
    pub po_id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub received_by: String,
    pub received_at: DateTime<Utc>,
    pub status: String,
    pub line_items: Vec<GRLineItemResponse>,
    pub notes: Option<String>,
}

impl From<GoodsReceipt> for GoodsReceiptResponse {
    fn from(gr: GoodsReceipt) -> Self {
        Self {
            id: gr.id,
            gr_number: gr.gr_number,
            po_id: gr.po_id,
            warehouse_id: gr.warehouse_id,
            received_by: gr.received_by,
            received_at: gr.received_at,
            status: gr.status.as_str().to_string(),
            line_items: gr
                .line_items
                .into_iter()
                .map(GRLineItemResponse::from)
                .collect(),
            notes: gr.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateResponse<T> {
    pub data: T,
    pub message: String,
}
