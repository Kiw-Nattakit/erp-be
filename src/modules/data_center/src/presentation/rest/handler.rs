//! REST API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use common::pagination::{Page, PageQuery};
use serde::Deserialize;
use uuid::Uuid;

use crate::application::command::CreateDataCenterCommand;
use crate::application::dto::{CreateDataCenterDto, DataCenterResponse};
use crate::infrastructure::PostgresDataCenterRepository;

pub type AppState = PostgresDataCenterRepository;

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
pub struct CreateDataCenterBody {
    pub name: String,
    pub location: String,
    pub capacity: i32,
}

pub async fn list_data_centers(
    State(repo): State<AppState>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<DataCenterResponse>>, HandlerError> {
    let pagination = page.pagination();

    let (dcs, total) = repo
        .list(pagination.offset(), pagination.limit())
        .await
        .map_err(|_| HandlerError::Internal)?;

    Ok(Json(Page::new(
        dcs.iter().map(DataCenterResponse::from).collect(),
        total,
        pagination,
    )))
}

pub async fn create_data_center(
    State(repo): State<AppState>,
    Json(body): Json<CreateDataCenterBody>,
) -> Result<(StatusCode, Json<DataCenterResponse>), HandlerError> {
    let dto = CreateDataCenterDto {
        name: body.name,
        location: body.location,
        capacity: body.capacity,
    };

    let command = CreateDataCenterCommand::new(dto);
    let dc = command
        .execute()
        .map_err(|e| HandlerError::Validation(e.to_string()))?;

    repo.save(&dc).await.map_err(|_| HandlerError::Internal)?;

    Ok((StatusCode::CREATED, Json(DataCenterResponse::from(&dc))))
}

pub async fn get_data_center(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<DataCenterResponse>, HandlerError> {
    let dc = repo
        .find_by_id(id)
        .await
        .map_err(|_| HandlerError::Internal)?
        .ok_or(HandlerError::NotFound)?;

    Ok(Json(DataCenterResponse::from(&dc)))
}

pub async fn delete_data_center(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, HandlerError> {
    repo.delete(id).await.map_err(|_| HandlerError::Internal)?;

    Ok(StatusCode::NO_CONTENT)
}

pub fn create_router(repo: PostgresDataCenterRepository) -> Router {
    Router::new()
        // axum 0.7 rejects an empty route path (it panics at startup); nesting
        // on `/api/modules/data-centers` with "/" already matches both forms.
        .route("/", get(list_data_centers).post(create_data_center))
        .route("/:id", get(get_data_center).delete(delete_data_center))
        .with_state(repo)
}
