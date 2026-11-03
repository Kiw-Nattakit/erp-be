//! Transfer REST API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::application::{
    ApproveTransferCommand, CancelTransferCommand, CompleteTransferCommand, CreateTransferCommand,
    CreateTransferResponse, ListTransfersQuery, UpdateTransferResponse,
};
use crate::TransferService;

pub fn create_router(service: Arc<TransferService>) -> Router {
    Router::new()
        .route("/", get(list_transfers))
        .route("/", post(create_transfer))
        .route("/:id", get(get_transfer))
        .route("/:id/approve", put(approve_transfer))
        .route("/:id/complete", put(complete_transfer))
        .route("/:id/cancel", put(cancel_transfer))
        .with_state(service)
}

async fn create_transfer(
    State(service): State<Arc<TransferService>>,
    Json(command): Json<CreateTransferCommand>,
) -> Result<Json<CreateTransferResponse>, StatusCode> {
    service
        .create(command)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create transfer: {}", e);
            StatusCode::BAD_REQUEST
        })
        .map(Json)
}

async fn get_transfer(
    State(service): State<Arc<TransferService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::application::TransferResponse>, StatusCode> {
    service
        .get_by_id(id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to get transfer: {}", e);
            StatusCode::NOT_FOUND
        })
        .map(Json)
}

async fn list_transfers(
    State(service): State<Arc<TransferService>>,
    Query(query): Query<ListTransfersQuery>,
) -> Result<Json<crate::application::PaginatedTransferResponse>, StatusCode> {
    service
        .list(query)
        .await
        .map_err(|e| {
            tracing::error!("Failed to list transfers: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })
        .map(Json)
}

async fn approve_transfer(
    State(service): State<Arc<TransferService>>,
    Path(id): Path<Uuid>,
    Json(command): Json<ApproveTransferCommand>,
) -> Result<Json<UpdateTransferResponse>, StatusCode> {
    service
        .approve(id, command)
        .await
        .map_err(|e| {
            tracing::error!("Failed to approve transfer: {}", e);
            StatusCode::BAD_REQUEST
        })
        .map(Json)
}

async fn complete_transfer(
    State(service): State<Arc<TransferService>>,
    Path(id): Path<Uuid>,
    Json(command): Json<CompleteTransferCommand>,
) -> Result<Json<UpdateTransferResponse>, StatusCode> {
    service
        .complete(id, command)
        .await
        .map_err(|e| {
            tracing::error!("Failed to complete transfer: {}", e);
            StatusCode::BAD_REQUEST
        })
        .map(Json)
}

async fn cancel_transfer(
    State(service): State<Arc<TransferService>>,
    Path(id): Path<Uuid>,
    Json(command): Json<CancelTransferCommand>,
) -> Result<Json<UpdateTransferResponse>, StatusCode> {
    service
        .cancel(id, command)
        .await
        .map_err(|e| {
            tracing::error!("Failed to cancel transfer: {}", e);
            StatusCode::BAD_REQUEST
        })
        .map(Json)
}
