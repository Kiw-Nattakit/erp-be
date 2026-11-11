//! Central API - Read Only / Report Generator
//!
//! อ่านข้อมูลข้าม module เพื่อสรุปเป็นรายงาน (ไม่มีการเขียนข้อมูลใด ๆ)
//!
//! หมายเหตุการออกแบบ:
//! - ใช้ SQL aggregate ตรง ๆ ผ่าน SeaORM (read-only) เพราะเป็นงานสรุปทั้งตาราง
//!   การโหลด entity ทั้งหมดมาreduce ใน memory จะช้าเมื่อข้อมูลโต
//! - ตัวเลขสต็อกอ้างจาก `inventory_levels` / `skus` / `warehouses` (โมเดลจริง)
//!   ไม่ใช่ตาราง `inventory_items` แบบเดิม

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use serde::Serialize;
use std::collections::HashMap;

// ============ REPORT TYPES ============

#[derive(Serialize)]
pub struct SystemOverviewReport {
    pub timestamp: String,
    pub modules: ModuleCounts,
    pub data_centers: DataCenterSummary,
    pub stock: StockSummary,
}

#[derive(Serialize)]
pub struct ModuleCounts {
    /// จำนวน SKU ที่ใช้งาน (เดิมนับตาราง legacy `inventory_items` ซึ่งไม่มีข้อมูลจริง)
    pub inventory_items: i32,
    pub job_orders: i32,
    pub data_centers: i32,
    pub employees: i32,
}

#[derive(Serialize)]
pub struct DataCenterSummary {
    pub total_capacity: i32,
    pub total_usage: i32,
    pub usage_percent: f64,
}

#[derive(Serialize)]
pub struct StockSummary {
    pub warehouse_count: i64,
    pub stock_lines: i64,
    pub total_quantity: f64,
    pub low_stock_lines: i64,
    pub out_of_stock_lines: i64,
}

#[derive(Serialize)]
pub struct InventoryReport {
    pub generated_at: String,
    pub totals: InventoryTotals,
    pub by_warehouse: Vec<WarehouseStock>,
    pub low_stock: Vec<LowStockLine>,
}

#[derive(Serialize)]
pub struct InventoryTotals {
    pub sku_count: i64,
    pub warehouse_count: i64,
    pub stock_lines: i64,
    pub total_quantity: f64,
    pub low_stock_lines: i64,
    pub out_of_stock_lines: i64,
}

#[derive(Serialize)]
pub struct WarehouseStock {
    pub warehouse_id: String,
    pub code: String,
    pub name: String,
    pub sku_lines: i64,
    pub total_quantity: f64,
    pub low_stock_lines: i64,
}

#[derive(Serialize)]
pub struct LowStockLine {
    pub sku_id: String,
    pub sku_code: String,
    pub sku_name: String,
    pub warehouse_code: String,
    pub quantity: f64,
    pub reorder_point: f64,
    pub shortfall: f64,
}

#[derive(Serialize)]
pub struct JobOrderReport {
    pub generated_at: String,
    pub total_orders: i64,
    pub by_status: HashMap<String, i64>,
    pub by_priority: HashMap<String, i64>,
    pub overdue: i64,
    pub unassigned: i64,
    pub orders: Vec<JobOrderInfo>,
}

#[derive(Serialize)]
pub struct JobOrderInfo {
    pub id: String,
    pub order_number: String,
    pub title: String,
    pub status: String,
    pub priority: i32,
    pub assignee_id: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Serialize)]
pub struct DataCenterReport {
    pub generated_at: String,
    pub data_centers: Vec<DataCenterInfo>,
    pub total_capacity: i64,
    pub total_usage: i64,
    pub usage_percent: f64,
}

#[derive(Serialize)]
pub struct DataCenterInfo {
    pub id: String,
    pub name: String,
    pub location: String,
    pub capacity: i64,
    pub current_usage: i64,
    pub usage_percent: f64,
}

#[derive(Serialize)]
pub struct HrmReport {
    pub generated_at: String,
    pub total_employees: i64,
    pub active_employees: i64,
    pub by_department: HashMap<String, i64>,
    pub leave_by_status: HashMap<String, i64>,
    pub pending_approvals: i64,
    pub leave_usage: Vec<LeaveUsage>,
    pub employees: Vec<EmployeeInfo>,
}

#[derive(Serialize)]
pub struct LeaveUsage {
    pub code: String,
    pub name: String,
    pub entitled_days: f64,
    pub used_days: f64,
    pub pending_days: f64,
    pub used_percent: f64,
}

#[derive(Serialize)]
pub struct EmployeeInfo {
    pub id: String,
    pub employee_number: String,
    pub full_name: String,
    pub department: String,
    pub position: String,
    pub status: String,
}

/// Error ภายในของ report layer
struct ReportError(String);

impl From<sea_orm::DbErr> for ReportError {
    fn from(error: sea_orm::DbErr) -> Self {
        ReportError(error.to_string())
    }
}

impl From<ReportError> for StatusCode {
    fn from(error: ReportError) -> Self {
        tracing::error!("Report query failed: {}", error.0);
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

// ============ helpers ============

async fn rows(
    db: &DatabaseConnection,
    sql: &str,
) -> Result<Vec<sea_orm::QueryResult>, ReportError> {
    let statement = Statement::from_string(DbBackend::Postgres, sql.to_string());
    Ok(db.query_all(statement).await?)
}

fn get_i64(row: &sea_orm::QueryResult, column: &str) -> i64 {
    row.try_get::<i64>("", column).unwrap_or(0)
}

fn get_f64(row: &sea_orm::QueryResult, column: &str) -> f64 {
    row.try_get::<f64>("", column).unwrap_or(0.0)
}

fn get_string(row: &sea_orm::QueryResult, column: &str) -> String {
    row.try_get::<String>("", column).unwrap_or_default()
}

fn get_opt_string(row: &sea_orm::QueryResult, column: &str) -> Option<String> {
    row.try_get::<Option<String>>("", column).unwrap_or(None)
}

// ============ endpoints ============

pub async fn get_system_overview(
    State(db): State<DatabaseConnection>,
) -> Result<Json<SystemOverviewReport>, StatusCode> {
    let stock_rows = rows(
        &db,
        r#"
        SELECT
            (SELECT COUNT(*) FROM warehouses WHERE is_active)                      AS warehouse_count,
            (SELECT COUNT(*) FROM inventory_levels)                                AS stock_lines,
            (SELECT COALESCE(SUM(quantity), 0)::float8 FROM inventory_levels)      AS total_quantity,
            (SELECT COUNT(*) FROM inventory_levels WHERE quantity <= reorder_point) AS low_stock_lines,
            (SELECT COUNT(*) FROM inventory_levels WHERE quantity <= 0)             AS out_of_stock_lines,
            (SELECT COUNT(*) FROM skus WHERE is_active)                            AS sku_count,
            (SELECT COUNT(*) FROM service_jobs WHERE status <> 'cancel')            AS job_orders,
            (SELECT COUNT(*) FROM data_centers)                                    AS data_centers,
            (SELECT COUNT(*) FROM employees)                                       AS employees,
            (SELECT COALESCE(SUM(capacity), 0) FROM data_centers)                   AS total_capacity,
            (SELECT COALESCE(SUM(current_usage), 0) FROM data_centers)              AS total_usage
        "#,
    )
    .await?;

    let row = stock_rows
        .first()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_capacity = get_i64(row, "total_capacity");
    let total_usage = get_i64(row, "total_usage");

    Ok(Json(SystemOverviewReport {
        timestamp: chrono::Utc::now().to_rfc3339(),
        modules: ModuleCounts {
            inventory_items: get_i64(row, "sku_count") as i32,
            job_orders: get_i64(row, "job_orders") as i32,
            data_centers: get_i64(row, "data_centers") as i32,
            employees: get_i64(row, "employees") as i32,
        },
        data_centers: DataCenterSummary {
            total_capacity: total_capacity as i32,
            total_usage: total_usage as i32,
            usage_percent: if total_capacity > 0 {
                (total_usage as f64 / total_capacity as f64) * 100.0
            } else {
                0.0
            },
        },
        stock: StockSummary {
            warehouse_count: get_i64(row, "warehouse_count"),
            stock_lines: get_i64(row, "stock_lines"),
            total_quantity: get_f64(row, "total_quantity"),
            low_stock_lines: get_i64(row, "low_stock_lines"),
            out_of_stock_lines: get_i64(row, "out_of_stock_lines"),
        },
    }))
}

pub async fn get_inventory_report(
    State(db): State<DatabaseConnection>,
) -> Result<Json<InventoryReport>, StatusCode> {
    let totals_row = rows(
        &db,
        r#"
        SELECT
            (SELECT COUNT(*) FROM skus WHERE is_active)                       AS sku_count,
            (SELECT COUNT(*) FROM warehouses)                                 AS warehouse_count,
            (SELECT COUNT(*) FROM inventory_levels)                           AS stock_lines,
            (SELECT COALESCE(SUM(quantity), 0)::float8 FROM inventory_levels) AS total_quantity,
            (SELECT COUNT(*) FROM inventory_levels WHERE quantity <= reorder_point) AS low_stock_lines,
            (SELECT COUNT(*) FROM inventory_levels WHERE quantity <= 0)        AS out_of_stock_lines
        "#,
    )
    .await?;
    let t = totals_row
        .first()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let warehouse_rows = rows(
        &db,
        r#"
        SELECT w.id::text       AS warehouse_id,
               w.code           AS code,
               w.name           AS name,
               COUNT(l.id)      AS sku_lines,
               COALESCE(SUM(l.quantity), 0)::float8 AS total_quantity,
               COUNT(l.id) FILTER (WHERE l.quantity <= l.reorder_point) AS low_stock_lines
        FROM warehouses w
        LEFT JOIN inventory_levels l ON l.warehouse_id = w.id
        GROUP BY w.id, w.code, w.name
        ORDER BY w.code
        "#,
    )
    .await?;

    let low_stock_rows = rows(
        &db,
        r#"
        SELECT l.sku_id::text  AS sku_id,
               s.sku_code      AS sku_code,
               s.name          AS sku_name,
               w.code          AS warehouse_code,
               l.quantity::float8       AS quantity,
               l.reorder_point::float8  AS reorder_point,
               (l.reorder_point - l.quantity)::float8 AS shortfall
        FROM inventory_levels l
        JOIN skus s ON s.id = l.sku_id
        JOIN warehouses w ON w.id = l.warehouse_id
        WHERE l.quantity <= l.reorder_point
        ORDER BY shortfall DESC
        LIMIT 50
        "#,
    )
    .await?;

    Ok(Json(InventoryReport {
        generated_at: chrono::Utc::now().to_rfc3339(),
        totals: InventoryTotals {
            sku_count: get_i64(t, "sku_count"),
            warehouse_count: get_i64(t, "warehouse_count"),
            stock_lines: get_i64(t, "stock_lines"),
            total_quantity: get_f64(t, "total_quantity"),
            low_stock_lines: get_i64(t, "low_stock_lines"),
            out_of_stock_lines: get_i64(t, "out_of_stock_lines"),
        },
        by_warehouse: warehouse_rows
            .iter()
            .map(|row| WarehouseStock {
                warehouse_id: get_string(row, "warehouse_id"),
                code: get_string(row, "code"),
                name: get_string(row, "name"),
                sku_lines: get_i64(row, "sku_lines"),
                total_quantity: get_f64(row, "total_quantity"),
                low_stock_lines: get_i64(row, "low_stock_lines"),
            })
            .collect(),
        low_stock: low_stock_rows
            .iter()
            .map(|row| LowStockLine {
                sku_id: get_string(row, "sku_id"),
                sku_code: get_string(row, "sku_code"),
                sku_name: get_string(row, "sku_name"),
                warehouse_code: get_string(row, "warehouse_code"),
                quantity: get_f64(row, "quantity"),
                reorder_point: get_f64(row, "reorder_point"),
                shortfall: get_f64(row, "shortfall"),
            })
            .collect(),
    }))
}

pub async fn get_job_order_report(
    State(db): State<DatabaseConnection>,
) -> Result<Json<JobOrderReport>, StatusCode> {
    let summary_rows = rows(
        &db,
        r#"
        SELECT
            (SELECT COUNT(*) FROM service_jobs WHERE status <> 'cancel') AS total_orders,
            (SELECT COUNT(*) FROM service_jobs
              WHERE due_date < CURRENT_DATE
                AND status NOT IN ('completed','cancel')) AS overdue,
            (SELECT COUNT(*) FROM service_jobs j
              WHERE j.status NOT IN ('completed','cancel','planned')
                AND NOT EXISTS (
                    SELECT 1 FROM service_job_assignments a WHERE a.job_id = j.id)) AS unassigned
        "#,
    )
    .await?;
    let summary = summary_rows
        .first()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let status_rows = rows(
        &db,
        "SELECT status, COUNT(*) AS count FROM service_jobs WHERE status <> 'cancel' GROUP BY status",
    )
    .await?;

    let priority_rows = rows(
        &db,
        "SELECT priority, COUNT(*) AS count FROM service_jobs GROUP BY priority ORDER BY priority",
    )
    .await?;

    let order_rows = rows(
        &db,
        r#"
        SELECT j.id::text AS id,
               COALESCE(j.job_no, j.plan_no, '') AS order_number,
               COALESCE(j.description, j.work_type) AS title,
               j.status,
               j.priority,
               (SELECT COALESCE(a.member_name, a.employee_id::text)
                  FROM service_job_assignments a
                 WHERE a.job_id = j.id
                 ORDER BY a.created_at
                 LIMIT 1) AS assignee_id,
               to_char(j.due_date, 'YYYY-MM-DD') AS due_date
        FROM service_jobs j
        WHERE j.status <> 'cancel'
        ORDER BY j.created_at DESC
        LIMIT 200
        "#,
    )
    .await?;

    let by_status: HashMap<String, i64> = status_rows
        .iter()
        .map(|row| (get_string(row, "status"), get_i64(row, "count")))
        .collect();

    let priority_label = |value: i32| match value {
        0 => "ต่ำ".to_string(),
        1 => "ปกติ".to_string(),
        2 => "สูง".to_string(),
        _ => "วิกฤต".to_string(),
    };

    let by_priority: HashMap<String, i64> = priority_rows
        .iter()
        .map(|row| {
            (
                priority_label(get_i64(row, "priority") as i32),
                get_i64(row, "count"),
            )
        })
        .collect();

    Ok(Json(JobOrderReport {
        generated_at: chrono::Utc::now().to_rfc3339(),
        total_orders: get_i64(summary, "total_orders"),
        by_status,
        by_priority,
        overdue: get_i64(summary, "overdue"),
        unassigned: get_i64(summary, "unassigned"),
        orders: order_rows
            .iter()
            .map(|row| JobOrderInfo {
                id: get_string(row, "id"),
                order_number: get_string(row, "order_number"),
                title: get_string(row, "title"),
                status: get_string(row, "status"),
                priority: get_i64(row, "priority") as i32,
                assignee_id: get_opt_string(row, "assignee_id"),
                due_date: get_opt_string(row, "due_date"),
            })
            .collect(),
    }))
}

pub async fn get_data_center_report(
    State(db): State<DatabaseConnection>,
) -> Result<Json<DataCenterReport>, StatusCode> {
    let rows_data = rows(
        &db,
        r#"
        SELECT id::text AS id,
               name,
               location,
               capacity,
               current_usage
        FROM data_centers
        ORDER BY name
        "#,
    )
    .await?;

    let data_centers: Vec<DataCenterInfo> = rows_data
        .iter()
        .map(|row| {
            let capacity = get_i64(row, "capacity");
            let current_usage = get_i64(row, "current_usage");
            DataCenterInfo {
                id: get_string(row, "id"),
                name: get_string(row, "name"),
                location: get_string(row, "location"),
                capacity,
                current_usage,
                usage_percent: if capacity > 0 {
                    (current_usage as f64 / capacity as f64) * 100.0
                } else {
                    0.0
                },
            }
        })
        .collect();

    let total_capacity: i64 = data_centers.iter().map(|dc| dc.capacity).sum();
    let total_usage: i64 = data_centers.iter().map(|dc| dc.current_usage).sum();

    Ok(Json(DataCenterReport {
        generated_at: chrono::Utc::now().to_rfc3339(),
        data_centers,
        total_capacity,
        total_usage,
        usage_percent: if total_capacity > 0 {
            (total_usage as f64 / total_capacity as f64) * 100.0
        } else {
            0.0
        },
    }))
}

pub async fn get_hrm_report(
    State(db): State<DatabaseConnection>,
) -> Result<Json<HrmReport>, StatusCode> {
    let summary_rows = rows(
        &db,
        r#"
        SELECT
            (SELECT COUNT(*) FROM employees)                                     AS total_employees,
            (SELECT COUNT(*) FROM employees WHERE status = 'Active')             AS active_employees,
            (SELECT COUNT(*) FROM leave_approvals WHERE status = 'PENDING')      AS pending_approvals
        "#,
    )
    .await?;
    let summary = summary_rows
        .first()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let dept_rows = rows(
        &db,
        "SELECT department, COUNT(*) AS count FROM employees GROUP BY department ORDER BY department",
    )
    .await?;

    let leave_status_rows = rows(
        &db,
        "SELECT status, COUNT(*) AS count FROM leave_requests GROUP BY status",
    )
    .await?;

    let leave_usage_rows = rows(
        &db,
        r#"
        SELECT lt.code                              AS code,
               lt.name                              AS name,
               COALESCE(SUM(lb.entitled_days), 0)::float8 AS entitled_days,
               COALESCE(SUM(lb.used_days), 0)::float8     AS used_days,
               COALESCE(SUM(lb.pending_days), 0)::float8  AS pending_days
        FROM leave_types lt
        LEFT JOIN leave_balances lb ON lb.leave_type_id = lt.id
        GROUP BY lt.code, lt.name
        ORDER BY lt.code
        "#,
    )
    .await?;

    let employee_rows = rows(
        &db,
        r#"
        SELECT id::text AS id,
               employee_number,
               first_name || ' ' || last_name AS full_name,
               department,
               position,
               status
        FROM employees
        ORDER BY employee_number
        "#,
    )
    .await?;

    Ok(Json(HrmReport {
        generated_at: chrono::Utc::now().to_rfc3339(),
        total_employees: get_i64(summary, "total_employees"),
        active_employees: get_i64(summary, "active_employees"),
        by_department: dept_rows
            .iter()
            .map(|row| (get_string(row, "department"), get_i64(row, "count")))
            .collect(),
        leave_by_status: leave_status_rows
            .iter()
            .map(|row| (get_string(row, "status"), get_i64(row, "count")))
            .collect(),
        pending_approvals: get_i64(summary, "pending_approvals"),
        leave_usage: leave_usage_rows
            .iter()
            .map(|row| {
                let entitled = get_f64(row, "entitled_days");
                let used = get_f64(row, "used_days");
                LeaveUsage {
                    code: get_string(row, "code"),
                    name: get_string(row, "name"),
                    entitled_days: entitled,
                    used_days: used,
                    pending_days: get_f64(row, "pending_days"),
                    used_percent: if entitled > 0.0 {
                        (used / entitled) * 100.0
                    } else {
                        0.0
                    },
                }
            })
            .collect(),
        employees: employee_rows
            .iter()
            .map(|row| EmployeeInfo {
                id: get_string(row, "id"),
                employee_number: get_string(row, "employee_number"),
                full_name: get_string(row, "full_name"),
                department: get_string(row, "department"),
                position: get_string(row, "position"),
                status: get_string(row, "status"),
            })
            .collect(),
    }))
}

pub fn create_router(state: DatabaseConnection) -> Router {
    Router::new()
        .route("/system-overview", get(get_system_overview))
        .route("/inventory", get(get_inventory_report))
        .route("/job-orders", get(get_job_order_report))
        .route("/data-centers", get(get_data_center_report))
        .route("/hrm", get(get_hrm_report))
        .with_state(state)
}
