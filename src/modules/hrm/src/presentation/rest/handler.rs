//! HRM REST API Handlers
//!
//! Implements the 20 leave-management endpoints mounted at `/api/modules/hrm`.
//!
//! Identity: there is no auth middleware yet (see WORK_PLAN P1.2), so the acting
//! employee is resolved from the `X-Employee-Id` header, then the `employee_id`
//! query parameter, and finally falls back to the first active employee.

use std::sync::Arc;

use axum::{
    extract::{Extension, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::{
    ApprovalResponse, ApprovalService, ApproveRequest, CreateLeaveRequestDto, CreateLeaveTypeDto,
    LeaveBalanceResponse, LeaveRequestResponse, LeaveService, NotificationResponse, RejectRequest,
    UnreadCountResponse, UpdateLeaveRequestDto, UpdateLeaveTypeDto,
};
use common::pagination::{Page, PageQuery};
use common::RequestUser;

use crate::domain::repository::EmployeeRepository;
use crate::domain::{DomainError, RepositoryError};

/// Application state for HRM handlers
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub approval_service: Arc<ApprovalService>,
    pub leave_service: Arc<LeaveService>,
    pub employee_repo: Arc<dyn EmployeeRepository>,
}

/// Error response structure
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
    details: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListLeaveTypesQuery {
    #[serde(default)]
    pub active_only: bool,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeScopeQuery {
    pub employee_id: Option<Uuid>,
    pub approver_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ListRequestsQuery {
    pub employee_id: Option<Uuid>,
    pub status: Option<String>,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Deserialize)]
pub struct BalanceQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct NotificationQuery {
    pub recipient_id: Option<Uuid>,
    #[serde(default)]
    pub unread_only: bool,
    #[serde(flatten)]
    pub page: PageQuery,
}

#[derive(Debug, Default, Deserialize)]
pub struct ActorQuery {
    pub approver_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
}

/// Create the HRM router
pub fn create_router(
    db: DatabaseConnection,
    approval_service: Arc<ApprovalService>,
    leave_service: Arc<LeaveService>,
    employee_repo: Arc<dyn EmployeeRepository>,
) -> Router {
    let state = AppState {
        db,
        approval_service,
        leave_service,
        employee_repo,
    };

    Router::new()
        // Employees (used by the UI to pick an approver / show names)
        .route("/employees", get(list_employees))
        // Leave Types
        .route("/leave-types", get(list_leave_types))
        .route("/leave-types/:id", get(get_leave_type))
        .route("/leave-types", post(create_leave_type))
        .route("/leave-types/:id", put(update_leave_type))
        .route("/leave-types/:id", delete(delete_leave_type))
        // Leave Balances
        .route("/leave-balances", get(list_my_leave_balances))
        .route(
            "/leave-balances/:employee_id",
            get(list_employee_leave_balances),
        )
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
// Identity helpers
// ============================================================================

fn header_uuid(headers: &HeaderMap, name: &str) -> Option<Uuid> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| Uuid::parse_str(value.trim()).ok())
}

/// Resolve the acting employee for the current request.
///
/// 1. The employee bound to the JWT wins (resolved from `employees` at login).
/// 2. An `admin` may act on behalf of another employee, using the
///    `X-Employee-Id` header or the `employee_id` / `approver_id` query param.
/// 3. Otherwise the request is rejected - the old "fall back to the first active
///    employee" behaviour allowed anyone to impersonate an arbitrary employee.
async fn resolve_employee(
    auth: &RequestUser,
    headers: &HeaderMap,
    override_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    let override_employee = if auth.is_admin() {
        header_uuid(headers, "x-employee-id").or(override_id)
    } else {
        None
    };

    if let Some(id) = override_employee {
        return Ok(id);
    }

    if let Some(id) = auth.employee_id {
        return Ok(id);
    }

    Err(AppError(DomainError::NotAuthorized))
}

// ============================================================================
// Employee Handlers
// ============================================================================

/// `GET /api/modules/hrm/employees` - active employees, for approver pickers.
async fn list_employees(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let employees = state
        .employee_repo
        .find_active()
        .await
        .map_err(AppError::from)?;

    let rows: Vec<crate::application::EmployeeResponse> = employees
        .iter()
        .map(crate::application::EmployeeResponse::from)
        .collect();

    Ok(Json(rows))
}

// ============================================================================
// Leave Type Handlers
// ============================================================================

async fn list_leave_types(
    State(state): State<AppState>,
    Query(query): Query<ListLeaveTypesQuery>,
) -> Result<impl IntoResponse, AppError> {
    let leave_types = state
        .leave_service
        .list_leave_types(query.active_only)
        .await?;
    Ok(Json(leave_types))
}

async fn get_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let leave_type = state.leave_service.get_leave_type(id).await?;
    Ok(Json(leave_type))
}

async fn create_leave_type(
    State(state): State<AppState>,
    Json(dto): Json<CreateLeaveTypeDto>,
) -> Result<impl IntoResponse, AppError> {
    let created = state.leave_service.create_leave_type(dto).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateLeaveTypeDto>,
) -> Result<impl IntoResponse, AppError> {
    let updated = state.leave_service.update_leave_type(id, dto).await?;
    Ok(Json(updated))
}

async fn delete_leave_type(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.leave_service.delete_leave_type(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Leave Balance Handlers
// ============================================================================

async fn list_my_leave_balances(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<BalanceQuery>,
) -> Result<impl IntoResponse, AppError> {
    let employee_id = resolve_employee(&auth, &headers, None).await?;
    let balances: Vec<LeaveBalanceResponse> = state
        .leave_service
        .list_balances(employee_id, query.year)
        .await?;
    Ok(Json(balances))
}

async fn list_employee_leave_balances(
    State(state): State<AppState>,
    Path(employee_id): Path<Uuid>,
    Query(query): Query<BalanceQuery>,
) -> Result<impl IntoResponse, AppError> {
    let balances = state
        .leave_service
        .list_balances(employee_id, query.year)
        .await?;
    Ok(Json(balances))
}

// ============================================================================
// Leave Request Handlers
// ============================================================================

async fn list_my_leave_requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<ListRequestsQuery>,
) -> Result<impl IntoResponse, AppError> {
    let employee_id = resolve_employee(&auth, &headers, query.employee_id).await?;
    let requests: Page<LeaveRequestResponse> = state
        .leave_service
        .list_requests(employee_id, query.status.as_deref(), query.page)
        .await?;
    Ok(Json(requests))
}

async fn get_leave_request(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let request = state.leave_service.get_request(id).await?;
    Ok(Json(request))
}

async fn create_leave_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<ActorQuery>,
    Json(dto): Json<CreateLeaveRequestDto>,
) -> Result<impl IntoResponse, AppError> {
    let employee_id = resolve_employee(&auth, &headers, query.employee_id).await?;
    let created = state.leave_service.create_request(employee_id, dto).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_leave_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateLeaveRequestDto>,
) -> Result<impl IntoResponse, AppError> {
    let employee_id = resolve_employee(&auth, &headers, None).await?;
    let updated = state
        .leave_service
        .update_request(employee_id, id, dto)
        .await?;
    Ok(Json(updated))
}

async fn cancel_leave_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let employee_id = resolve_employee(&auth, &headers, None).await?;
    let cancelled = state.leave_service.cancel_request(employee_id, id).await?;
    Ok(Json(cancelled))
}

// ============================================================================
// Approval Handlers
// ============================================================================

async fn list_pending_approvals(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<EmployeeScopeQuery>,
) -> Result<impl IntoResponse, AppError> {
    let approver_id = resolve_employee(&auth, &headers, query.approver_id).await?;
    let pending = state
        .approval_service
        .get_pending_approvals(approver_id)
        .await?;

    let mut response = Vec::with_capacity(pending.len());
    for item in pending {
        response.push(
            state
                .leave_service
                .approval_details(&item.approval, &item.request)
                .await,
        );
    }

    Ok(Json(response))
}

async fn list_approval_history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<EmployeeScopeQuery>,
) -> Result<impl IntoResponse, AppError> {
    let approver_id = resolve_employee(&auth, &headers, query.approver_id).await?;
    let history = state.leave_service.approval_history(approver_id).await?;
    Ok(Json(history))
}

async fn approve_leave(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Path(request_id): Path<Uuid>,
    Query(query): Query<ActorQuery>,
    Json(body): Json<ApproveRequest>,
) -> Result<impl IntoResponse, AppError> {
    let approver_id = resolve_employee(&auth, &headers, query.approver_id).await?;
    let result: ApprovalResponse = state
        .approval_service
        .approve(request_id, approver_id, body.comments)
        .await?;
    Ok(Json(result))
}

async fn reject_leave(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Path(request_id): Path<Uuid>,
    Query(query): Query<ActorQuery>,
    Json(body): Json<RejectRequest>,
) -> Result<impl IntoResponse, AppError> {
    let approver_id = resolve_employee(&auth, &headers, query.approver_id).await?;
    let result = state
        .approval_service
        .reject(request_id, approver_id, body.reason, body.comments)
        .await?;
    Ok(Json(result))
}

// ============================================================================
// Notification Handlers
// ============================================================================

async fn list_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Query(query): Query<NotificationQuery>,
) -> Result<impl IntoResponse, AppError> {
    let recipient_id = resolve_employee(&auth, &headers, query.recipient_id).await?;
    let notifications: Page<NotificationResponse> = state
        .leave_service
        .list_notifications(recipient_id, query.unread_only, query.page)
        .await?;
    Ok(Json(notifications))
}

async fn get_unread_count(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    let recipient_id = resolve_employee(&auth, &headers, None).await?;
    let count = state.leave_service.unread_count(recipient_id).await?;
    Ok(Json(UnreadCountResponse { count }))
}

async fn mark_notification_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let recipient_id = resolve_employee(&auth, &headers, None).await?;
    let notification = state
        .leave_service
        .mark_notification_read(recipient_id, id)
        .await?;
    Ok(Json(notification))
}

async fn mark_all_notifications_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Extension(auth): Extension<RequestUser>,
) -> Result<impl IntoResponse, AppError> {
    let recipient_id = resolve_employee(&auth, &headers, None).await?;
    state
        .leave_service
        .mark_all_notifications_read(recipient_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Error handling
// ============================================================================

/// Application error wrapper
pub struct AppError(DomainError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message, details) = match &self.0 {
            DomainError::LeaveTypeNotFound(msg)
            | DomainError::LeaveRequestNotFound(msg)
            | DomainError::EmployeeNotFound(msg)
            | DomainError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                msg.clone(),
                None,
            ),
            DomainError::ApprovalNotFound(msg, approver) => (
                StatusCode::NOT_FOUND,
                "APPROVAL_NOT_FOUND",
                format!("Approval not found for request {msg} and approver {approver}"),
                None,
            ),
            DomainError::LeaveBalanceNotFound(employee, leave_type, year) => (
                StatusCode::NOT_FOUND,
                "BALANCE_NOT_FOUND",
                format!("No leave balance for employee {employee}, leave type {leave_type}, year {year}"),
                None,
            ),
            DomainError::InsufficientBalance {
                requested,
                available,
            } => (
                StatusCode::CONFLICT,
                "INSUFFICIENT_BALANCE",
                format!("Insufficient balance: requested {requested}, available {available}"),
                None,
            ),
            DomainError::OverlappingLeave => (
                StatusCode::CONFLICT,
                "OVERLAPPING_LEAVE",
                "An overlapping leave request already exists".to_string(),
                None,
            ),
            DomainError::MinimumNoticeNotMet { required } => (
                StatusCode::BAD_REQUEST,
                "MIN_NOTICE_NOT_MET",
                format!("Minimum notice period not met: requires {required} days"),
                None,
            ),
            DomainError::ExceedsMaxConsecutiveDays { max } => (
                StatusCode::BAD_REQUEST,
                "MAX_CONSECUTIVE_DAYS",
                format!("Exceeds maximum consecutive days: {max}"),
                None,
            ),
            DomainError::SelfApprovalNotAllowed => (
                StatusCode::FORBIDDEN,
                "SELF_APPROVAL",
                "Self-approval is not allowed".to_string(),
                None,
            ),
            DomainError::ConcurrentModification { entity, id } => (
                StatusCode::CONFLICT,
                "CONCURRENT_MODIFICATION",
                format!("Concurrent modification detected for {entity} with id {id}"),
                None,
            ),
            DomainError::InvalidStatus(msg)
            | DomainError::InvalidAction(msg)
            | DomainError::Validation(msg) => (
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
            DomainError::Repository(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "REPOSITORY_ERROR",
                msg.clone(),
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
