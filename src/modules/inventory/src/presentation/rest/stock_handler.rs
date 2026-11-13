//! REST handlers for the v1 inventory API (multi-warehouse stock model).
//!
//! Mounted at `/api/v1/inventory`:
//! - `GET    /`              list stock balances
//! - `GET    /balance`       list stock balances (optionally by warehouse)
//! - `GET    /transactions`  paginated movement ledger
//! - `POST   /adjust`        signed manual adjustment
//! - `POST   /issue`         outbound consumption (stock issue)
//! - `POST   /transfer`      warehouse-to-warehouse transfer

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement, Value};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::stock_service::{
    self, AdjustRequest, InventoryBalanceDto, InventoryTransactionDto, IssueRequest, OnVesselRow,
    StockError, TransferRequest, WriteOffRequest,
};

const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 500;

/// Route table only - kept separate from `create_v1_router` so the paths can be
/// validated without a database connection (axum panics on invalid patterns).
fn v1_routes() -> Router<DatabaseConnection> {
    Router::new()
        .route("/", get(list_inventory))
        .route("/balance", get(list_balance))
        .route("/transactions", get(list_transactions))
        .route("/adjust", post(adjust_stock))
        .route("/issue", post(issue_stock))
        .route("/write-off", post(write_off_stock))
        .route("/on-vessel", get(on_vessel_stock))
        .route("/transfer", post(transfer_stock))
        // ราคามาตรฐานต่อ SKU (ใช้ snapshot ต้นทุนวัสดุต่องาน)
        .route("/sku-costs", get(list_sku_costs))
        .route("/sku-costs/:sku_id", put(set_sku_cost))
}

pub fn create_v1_router(db: DatabaseConnection) -> Router {
    v1_routes().with_state(db)
}

#[derive(Debug, Deserialize)]
pub struct ListBalanceQuery {
    pub warehouse_id: Option<Uuid>,
    pub sku_id: Option<Uuid>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ListTransactionsQuery {
    pub sku_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub transaction_type: Option<String>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

/// `POST /api/v1/inventory/issue` - consume stock (outbound).
async fn issue_stock(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<IssueRequest>,
) -> Result<(StatusCode, Json<AdjustResponse>), StockError> {
    let inventory =
        stock_service::issue(&db, request, idempotency_key(&headers), actor(&headers)).await?;

    Ok((
        StatusCode::CREATED,
        Json(AdjustResponse {
            message: "Stock issued successfully".to_string(),
            inventory,
        }),
    ))
}

#[derive(Debug, Serialize)]
pub struct BalanceListResponse {
    pub data: Vec<InventoryBalanceDto>,
}

#[derive(Debug, Serialize)]
pub struct TransactionListResponse {
    pub data: Vec<InventoryTransactionDto>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

#[derive(Debug, Serialize)]
pub struct AdjustResponse {
    pub inventory: InventoryBalanceDto,
    pub message: String,
}

fn page_params(page: Option<u64>, page_size: Option<u64>) -> (u64, u64) {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    (page, page_size)
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-idempotency-key")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_string())
}

/// Actor recorded on the ledger. Until JWT middleware is wired in, the frontend
/// may pass `X-User-Id`; otherwise the movement is attributed to `system`.
fn actor(headers: &HeaderMap) -> String {
    headers
        .get("x-user-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("system")
        .to_string()
}

/// `GET /api/v1/inventory`
async fn list_inventory(
    State(db): State<DatabaseConnection>,
    Query(query): Query<ListBalanceQuery>,
) -> Result<Json<BalanceListResponse>, StockError> {
    let (page, page_size) = page_params(query.page, query.page_size);
    let data = stock_service::list_balances(&db, query.warehouse_id, query.sku_id, page, page_size)
        .await?;
    Ok(Json(BalanceListResponse { data }))
}

/// `GET /api/v1/inventory/balance`
async fn list_balance(
    State(db): State<DatabaseConnection>,
    Query(query): Query<ListBalanceQuery>,
) -> Result<Json<BalanceListResponse>, StockError> {
    let (page, page_size) = page_params(query.page, query.page_size);
    let data = stock_service::list_balances(&db, query.warehouse_id, query.sku_id, page, page_size)
        .await?;
    Ok(Json(BalanceListResponse { data }))
}

/// `GET /api/v1/inventory/transactions`
async fn list_transactions(
    State(db): State<DatabaseConnection>,
    Query(query): Query<ListTransactionsQuery>,
) -> Result<Json<TransactionListResponse>, StockError> {
    let (page, page_size) = page_params(query.page, query.page_size);
    let (data, total) = stock_service::list_transactions(
        &db,
        query.sku_id,
        query.warehouse_id,
        query.transaction_type,
        page,
        page_size,
    )
    .await?;

    Ok(Json(TransactionListResponse {
        data,
        total,
        page,
        page_size,
    }))
}

/// `POST /api/v1/inventory/adjust`
async fn adjust_stock(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<AdjustRequest>,
) -> Result<(StatusCode, Json<AdjustResponse>), StockError> {
    let inventory = stock_service::adjust(
        &db,
        request,
        idempotency_key(&headers),
        actor(&headers),
        None,
    )
    .await?;

    Ok((
        StatusCode::OK,
        Json(AdjustResponse {
            inventory,
            message: "Stock adjusted".to_string(),
        }),
    ))
}

/// `POST /api/v1/inventory/write-off` — ตัดของหมดอายุ/ของเสียออกจากคลัง
async fn write_off_stock(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<WriteOffRequest>,
) -> Result<(StatusCode, Json<AdjustResponse>), StockError> {
    let inventory =
        stock_service::write_off(&db, request, idempotency_key(&headers), actor(&headers)).await?;

    Ok((
        StatusCode::CREATED,
        Json(AdjustResponse {
            inventory,
            message: "Stock written off".to_string(),
        }),
    ))
}

#[derive(Debug, Deserialize)]
pub struct OnVesselQuery {
    pub vessel_id: Uuid,
}

/// `GET /api/v1/inventory/on-vessel?vessel_id=` — ยอดคงเหลือบนเรือจาก ledger
async fn on_vessel_stock(
    State(db): State<DatabaseConnection>,
    Query(query): Query<OnVesselQuery>,
) -> Result<Json<Vec<OnVesselRow>>, StockError> {
    Ok(Json(
        stock_service::on_vessel_stock(&db, query.vessel_id).await?,
    ))
}

/// `POST /api/v1/inventory/transfer`
async fn transfer_stock(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<TransferRequest>,
) -> Result<(StatusCode, Json<BalanceListResponse>), StockError> {
    let data =
        stock_service::transfer(&db, request, idempotency_key(&headers), actor(&headers)).await?;

    Ok((StatusCode::OK, Json(BalanceListResponse { data })))
}

impl IntoResponse for StockError {
    fn into_response(self) -> Response {
        let status = match &self {
            StockError::Validation(_) => StatusCode::BAD_REQUEST,
            StockError::NotFound(_) => StatusCode::NOT_FOUND,
            StockError::InsufficientStock { .. } => StatusCode::CONFLICT,
            StockError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = serde_json::json!({ "error": self.to_string() });
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Route patterns must be valid for axum 0.7 (`:param`, not `{param}`):
    /// axum panics while adding a route if the syntax is wrong, so building the
    /// route table without a database connection is a real regression guard.
    #[test]
    fn v1_route_table_builds() {
        let _router = v1_routes();
    }
}

// ============================================================== SKU costs

#[derive(Debug, Deserialize)]
pub struct SkuCostQuery {
    pub q: Option<String>,
    pub limit: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct SkuCostRow {
    pub sku_id: Uuid,
    pub sku_code: String,
    pub name: String,
    pub unit: String,
    pub standard_cost: f64,
}

#[derive(Debug, Deserialize)]
pub struct SetSkuCostRequest {
    pub standard_cost: f64,
}

/// `GET /api/v1/inventory/sku-costs` - ราคามาตรฐานของ SKU (สำหรับคิดต้นทุนวัสดุ)
async fn list_sku_costs(
    State(db): State<DatabaseConnection>,
    Query(query): Query<SkuCostQuery>,
) -> Result<Json<Vec<SkuCostRow>>, StockError> {
    let limit = query.limit.unwrap_or(200).clamp(1, 500) as i64;
    let pattern = format!("%{}%", query.q.unwrap_or_default());
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT id::text AS sku_id, sku_code, name, unit, standard_cost::text AS standard_cost
        FROM skus
        WHERE is_active AND (sku_code ILIKE $1 OR name ILIKE $1)
        ORDER BY sku_code
        LIMIT $2
        "#,
        vec![Value::from(pattern), Value::from(limit)],
    );
    let rows = db
        .query_all(statement)
        .await
        .map_err(StockError::Database)?;
    let data = rows
        .into_iter()
        .map(|row| SkuCostRow {
            sku_id: row
                .try_get::<String>("", "sku_id")
                .ok()
                .and_then(|value| Uuid::parse_str(&value).ok())
                .unwrap_or_default(),
            sku_code: row.try_get("", "sku_code").unwrap_or_default(),
            name: row.try_get("", "name").unwrap_or_default(),
            unit: row.try_get("", "unit").unwrap_or_default(),
            standard_cost: row
                .try_get::<Option<String>>("", "standard_cost")
                .ok()
                .flatten()
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0),
        })
        .collect();
    Ok(Json(data))
}

/// `PUT /api/v1/inventory/sku-costs/{sku_id}` - ตั้ง/แก้ราคามาตรฐาน
async fn set_sku_cost(
    State(db): State<DatabaseConnection>,
    axum::extract::Path(sku_id): axum::extract::Path<Uuid>,
    Json(request): Json<SetSkuCostRequest>,
) -> Result<Json<SkuCostRow>, StockError> {
    if !request.standard_cost.is_finite() || request.standard_cost < 0.0 {
        return Err(StockError::Validation(
            "standard_cost ต้องเป็นตัวเลข ≥ 0".to_string(),
        ));
    }
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        UPDATE skus SET standard_cost = $2, updated_at = now()
        WHERE id = CAST($1 AS uuid)
        RETURNING id::text AS sku_id, sku_code, name, unit, standard_cost::text AS standard_cost
        "#,
        vec![
            Value::from(sku_id.to_string()),
            Value::from(request.standard_cost),
        ],
    );
    let Some(row) = db
        .query_one(statement)
        .await
        .map_err(StockError::Database)?
    else {
        return Err(StockError::NotFound(format!("sku {sku_id}")));
    };
    Ok(Json(SkuCostRow {
        sku_id,
        sku_code: row.try_get("", "sku_code").unwrap_or_default(),
        name: row.try_get("", "name").unwrap_or_default(),
        unit: row.try_get("", "unit").unwrap_or_default(),
        standard_cost: request.standard_cost,
    }))
}
