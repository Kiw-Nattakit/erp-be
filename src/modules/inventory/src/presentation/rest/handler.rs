//! REST API Handlers

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
    routing::{get, post, put},
    Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::application::dto::{CreateItemDto, UpdateItemDto, ItemResponse};
use crate::application::command::{CreateItemCommand, UpdateItemCommand};
use crate::infrastructure::PostgresInventoryRepository;

pub type AppState = PostgresInventoryRepository;

/// Error type for handlers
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

// Request body for Create
#[derive(Debug, Deserialize)]
pub struct CreateItemBody {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub quantity: i32,
    pub location: String,
    pub warehouse_id: Uuid,
}

// Request body for Update
#[derive(Debug, Deserialize)]
pub struct UpdateItemBody {
    pub name: String,
    pub description: Option<String>,
    pub location: String,
}

/// GET /api/modules/inventory - List all items
pub async fn list_inventory(
    State(repo): State<AppState>,
) -> Result<Json<Vec<ItemResponse>>, HandlerError> {
    let items = repo.list()
        .await
        .map_err(|_| HandlerError::Internal)?
        .iter()
        .map(ItemResponse::from)
        .collect();
    
    Ok(Json(items))
}

/// POST /api/modules/inventory - Create new item
pub async fn create_inventory_item(
    State(repo): State<AppState>,
    Json(body): Json<CreateItemBody>,
) -> Result<(StatusCode, Json<ItemResponse>), HandlerError> {
    let dto = CreateItemDto {
        sku: body.sku,
        name: body.name,
        description: body.description,
        quantity: body.quantity,
        location: body.location,
        warehouse_id: body.warehouse_id,
    };
    
    let command = CreateItemCommand::new(dto);
    let item = command.execute()
        .map_err(|e| HandlerError::Validation(e.to_string()))?;
    
    repo.save(&item)
        .await
        .map_err(|_| HandlerError::Internal)?;
    
    Ok((StatusCode::CREATED, Json(ItemResponse::from(&item))))
}

/// GET /api/modules/inventory/{id} - Get item by ID
pub async fn get_inventory_item(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ItemResponse>, HandlerError> {
    let item = repo.find_by_id(id)
        .await
        .map_err(|_| HandlerError::Internal)?
        .ok_or(HandlerError::NotFound)?;
    
    Ok(Json(ItemResponse::from(&item)))
}

/// PUT /api/modules/inventory/{id} - Update item
pub async fn update_inventory_item(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateItemBody>,
) -> Result<Json<ItemResponse>, HandlerError> {
    let mut item = repo.find_by_id(id)
        .await
        .map_err(|_| HandlerError::Internal)?
        .ok_or(HandlerError::NotFound)?;
    
    item.update(body.name, body.description, body.location)
        .map_err(|e| HandlerError::Validation(e.to_string()))?;
    
    repo.update(&item)
        .await
        .map_err(|_| HandlerError::Internal)?;
    
    Ok(Json(ItemResponse::from(&item)))
}

/// DELETE /api/modules/inventory/{id} - Delete item
pub async fn delete_inventory_item(
    State(repo): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, HandlerError> {
    repo.delete(id)
        .await
        .map_err(|_| HandlerError::Internal)?;
    
    Ok(StatusCode::NO_CONTENT)
}

/// Create router
pub fn create_router(repo: PostgresInventoryRepository) -> Router {
    Router::new()
        .route("/", get(list_inventory).post(create_inventory_item))
        .route("/{id}", get(get_inventory_item).put(update_inventory_item).delete(delete_inventory_item))
        .with_state(repo)
}
