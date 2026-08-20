//! Warehouse REST API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::{
    CreateWarehouseCommand, CreateWarehouseResponse, 
    DeleteWarehouseResponse, ListWarehousesQuery, 
    UpdateWarehouseCommand, UpdateWarehouseResponse, 
    WarehouseService,
};
use crate::domain::DomainError;

/// Application state for warehouse handlers
#[derive(Clone)]
pub struct AppState {
    pub service: Arc<WarehouseService>,
}

/// Error response structure
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

/// Create the warehouse router
pub fn create_router(service: Arc<WarehouseService>) -> Router {
    let state = AppState { service };
    
    Router::new()
        .route("/", get(list_warehouses))
        .route("/", post(create_warehouse))
        .route("/:id", get(get_warehouse))
        .route("/:id", put(update_warehouse))
        .route("/:id", delete(delete_warehouse))
        .with_state(state)
}

/// GET /api/v1/warehouses - List all warehouses
async fn list_warehouses(
    State(state): State<AppState>,
    Query(query): Query<ListWarehousesQuery>,
) -> Result<impl IntoResponse, AppError> {
    let warehouses = state.service.list(query).await?;
    Ok(Json(warehouses))
}

/// GET /api/v1/warehouses/:id - Get warehouse by ID
async fn get_warehouse(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let warehouse = state.service.get_by_id(id).await?;
    Ok(Json(warehouse))
}

/// POST /api/v1/warehouses - Create new warehouse
async fn create_warehouse(
    State(state): State<AppState>,
    Json(command): Json<CreateWarehouseCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

/// PUT /api/v1/warehouses/:id - Update warehouse
async fn update_warehouse(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<UpdateWarehouseCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.update(id, command).await?;
    Ok(Json(result))
}

/// DELETE /api/v1/warehouses/:id - Delete (deactivate) warehouse
async fn delete_warehouse(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.delete(id).await?;
    Ok(Json(result))
}

/// Custom error type for warehouse handlers
struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self.0 {
            DomainError::WarehouseNotFound(id) => (
                StatusCode::NOT_FOUND,
                "WAREHOUSE_NOT_FOUND",
                format!("Warehouse not found: {}", id),
            ),
            DomainError::DuplicateWarehouseCode(code) => (
                StatusCode::CONFLICT,
                "DUPLICATE_WAREHOUSE_CODE",
                format!("Warehouse code already exists: {}", code),
            ),
            DomainError::InvalidWarehouseCode(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_WAREHOUSE_CODE",
                msg,
            ),
            DomainError::InvalidWarehouseName(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_WAREHOUSE_NAME",
                msg,
            ),
            DomainError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                msg,
            ),
            DomainError::CannotDeactivateWithInventory(msg) => (
                StatusCode::CONFLICT,
                "CANNOT_DEACTIVATE",
                msg,
            ),
        };
        
        let body = Json(ErrorResponse {
            error: message,
            code: code.to_string(),
        });
        
        (status, body).into_response()
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError(err)
    }
}

impl From<crate::domain::RepositoryError> for AppError {
    fn from(err: crate::domain::RepositoryError) -> Self {
        AppError(DomainError::Validation(format!("Database error: {:?}", err)))
    }
}
