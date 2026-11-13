//! Purchase Application Service

use common::pagination::{Page, PageQuery};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement};
use std::collections::HashSet;
use std::sync::Arc;
use uuid::Uuid;

use inventory::application::stock_service::{self, AdjustRequest, StockReference};

use crate::domain::{
    DomainError, GRLineItem, GoodsReceipt, POLineItem, POStatus, PRLineItem, PRStatus,
    PurchaseOrder, PurchaseRepository, PurchaseRequisition, Quantity,
};

use super::{
    ApprovePRCommand, CreateGRCommand, CreatePOCommand, CreatePRCommand, GoodsReceiptResponse,
    PurchaseOrderResponse, PurchaseRequisitionResponse, UpdatePOStatusCommand,
};

pub struct PurchaseService {
    repository: Arc<dyn PurchaseRepository>,
    /// Present in the running app: goods receipts are posted to the stock ledger.
    db: Option<DatabaseConnection>,
}

impl PurchaseService {
    pub fn new(repository: Arc<dyn PurchaseRepository>) -> Self {
        Self {
            repository,
            db: None,
        }
    }

    /// Service with a live DB handle, so `create_gr` also moves stock and
    /// updates the referenced purchase order.
    pub fn with_stock(repository: Arc<dyn PurchaseRepository>, db: DatabaseConnection) -> Self {
        Self {
            repository,
            db: Some(db),
        }
    }

    /// ออกเลขเอกสารจาก DB แบบ atomic (เดิมใช้ rand() → ชนกันแล้วได้ 500)
    async fn next_number(&self, doc_type: &str, prefix: &str) -> Result<String, DomainError> {
        self.repository
            .next_document_number(doc_type, prefix)
            .await
            .map_err(DomainError::from)
    }

    // PR Operations

    pub async fn create_pr(
        &self,
        command: CreatePRCommand,
    ) -> Result<PurchaseRequisitionResponse, DomainError> {
        let pr_number = self.next_number("PR", "PR").await?;
        let mut pr = PurchaseRequisition::new(
            pr_number,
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
        self.repository
            .save_pr(&pr)
            .await
            .map_err(DomainError::from)?;

        Ok(PurchaseRequisitionResponse::from(pr))
    }

    pub async fn approve_pr(
        &self,
        id: Uuid,
        command: ApprovePRCommand,
    ) -> Result<PurchaseRequisitionResponse, DomainError> {
        let mut pr = self
            .repository
            .find_pr_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;

        pr.approve(command.approver_id)?;
        self.repository
            .update_pr(&pr)
            .await
            .map_err(DomainError::from)?;

        Ok(PurchaseRequisitionResponse::from(pr))
    }

    pub async fn reject_pr(&self, id: Uuid) -> Result<PurchaseRequisitionResponse, DomainError> {
        let mut pr = self
            .repository
            .find_pr_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;

        pr.reject()?;
        self.repository
            .update_pr(&pr)
            .await
            .map_err(DomainError::from)?;

        Ok(PurchaseRequisitionResponse::from(pr))
    }

    pub async fn get_pr(&self, id: Uuid) -> Result<PurchaseRequisitionResponse, DomainError> {
        let pr = self
            .repository
            .find_pr_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PRNotFound(id.to_string()))?;
        Ok(PurchaseRequisitionResponse::from(pr))
    }

    pub async fn list_prs(
        &self,
        status: Option<String>,
        page: PageQuery,
    ) -> Result<Page<PurchaseRequisitionResponse>, DomainError> {
        let pagination = page.pagination();
        let pr_status = status.map(|s| PRStatus::from_str(&s));

        let (prs, total) = self
            .repository
            .find_prs(pr_status, pagination.offset(), pagination.limit())
            .await
            .map_err(DomainError::from)?;

        Ok(Page::new(
            prs.into_iter()
                .map(PurchaseRequisitionResponse::from)
                .collect(),
            total,
            pagination,
        ))
    }

    // PO Operations

    pub async fn create_po(
        &self,
        command: CreatePOCommand,
    ) -> Result<PurchaseOrderResponse, DomainError> {
        let po_number = self.next_number("PO", "PO").await?;
        let mut po = PurchaseOrder::new(
            po_number,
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
        self.repository
            .save_po(&po)
            .await
            .map_err(DomainError::from)?;

        Ok(PurchaseOrderResponse::from(po))
    }

    pub async fn update_po_status(
        &self,
        id: Uuid,
        command: UpdatePOStatusCommand,
    ) -> Result<PurchaseOrderResponse, DomainError> {
        let mut po = self
            .repository
            .find_po_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PONotFound(id.to_string()))?;

        let new_status = POStatus::from_str(&command.status);
        po.status = new_status;

        self.repository
            .update_po(&po)
            .await
            .map_err(DomainError::from)?;

        Ok(PurchaseOrderResponse::from(po))
    }

    pub async fn get_po(&self, id: Uuid) -> Result<PurchaseOrderResponse, DomainError> {
        let po = self
            .repository
            .find_po_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::PONotFound(id.to_string()))?;
        Ok(PurchaseOrderResponse::from(po))
    }

    pub async fn list_pos(
        &self,
        status: Option<String>,
        supplier_id: Option<Uuid>,
        page: PageQuery,
    ) -> Result<Page<PurchaseOrderResponse>, DomainError> {
        let pagination = page.pagination();
        let status = status.map(|raw| POStatus::from_str(&raw));

        let (mut pos, mut total) = self
            .repository
            .find_pos(status, pagination.offset(), pagination.limit())
            .await
            .map_err(DomainError::from)?;

        // supplier filter ทำที่ service (ผู้ขายต่อใบมีไม่มาก) — ปรับ total ตามผลกรอง
        if let Some(supplier_id) = supplier_id {
            pos.retain(|po| po.supplier_id == Some(supplier_id));
            total = pos.len() as i64;
        }

        Ok(Page::new(
            pos.into_iter().map(PurchaseOrderResponse::from).collect(),
            total,
            pagination,
        ))
    }

    // GR Operations

    pub async fn create_gr(
        &self,
        command: CreateGRCommand,
    ) -> Result<GoodsReceiptResponse, DomainError> {
        let gr_number = self.next_number("GR", "GR").await?;
        let mut gr = GoodsReceipt::new(
            gr_number,
            command.po_id,
            command.warehouse_id,
            command.received_by,
            command.notes,
        );

        for item in command.line_items {
            let qty = Quantity::new(item.received_quantity)
                .map_err(|e| DomainError::Validation(e.to_string()))?;

            // SN ต้องครบตามจำนวนที่รับ (ถ้าเป็นสินค้าที่ใช้ SN)
            let mut serials: Vec<String> = item
                .serial_numbers
                .into_iter()
                .map(|serial| serial.trim().to_string())
                .filter(|serial| !serial.is_empty())
                .collect();
            if !serials.is_empty() && serials.len() as i64 != item.received_quantity {
                return Err(DomainError::Validation(format!(
                    "SKU {}: จำนวน SN ({}) ไม่ตรงกับจำนวนที่รับ ({})",
                    item.sku_id,
                    serials.len(),
                    item.received_quantity
                )));
            }
            let mut seen = HashSet::new();
            for serial in &serials {
                if !seen.insert(serial.clone()) {
                    return Err(DomainError::Validation(format!(
                        "SKU {}: SN {serial} ซ้ำในใบรับเดียว",
                        item.sku_id
                    )));
                }
            }
            serials.shrink_to_fit();

            let line_item = GRLineItem::new(
                item.sku_id,
                qty,
                item.unit.unwrap_or_else(|| "PCS".to_string()),
                item.condition_notes,
                serials,
            );
            gr.add_line_item(line_item);
        }

        // เช็คก่อนบันทึก: SN ต้องว่าง (in_stock/returned) — กัน SN ถูกใช้ซ้ำ
        self.ensure_serials_available(&gr).await?;

        self.repository
            .save_gr(&gr)
            .await
            .map_err(DomainError::from)?;

        self.post_receipt_to_stock(&gr).await?;
        self.register_received_serials(&gr).await?;
        self.apply_receipt_to_po(&gr).await?;

        Ok(GoodsReceiptResponse::from(gr))
    }

    /// SN ที่ระบุในใบรับต้องว่าง (in_stock/returned) ก่อน — กัน SN ถูกใช้ซ้ำ
    async fn ensure_serials_available(&self, gr: &GoodsReceipt) -> Result<(), DomainError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        for item in &gr.line_items {
            for serial in &item.serial_numbers {
                let stmt = Statement::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "SELECT status FROM sku_serials WHERE sku_id = $1 AND serial_number = $2",
                    vec![item.sku_id.into(), serial.clone().into()],
                );
                let row = db.query_one(stmt).await.map_err(|error| {
                    DomainError::Validation(format!("ตรวจสอบ SN {serial} ไม่สำเร็จ: {error}"))
                })?;
                if let Some(row) = row {
                    let status: String = row.try_get("", "status").unwrap_or_default();
                    if status != "in_stock" && status != "returned" {
                        return Err(DomainError::Validation(format!(
                            "SN {serial} ถูกใช้งานอยู่ (status={status})"
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// ลงทะเบียน SN ที่รับเข้าคลัง → `sku_serials` (status = in_stock)
    async fn register_received_serials(&self, gr: &GoodsReceipt) -> Result<(), DomainError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        for item in &gr.line_items {
            for serial in &item.serial_numbers {
                let note = format!("รับเข้าจาก {} โดย {}", gr.gr_number, gr.received_by);
                let stmt = Statement::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    r#"
                    INSERT INTO sku_serials (sku_id, serial_number, warehouse_id, status, note)
                    VALUES ($1, $2, $3, 'in_stock', $4)
                    ON CONFLICT (sku_id, serial_number) DO UPDATE SET
                        warehouse_id = EXCLUDED.warehouse_id,
                        status       = 'in_stock',
                        returned_at  = NULL,
                        updated_at   = now()
                    WHERE sku_serials.status IN ('in_stock', 'returned')
                    "#,
                    vec![
                        item.sku_id.into(),
                        serial.clone().into(),
                        gr.warehouse_id.into(),
                        note.into(),
                    ],
                );
                let result = db.execute(stmt).await.map_err(|error| {
                    DomainError::Validation(format!("ลงทะเบียน SN {serial} ไม่สำเร็จ: {error}"))
                })?;
                if result.rows_affected() == 0 {
                    return Err(DomainError::Validation(format!(
                        "SN {serial} ไม่ว่าง (ถูกเบิกหรือติดตั้งอยู่)"
                    )));
                }
            }
        }
        Ok(())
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
        let gr = self
            .repository
            .find_gr_by_id(id)
            .await
            .map_err(DomainError::from)?
            .ok_or_else(|| DomainError::GRNotFound(id.to_string()))?;
        Ok(GoodsReceiptResponse::from(gr))
    }

    pub async fn list_grs(
        &self,
        warehouse_id: Option<Uuid>,
        page: PageQuery,
    ) -> Result<Page<GoodsReceiptResponse>, DomainError> {
        let pagination = page.pagination();

        let (grs, total) = self
            .repository
            .find_grs(None, warehouse_id, pagination.offset(), pagination.limit())
            .await
            .map_err(DomainError::from)?;

        Ok(Page::new(
            grs.into_iter().map(GoodsReceiptResponse::from).collect(),
            total,
            pagination,
        ))
    }
}
