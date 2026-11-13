//! Purchase Database Repository Implementation
//!
//! Real SeaORM implementation backing `/api/v1/purchase/*`.
//! Headers and line items are always written inside a single DB transaction.

pub mod entity;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::prelude::ToPrimitive;
use sea_orm::prelude::Decimal;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, DbErr,
    EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, Statement,
    TransactionTrait,
};
use uuid::Uuid;

use entity::{gr_line_items, grs, po_line_items, pos, pr_line_items, prs};

use crate::domain::{
    GRLineItem, GRStatus, GoodsReceipt, POLineItem, POStatus, PRLineItem, PRStatus, PurchaseOrder,
    PurchaseRepository as PurchaseRepositoryTrait, PurchaseRequisition, Quantity, RepositoryError,
};

#[derive(Clone)]
pub struct PostgresPurchaseRepository {
    db: DatabaseConnection,
}

impl PostgresPurchaseRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

// ---------------------------------------------------------------------------
// conversion helpers (DB model <-> domain entity)
// ---------------------------------------------------------------------------

fn dec(value: i64) -> Decimal {
    Decimal::from(value)
}

fn to_i64(value: Decimal) -> i64 {
    value.to_i64().unwrap_or(0)
}

fn to_utc(value: chrono::NaiveDateTime) -> DateTime<Utc> {
    DateTime::from_naive_utc_and_offset(value, Utc)
}

fn to_naive(value: DateTime<Utc>) -> chrono::NaiveDateTime {
    value.naive_utc()
}

fn to_quantity(value: i64) -> Quantity {
    Quantity::new(value).unwrap_or_else(|_| Quantity::zero())
}

fn today() -> NaiveDate {
    Utc::now().date_naive()
}

/// Map a SeaORM error to a repository error, keeping unique-constraint
/// violations distinguishable so the service can report duplicates.
fn map_db_err(err: DbErr) -> RepositoryError {
    let message = err.to_string();
    if message.contains("duplicate key") || message.contains("unique constraint") {
        RepositoryError::Duplicate(message)
    } else {
        RepositoryError::Database(err)
    }
}

// --- Purchase Requisition ------------------------------------------------

fn pr_line_to_domain(model: pr_line_items::Model) -> PRLineItem {
    PRLineItem {
        id: model.id,
        sku_id: model.sku_id,
        warehouse_id: model.warehouse_id,
        requested_quantity: to_quantity(to_i64(model.requested_quantity)),
        unit: model.unit,
        notes: model.notes,
    }
}

fn pr_to_domain(model: prs::Model, items: Vec<pr_line_items::Model>) -> PurchaseRequisition {
    PurchaseRequisition {
        id: model.id,
        pr_number: model.pr_number,
        requester_id: model.requester_id,
        requester_name: model.requester_name,
        department: model.department,
        status: PRStatus::from_str(&model.status),
        line_items: items.into_iter().map(pr_line_to_domain).collect(),
        requested_at: to_utc(model.requested_at),
        approved_at: model.approved_at.map(to_utc),
        approved_by: model.approved_by,
        notes: model.notes,
        created_at: to_utc(model.created_at),
        updated_at: to_utc(model.updated_at),
    }
}

fn pr_active(pr: &PurchaseRequisition) -> prs::ActiveModel {
    prs::ActiveModel {
        id: Set(pr.id),
        pr_number: Set(pr.pr_number.clone()),
        requester_id: Set(pr.requester_id.clone()),
        requester_name: Set(pr.requester_name.clone()),
        department: Set(pr.department.clone()),
        status: Set(pr.status.as_str().to_string()),
        requested_at: Set(to_naive(pr.requested_at)),
        approved_at: Set(pr.approved_at.map(to_naive)),
        approved_by: Set(pr.approved_by.clone()),
        notes: Set(pr.notes.clone()),
        created_at: Set(to_naive(pr.created_at)),
        updated_at: Set(to_naive(pr.updated_at)),
    }
}

fn pr_line_active(pr_id: Uuid, item: &PRLineItem) -> pr_line_items::ActiveModel {
    pr_line_items::ActiveModel {
        id: Set(item.id),
        pr_id: Set(pr_id),
        sku_id: Set(item.sku_id),
        warehouse_id: Set(item.warehouse_id),
        requested_quantity: Set(dec(item.requested_quantity.value())),
        unit: Set(item.unit.clone()),
        notes: Set(item.notes.clone()),
        created_at: Set(Utc::now().naive_utc()),
    }
}

// --- Purchase Order ------------------------------------------------------

fn po_line_to_domain(model: po_line_items::Model) -> POLineItem {
    POLineItem {
        id: model.id,
        sku_id: model.sku_id,
        ordered_quantity: to_quantity(to_i64(model.ordered_quantity)),
        received_quantity: to_quantity(to_i64(model.received_quantity)),
        unit_price: to_i64(model.unit_price),
        unit: model.unit,
    }
}

fn po_to_domain(model: pos::Model, items: Vec<po_line_items::Model>) -> PurchaseOrder {
    PurchaseOrder {
        id: model.id,
        po_number: model.po_number,
        pr_id: model.pr_id,
        supplier_id: model.supplier_id,
        supplier_name: model.supplier_name,
        supplier_contact: model.supplier_contact,
        warehouse_id: model.warehouse_id,
        status: POStatus::from_str(&model.status),
        order_date: model.order_date,
        expected_delivery_date: model.expected_delivery_date,
        received_at: model.received_at.map(to_utc),
        line_items: items.into_iter().map(po_line_to_domain).collect(),
        notes: model.notes,
        created_at: to_utc(model.created_at),
        updated_at: to_utc(model.updated_at),
    }
}

fn po_active(po: &PurchaseOrder) -> pos::ActiveModel {
    let total: i64 = po
        .line_items
        .iter()
        .map(|item| {
            item.unit_price
                .saturating_mul(item.ordered_quantity.value())
        })
        .sum();

    pos::ActiveModel {
        id: Set(po.id),
        po_number: Set(po.po_number.clone()),
        pr_id: Set(po.pr_id),
        supplier_id: Set(po.supplier_id),
        supplier_name: Set(po.supplier_name.clone()),
        supplier_contact: Set(po.supplier_contact.clone()),
        warehouse_id: Set(po.warehouse_id),
        status: Set(po.status.as_str().to_string()),
        order_date: Set(po.order_date),
        expected_delivery_date: Set(po.expected_delivery_date),
        received_at: Set(po.received_at.map(to_naive)),
        total_amount: Set(dec(total)),
        notes: Set(po.notes.clone()),
        created_at: Set(to_naive(po.created_at)),
        updated_at: Set(to_naive(po.updated_at)),
    }
}

fn po_line_active(po_id: Uuid, item: &POLineItem) -> po_line_items::ActiveModel {
    po_line_items::ActiveModel {
        id: Set(item.id),
        po_id: Set(po_id),
        sku_id: Set(item.sku_id),
        ordered_quantity: Set(dec(item.ordered_quantity.value())),
        received_quantity: Set(dec(item.received_quantity.value())),
        unit_price: Set(dec(item.unit_price)),
        unit: Set(item.unit.clone()),
        created_at: Set(Utc::now().naive_utc()),
    }
}

// --- Goods Receipt -------------------------------------------------------

fn gr_line_to_domain(model: gr_line_items::Model) -> GRLineItem {
    let serial_numbers = model
        .serial_numbers
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    GRLineItem {
        id: model.id,
        sku_id: model.sku_id,
        received_quantity: to_quantity(to_i64(model.received_quantity)),
        unit: model.unit,
        condition_notes: model.condition_notes,
        serial_numbers,
    }
}

fn gr_to_domain(model: grs::Model, items: Vec<gr_line_items::Model>) -> GoodsReceipt {
    GoodsReceipt {
        id: model.id,
        gr_number: model.gr_number,
        po_id: model.po_id,
        warehouse_id: model.warehouse_id,
        received_by: model.received_by,
        received_at: to_utc(model.received_at),
        status: GRStatus::from_str(&model.status),
        line_items: items.into_iter().map(gr_line_to_domain).collect(),
        notes: model.notes,
        created_at: to_utc(model.created_at),
        updated_at: to_utc(model.updated_at),
    }
}

fn gr_active(gr: &GoodsReceipt) -> grs::ActiveModel {
    grs::ActiveModel {
        id: Set(gr.id),
        gr_number: Set(gr.gr_number.clone()),
        po_id: Set(gr.po_id),
        warehouse_id: Set(gr.warehouse_id),
        received_by: Set(gr.received_by.clone()),
        received_at: Set(to_naive(gr.received_at)),
        status: Set(gr.status.as_str().to_string()),
        notes: Set(gr.notes.clone()),
        created_at: Set(to_naive(gr.created_at)),
        updated_at: Set(to_naive(gr.updated_at)),
    }
}

fn gr_line_active(gr_id: Uuid, item: &GRLineItem) -> gr_line_items::ActiveModel {
    gr_line_items::ActiveModel {
        id: Set(item.id),
        gr_id: Set(gr_id),
        sku_id: Set(item.sku_id),
        received_quantity: Set(dec(item.received_quantity.value())),
        unit: Set(item.unit.clone()),
        condition_notes: Set(item.condition_notes.clone()),
        serial_numbers: Set(serde_json::Value::Array(
            item.serial_numbers
                .iter()
                .map(|serial| serde_json::Value::String(serial.clone()))
                .collect(),
        )),
        created_at: Set(Utc::now().naive_utc()),
    }
}

// ---------------------------------------------------------------------------
// repository
// ---------------------------------------------------------------------------

#[async_trait]
impl PurchaseRepositoryTrait for PostgresPurchaseRepository {
    // ----- PR -----

    async fn save_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        prs::Entity::insert(pr_active(pr))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &pr.line_items {
            pr_line_items::Entity::insert(pr_line_active(pr.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn update_pr(&self, pr: &PurchaseRequisition) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        pr_active(pr).update(&txn).await.map_err(map_db_err)?;

        pr_line_items::Entity::delete_many()
            .filter(pr_line_items::Column::PrId.eq(pr.id))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &pr.line_items {
            pr_line_items::Entity::insert(pr_line_active(pr.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn find_pr_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<PurchaseRequisition>, RepositoryError> {
        let Some(model) = prs::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?
        else {
            return Ok(None);
        };

        let items = pr_line_items::Entity::find()
            .filter(pr_line_items::Column::PrId.eq(id))
            .order_by_asc(pr_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok(Some(pr_to_domain(model, items)))
    }

    async fn find_prs(
        &self,
        status: Option<PRStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<PurchaseRequisition>, i64), RepositoryError> {
        let mut query = prs::Entity::find();
        if let Some(status) = status {
            query = query.filter(prs::Column::Status.eq(status.as_str()));
        }

        let total = query.clone().count(&self.db).await.map_err(map_db_err)? as i64;

        let headers = query
            .order_by_desc(prs::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        if headers.is_empty() {
            return Ok((Vec::new(), total));
        }

        let ids: Vec<Uuid> = headers.iter().map(|header| header.id).collect();
        let items = pr_line_items::Entity::find()
            .filter(pr_line_items::Column::PrId.is_in(ids))
            .order_by_asc(pr_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok((
            headers
                .into_iter()
                .map(|header| {
                    let mut own: Vec<pr_line_items::Model> = items
                        .iter()
                        .filter(|item| item.pr_id == header.id)
                        .cloned()
                        .collect();
                    own.sort_by_key(|item| item.created_at);
                    pr_to_domain(header, own)
                })
                .collect(),
            total,
        ))
    }

    // ----- PO -----

    async fn save_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        pos::Entity::insert(po_active(po))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &po.line_items {
            po_line_items::Entity::insert(po_line_active(po.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn update_po(&self, po: &PurchaseOrder) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        po_active(po).update(&txn).await.map_err(map_db_err)?;

        po_line_items::Entity::delete_many()
            .filter(po_line_items::Column::PoId.eq(po.id))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &po.line_items {
            po_line_items::Entity::insert(po_line_active(po.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn find_po_by_id(&self, id: Uuid) -> Result<Option<PurchaseOrder>, RepositoryError> {
        let Some(model) = pos::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?
        else {
            return Ok(None);
        };

        let items = po_line_items::Entity::find()
            .filter(po_line_items::Column::PoId.eq(id))
            .order_by_asc(po_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok(Some(po_to_domain(model, items)))
    }

    async fn find_pos(
        &self,
        status: Option<POStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<PurchaseOrder>, i64), RepositoryError> {
        let mut query = pos::Entity::find();
        if let Some(status) = status {
            query = query.filter(pos::Column::Status.eq(status.as_str()));
        }

        let total = query.clone().count(&self.db).await.map_err(map_db_err)? as i64;

        let headers = query
            .order_by_desc(pos::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        if headers.is_empty() {
            return Ok((Vec::new(), total));
        }

        let ids: Vec<Uuid> = headers.iter().map(|header| header.id).collect();
        let items = po_line_items::Entity::find()
            .filter(po_line_items::Column::PoId.is_in(ids))
            .order_by_asc(po_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok((
            headers
                .into_iter()
                .map(|header| {
                    let own: Vec<po_line_items::Model> = items
                        .iter()
                        .filter(|item| item.po_id == header.id)
                        .cloned()
                        .collect();
                    po_to_domain(header, own)
                })
                .collect(),
            total,
        ))
    }

    // ----- GR -----

    async fn save_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        grs::Entity::insert(gr_active(gr))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &gr.line_items {
            gr_line_items::Entity::insert(gr_line_active(gr.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn update_gr(&self, gr: &GoodsReceipt) -> Result<(), RepositoryError> {
        let txn = self.db.begin().await.map_err(map_db_err)?;

        gr_active(gr).update(&txn).await.map_err(map_db_err)?;

        gr_line_items::Entity::delete_many()
            .filter(gr_line_items::Column::GrId.eq(gr.id))
            .exec(&txn)
            .await
            .map_err(map_db_err)?;

        for item in &gr.line_items {
            gr_line_items::Entity::insert(gr_line_active(gr.id, item))
                .exec(&txn)
                .await
                .map_err(map_db_err)?;
        }

        txn.commit().await.map_err(map_db_err)?;
        Ok(())
    }

    async fn find_gr_by_id(&self, id: Uuid) -> Result<Option<GoodsReceipt>, RepositoryError> {
        let Some(model) = grs::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(map_db_err)?
        else {
            return Ok(None);
        };

        let items = gr_line_items::Entity::find()
            .filter(gr_line_items::Column::GrId.eq(id))
            .order_by_asc(gr_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok(Some(gr_to_domain(model, items)))
    }

    async fn find_grs(
        &self,
        status: Option<GRStatus>,
        warehouse_id: Option<Uuid>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<GoodsReceipt>, i64), RepositoryError> {
        let mut query = grs::Entity::find();
        if let Some(status) = status {
            query = query.filter(grs::Column::Status.eq(status.as_str()));
        }
        if let Some(warehouse_id) = warehouse_id {
            query = query.filter(grs::Column::WarehouseId.eq(warehouse_id));
        }

        let total = query.clone().count(&self.db).await.map_err(map_db_err)? as i64;

        let headers = query
            .order_by_desc(grs::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        if headers.is_empty() {
            return Ok((Vec::new(), total));
        }

        let ids: Vec<Uuid> = headers.iter().map(|header| header.id).collect();
        let items = gr_line_items::Entity::find()
            .filter(gr_line_items::Column::GrId.is_in(ids))
            .order_by_asc(gr_line_items::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(map_db_err)?;

        Ok((
            headers
                .into_iter()
                .map(|header| {
                    let own: Vec<gr_line_items::Model> = items
                        .iter()
                        .filter(|item| item.gr_id == header.id)
                        .cloned()
                        .collect();
                    gr_to_domain(header, own)
                })
                .collect(),
            total,
        ))
    }

    async fn next_document_number(
        &self,
        doc_type: &str,
        prefix: &str,
    ) -> Result<String, RepositoryError> {
        let period = Utc::now().format("%Y%m%d").to_string();

        // Atomic increment: ไม่มี race แม้มีหลาย request พร้อมกัน
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"
            INSERT INTO document_sequences (doc_type, period, last_number, updated_at)
            VALUES ($1, $2, 1, now())
            ON CONFLICT (doc_type, period)
            DO UPDATE SET last_number = document_sequences.last_number + 1, updated_at = now()
            RETURNING last_number
            "#,
            [doc_type.into(), period.clone().into()],
        );

        let row = self
            .db
            .query_one(statement)
            .await
            .map_err(map_db_err)?
            .ok_or_else(|| {
                RepositoryError::NotFound("document_sequences returned no row".to_string())
            })?;

        let number: i64 = row.try_get("", "last_number").map_err(map_db_err)?;

        Ok(format!("{}-{}-{:04}", prefix, period, number))
    }
}

/// Kept for callers that need a "today" order date without pulling chrono in.
pub fn default_order_date() -> NaiveDate {
    today()
}
