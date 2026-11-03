//! Transfer Application DTOs

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::WarehouseTransfer;

#[derive(Debug, Serialize)]
pub struct TransferResponse {
    pub id: Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub status: String,
    pub line_items: Vec<TransferItemResponse>,
    pub initiated_by: String,
    pub approved_by: Option<String>,
    pub initiated_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TransferItemResponse {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub requested_quantity: f64,
    pub transferred_quantity: f64,
}

impl TransferResponse {
    pub fn from(transfer: WarehouseTransfer) -> Self {
        Self {
            id: transfer.id,
            transfer_number: transfer.transfer_number,
            from_warehouse_id: transfer.from_warehouse_id,
            to_warehouse_id: transfer.to_warehouse_id,
            status: transfer.status.as_str().to_string(),
            line_items: transfer
                .line_items
                .into_iter()
                .map(|item| TransferItemResponse {
                    id: item.id,
                    sku_id: item.sku_id,
                    requested_quantity: item.requested_quantity,
                    transferred_quantity: item.transferred_quantity,
                })
                .collect(),
            initiated_by: transfer.initiated_by,
            approved_by: transfer.approved_by,
            initiated_at: transfer.initiated_at,
            approved_at: transfer.approved_at,
            completed_at: transfer.completed_at,
            notes: transfer.notes,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CreateTransferResponse {
    pub transfer: TransferResponse,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct UpdateTransferResponse {
    pub transfer: TransferResponse,
    pub message: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct ListTransfersQuery {
    pub status: Option<String>,
    #[serde(flatten)]
    pub page: common::pagination::PageQuery,
}

#[derive(Debug, Serialize)]
pub struct PaginatedTransferResponse {
    pub data: Vec<TransferResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

impl PaginatedTransferResponse {
    pub fn new(transfers: Vec<WarehouseTransfer>, total: i64, page: i64, page_size: i64) -> Self {
        Self {
            data: transfers.into_iter().map(TransferResponse::from).collect(),
            total,
            page,
            page_size,
        }
    }
}
