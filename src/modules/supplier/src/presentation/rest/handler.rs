//! Supplier REST API Handlers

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
    CreateSupplierCommand, CreateSupplierResponse, 
    DeleteSupplierResponse, ListSuppliersQuery, 
    SupplierResponse, UpdateSupplierCommand, 
    UpdateSupplierResponse, SupplierService,
};
use crate::domain::DomainError;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<SupplierService>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

pub fn create_router(service: Arc<SupplierService>) -> Router {
    let state = AppState { service };
    
    Router::new()
        .route("/", get(list_suppliers))
        .route("/", post(create_supplier))
        .route("/:id", get(get_supplier))
        .route("/:id", put(update_supplier))
        .route("/:id", delete(delete_supplier))
        .with_state(state)
}

async fn list_suppliers(
    State(state): State<AppState>,
    Query(query): Query<ListSuppliersQuery>,
) -> Result<impl IntoResponse, AppError> {
    let suppliers = state.service.list(query).await?;
    Ok(Json(suppliers))
}

async fn get_supplier(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let supplier = state.service.get_by_id(id).await?;
    Ok(Json(supplier))
}

async fn create_supplier(
    State(state): State<AppState>,
    Json(command): Json<CreateSupplierCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn update_supplier(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<UpdateSupplierCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.update(id, command).await?;
    Ok(Json(result))
}

async fn delete_supplier(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.delete(id).await?;
    Ok(Json(result))
}

struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self.0 {
            DomainError::SupplierNotFound(id) => (
                StatusCode::NOT_FOUND,
                "SUPPLIER_NOT_FOUND",
                format!("Supplier not found: {}", id),
            ),
            DomainError::DuplicateSupplierCode(code) => (
                StatusCode::CONFLICT,
                "DUPLICATE_SUPPLIER_CODE",
                format!("Supplier code already exists: {}", code),
            ),
            DomainError::InvalidSupplierCode(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_SUPPLIER_CODE",
                msg,
            ),
            DomainError::InvalidSupplierName(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_SUPPLIER_NAME",
                msg,
            ),
            DomainError::InvalidSupplierEmail(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_EMAIL",
                msg,
            ),
            DomainError::InvalidTaxId(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_TAX_ID",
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
