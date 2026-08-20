//! HRM REST API Handlers

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use sea_orm::DatabaseConnection;
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::application::{
    ApprovalService, CreateEmployeeDto, EmployeeResponse, LeaveTypeResponse,
    LeaveBalanceResponse, LeaveRequestResponse, ApprovalResponse,
    NotificationResponse, UnreadCountResponse,
    CreateLeaveTypeDto, UpdateLeaveTypeDto,
    CreateLeaveRequestDto, UpdateLeaveRequestDto,
    ApproveRequest, RejectRequest,
};
use crate::domain::{DomainError, RepositoryError};

/// Application state for HRM handlers
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub approval_service: Arc<ApprovalService>,
}

/// Error response structure
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
    details: Option<String>,
}

/// Create the HRM router
pub fn create_router(
    db: DatabaseConnection,
    approval_service: Arc<ApprovalService>,
) -> Router {
    let state = AppState { db, approval_service };
    
    Router::new()
        // Leave Types
        .route("/leave-types", get(list_leave_types))
        .route("/leave-types/:id", get(get_leave_type))
        .route("/leave-types", post(create_leave_type))
        .route("/leave-types/:id", put(update_leave_type))
        .route("/leave-types/:id", delete(delete_leave_type))
        
        // Leave Balances
        .route("/leave-balances", get(list_my_leave_balances))
        .route("/leave-balances/:employee_id", get(list_employee_leave_balances))
        
        // Leave Requests
        .route("/leave-requests", get(list_my_leave_requests))
        .route("/leave-requests/:id", get(get_leave_request))
        .route("/leave-requests", post(create_leave_request))
        .route("/leave-requests/:id", put(update_leave_request))
        .route("/leave-requests/:id", delete(cancel_leave_request))
        
        // Approvals
        .route("/approvals/pending", get(list_pending_approvals))
        .route("/approvals/history", get(list_approval_history))
        .route("/approvals/:request_id/approve", post(approve_leave))
        .route("/approvals/:request_id/reject", post(reject_leave))
        
        // Notifications
        .route("/notifications", get(list_notifications))
        .route("/notifications/unread-count", get(get_unread_count))
        .route("/notifications/:id/read", put(mark_notification_read))
        .route("/notifications/read-all", put(mark_all_notifications_read))
        
        .with_state(state)
}

// ============================================================================
// Leave Type Handlers
// ============================================================================

async fn list_leave_types(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn get_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn create_leave_type(
    State(state): State<AppState>,
    Json(dto): Json<CreateLeaveTypeDto>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "message": "Not implemented yet"
    }))))
}

async fn update_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateLeaveTypeDto>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn delete_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement (soft delete)
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

// ============================================================================
// Leave Balance Handlers
// ============================================================================

async fn list_my_leave_balances(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    // For now, return placeholder
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn list_employee_leave_balances(
    State(state): State<AppState>,
    Path(employee_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

// ============================================================================
// Leave Request Handlers
// ============================================================================

async fn list_my_leave_requests(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn get_leave_request(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn create_leave_request(
    State(state): State<AppState>,
    Json(dto): Json<CreateLeaveRequestDto>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "message": "Not implemented yet"
    }))))
}

async fn update_leave_request(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateLeaveRequestDto>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn cancel_leave_request(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

// ============================================================================
// Approval Handlers
// ============================================================================

async fn list_pending_approvals(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context (approver_id)
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn list_approval_history(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn approve_leave(
    State(state): State<AppState>,
    Path(request_id): Path<Uuid>,
    Json(dto): Json<ApproveRequest>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context (approver_id)
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn reject_leave(
    State(state): State<AppState>,
    Path(request_id): Path<Uuid>,
    Json(dto): Json<RejectRequest>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

// ============================================================================
// Notification Handlers
// ============================================================================

async fn list_notifications(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn get_unread_count(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(UnreadCountResponse { count: 0 }))
}

async fn mark_notification_read(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Implement
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

async fn mark_all_notifications_read(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: Get current user from auth context
    Ok(Json(serde_json::json!({
        "message": "Not implemented yet"
    })))
}

// ============================================================================
// Error Handling
// ============================================================================

struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message, details) = match &self.0 {
            DomainError::LeaveTypeNotFound(id) => (
                StatusCode::NOT_FOUND,
                "LEAVE_TYPE_NOT_FOUND",
                format!("Leave type not found: {}", id),
                None,
            ),
            DomainError::LeaveRequestNotFound(id) => (
                StatusCode::NOT_FOUND,
                "LEAVE_REQUEST_NOT_FOUND",
                format!("Leave request not found: {}", id),
                None,
            ),
            DomainError::LeaveBalanceNotFound(eid, ltid, year) => (
                StatusCode::NOT_FOUND,
                "LEAVE_BALANCE_NOT_FOUND",
                format!("Leave balance not found for employee {} and leave type {} in year {}", eid, ltid, year),
                None,
            ),
            DomainError::InsufficientBalance { requested, available } => (
                StatusCode::BAD_REQUEST,
                "INSUFFICIENT_BALANCE",
                "Insufficient leave balance".to_string(),
                Some(format!("Requested: {}, Available: {}", requested, available)),
            ),
            DomainError::InvalidStatus(msg) => (
                StatusCode::BAD_REQUEST,
                "INVALID_STATUS",
                msg.clone(),
                None,
            ),
            DomainError::NotAuthorized => (
                StatusCode::FORBIDDEN,
                "NOT_AUTHORIZED",
                "You are not authorized to perform this action".to_string(),
                None,
            ),
            DomainError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                msg.clone(),
                None,
            ),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An internal error occurred".to_string(),
                None,
            ),
        };

        let body = Json(ErrorResponse {
            error: message,
            code: code.to_string(),
            details,
        });

        (status, body).into_response()
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError(err)
    }
}

impl From<RepositoryError> for AppError {
    fn from(err: RepositoryError) -> Self {
        AppError(DomainError::Repository(err.to_string()))
    }
}
