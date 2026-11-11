//! Users REST API Handlers
//!
//! mount ที่ `/api/users` — ต้องเป็น admin เท่านั้น (guard อยู่ที่
//! `auth::require_module` ผ่าน module พิเศษ `_users`)

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Extension, Json, Router,
};
use serde::Serialize;
use uuid::Uuid;

use common::RequestUser;

use crate::application::{
    CreateUserCommand, ListUsersQuery, ResetPasswordCommand, UpdateUserCommand, UsersService,
};
use crate::domain::DomainError;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<UsersService>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

#[derive(Debug, Serialize)]
struct MessageResponse {
    message: String,
}

pub fn create_router(service: Arc<UsersService>) -> Router {
    let state = AppState { service };

    Router::new()
        .route("/", get(list_users))
        .route("/", post(create_user))
        // static path ต้องมาก่อน `/:id`
        .route("/meta", get(get_meta))
        .route("/:id", get(get_user))
        .route("/:id", put(update_user))
        .route("/:id/password", put(reset_password))
        .route("/:id", delete(deactivate_user))
        .with_state(state)
}

/// GET /api/users
async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.list(query).await?))
}

/// GET /api/users/meta — role/module ที่ระบบรองรับ
async fn get_meta(State(state): State<AppState>) -> impl IntoResponse {
    Json(state.service.meta())
}

/// GET /api/users/:id
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(Json(state.service.get(id).await?))
}

/// POST /api/users
async fn create_user(
    State(state): State<AppState>,
    Json(command): Json<CreateUserCommand>,
) -> Result<impl IntoResponse, AppError> {
    let user = state.service.create(command).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

/// PUT /api/users/:id — แทนที่ role/modules/สถานะ
async fn update_user(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(command): Json<UpdateUserCommand>,
) -> Result<impl IntoResponse, AppError> {
    let user = state.service.update(&actor.username, id, command).await?;
    Ok(Json(user))
}

/// PUT /api/users/:id/password
async fn reset_password(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(command): Json<ResetPasswordCommand>,
) -> Result<impl IntoResponse, AppError> {
    state.service.reset_password(id, command).await?;
    Ok(Json(MessageResponse {
        message: "Password updated".to_string(),
    }))
}

/// DELETE /api/users/:id — ปิดใช้งานบัญชี (soft delete)
async fn deactivate_user(
    State(state): State<AppState>,
    Extension(actor): Extension<RequestUser>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.service.deactivate(&actor.username, id).await?;
    Ok(Json(MessageResponse {
        message: "User deactivated".to_string(),
    }))
}

/// แปลง domain error → HTTP status + code ที่ frontend ใช้แสดงผลได้
struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match &self.0 {
            DomainError::UserNotFound(id) => (
                StatusCode::NOT_FOUND,
                "USER_NOT_FOUND",
                format!("User not found: {id}"),
            ),
            DomainError::DuplicateUsername(username) => (
                StatusCode::CONFLICT,
                "DUPLICATE_USERNAME",
                format!("Username already exists: {username}"),
            ),
            DomainError::LastAdmin => (StatusCode::CONFLICT, "LAST_ADMIN", self.0.to_string()),
            DomainError::CannotModifySelf(reason) => (
                StatusCode::CONFLICT,
                "CANNOT_MODIFY_SELF",
                format!("You cannot change your own access: {reason}"),
            ),
            DomainError::InvalidUsername(msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_USERNAME", msg.clone())
            }
            DomainError::InvalidRole(msg) => (StatusCode::BAD_REQUEST, "INVALID_ROLE", msg.clone()),
            DomainError::InvalidModule(msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_MODULE", msg.clone())
            }
            DomainError::InvalidPassword(msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_PASSWORD", msg.clone())
            }
            DomainError::Validation(msg) => {
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", msg.clone())
            }
        };

        (
            status,
            Json(ErrorResponse {
                error: message,
                code: code.to_string(),
            }),
        )
            .into_response()
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError(err)
    }
}
