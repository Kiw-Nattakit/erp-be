//! SKU REST API Handlers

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
    CreateSkuCommand, CreateSkuResponse, 
    DeleteSkuResponse, ListSkusQuery, 
    SkuResponse, UpdateSkuCommand, 
    UpdateSkuResponse, SkuService,
};
use crate::domain::DomainError;

/// Application state for SKU handlers
#[derive(Clone)]
pub struct AppState {
    pub service: Arc<SkuService>,
}

/// Error response structure
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

/// Create the SKU router
pub fn create_router(service: Arc<SkuService>) -> Router {
    let state = AppState { service };
    
    Router::new()
        .route("/", get(list_skus))
        .route("/", post(create_sku))
        .route("/:id", get(get_sku))
        .route("/:id", put(update_sku))
        .route("/:id", delete(delete_sku))
        .with_state(state)
}

/// GET /api/v1/skus - List all SKUs
async fn list_skus(
    State(state): State<AppState>,
    Query(query): Query<ListSkusQuery>,
) -> Result<impl IntoResponse, AppError> {
    let skus = state.service.list(query).await?;
    Ok(Json(skus))
}

/// GET /api/v1/skus/:id - Get SKU by ID
async fn get_sku(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let sku = state.service.get_by_id(id).await?;
    Ok(Json(sku))
}

/// POST /api/v1/skus - Create new SKU
async fn create_sku(
    State(state): State<AppState>,
    Json(command): Json<CreateSkuCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

/// PUT /api/v1/skus/:id - Update SKU
async fn update_sku(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<UpdateSkuCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.update(id, command).await?;
    Ok(Json(result))
}

/// DELETE /api/v1/skus/:id - Delete (deactivate) SKU
async fn delete_sku(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.delete(id).await?;
    Ok(Json(result))
}

/// Custom error type for SKU handlers
struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self.0 {
            DomainError::SkuNotFound(id) => (
                StatusCode::NOT_FOUND,
                "SKU_NOT_FOUND",
                format!("SKU not found: {}", id),
            ),
            DomainError::DuplicateSkuCode(code) => (
                StatusCode::CONFLICT,
                "DUPLICATE_SKU_CODE",
                format!("SKU code already exists: {}", code),
            ),
            DomainError::InvalidSkuCode(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_SKU_CODE",
                msg,
            ),
            DomainError::InvalidSkuName(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_SKU_NAME",
                msg,
            ),
            DomainError::InvalidSkuUnit(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_SKU_UNIT",
                msg,
            ),
            DomainError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                msg,
            ),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An unexpected error occurred".to_string(),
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
