//! Inventory v1 service - multi-warehouse stock balances, manual adjustments and
//! warehouse-to-warehouse transfers.
//!
//! Every write path runs inside a database transaction, locks the affected
//! `inventory_levels` rows (`SELECT ... FOR UPDATE`, in deterministic order) and
//! appends to the `inventory_transactions` ledger, so stock can never drift from
//! its movement history.
//!
//! Idempotency: the `X-Idempotency-Key` header sent by the frontend is stored on
//! the ledger row. Replaying the same key returns the current balance instead of
//! applying the movement twice.

use std::collections::{HashMap, HashSet};

use chrono::{NaiveDateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use sea_orm::prelude::Decimal;
use sea_orm::sea_query::Value;
use sea_orm::{DbBackend, Statement};

use std::str::FromStr;

use crate::infrastructure::db::stock::{levels, skus, transactions, warehouses};

// ============================================================================
// DTOs (field names match the TypeScript contracts in inventoryService.ts)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct InventoryLevelDto {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: f64,
    pub reserved_quantity: f64,
    pub reorder_point: f64,
    pub available_quantity: f64,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct InventoryBalanceDto {
    pub inventory: InventoryLevelDto,
    pub sku_code: String,
    pub sku_name: String,
    pub warehouse_code: String,
    pub warehouse_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InventoryTransactionDto {
    pub id: Uuid,
    pub transaction_number: String,
    pub transaction_type: String,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: f64,
    /// ราคาต่อหน่วยที่ snapshot ไว้ตอนเกิดรายการ (null = ไม่ได้ตั้งราคา SKU)
    pub unit_cost: Option<f64>,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    /// ปลายทางของ movement (WAREHOUSE/VESSEL/SCRAP/EXPIRED)
    pub location_type: Option<String>,
    pub location_id: Option<Uuid>,
    /// expired | damaged | scrap | lost
    pub write_off_reason: Option<String>,
    pub created_by: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdjustRequest {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    /// Signed delta: `+100` receives stock, `-50` issues stock.
    pub quantity: f64,
    pub reason: String,
    pub notes: Option<String>,
}

/// `POST /api/v1/inventory/issue` - consume stock (outbound).
///
/// `quantity` is always positive; the service posts the matching negative delta
/// so callers never have to think in signs.
#[derive(Debug, Clone, Deserialize)]
pub struct IssueRequest {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: f64,
    /// Why the stock leaves the warehouse (e.g. `production`, `damage`).
    pub reason: String,
    /// What the issue belongs to, e.g. `JOB_ORDER`.
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
}

/// หนึ่งบรรทัดของใบเบิกหลายรายการ (multi-line issue)
#[derive(Debug, Clone, Deserialize)]
pub struct IssueItemRequest {
    pub sku_id: Uuid,
    pub quantity: f64,
}

/// `POST /api/v1/inventory/issue-batch` — เบิกหลายรายการในธุรกรรมเดียว
/// (ใช้โดย Job Order: ตัดอะไหล่ทั้งใบพร้อมกัน ไม่ตัดครึ่ง ๆ กลาง ๆ)
#[derive(Debug, Clone, Deserialize)]
pub struct IssueBatchRequest {
    pub warehouse_id: Uuid,
    pub items: Vec<IssueItemRequest>,
    pub reason: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    /// ปลายทางที่ของถูกส่งไป (เช่น VESSEL + vessel_id)
    pub location_type: Option<String>,
    pub location_id: Option<Uuid>,
}

/// `POST /api/v1/inventory/return-batch` — คืนของเข้าเดิม (เช่น อะไหล่ที่เบิกเกิน)
#[derive(Debug, Clone, Deserialize)]
pub struct ReturnBatchRequest {
    pub warehouse_id: Uuid,
    pub items: Vec<IssueItemRequest>,
    pub reason: String,
    /// เอกสารต้นทางที่เคยเบิก (ใช้ตรวจว่าไม่คืนเกินที่เบิกไป)
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TransferItemRequest {
    pub sku_id: Uuid,
    pub quantity: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TransferRequest {
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub items: Vec<TransferItemRequest>,
    pub notes: Option<String>,
}

// ============================================================================
// Errors
// ============================================================================

#[derive(Debug, Error)]
pub enum StockError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("Insufficient stock for SKU {sku_code}: available {available}, requested {requested}")]
    InsufficientStock {
        sku_code: String,
        available: f64,
        requested: f64,
    },
    #[error("Database error: {0}")]
    Database(#[from] DbErr),
}

// ============================================================================
// Helpers
// ============================================================================

/// ราคามาตรฐานของ SKU ณ ตอนนี้ (snapshot ลง ledger เพื่อให้ต้นทุนย้อนหลังไม่เปลี่ยน)
async fn sku_standard_cost<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
) -> Result<Option<Decimal>, StockError> {
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT standard_cost::text AS cost FROM skus WHERE id = CAST($1 AS uuid)",
        vec![Value::from(sku_id.to_string())],
    );
    let Some(row) = db.query_one(statement).await? else {
        return Ok(None);
    };
    let cost: Option<String> = row.try_get("", "cost").ok().flatten();
    Ok(cost
        .and_then(|value| Decimal::from_str(&value).ok())
        .filter(|value| *value > Decimal::ZERO))
}

fn to_decimal(value: f64) -> Result<Decimal, StockError> {
    if !value.is_finite() {
        return Err(StockError::Validation(
            "Quantity must be a finite number".to_string(),
        ));
    }
    value
        .to_string()
        .parse::<Decimal>()
        .map_err(|_| StockError::Validation(format!("Invalid quantity: {value}")))
}

fn to_f64(value: &Decimal) -> f64 {
    value.to_string().parse::<f64>().unwrap_or(0.0)
}

fn next_transaction_number(prefix: &str) -> String {
    format!(
        "{}-{}-{}",
        prefix,
        Utc::now().format("%Y%m%d%H%M%S"),
        &Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    )
}

async fn lookups<C: ConnectionTrait>(
    db: &C,
) -> Result<
    (
        HashMap<Uuid, (String, String)>,
        HashMap<Uuid, (String, String)>,
    ),
    StockError,
> {
    let sku_rows = skus::Entity::find().all(db).await?;
    let warehouse_rows = warehouses::Entity::find().all(db).await?;

    let sku_map = sku_rows
        .into_iter()
        .map(|s| (s.id, (s.sku_code, s.name)))
        .collect();
    let warehouse_map = warehouse_rows
        .into_iter()
        .map(|w| (w.id, (w.code, w.name)))
        .collect();

    Ok((sku_map, warehouse_map))
}

fn balance_from(
    level: levels::Model,
    sku_map: &HashMap<Uuid, (String, String)>,
    warehouse_map: &HashMap<Uuid, (String, String)>,
) -> InventoryBalanceDto {
    let (sku_code, sku_name) = sku_map
        .get(&level.sku_id)
        .cloned()
        .unwrap_or_else(|| ("UNKNOWN".to_string(), "Unknown SKU".to_string()));
    let (warehouse_code, warehouse_name) = warehouse_map
        .get(&level.warehouse_id)
        .cloned()
        .unwrap_or_else(|| ("UNKNOWN".to_string(), "Unknown warehouse".to_string()));

    let quantity = to_f64(&level.quantity);
    let reserved = to_f64(&level.reserved_quantity);

    InventoryBalanceDto {
        inventory: InventoryLevelDto {
            id: level.id,
            sku_id: level.sku_id,
            warehouse_id: level.warehouse_id,
            quantity,
            reserved_quantity: reserved,
            reorder_point: to_f64(&level.reorder_point),
            available_quantity: quantity - reserved,
            created_at: level.created_at,
            updated_at: level.updated_at,
        },
        sku_code,
        sku_name,
        warehouse_code,
        warehouse_name,
    }
}

async fn to_balance<C: ConnectionTrait>(
    db: &C,
    level: levels::Model,
) -> Result<InventoryBalanceDto, StockError> {
    let (sku_map, warehouse_map) = lookup_scope(db, &level.sku_id, &level.warehouse_id).await?;
    Ok(balance_from(level, &sku_map, &warehouse_map))
}

async fn lookup_scope<C: ConnectionTrait>(
    db: &C,
    sku_id: &Uuid,
    warehouse_id: &Uuid,
) -> Result<
    (
        HashMap<Uuid, (String, String)>,
        HashMap<Uuid, (String, String)>,
    ),
    StockError,
> {
    let sku = skus::Entity::find_by_id(*sku_id).one(db).await?;
    let warehouse = warehouses::Entity::find_by_id(*warehouse_id)
        .one(db)
        .await?;

    let mut sku_map = HashMap::new();
    if let Some(s) = sku {
        sku_map.insert(s.id, (s.sku_code, s.name));
    }
    let mut warehouse_map = HashMap::new();
    if let Some(w) = warehouse {
        warehouse_map.insert(w.id, (w.code, w.name));
    }
    Ok((sku_map, warehouse_map))
}

// ============================================================================
// Queries
// ============================================================================

/// `GET /api/v1/inventory` and `GET /api/v1/inventory/balance`
pub async fn list_balances(
    db: &DatabaseConnection,
    warehouse_id: Option<Uuid>,
    sku_id: Option<Uuid>,
    page: u64,
    page_size: u64,
) -> Result<Vec<InventoryBalanceDto>, StockError> {
    let mut query = levels::Entity::find();
    if let Some(warehouse_id) = warehouse_id {
        query = query.filter(levels::Column::WarehouseId.eq(warehouse_id));
    }
    if let Some(sku_id) = sku_id {
        query = query.filter(levels::Column::SkuId.eq(sku_id));
    }

    let rows = query
        .order_by_asc(levels::Column::SkuId)
        .order_by_asc(levels::Column::WarehouseId)
        .offset((page.saturating_sub(1)) * page_size)
        .limit(page_size)
        .all(db)
        .await?;

    let (sku_map, warehouse_map) = lookups(db).await?;
    Ok(rows
        .into_iter()
        .map(|level| balance_from(level, &sku_map, &warehouse_map))
        .collect())
}

/// `GET /api/v1/inventory/transactions`
pub async fn list_transactions(
    db: &DatabaseConnection,
    sku_id: Option<Uuid>,
    warehouse_id: Option<Uuid>,
    transaction_type: Option<String>,
    page: u64,
    page_size: u64,
) -> Result<(Vec<InventoryTransactionDto>, u64), StockError> {
    let mut query = transactions::Entity::find();
    if let Some(sku_id) = sku_id {
        query = query.filter(transactions::Column::SkuId.eq(sku_id));
    }
    if let Some(warehouse_id) = warehouse_id {
        query = query.filter(transactions::Column::WarehouseId.eq(warehouse_id));
    }
    if let Some(transaction_type) = transaction_type {
        query = query.filter(transactions::Column::TransactionType.eq(transaction_type));
    }

    let total = query.clone().count(db).await?;
    let rows = query
        .order_by_desc(transactions::Column::CreatedAt)
        .offset((page.saturating_sub(1)) * page_size)
        .limit(page_size)
        .all(db)
        .await?;

    let data = rows
        .into_iter()
        .map(|tx| InventoryTransactionDto {
            id: tx.id,
            unit_cost: tx.unit_cost.map(|value| to_f64(&value)),
            transaction_number: tx.transaction_number,
            transaction_type: tx.transaction_type,
            sku_id: tx.sku_id,
            warehouse_id: tx.warehouse_id,
            quantity: to_f64(&tx.quantity),
            reference_type: tx.reference_type,
            reference_id: tx.reference_id,
            reference_number: tx.reference_number,
            notes: tx.notes,
            location_type: tx.location_type,
            location_id: tx.location_id,
            write_off_reason: tx.write_off_reason,
            created_by: tx.created_by,
            created_at: tx.created_at,
        })
        .collect();

    Ok((data, total))
}

// ============================================================================
// Commands
// ============================================================================

/// Ledger metadata for a stock movement triggered by another module
/// (e.g. a goods receipt). `None` means a manual adjustment.
#[derive(Debug, Clone)]
pub struct StockReference {
    pub reference_type: String,
    pub reference_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub transaction_type: String,
    pub transaction_prefix: String,
    /// ปลายทางของ movement (WAREHOUSE/VESSEL/SCRAP/EXPIRED)
    pub location_type: Option<String>,
    pub location_id: Option<Uuid>,
    /// expired | damaged | scrap | lost
    pub write_off_reason: Option<String>,
}

impl StockReference {
    /// กำหนด location ปลายทาง (เช่น เรือที่ของถูกส่งไป)
    pub fn at_location(mut self, location_type: &str, location_id: Option<Uuid>) -> Self {
        self.location_type = Some(location_type.to_string());
        self.location_id = location_id;
        self
    }

    pub fn with_write_off_reason(mut self, reason: &str) -> Self {
        self.write_off_reason = Some(reason.to_string());
        self
    }
}

impl StockReference {
    /// Outbound movement created by `POST /api/v1/inventory/issue`.
    pub fn issue(
        reference_type: String,
        reference_id: Option<Uuid>,
        reference_number: Option<String>,
    ) -> Self {
        Self {
            reference_type,
            reference_id,
            reference_number,
            transaction_type: "Issue".to_string(),
            transaction_prefix: "ISS".to_string(),
            location_type: None,
            location_id: None,
            write_off_reason: None,
        }
    }

    /// Inbound movement created by `POST /api/v1/purchase/receipts`.
    pub fn goods_receipt(gr_id: Uuid, gr_number: &str) -> Self {
        Self {
            reference_type: "GOODS_RECEIPT".to_string(),
            reference_id: Some(gr_id),
            reference_number: Some(gr_number.to_string()),
            transaction_type: "GoodsReceipt".to_string(),
            transaction_prefix: "GR".to_string(),
            location_type: None,
            location_id: None,
            write_off_reason: None,
        }
    }
}

/// `POST /api/v1/inventory/adjust` - signed manual adjustment.
pub async fn adjust(
    db: &DatabaseConnection,
    request: AdjustRequest,
    idempotency_key: Option<String>,
    created_by: String,
    reference: Option<StockReference>,
) -> Result<InventoryBalanceDto, StockError> {
    let delta = to_decimal(request.quantity)?;
    if delta == Decimal::ZERO {
        return Err(StockError::Validation(
            "Adjustment quantity must not be zero".to_string(),
        ));
    }
    if request.reason.trim().is_empty() {
        return Err(StockError::Validation("Reason is required".to_string()));
    }

    let txn = db.begin().await?;

    // Idempotent replay: same key -> return current balance, do not re-apply.
    if let Some(key) = idempotency_key.as_deref() {
        if let Some(existing) = transactions::Entity::find()
            .filter(transactions::Column::IdempotencyKey.eq(key))
            .one(&txn)
            .await?
        {
            let level = levels::Entity::find()
                .filter(levels::Column::SkuId.eq(existing.sku_id))
                .filter(levels::Column::WarehouseId.eq(existing.warehouse_id))
                .one(&txn)
                .await?
                .ok_or_else(|| StockError::NotFound("Inventory level not found".to_string()))?;
            let dto = to_balance(&txn, level).await?;
            txn.commit().await?;
            return Ok(dto);
        }
    }

    let current = levels::Entity::find()
        .filter(levels::Column::SkuId.eq(request.sku_id))
        .filter(levels::Column::WarehouseId.eq(request.warehouse_id))
        .lock_exclusive()
        .one(&txn)
        .await?;

    let level = match current {
        Some(existing) => {
            let new_quantity = existing.quantity + delta;
            if new_quantity < Decimal::ZERO {
                let sku_code = skus::Entity::find_by_id(request.sku_id)
                    .one(&txn)
                    .await?
                    .map(|s| s.sku_code)
                    .unwrap_or_else(|| request.sku_id.to_string());
                return Err(StockError::InsufficientStock {
                    sku_code,
                    available: to_f64(&existing.quantity),
                    requested: to_f64(&delta).abs(),
                });
            }

            let mut active: levels::ActiveModel = existing.clone().into();
            active.quantity = Set(new_quantity);
            active.version = Set(existing.version + 1);
            active.updated_at = Set(Utc::now().naive_utc());
            active.update(&txn).await?
        }
        None => {
            if delta < Decimal::ZERO {
                return Err(StockError::InsufficientStock {
                    sku_code: request.sku_id.to_string(),
                    available: 0.0,
                    requested: to_f64(&delta).abs(),
                });
            }
            levels::ActiveModel {
                sku_id: Set(request.sku_id),
                warehouse_id: Set(request.warehouse_id),
                quantity: Set(delta),
                ..Default::default()
            }
            .insert(&txn)
            .await?
        }
    };

    let (
        reference_type,
        reference_id,
        reference_number,
        transaction_type,
        prefix,
        location_type,
        location_id,
        write_off_reason,
    ) = match reference {
        Some(reference) => (
            reference.reference_type,
            reference.reference_id,
            reference
                .reference_number
                .or_else(|| Some(request.reason.clone())),
            reference.transaction_type,
            reference.transaction_prefix,
            reference.location_type,
            reference.location_id,
            reference.write_off_reason,
        ),
        None => (
            "MANUAL_ADJUSTMENT".to_string(),
            None,
            Some(request.reason.clone()),
            "Adjustment".to_string(),
            "ADJ".to_string(),
            Some("WAREHOUSE".to_string()),
            Some(request.warehouse_id),
            None,
        ),
    };

    let unit_cost = sku_standard_cost(&txn, request.sku_id).await?;

    transactions::ActiveModel {
        transaction_number: Set(next_transaction_number(&prefix)),
        transaction_type: Set(transaction_type),
        sku_id: Set(request.sku_id),
        warehouse_id: Set(request.warehouse_id),
        quantity: Set(delta),
        unit_cost: Set(unit_cost),
        reference_type: Set(Some(reference_type)),
        reference_id: Set(reference_id),
        reference_number: Set(reference_number),
        notes: Set(request.notes.clone()),
        location_type: Set(location_type),
        location_id: Set(location_id),
        write_off_reason: Set(write_off_reason),
        created_by: Set(created_by),
        idempotency_key: Set(idempotency_key),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let dto = to_balance(&txn, level).await?;
    txn.commit().await?;
    Ok(dto)
}

/// `POST /api/v1/inventory/issue` - consume stock for outbound demand.
///
/// Reuses [`adjust`] (same row locks + idempotency + negative-stock guard) but
/// writes a dedicated `Issue` ledger entry linked to the reference document.
pub async fn issue(
    db: &DatabaseConnection,
    request: IssueRequest,
    idempotency_key: Option<String>,
    created_by: String,
) -> Result<InventoryBalanceDto, StockError> {
    if !request.quantity.is_finite() || request.quantity <= 0.0 {
        return Err(StockError::Validation(
            "Issue quantity must be greater than zero".to_string(),
        ));
    }

    let reference = StockReference::issue(
        request
            .reference_type
            .unwrap_or_else(|| "ISSUE".to_string()),
        request.reference_id,
        request.reference_number,
    );

    adjust(
        db,
        AdjustRequest {
            sku_id: request.sku_id,
            warehouse_id: request.warehouse_id,
            quantity: -request.quantity,
            reason: request.reason,
            notes: request.notes,
        },
        idempotency_key,
        created_by,
        Some(reference),
    )
    .await
}

/// `POST /api/v1/inventory/issue-batch` — เบิกหลาย SKU จากคลังเดียวในธุรกรรมเดียว
///
/// ต่างจาก [`issue`] (บรรทัดเดียว) ตรงที่ล็อกระดับสต็อกของทุก SKU
/// เรียงตาม `sku_id` ก่อน แล้วตรวจว่าพอทั้งหมด → เขียน ledger ทุกรายการ
/// แล้ว commit ครั้งเดียว ถ้ารายการใดไม่พอจะไม่มีอะไรถูกตัดเลย
pub async fn issue_batch(
    db: &DatabaseConnection,
    request: IssueBatchRequest,
    idempotency_key: Option<String>,
    created_by: String,
) -> Result<Vec<InventoryBalanceDto>, StockError> {
    if request.items.is_empty() {
        return Err(StockError::Validation(
            "Issue must contain at least one item".to_string(),
        ));
    }
    if request.reason.trim().is_empty() {
        return Err(StockError::Validation("Reason is required".to_string()));
    }

    let mut seen: HashSet<Uuid> = HashSet::new();
    let mut wanted: Vec<(Uuid, Decimal)> = Vec::with_capacity(request.items.len());
    for item in &request.items {
        if !seen.insert(item.sku_id) {
            return Err(StockError::Validation(format!(
                "Duplicate SKU in issue items: {}",
                item.sku_id
            )));
        }
        let quantity = to_decimal(item.quantity)?;
        if quantity <= Decimal::ZERO {
            return Err(StockError::Validation(
                "Issue quantity must be greater than zero".to_string(),
            ));
        }
        wanted.push((item.sku_id, quantity));
    }
    // ล็อก/ตรวจตามลำดับ sku_id เสมอ เพื่อกัน deadlock กับ request อื่น
    wanted.sort_by_key(|(sku_id, _)| *sku_id);

    let mut reference = StockReference::issue(
        request
            .reference_type
            .unwrap_or_else(|| "ISSUE".to_string()),
        request.reference_id,
        request.reference_number,
    );
    if request.location_type.is_some() || request.location_id.is_some() {
        reference.location_type = request.location_type.clone();
        reference.location_id = request.location_id;
    }

    let txn = db.begin().await?;

    // idempotent replay: ถ้า key นี้เคยบันทึกแล้ว คืนยอดปัจจุบันโดยไม่ตัดซ้ำ
    if let Some(key) = idempotency_key.as_deref() {
        if transactions::Entity::find()
            .filter(transactions::Column::IdempotencyKey.eq(key))
            .one(&txn)
            .await?
            .is_some()
        {
            let mut replay = Vec::new();
            for (sku_id, _) in &wanted {
                if let Some(level) = levels::Entity::find()
                    .filter(levels::Column::SkuId.eq(*sku_id))
                    .filter(levels::Column::WarehouseId.eq(request.warehouse_id))
                    .one(&txn)
                    .await?
                {
                    replay.push(to_balance(&txn, level).await?);
                }
            }
            txn.commit().await?;
            return Ok(replay);
        }
    }

    let sku_ids: Vec<Uuid> = wanted.iter().map(|(sku_id, _)| *sku_id).collect();
    let locked = levels::Entity::find()
        .filter(levels::Column::SkuId.is_in(sku_ids))
        .filter(levels::Column::WarehouseId.eq(request.warehouse_id))
        .order_by_asc(levels::Column::SkuId)
        .lock_exclusive()
        .all(&txn)
        .await?;

    let by_sku: HashMap<Uuid, levels::Model> = locked
        .into_iter()
        .map(|level| (level.sku_id, level))
        .collect();

    // ตรวจให้ครบก่อนเขียนอะไรทั้งสิ้น
    for (sku_id, quantity) in &wanted {
        let available = by_sku
            .get(sku_id)
            .map(|l| l.quantity)
            .unwrap_or(Decimal::ZERO);
        if available < *quantity {
            let sku_code = skus::Entity::find_by_id(*sku_id)
                .one(&txn)
                .await?
                .map(|sku| sku.sku_code)
                .unwrap_or_else(|| sku_id.to_string());
            return Err(StockError::InsufficientStock {
                sku_code,
                available: to_f64(&available),
                requested: to_f64(quantity),
            });
        }
    }

    let reference_type = reference.reference_type.clone();
    let reference_id = reference.reference_id;
    let reference_number = reference.reference_number.clone();

    let mut results = Vec::with_capacity(wanted.len());
    for (sku_id, quantity) in &wanted {
        let level = by_sku
            .get(sku_id)
            .cloned()
            .ok_or_else(|| StockError::NotFound(format!("No stock for SKU {sku_id}")))?;

        let mut active: levels::ActiveModel = level.clone().into();
        active.quantity = Set(level.quantity - *quantity);
        active.version = Set(level.version + 1);
        active.updated_at = Set(Utc::now().naive_utc());
        let updated = active.update(&txn).await?;

        let unit_cost = sku_standard_cost(&txn, *sku_id).await?;

        transactions::ActiveModel {
            transaction_number: Set(next_transaction_number(&reference.transaction_prefix)),
            transaction_type: Set(reference.transaction_type.clone()),
            sku_id: Set(*sku_id),
            warehouse_id: Set(request.warehouse_id),
            quantity: Set(-*quantity),
            unit_cost: Set(unit_cost),
            reference_type: Set(Some(reference_type.clone())),
            reference_id: Set(reference_id),
            reference_number: Set(reference_number.clone()),
            notes: Set(request
                .notes
                .clone()
                .or_else(|| Some(request.reason.clone()))),
            location_type: Set(reference.location_type.clone()),
            location_id: Set(reference.location_id),
            created_by: Set(created_by.clone()),
            idempotency_key: Set(idempotency_key.clone()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        results.push(to_balance(&txn, updated).await?);
    }

    txn.commit().await?;
    Ok(results)
}

/// `POST /api/v1/inventory/return-batch` — คืนของจากเอกสารที่เคยเบิก
///
/// เพิ่มสต็อกกลับเข้าเดิมในธุรกรรมเดียว และ **ห้ามคืนเกินยอดที่เบิกไป** ของ
/// เอกสารอ้างอิงเดียวกัน (ดูจาก ledger: Issue − Return ต่อ SKU)
pub async fn return_batch(
    db: &DatabaseConnection,
    request: ReturnBatchRequest,
    idempotency_key: Option<String>,
    created_by: String,
) -> Result<Vec<InventoryBalanceDto>, StockError> {
    if request.items.is_empty() {
        return Err(StockError::Validation(
            "Return must contain at least one item".to_string(),
        ));
    }

    let mut seen: HashSet<Uuid> = HashSet::new();
    let mut wanted: Vec<(Uuid, Decimal)> = Vec::with_capacity(request.items.len());
    for item in &request.items {
        if !seen.insert(item.sku_id) {
            return Err(StockError::Validation(format!(
                "Duplicate SKU in return items: {}",
                item.sku_id
            )));
        }
        let quantity = to_decimal(item.quantity)?;
        if quantity <= Decimal::ZERO {
            return Err(StockError::Validation(
                "Return quantity must be greater than zero".to_string(),
            ));
        }
        wanted.push((item.sku_id, quantity));
    }
    wanted.sort_by_key(|(sku_id, _)| *sku_id);

    let reference_type = request
        .reference_type
        .clone()
        .unwrap_or_else(|| "ISSUE".to_string());

    let txn = db.begin().await?;

    // ต้องรู้ยอดที่เบิกไปของเอกสารนี้ก่อน (ถ้าระบุ reference_id มา)
    if let Some(reference_id) = request.reference_id {
        for (sku_id, quantity) in &wanted {
            let issued = transactions::Entity::find()
                .filter(transactions::Column::ReferenceType.eq(reference_type.clone()))
                .filter(transactions::Column::ReferenceId.eq(reference_id))
                .filter(transactions::Column::SkuId.eq(*sku_id))
                .all(&txn)
                .await?
                .into_iter()
                .fold(Decimal::ZERO, |sum, tx| {
                    // Issue ถูกบันทึกเป็นค่าลบ, Return เป็นค่าบวก
                    if tx.quantity < Decimal::ZERO {
                        sum + tx.quantity.abs()
                    } else {
                        sum - tx.quantity
                    }
                });

            if issued < *quantity {
                let sku_code = skus::Entity::find_by_id(*sku_id)
                    .one(&txn)
                    .await?
                    .map(|sku| sku.sku_code)
                    .unwrap_or_else(|| sku_id.to_string());
                return Err(StockError::Validation(format!(
                    "Cannot return {quantity} of {sku_code}: only {issued} issued so far"
                )));
            }
        }
    }

    let sku_ids: Vec<Uuid> = wanted.iter().map(|(sku_id, _)| *sku_id).collect();
    let locked = levels::Entity::find()
        .filter(levels::Column::SkuId.is_in(sku_ids))
        .filter(levels::Column::WarehouseId.eq(request.warehouse_id))
        .order_by_asc(levels::Column::SkuId)
        .lock_exclusive()
        .all(&txn)
        .await?;

    let mut by_sku: HashMap<Uuid, levels::Model> = locked
        .into_iter()
        .map(|level| (level.sku_id, level))
        .collect();

    let mut results = Vec::with_capacity(wanted.len());
    for (sku_id, quantity) in &wanted {
        let level = match by_sku.remove(sku_id) {
            Some(existing) => {
                let mut active: levels::ActiveModel = existing.clone().into();
                active.quantity = Set(existing.quantity + *quantity);
                active.version = Set(existing.version + 1);
                active.updated_at = Set(Utc::now().naive_utc());
                active.update(&txn).await?
            }
            None => {
                levels::ActiveModel {
                    sku_id: Set(*sku_id),
                    warehouse_id: Set(request.warehouse_id),
                    quantity: Set(*quantity),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
            }
        };

        let unit_cost = sku_standard_cost(&txn, *sku_id).await?;

        transactions::ActiveModel {
            transaction_number: Set(next_transaction_number("RET")),
            transaction_type: Set("Return".to_string()),
            sku_id: Set(*sku_id),
            warehouse_id: Set(request.warehouse_id),
            quantity: Set(*quantity),
            unit_cost: Set(unit_cost),
            reference_type: Set(Some(reference_type.clone())),
            reference_id: Set(request.reference_id),
            reference_number: Set(request.reference_number.clone()),
            notes: Set(request
                .notes
                .clone()
                .or_else(|| Some(request.reason.clone()))),
            location_type: Set(Some("WAREHOUSE".to_string())),
            location_id: Set(Some(request.warehouse_id)),
            created_by: Set(created_by.clone()),
            idempotency_key: Set(idempotency_key.clone()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        results.push(to_balance(&txn, level).await?);
    }

    txn.commit().await?;
    Ok(results)
}

/// รายการเบิกที่อ้างถึงเอกสารเดียวกัน (เช่น ใบสั่งงานหนึ่งใบ)
pub async fn list_issues_by_reference(
    db: &DatabaseConnection,
    reference_type: &str,
    reference_id: Uuid,
) -> Result<Vec<InventoryTransactionDto>, StockError> {
    let rows = transactions::Entity::find()
        .filter(transactions::Column::ReferenceType.eq(reference_type))
        .filter(transactions::Column::ReferenceId.eq(reference_id))
        .order_by_asc(transactions::Column::CreatedAt)
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|tx| InventoryTransactionDto {
            id: tx.id,
            unit_cost: tx.unit_cost.map(|value| to_f64(&value)),
            transaction_number: tx.transaction_number,
            transaction_type: tx.transaction_type,
            sku_id: tx.sku_id,
            warehouse_id: tx.warehouse_id,
            quantity: to_f64(&tx.quantity),
            reference_type: tx.reference_type,
            reference_id: tx.reference_id,
            reference_number: tx.reference_number,
            notes: tx.notes,
            location_type: tx.location_type,
            location_id: tx.location_id,
            write_off_reason: tx.write_off_reason,
            created_by: tx.created_by,
            created_at: tx.created_at,
        })
        .collect())
}

/// `POST /api/v1/inventory/transfer` - move stock between two warehouses.
pub async fn transfer(
    db: &DatabaseConnection,
    request: TransferRequest,
    idempotency_key: Option<String>,
    created_by: String,
) -> Result<Vec<InventoryBalanceDto>, StockError> {
    if request.from_warehouse_id == request.to_warehouse_id {
        return Err(StockError::Validation(
            "Source and destination warehouse must differ".to_string(),
        ));
    }
    if request.items.is_empty() {
        return Err(StockError::Validation(
            "Transfer must contain at least one item".to_string(),
        ));
    }

    let mut seen: HashSet<Uuid> = HashSet::new();
    for item in &request.items {
        if !seen.insert(item.sku_id) {
            return Err(StockError::Validation(
                "Duplicate SKU in transfer items".to_string(),
            ));
        }
        if to_decimal(item.quantity)? <= Decimal::ZERO {
            return Err(StockError::Validation(
                "Transfer quantity must be greater than zero".to_string(),
            ));
        }
    }

    let txn = db.begin().await?;

    if let Some(key) = idempotency_key.as_deref() {
        if transactions::Entity::find()
            .filter(transactions::Column::IdempotencyKey.eq(key))
            .one(&txn)
            .await?
            .is_some()
        {
            let (sku_map, warehouse_map) = lookups(&txn).await?;
            let mut replay = Vec::new();
            for item in &request.items {
                if let Some(level) = levels::Entity::find()
                    .filter(levels::Column::SkuId.eq(item.sku_id))
                    .filter(levels::Column::WarehouseId.eq(request.to_warehouse_id))
                    .one(&txn)
                    .await?
                {
                    replay.push(balance_from(level, &sku_map, &warehouse_map));
                }
            }
            txn.commit().await?;
            return Ok(replay);
        }
    }

    let mut results = Vec::new();

    for item in &request.items {
        let quantity = to_decimal(item.quantity)?;

        // Lock both legs in a deterministic order (warehouse id) to avoid
        // deadlocks between opposing transfers.
        let mut legs = levels::Entity::find()
            .filter(levels::Column::SkuId.eq(item.sku_id))
            .filter(
                levels::Column::WarehouseId
                    .is_in([request.from_warehouse_id, request.to_warehouse_id]),
            )
            .order_by_asc(levels::Column::WarehouseId)
            .lock_exclusive()
            .all(&txn)
            .await?;

        let from_index = legs
            .iter()
            .position(|l| l.warehouse_id == request.from_warehouse_id)
            .ok_or_else(|| {
                StockError::NotFound(format!(
                    "No stock for SKU {} in the source warehouse",
                    item.sku_id
                ))
            })?;
        let from_level = legs.remove(from_index);

        if from_level.quantity < quantity {
            let sku_code = skus::Entity::find_by_id(item.sku_id)
                .one(&txn)
                .await?
                .map(|s| s.sku_code)
                .unwrap_or_else(|| item.sku_id.to_string());
            return Err(StockError::InsufficientStock {
                sku_code,
                available: to_f64(&from_level.quantity),
                requested: to_f64(&quantity),
            });
        }

        let mut from_active: levels::ActiveModel = from_level.clone().into();
        from_active.quantity = Set(from_level.quantity - quantity);
        from_active.version = Set(from_level.version + 1);
        from_active.updated_at = Set(Utc::now().naive_utc());
        from_active.update(&txn).await?;

        let to_level = match legs.into_iter().next() {
            Some(existing) => {
                let mut active: levels::ActiveModel = existing.clone().into();
                active.quantity = Set(existing.quantity + quantity);
                active.version = Set(existing.version + 1);
                active.updated_at = Set(Utc::now().naive_utc());
                active.update(&txn).await?
            }
            None => {
                levels::ActiveModel {
                    sku_id: Set(item.sku_id),
                    warehouse_id: Set(request.to_warehouse_id),
                    quantity: Set(quantity),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
            }
        };

        let out_transaction_id = Uuid::new_v4();
        let notes = request.notes.clone();
        let unit_cost = sku_standard_cost(&txn, item.sku_id).await?;

        transactions::ActiveModel {
            id: Set(out_transaction_id),
            transaction_number: Set(next_transaction_number("TRF-OUT")),
            transaction_type: Set("TransferOut".to_string()),
            sku_id: Set(item.sku_id),
            warehouse_id: Set(request.from_warehouse_id),
            quantity: Set(-quantity),
            unit_cost: Set(unit_cost),
            reference_type: Set(Some("WAREHOUSE_TRANSFER".to_string())),
            reference_id: Set(Some(out_transaction_id)),
            reference_number: Set(Some(format!(
                "{} -> {}",
                request.from_warehouse_id, request.to_warehouse_id
            ))),
            notes: Set(notes.clone()),
            created_by: Set(created_by.clone()),
            idempotency_key: Set(idempotency_key.clone()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        transactions::ActiveModel {
            transaction_number: Set(next_transaction_number("TRF-IN")),
            transaction_type: Set("TransferIn".to_string()),
            sku_id: Set(item.sku_id),
            warehouse_id: Set(request.to_warehouse_id),
            quantity: Set(quantity),
            unit_cost: Set(unit_cost),
            reference_type: Set(Some("WAREHOUSE_TRANSFER".to_string())),
            reference_id: Set(Some(out_transaction_id)),
            reference_number: Set(Some(format!(
                "{} -> {}",
                request.from_warehouse_id, request.to_warehouse_id
            ))),
            notes: Set(notes),
            created_by: Set(created_by.clone()),
            idempotency_key: Set(None),
            related_transaction_id: Set(Some(out_transaction_id)),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        results.push(to_balance(&txn, to_level).await?);
    }

    txn.commit().await?;
    Ok(results)
}

// ============================================================================
// Write-off (ของหมดอายุ/ของเสีย) + On-vessel stock (Location = เรือ)
// ============================================================================

/// `POST /api/v1/inventory/write-off` — ตัดจำหน่ายของออกจากคลัง
#[derive(Debug, Clone, Deserialize)]
pub struct WriteOffRequest {
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    /// จำนวนที่ตัดจำหน่าย (ค่าบวก)
    pub quantity: f64,
    /// expired | damaged | scrap | lost
    pub reason: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OnVesselRow {
    pub sku_id: Uuid,
    pub sku_code: String,
    pub sku_name: String,
    pub unit: String,
    pub quantity: f64,
}

/// ตัดของออกจากคลังเป็นของหมดอายุ/ของเสีย (ledger บันทึก reason + location)
pub async fn write_off(
    db: &DatabaseConnection,
    request: WriteOffRequest,
    idempotency_key: Option<String>,
    created_by: String,
) -> Result<InventoryBalanceDto, StockError> {
    if !request.quantity.is_finite() || request.quantity <= 0.0 {
        return Err(StockError::Validation(
            "Write-off quantity must be greater than zero".to_string(),
        ));
    }
    let reason = request.reason.trim().to_lowercase();
    let (label, location_type) = match reason.as_str() {
        "expired" => ("สินค้าหมดอายุ", "EXPIRED"),
        "damaged" => ("สินค้าเสียหาย", "SCRAP"),
        "scrap" => ("ตัดเป็นของเสีย", "SCRAP"),
        "lost" => ("สูญหาย", "SCRAP"),
        _ => {
            return Err(StockError::Validation(
                "reason ต้องเป็น expired | damaged | scrap | lost".to_string(),
            ))
        }
    };

    let reference = StockReference {
        reference_type: "WRITE_OFF".to_string(),
        reference_id: None,
        reference_number: Some(format!("{label} ({reason})")),
        transaction_type: "WriteOff".to_string(),
        transaction_prefix: "WO".to_string(),
        location_type: Some(location_type.to_string()),
        location_id: None,
        write_off_reason: Some(reason),
    };

    adjust(
        db,
        AdjustRequest {
            sku_id: request.sku_id,
            warehouse_id: request.warehouse_id,
            quantity: -request.quantity,
            reason: label.to_string(),
            notes: request.notes,
        },
        idempotency_key,
        created_by,
        Some(reference),
    )
    .await
}

/// ยอดคงเหลือบนเรือ (Location = VESSEL) จาก ledger — Issue(–) + Return(+)
pub async fn on_vessel_stock(
    db: &DatabaseConnection,
    vessel_id: Uuid,
) -> Result<Vec<OnVesselRow>, StockError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT t.sku_id::text AS sku_id, s.sku_code, s.name AS sku_name, s.unit,
               SUM(-t.quantity)::float8 AS quantity
        FROM inventory_transactions t
        JOIN skus s ON s.id = t.sku_id
        WHERE t.location_type = 'VESSEL'
          AND t.location_id = CAST($1 AS uuid)
        GROUP BY t.sku_id, s.sku_code, s.name, s.unit
        HAVING SUM(-t.quantity) <> 0
        ORDER BY s.sku_code
        "#,
        vec![vessel_id.into()],
    );

    let rows = db.query_all(stmt).await?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        result.push(OnVesselRow {
            sku_id: row
                .try_get::<String>("", "sku_id")
                .ok()
                .and_then(|value| Uuid::parse_str(&value).ok())
                .unwrap_or_default(),
            sku_code: row.try_get("", "sku_code").unwrap_or_default(),
            sku_name: row.try_get("", "sku_name").unwrap_or_default(),
            unit: row.try_get("", "unit").unwrap_or_default(),
            quantity: row.try_get("", "quantity").unwrap_or_default(),
        });
    }
    Ok(result)
}
