//! REST API Handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::application::dto::{CreateJobOrderDto, JobOrderResponse};
use crate::application::command::CreateJobOrderCommand;
use crate::infrastructure::PostgresJobOrderRepository;

pub type AppState = PostgresJobOrderRepository;

#[derive(Debug, thiserror::Error)]
pub enum HandlerError {
    #[error("Not found")]
    NotFound,
    #[error("Validation: {0}")]
    Validation(String),
    #[error("Internal error")]
    Internal,
}

impl IntoResponse for HandlerError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            HandlerError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            HandlerError::Validation(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            HandlerError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };
        let body = serde_json::json!({"error": message});
        (status, Json(body)).into_response()
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderBody {
    pub order_number: String,
    pub title: String,
    pub priority: i32,
}

/// GET /api/job-orders
pub async fn list_job_orders(
    State(repo): State<AppState>,
) -> Result<Json<Vec<JobOrderResponse>>, HandlerError> {
    let orders = repo.list()
        .await
        .map_err(|_| HandlerError::Internal)?
        .iter()
        .map(JobOrderResponse::from)
        .collect();
    Ok(Json(orders))
}

/// POST /api/job-orders
pub async fn create_job_order(
    State(repo): State<AppState>,
    Json(body): Json<CreateOrderBody>,
) -> Result<(StatusCode, Json<JobOrderResponse>), HandlerError> {
    let dto = CreateJobOrderDto {
        order_number: body.order_number,
        title: body.title,
        priority: body.priority,
    };

    let command = CreateJobOrderCommand::new(dto);
    let order = command.execute()
        .map_err(|e| HandlerError::Validation(e.to_string()))?;

    repo.save(&order)
        .await
        .map_err(|_| HandlerError::Internal)?;

    Ok((StatusCode::CREATED, Json(JobOrderResponse::from(&order))))
}

/// GET /api/job-orders/{id}
pub async fn get_job_order(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<JobOrderResponse>, HandlerError> {
    let order = repo.find_by_id(id)
        .await
        .map_err(|_| HandlerError::Internal)?
        .ok_or(HandlerError::NotFound)?;

    Ok(Json(JobOrderResponse::from(&order)))
}

/// DELETE /api/job-orders/{id}
pub async fn delete_job_order(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, HandlerError> {
    repo.delete(id)
        .await
        .map_err(|_| HandlerError::Internal)?;

    Ok(StatusCode::NO_CONTENT)
}

/// Create router
pub fn create_router(repo: PostgresJobOrderRepository) -> Router {
    Router::new()
        // Accept both `/api/modules/job-orders` and `/api/modules/job-orders/`
        .route("", get(list_job_orders).post(create_job_order))
        .route("/", get(list_job_orders).post(create_job_order))
        .route("/:id", get(get_job_order).delete(delete_job_order))
        .with_state(repo)
}
