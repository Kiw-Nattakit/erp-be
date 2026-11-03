//! Purchase Application Service

use std::sync::Arc;
use uuid::Uuid;
use chrono::Datelike;
use rand::Rng;
use sea_orm::DatabaseConnection;

use inventory::application::stock_service::{self, AdjustRequest, StockReference};

use crate::domain::{
    DomainError,
    GRLineItem, GoodsReceipt, GRStatus,
    POLineItem, PurchaseOrder, POStatus,
    PRLineItem, PurchaseRequisition, PRStatus,
    Quantity,
    PurchaseRepository,
};

use super::{
    CreateGRCommand, CreatePOCommand, CreatePRCommand,
    ApprovePRCommand, UpdatePOStatusCommand,
    GoodsReceiptResponse, PurchaseOrderResponse, PurchaseRequisitionResponse,
};

pub struct PurchaseService {
    repository: Arc<dyn PurchaseRepository>,
    /// Present in the running app: goods receipts are posted to the stock ledger.
    db: Option<DatabaseConnection>,
}

impl PurchaseService {
    pub fn new(repository: Arc<dyn PurchaseRepository>) -> Self {
        Self { repository, db: None }
    }

    /// Service with a live DB handle, so `create_gr` also moves stock and
    /// updates the referenced purchase order.
    pub fn with_stock(
        repository: Arc<dyn PurchaseRepository>,
        db: DatabaseConnection,
    ) -> Self {
        Self { repository, db: Some(db) }
    }
    
    /// Generate PR number
    fn generate_pr_number(&self) -> String {
        let now = chrono::Utc::now();
        format!("PR-{}{:02}{:02}-{:04}", now.year(), now.month(), now.day(), rand::random::<u16>() % 10000)
    }
    
    /// Generate PO number
    fn generate_po_number(&self) -> String {
        let now = chrono::Utc::now();
        format!("PO-{}{:02}{:02}-{:04}", now.year(), now.month(), now.day(), rand::random::<u16>() % 10000)
    }
    
    /// Generate GR number
    fn generate_gr_number(&self) -> String {
        let now = chrono::Utc::now();
        format!("GR-{}{:02}{:02}-{:04}", now.year(), now.month(), now.day(), rand::random::<u16>() % 10000)
    }
    
    // PR Operations
    
    pub async fn create_pr(&self, command: CreatePRCommand) -> Result<PurchaseRequisitionResponse, DomainError> {
        let mut pr = PurchaseRequisition::new(
            self.generate_pr_number(),
            command.requester_id,
            command.requester_name,
            command.department,
            command.notes,
        );
        
        for item in command.line_items {
            let qty = Quantity::new(item.requested_quantity)
                .map_err(|e| DomainError::Validation(e.to_string()))?;
            let line_item = PRLineItem::new(
                item.sku_id,
                item.warehouse_id,
                qty,
                item.unit.unwrap_or_else(|| "PCS".to_string()),
                item.notes,
            );
            pr.add_line_item(line_item);
        }
        
        pr.submit()?;
        self.repository.save_pr(&pr).await.map_err(DomainError::from)?;
        
        Ok(PurchaseRequisitionResponse::from(pr))
    }
    
    pub async fn approve_pr(&self, id: Uuid, command: ApprovePRCommand) -> Result<PurchaseRequisitionResponse, DomainError> {
        let mut pr = self.repository.find_pr_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;
        
        pr.approve(command.approver_id)?;
        self.repository.update_pr(&pr).await.map_err(DomainError::from)?;
        
        Ok(PurchaseRequisitionResponse::from(pr))
    }
    
    pub async fn reject_pr(&self, id: Uuid) -> Result<PurchaseRequisitionResponse, DomainError> {
        let mut pr = self.repository.find_pr_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;
        
        pr.reject()?;
        self.repository.update_pr(&pr).await.map_err(DomainError::from)?;
        
        Ok(PurchaseRequisitionResponse::from(pr))
    }
    
    pub async fn get_pr(&self, id: Uuid) -> Result<PurchaseRequisitionResponse, DomainError> {
        let pr = self.repository.find_pr_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;
        Ok(PurchaseRequisitionResponse::from(pr))
    }
    
    pub async fn list_prs(&self, status: Option<String>) -> Result<Vec<PurchaseRequisitionResponse>, DomainError> {
        let pr_status = status.map(|s| PRStatus::from_str(&s));
        let prs = self.repository.find_prs(pr_status).await.map_err(DomainError::from)?;
        Ok(prs.into_iter().map(PurchaseRequisitionResponse::from).collect())
    }
    
    // PO Operations
    
    pub async fn create_po(&self, command: CreatePOCommand) -> Result<PurchaseOrderResponse, DomainError> {
        let mut po = PurchaseOrder::new(
            self.generate_po_number(),
            command.pr_id,
            command.supplier_id,
            command.supplier_name,
            command.supplier_contact,
            command.warehouse_id,
            command.order_date,
            command.expected_delivery_date,
            command.notes,
        );
        
        for item in command.line_items {
            let qty = Quantity::new(item.ordered_quantity)
                .map_err(|e| DomainError::Validation(e.to_string()))?;
            let line_item = POLineItem::new(
                item.sku_id,
                qty,
                item.unit_price,
                item.unit.unwrap_or_else(|| "PCS".to_string()),
            );
            po.add_line_item(line_item);
        }
        
        po.confirm()?;
        self.repository.save_po(&po).await.map_err(DomainError::from)?;
        
        Ok(PurchaseOrderResponse::from(po))
    }
    
    pub async fn update_po_status(&self, id: Uuid, command: UpdatePOStatusCommand) -> Result<PurchaseOrderResponse, DomainError> {
        let mut po = self.repository.find_po_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PONotFound(id.to_string()))?;
        
        let new_status = POStatus::from_str(&command.status);
        po.status = new_status;
        
        self.repository.update_po(&po).await.map_err(DomainError::from)?;
        
        Ok(PurchaseOrderResponse::from(po))
    }
    
    pub async fn get_po(&self, id: Uuid) -> Result<PurchaseOrderResponse, DomainError> {
        let po = self.repository.find_po_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PONotFound(id.to_string()))?;
        Ok(PurchaseOrderResponse::from(po))
    }
    
    pub async fn list_pos(&self) -> Result<Vec<PurchaseOrderResponse>, DomainError> {
        let pos = self.repository.find_pos(None).await.map_err(DomainError::from)?;
        Ok(pos.into_iter().map(PurchaseOrderResponse::from).collect())
    }
    
    // GR Operations
    
    pub async fn create_gr(&self, command: CreateGRCommand) -> Result<GoodsReceiptResponse, DomainError> {
        let mut gr = GoodsReceipt::new(
            self.generate_gr_number(),
            command.po_id,
            command.warehouse_id,
            command.received_by,
            command.notes,
        );
        
        for item in command.line_items {
            let qty = Quantity::new(item.received_quantity)
                .map_err(|e| DomainError::Validation(e.to_string()))?;
            let line_item = GRLineItem::new(
                item.sku_id,
                qty,
                item.unit.unwrap_or_else(|| "PCS".to_string()),
                item.condition_notes,
            );
            gr.add_line_item(line_item);
        }
        
        self.repository.save_gr(&gr).await.map_err(DomainError::from)?;

        self.post_receipt_to_stock(&gr).await?;
        self.apply_receipt_to_po(&gr).await?;

        Ok(GoodsReceiptResponse::from(gr))
    }

    /// Push every received line into `inventory_levels` / `inventory_transactions`
    /// so stock actually increases. Each line uses its own idempotency key
    /// (`<gr_number>:<sku_id>`) so retrying the same receipt cannot double-count.
    async fn post_receipt_to_stock(&self, gr: &GoodsReceipt) -> Result<(), DomainError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };

        for item in &gr.line_items {
            let request = AdjustRequest {
                sku_id: item.sku_id,
                warehouse_id: gr.warehouse_id,
                quantity: item.received_quantity.value() as f64,
                reason: format!("Goods receipt {}", gr.gr_number),
                notes: item.condition_notes.clone(),
            };

            stock_service::adjust(
                db,
                request,
                Some(format!("{}:{}", gr.gr_number, item.sku_id)),
                gr.received_by.clone(),
                Some(StockReference::goods_receipt(gr.id, &gr.gr_number)),
            )
            .await
            .map_err(|error| {
                DomainError::Validation(format!(
                    "Failed to post stock for SKU {}: {}",
                    item.sku_id, error
                ))
            })?;
        }

        Ok(())
    }

    /// Roll the received quantities into the purchase order and flip its status
    /// to `PARTIALLY_RECEIVED` / `RECEIVED`.
    async fn apply_receipt_to_po(&self, gr: &GoodsReceipt) -> Result<(), DomainError> {
        let Some(po_id) = gr.po_id else {
            return Ok(());
        };

        let Some(mut po) = self
            .repository
            .find_po_by_id(po_id)
            .await
            .map_err(DomainError::from)?
        else {
            return Ok(());
        };

        for received in &gr.line_items {
            if let Some(line) = po
                .line_items
                .iter_mut()
                .find(|line| line.sku_id == received.sku_id)
            {
                let total = line.received_quantity.value() + received.received_quantity.value();
                line.received_quantity = Quantity::new(total).unwrap_or_else(|_| Quantity::zero());
            }
        }

        let fully_received = po
            .line_items
            .iter()
            .all(|line| line.received_quantity.value() >= line.ordered_quantity.value());

        if fully_received {
            po.status = POStatus::Received;
            po.received_at = Some(chrono::Utc::now());
        } else if po
            .line_items
            .iter()
            .any(|line| line.received_quantity.value() > 0)
        {
            po.status = POStatus::PartiallyReceived;
        }

        po.updated_at = chrono::Utc::now();
        self.repository
            .update_po(&po)
            .await
            .map_err(DomainError::from)?;

        Ok(())
    }
    
    pub async fn get_gr(&self, id: Uuid) -> Result<GoodsReceiptResponse, DomainError> {
        let gr = self.repository.find_gr_by_id(id).await.map_err(DomainError::from)?
            .ok_or_else(|| DomainError::GRNotFound(id.to_string()))?;
        Ok(GoodsReceiptResponse::from(gr))
    }
    
    pub async fn list_grs(&self) -> Result<Vec<GoodsReceiptResponse>, DomainError> {
        let grs = self.repository.find_grs(None).await.map_err(DomainError::from)?;
        Ok(grs.into_iter().map(GoodsReceiptResponse::from).collect())
    }
}
