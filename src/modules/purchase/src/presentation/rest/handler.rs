//! Purchase REST API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::{
    ApprovePRCommand, CreateGRCommand, CreatePOCommand, CreatePRCommand, ListGRsQuery,
    ListPOsQuery, ListPRsQuery, PurchaseService, UpdatePOStatusCommand,
};
use crate::domain::DomainError;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<PurchaseService>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

pub fn create_router(service: Arc<PurchaseService>) -> Router {
    let state = AppState { service };

    Router::new()
        // PR routes
        .route("/requisitions", post(create_pr))
        .route("/requisitions", get(list_prs))
        .route("/requisitions/:id", get(get_pr))
        .route("/requisitions/:id/approve", put(approve_pr))
        .route("/requisitions/:id/reject", put(reject_pr))
        // PO routes
        .route("/orders", post(create_po))
        .route("/orders", get(list_pos))
        .route("/orders/:id", get(get_po))
        .route("/orders/:id/status", put(update_po_status))
        // GR routes
        .route("/receipts", post(create_gr))
        .route("/receipts", get(list_grs))
        .route("/receipts/:id", get(get_gr))
        .with_state(state)
}

// PR Handlers
async fn create_pr(
    State(state): State<AppState>,
    Json(command): Json<CreatePRCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create_pr(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn list_prs(
    State(state): State<AppState>,
    Query(query): Query<ListPRsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let prs = state.service.list_prs(query.status, query.page).await?;
    Ok(Json(prs))
}

async fn get_pr(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let pr = state.service.get_pr(id).await?;
    Ok(Json(pr))
}

async fn approve_pr(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<ApprovePRCommand>,
) -> Result<impl IntoResponse, AppError> {
    let pr = state.service.approve_pr(id, command).await?;
    Ok(Json(pr))
}

async fn reject_pr(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let pr = state.service.reject_pr(id).await?;
    Ok(Json(pr))
}

// PO Handlers
async fn create_po(
    State(state): State<AppState>,
    Json(command): Json<CreatePOCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create_po(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn list_pos(
    State(state): State<AppState>,
    Query(query): Query<ListPOsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let pos = state
        .service
        .list_pos(query.status, query.supplier_id, query.page)
        .await?;
    Ok(Json(pos))
}

async fn get_po(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let po = state.service.get_po(id).await?;
    Ok(Json(po))
}

async fn update_po_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<UpdatePOStatusCommand>,
) -> Result<impl IntoResponse, AppError> {
    let po = state.service.update_po_status(id, command).await?;
    Ok(Json(po))
}

// GR Handlers
async fn create_gr(
    State(state): State<AppState>,
    Json(command): Json<CreateGRCommand>,
) -> Result<impl IntoResponse, AppError> {
    let result = state.service.create_gr(command).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

async fn list_grs(
    State(state): State<AppState>,
    Query(query): Query<ListGRsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let grs = state
        .service
        .list_grs(query.warehouse_id, query.page)
        .await?;
    Ok(Json(grs))
}

async fn get_gr(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let gr = state.service.get_gr(id).await?;
    Ok(Json(gr))
}

struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self.0 {
            DomainError::PRNotFound(id) => (
                StatusCode::NOT_FOUND,
                "PR_NOT_FOUND",
                format!("PR not found: {}", id),
            ),
            DomainError::PONotFound(id) => (
                StatusCode::NOT_FOUND,
                "PO_NOT_FOUND",
                format!("PO not found: {}", id),
            ),
            DomainError::GRNotFound(id) => (
                StatusCode::NOT_FOUND,
                "GR_NOT_FOUND",
                format!("GR not found: {}", id),
            ),
            DomainError::InvalidStatus(msg) => (StatusCode::BAD_REQUEST, "INVALID_STATUS", msg),
            DomainError::Validation(msg) => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg),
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
        AppError(DomainError::Validation(format!(
            "Database error: {:?}",
            err
        )))
    }
}
