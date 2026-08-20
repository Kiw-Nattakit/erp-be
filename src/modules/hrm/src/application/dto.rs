//! HRM Application DTOs

use chrono::{NaiveDate, DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entity::{Employee, EmployeeStatus};
use crate::domain::{
    LeaveType, LeaveBalance, LeaveRequest, LeaveApproval, ApprovalChain, Notification,
    value_objects::{LeaveStatus, ApprovalStatus, NotificationType},
};

// ============================================================================
// Employee DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateEmployeeDto {
    pub employee_number: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub department: String,
    pub position: String,
}

#[derive(Debug, Serialize)]
pub struct EmployeeResponse {
    pub id: Uuid,
    pub employee_number: String,
    pub first_name: String,
    pub last_name: String,
    pub full_name: String,
    pub email: String,
    pub department: String,
    pub position: String,
    pub status: String,
    pub hire_date: String,
}

impl From<&Employee> for EmployeeResponse {
    fn from(emp: &Employee) -> Self {
        Self {
            id: emp.id,
            employee_number: emp.employee_number.clone(),
            first_name: emp.first_name.clone(),
            last_name: emp.last_name.clone(),
            full_name: emp.full_name(),
            email: emp.email.clone(),
            department: emp.department.clone(),
            position: emp.position.clone(),
            status: format!("{:?}", emp.status),
            hire_date: emp.hire_date.to_rfc3339(),
        }
    }
}

// ============================================================================
// Leave Type DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateLeaveTypeDto {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub default_days: i32,
    pub is_paid: bool,
    pub requires_approval: bool,
    pub min_days_notice: i32,
    pub max_consecutive_days: Option<i32>,
    pub carry_forward: bool,
    pub max_carry_forward_days: Option<i32>,
    pub approval_levels: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLeaveTypeDto {
    pub name: Option<String>,
    pub description: Option<String>,
    pub default_days: Option<i32>,
    pub is_paid: Option<bool>,
    pub is_active: Option<bool>,
    pub requires_approval: Option<bool>,
    pub min_days_notice: Option<i32>,
    pub max_consecutive_days: Option<i32>,
    pub carry_forward: Option<bool>,
    pub max_carry_forward_days: Option<i32>,
    pub approval_levels: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct LeaveTypeResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub default_days: i32,
    pub is_paid: bool,
    pub is_active: bool,
    pub requires_approval: bool,
    pub min_days_notice: i32,
    pub max_consecutive_days: Option<i32>,
    pub carry_forward: bool,
    pub max_carry_forward_days: Option<i32>,
    pub approval_levels: i32,
}

impl From<&LeaveType> for LeaveTypeResponse {
    fn from(lt: &LeaveType) -> Self {
        Self {
            id: lt.id,
            code: lt.code.clone(),
            name: lt.name.clone(),
            description: lt.description.clone(),
            default_days: lt.default_days,
            is_paid: lt.is_paid,
            is_active: lt.is_active,
            requires_approval: lt.requires_approval,
            min_days_notice: lt.min_days_notice,
            max_consecutive_days: lt.max_consecutive_days,
            carry_forward: lt.carry_forward,
            max_carry_forward_days: lt.max_carry_forward_days,
            approval_levels: lt.approval_levels,
        }
    }
}

// ============================================================================
// Leave Balance DTOs
// ============================================================================

#[derive(Debug, Serialize)]
pub struct LeaveBalanceResponse {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub leave_type_name: String,
    pub leave_type_code: String,
    pub year: i32,
    pub entitled_days: String,
    pub used_days: String,
    pub pending_days: String,
    pub carried_forward_days: String,
    pub available_days: String,
    pub used_percentage: String,
}

impl LeaveBalanceResponse {
    pub fn from_balance(balance: &LeaveBalance, leave_type: &LeaveType) -> Self {
        Self {
            id: balance.id,
            employee_id: balance.employee_id,
            leave_type_id: balance.leave_type_id,
            leave_type_name: leave_type.name.clone(),
            leave_type_code: leave_type.code.clone(),
            year: balance.year,
            entitled_days: balance.entitled_days.to_string(),
            used_days: balance.used_days.to_string(),
            pending_days: balance.pending_days.to_string(),
            carried_forward_days: balance.carried_forward_days.to_string(),
            available_days: balance.available_days().to_string(),
            used_percentage: format!("{:.1}", balance.used_percentage()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct InitializeBalanceDto {
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub year: i32,
    pub entitled_days: Decimal,
    pub carried_forward_days: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct AdjustBalanceDto {
    pub entitled_days: Option<Decimal>,
    pub carried_forward_days: Option<Decimal>,
}

// ============================================================================
// Leave Request DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateLeaveRequestDto {
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_days: Decimal,
    pub reason: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_email: Option<String>,
    pub assigned_person_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLeaveRequestDto {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub total_days: Option<Decimal>,
    pub reason: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_email: Option<String>,
    pub assigned_person_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct LeaveRequestResponse {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub employee_name: String,
    pub leave_type_id: Uuid,
    pub leave_type_name: String,
    pub start_date: String,
    pub end_date: String,
    pub total_days: String,
    pub reason: Option<String>,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_email: Option<String>,
    pub assigned_person_id: Option<Uuid>,
    pub submitted_at: String,
    pub processed_at: Option<String>,
    pub processed_by: Option<Uuid>,
}

impl LeaveRequestResponse {
    pub fn from_request(request: &LeaveRequest, employee_name: &str, leave_type_name: &str) -> Self {
        Self {
            id: request.id,
            employee_id: request.employee_id,
            employee_name: employee_name.to_string(),
            leave_type_id: request.leave_type_id,
            leave_type_name: leave_type_name.to_string(),
            start_date: request.start_date.to_string(),
            end_date: request.end_date.to_string(),
            total_days: request.total_days.to_string(),
            reason: request.reason.clone(),
            status: request.status.to_string(),
            rejection_reason: request.rejection_reason.clone(),
            contact_phone: request.contact_phone.clone(),
            contact_email: request.contact_email.clone(),
            assigned_person_id: request.assigned_person_id,
            submitted_at: request.submitted_at.to_rfc3339(),
            processed_at: request.processed_at.map(|dt| dt.to_rfc3339()),
            processed_by: request.processed_by,
        }
    }
}

// ============================================================================
// Approval DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct ApproveRequest {
    pub comments: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RejectRequest {
    pub reason: String,
    pub comments: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ApprovalResponse {
    pub request_id: Uuid,
    pub status: String,
    pub message: String,
    pub processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ApprovalWithDetailsResponse {
    pub approval_id: Uuid,
    pub request_id: Uuid,
    pub level: i32,
    pub status: String,
    pub approver_id: Uuid,
    pub approver_name: String,
    pub employee_id: Uuid,
    pub employee_name: String,
    pub leave_type_name: String,
    pub start_date: String,
    pub end_date: String,
    pub total_days: String,
    pub reason: Option<String>,
    pub submitted_at: String,
    pub decision_at: Option<String>,
    pub comments: Option<String>,
}

// ============================================================================
// Approval Chain DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateApprovalChainDto {
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ApprovalChainResponse {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub approver_name: String,
    pub is_active: bool,
    pub effective_from: Option<String>,
    pub effective_to: Option<String>,
    pub reason: Option<String>,
}

impl From<&ApprovalChain> for ApprovalChainResponse {
    fn from(chain: &ApprovalChain) -> Self {
        Self {
            id: chain.id,
            employee_id: chain.employee_id,
            leave_type_id: chain.leave_type_id,
            level: chain.level,
            approver_id: chain.approver_id,
            approver_name: String::new(), // Will be filled by service
            is_active: chain.is_active,
            effective_from: chain.effective_from.map(|d| d.to_string()),
            effective_to: chain.effective_to.map(|d| d.to_string()),
            reason: chain.reason.clone(),
        }
    }
}

// ============================================================================
// Notification DTOs
// ============================================================================

#[derive(Debug, Serialize)]
pub struct NotificationResponse {
    pub id: Uuid,
    pub recipient_id: Uuid,
    pub sender_id: Option<Uuid>,
    pub notification_type: String,
    pub title: String,
    pub message: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub read_at: Option<String>,
    pub created_at: String,
}

impl From<&Notification> for NotificationResponse {
    fn from(notif: &Notification) -> Self {
        Self {
            id: notif.id,
            recipient_id: notif.recipient_id,
            sender_id: notif.sender_id,
            notification_type: notif.notification_type.to_string(),
            title: notif.title.clone(),
            message: notif.message.clone(),
            reference_type: notif.reference_type.clone(),
            reference_id: notif.reference_id,
            is_read: notif.is_read,
            read_at: notif.read_at.map(|dt| dt.to_rfc3339()),
            created_at: notif.created_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UnreadCountResponse {
    pub count: i64,
}
