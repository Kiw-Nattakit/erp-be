//! Central API - Read Only / Report Generator
//!
//! This module ONLY reads data and generates reports.

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;

use data_center::infrastructure::PostgresDataCenterRepository;
use hrm::infrastructure::PostgresEmployeeRepository;
use inventory::infrastructure::PostgresInventoryRepository;
use job_order::infrastructure::PostgresJobOrderRepository;

#[derive(Clone)]
pub struct AppState {
    pub inventory_repo: PostgresInventoryRepository,
    pub job_order_repo: PostgresJobOrderRepository,
    pub data_center_repo: PostgresDataCenterRepository,
    pub hrm_repo: PostgresEmployeeRepository,
}

// ============ REPORT TYPES ============

#[derive(Serialize)]
pub struct SystemOverviewReport {
    pub timestamp: String,
    pub modules: ModuleCounts,
    pub data_centers: DataCenterSummary,
}

#[derive(Serialize)]
pub struct ModuleCounts {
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
pub struct InventoryReport {
    pub items: Vec<InventoryItemInfo>,
    pub total_items: i32,
}

#[derive(Serialize)]
pub struct InventoryItemInfo {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub quantity: i32,
}

#[derive(Serialize)]
pub struct JobOrderReport {
    pub orders: Vec<JobOrderInfo>,
    pub total_orders: i32,
}

#[derive(Serialize)]
pub struct JobOrderInfo {
    pub id: String,
    pub order_number: String,
    pub title: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct DataCenterReport {
    pub data_centers: Vec<DataCenterInfo>,
    pub total_capacity: i32,
    pub total_usage: i32,
}

#[derive(Serialize)]
pub struct DataCenterInfo {
    pub id: String,
    pub name: String,
    pub location: String,
    pub capacity: i32,
    pub current_usage: i32,
    pub usage_percent: f64,
}

#[derive(Serialize)]
pub struct HrmReport {
    pub employees: Vec<EmployeeInfo>,
    pub total_employees: i32,
    pub by_department: std::collections::HashMap<String, i32>,
}

#[derive(Serialize)]
pub struct EmployeeInfo {
    pub id: String,
    pub employee_number: String,
    pub full_name: String,
    pub department: String,
    pub position: String,
}

// ============ ENDPOINTS ============

pub async fn get_system_overview(
    State(state): State<AppState>,
) -> Result<Json<SystemOverviewReport>, StatusCode> {
    let inventory = state
        .inventory_repo
        .list()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let job_orders = state
        .job_order_repo
        .list(None, 0, 500)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .0;
    let data_centers = state
        .data_center_repo
        .list(0, 500)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .0;
    let employees = state
        .hrm_repo
        .list()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total_cap: i32 = data_centers.iter().map(|dc| dc.capacity).sum();
    let total_use: i32 = data_centers.iter().map(|dc| dc.current_usage).sum();

    Ok(Json(SystemOverviewReport {
        timestamp: chrono::Utc::now().to_rfc3339(),
        modules: ModuleCounts {
            inventory_items: inventory.len() as i32,
            job_orders: job_orders.len() as i32,
            data_centers: data_centers.len() as i32,
            employees: employees.len() as i32,
        },
        data_centers: DataCenterSummary {
            total_capacity: total_cap,
            total_usage: total_use,
            usage_percent: if total_cap > 0 {
                (total_use as f64 / total_cap as f64) * 100.0
            } else {
                0.0
            },
        },
    }))
}

pub async fn get_inventory_report(
    State(state): State<AppState>,
) -> Result<Json<InventoryReport>, StatusCode> {
    let items = state
        .inventory_repo
        .list()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(InventoryReport {
        total_items: items.len() as i32,
        items: items
            .iter()
            .map(|i| InventoryItemInfo {
                id: i.id.to_string(),
                sku: i.sku.value().to_string(),
                name: i.name.clone(),
                quantity: i.quantity.value(),
            })
            .collect(),
    }))
}

pub async fn get_job_order_report(
    State(state): State<AppState>,
) -> Result<Json<JobOrderReport>, StatusCode> {
    let orders = state
        .job_order_repo
        .list(None, 0, 500)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .0;
    Ok(Json(JobOrderReport {
        total_orders: orders.len() as i32,
        orders: orders
            .iter()
            .map(|o| JobOrderInfo {
                id: o.id.to_string(),
                order_number: o.order_number.clone(),
                title: o.title.clone(),
                status: format!("{:?}", o.status),
            })
            .collect(),
    }))
}

pub async fn get_data_center_report(
    State(state): State<AppState>,
) -> Result<Json<DataCenterReport>, StatusCode> {
    let data_centers = state
        .data_center_repo
        .list(0, 500)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .0;
    let total_cap: i32 = data_centers.iter().map(|dc| dc.capacity).sum();
    let total_use: i32 = data_centers.iter().map(|dc| dc.current_usage).sum();
    Ok(Json(DataCenterReport {
        data_centers: data_centers
            .iter()
            .map(|dc| DataCenterInfo {
                id: dc.id.to_string(),
                name: dc.name.clone(),
                location: dc.location.clone(),
                capacity: dc.capacity,
                current_usage: dc.current_usage,
                usage_percent: if dc.capacity > 0 {
                    (dc.current_usage as f64 / dc.capacity as f64) * 100.0
                } else {
                    0.0
                },
            })
            .collect(),
        total_capacity: total_cap,
        total_usage: total_use,
    }))
}

pub async fn get_hrm_report(State(state): State<AppState>) -> Result<Json<HrmReport>, StatusCode> {
    let employees = state
        .hrm_repo
        .list()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut by_dept = std::collections::HashMap::new();
    for emp in &employees {
        *by_dept.entry(emp.department.clone()).or_insert(0) += 1;
    }
    Ok(Json(HrmReport {
        total_employees: employees.len() as i32,
        by_department: by_dept,
        employees: employees
            .iter()
            .map(|e| EmployeeInfo {
                id: e.id.to_string(),
                employee_number: e.employee_number.clone(),
                full_name: e.full_name(),
                department: e.department.clone(),
                position: e.position.clone(),
            })
            .collect(),
    }))
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/system-overview", get(get_system_overview))
        .route("/inventory", get(get_inventory_report))
        .route("/job-orders", get(get_job_order_report))
        .route("/data-centers", get(get_data_center_report))
        .route("/hrm", get(get_hrm_report))
        .with_state(state)
}
