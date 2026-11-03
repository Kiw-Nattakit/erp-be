//! Transfer Application Commands

use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateTransferCommand {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub items: Vec<TransferItemInput>,
    pub notes: Option<String>,
    pub initiated_by: String,
}

#[derive(Debug, Deserialize)]
pub struct TransferItemInput {
    pub sku_id: Uuid,
    pub quantity: f64,
}

impl CreateTransferCommand {
    pub fn validate(&self) -> Result<(), String> {
        if self.from_warehouse_id == self.to_warehouse_id {
            return Err("Source and destination warehouse must be different".to_string());
        }

        if self.items.is_empty() {
            return Err("Transfer must have at least one item".to_string());
        }

        for item in &self.items {
            if item.quantity <= 0.0 {
                return Err(format!(
                    "Quantity must be positive for SKU: {}",
                    item.sku_id
                ));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct ApproveTransferCommand {
    pub approved_by: String,
}

#[derive(Debug, Deserialize)]
pub struct CompleteTransferCommand {
    pub completed_by: String,
}

#[derive(Debug, Deserialize)]
pub struct CancelTransferCommand {
    pub reason: String,
    pub cancelled_by: String,
}
