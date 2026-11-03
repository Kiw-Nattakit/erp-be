//! REST API Handlers — Job Order
//!
//! - `GET    /`              list (กรอง `?status=` ได้)
//! - `POST   /`              สร้างใบสั่งงาน
//! - `GET    /:id`           ดูใบเดียว
//! - `PUT    /:id`           แก้หัวข้อ/รายละเอียด/ความสำคัญ
//! - `PUT    /:id/status`    เปลี่ยนสถานะ (ตาม state machine ใน domain)
//! - `DELETE /:id`           ลบ

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, put},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::dto::{
    CreateJobOrderDto, JobOrderResponse, UpdateJobOrderDto, UpdateJobOrderStatusDto,
};
use crate::application::JobOrderService;
use crate::domain::DomainError;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<JobOrderService>,
}

#[derive(Debug, thiserror::Error)]
pub enum HandlerError {
    #[error("{0}")]
    Domain(#[from] DomainError),
    #[error("Internal error")]
    Internal,
}

impl IntoResponse for HandlerError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match &self {
            HandlerError::Domain(DomainError::ItemNotFound(id)) => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                format!("Job order not found: {id}"),
            ),
            HandlerError::Domain(DomainError::InvalidTitle) => (
                StatusCode::BAD_REQUEST,
                "INVALID_TITLE",
                "Title must not be empty".to_string(),
            ),
            HandlerError::Domain(DomainError::InvalidStatusTransition) => (
                StatusCode::CONFLICT,
                "INVALID_STATUS_TRANSITION",
                "Status transition is not allowed".to_string(),
            ),
            HandlerError::Domain(DomainError::Validation(message)) => {
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", message.clone())
            }
            HandlerError::Domain(DomainError::Duplicate(message)) => {
                (StatusCode::CONFLICT, "DUPLICATE", message.clone())
            }
            HandlerError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An internal error occurred".to_string(),
            ),
        };

        let body = serde_json::json!({ "error": message, "code": code });
        (status, Json(body)).into_response()
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
}

/// `GET /api/modules/job-orders`
pub async fn list_job_orders(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<JobOrderResponse>>, HandlerError> {
    let orders = state.service.list(query.status.as_deref()).await?;
    Ok(Json(orders))
}

/// `POST /api/modules/job-orders`
pub async fn create_job_order(
    State(state): State<AppState>,
    Json(body): Json<CreateJobOrderDto>,
) -> Result<(StatusCode, Json<JobOrderResponse>), HandlerError> {
    let created = state.service.create(body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// `GET /api/modules/job-orders/:id`
pub async fn get_job_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<JobOrderResponse>, HandlerError> {
    let order = state.service.get(id).await?;
    Ok(Json(order))
}

/// `PUT /api/modules/job-orders/:id`
pub async fn update_job_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateJobOrderDto>,
) -> Result<Json<JobOrderResponse>, HandlerError> {
    let updated = state.service.update(id, body).await?;
    Ok(Json(updated))
}

/// `PUT /api/modules/job-orders/:id/status`
pub async fn change_job_order_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateJobOrderStatusDto>,
) -> Result<Json<JobOrderResponse>, HandlerError> {
    let updated = state.service.change_status(id, &body.status).await?;
    Ok(Json(updated))
}

/// `DELETE /api/modules/job-orders/:id`
pub async fn delete_job_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, HandlerError> {
    state.service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// สร้าง router (รองรับทั้ง `/api/modules/job-orders` และแบบมี `/` ปิดท้าย)
pub fn create_router(service: Arc<JobOrderService>) -> Router {
    let state = AppState { service };

    Router::new()
        .route("/", get(list_job_orders).post(create_job_order))
        .route("", get(list_job_orders).post(create_job_order))
        .route(
            "/:id",
            get(get_job_order)
                .put(update_job_order)
                .delete(delete_job_order),
        )
        .route("/:id/status", put(change_job_order_status))
        .with_state(state)
}
