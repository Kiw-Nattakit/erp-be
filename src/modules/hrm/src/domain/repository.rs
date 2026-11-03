//! Repository Traits for HRM Domain
//!
//! Defines contracts for data persistence

use async_trait::async_trait;
use chrono::NaiveDate;
use sea_orm::DatabaseTransaction;
use uuid::Uuid;

use super::entity::Employee;
use super::leave_approval::{ApprovalChain, LeaveApproval};
use super::leave_balance::LeaveBalance;
use super::leave_request::LeaveRequest;
use super::leave_type::LeaveType;
use super::notification::Notification;
use super::value_objects::LeaveStatus;
use super::RepositoryError;

// ============================================================================
// Employee Repository
// ============================================================================

/// Repository trait for employee persistence
#[async_trait]
pub trait EmployeeRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Employee>, RepositoryError>;

    async fn find_by_employee_number(
        &self,
        employee_number: &str,
    ) -> Result<Option<Employee>, RepositoryError>;

    async fn find_all(&self) -> Result<Vec<Employee>, RepositoryError>;

    async fn find_active(&self) -> Result<Vec<Employee>, RepositoryError>;

    async fn find_by_department(
        &self,
        department_id: Uuid,
    ) -> Result<Vec<Employee>, RepositoryError>;

    async fn find_by_manager(&self, manager_id: Uuid) -> Result<Vec<Employee>, RepositoryError>;

    async fn save(&self, employee: &Employee) -> Result<(), RepositoryError>;

    async fn update(&self, employee: &Employee) -> Result<(), RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

// ============================================================================
// Leave Type Repository
// ============================================================================

/// Repository trait for leave type persistence
#[async_trait]
pub trait LeaveTypeRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveType>, RepositoryError>;

    async fn find_by_code(&self, code: &str) -> Result<Option<LeaveType>, RepositoryError>;

    async fn find_all(&self) -> Result<Vec<LeaveType>, RepositoryError>;

    async fn find_active(&self) -> Result<Vec<LeaveType>, RepositoryError>;

    async fn save(&self, leave_type: &LeaveType) -> Result<(), RepositoryError>;

    async fn update(&self, leave_type: &LeaveType) -> Result<(), RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

// ============================================================================
// Leave Balance Repository
// ============================================================================

/// Repository trait for leave balance persistence
#[async_trait]
pub trait LeaveBalanceRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveBalance>, RepositoryError>;

    async fn find_by_employee_leave_type_year(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
        year: i32,
    ) -> Result<Option<LeaveBalance>, RepositoryError>;

    async fn find_by_employee_year(
        &self,
        employee_id: Uuid,
        year: i32,
    ) -> Result<Vec<LeaveBalance>, RepositoryError>;

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<LeaveBalance>, RepositoryError>;

    async fn save(&self, balance: &LeaveBalance) -> Result<(), RepositoryError>;

    async fn update(&self, balance: &LeaveBalance) -> Result<(), RepositoryError>;

    async fn upsert(&self, balance: &LeaveBalance) -> Result<(), RepositoryError>;

    /// Find balance with lock for transaction
    async fn find_for_update(
        &self,
        tx: &DatabaseTransaction,
        id: Uuid,
    ) -> Result<Option<LeaveBalance>, RepositoryError>;

    /// Update with lock for transaction
    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        balance: &LeaveBalance,
    ) -> Result<(), RepositoryError>;
}

// ============================================================================
// Leave Request Repository
// ============================================================================

/// Repository trait for leave request persistence
#[async_trait]
pub trait LeaveRequestRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveRequest>, RepositoryError>;

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<LeaveRequest>, RepositoryError>;

    async fn find_by_employee_status(
        &self,
        employee_id: Uuid,
        status: LeaveStatus,
    ) -> Result<Vec<LeaveRequest>, RepositoryError>;

    /// ค้นหาแบบแบ่งหน้า (คืน (รายการ, ทั้งหมด))
    async fn find_by_employee_paged(
        &self,
        employee_id: Uuid,
        status: Option<LeaveStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<LeaveRequest>, i64), RepositoryError>;

    async fn find_pending(&self) -> Result<Vec<LeaveRequest>, RepositoryError>;

    async fn find_by_date_range(
        &self,
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<LeaveRequest>, RepositoryError>;

    async fn find_overlapping(
        &self,
        employee_id: Uuid,
        start_date: NaiveDate,
        end_date: NaiveDate,
        exclude_id: Option<Uuid>,
    ) -> Result<Vec<LeaveRequest>, RepositoryError>;

    async fn save(&self, request: &LeaveRequest) -> Result<(), RepositoryError>;

    async fn update(&self, request: &LeaveRequest) -> Result<(), RepositoryError>;

    /// Find request with lock for transaction
    async fn find_for_update(
        &self,
        tx: &DatabaseTransaction,
        id: Uuid,
    ) -> Result<Option<LeaveRequest>, RepositoryError>;

    /// Update with lock for transaction
    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request: &LeaveRequest,
    ) -> Result<(), RepositoryError>;
}

// ============================================================================
// Leave Approval Repository
// ============================================================================

/// Repository trait for leave approval persistence
#[async_trait]
pub trait LeaveApprovalRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveApproval>, RepositoryError>;

    async fn find_by_request(
        &self,
        request_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError>;

    async fn find_by_request_and_approver(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
    ) -> Result<Option<LeaveApproval>, RepositoryError>;

    async fn find_pending_by_approver(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError>;

    async fn find_history_by_approver(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError>;

    async fn save(&self, approval: &LeaveApproval) -> Result<(), RepositoryError>;

    async fn update(&self, approval: &LeaveApproval) -> Result<(), RepositoryError>;

    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        approval: &LeaveApproval,
    ) -> Result<(), RepositoryError>;

    async fn are_all_approved(&self, request_id: Uuid) -> Result<bool, RepositoryError>;

    async fn are_all_approved_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request_id: Uuid,
    ) -> Result<bool, RepositoryError>;

    async fn get_next_pending_approver(
        &self,
        request_id: Uuid,
    ) -> Result<Option<Uuid>, RepositoryError>;

    async fn get_next_pending_approver_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request_id: Uuid,
    ) -> Result<Option<Uuid>, RepositoryError>;
}

// ============================================================================
// Approval Chain Repository
// ============================================================================

/// Repository trait for approval chain configuration
#[async_trait]
pub trait ApprovalChainRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ApprovalChain>, RepositoryError>;

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError>;

    async fn find_by_employee_and_leave_type(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError>;

    async fn find_active_for_employee(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError>;

    async fn save(&self, chain: &ApprovalChain) -> Result<(), RepositoryError>;

    async fn update(&self, chain: &ApprovalChain) -> Result<(), RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}

// ============================================================================
// Notification Repository
// ============================================================================

/// Repository trait for notification persistence
#[async_trait]
pub trait NotificationRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Notification>, RepositoryError>;

    async fn find_by_recipient(
        &self,
        recipient_id: Uuid,
    ) -> Result<Vec<Notification>, RepositoryError>;

    /// ค้นหาแบบแบ่งหน้า (คืน (รายการ, ทั้งหมด))
    async fn find_by_recipient_paged(
        &self,
        recipient_id: Uuid,
        unread_only: bool,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<Notification>, i64), RepositoryError>;

    async fn find_unread_by_recipient(
        &self,
        recipient_id: Uuid,
    ) -> Result<Vec<Notification>, RepositoryError>;

    async fn find_recent_by_recipient(
        &self,
        recipient_id: Uuid,
        limit: i32,
    ) -> Result<Vec<Notification>, RepositoryError>;

    async fn count_unread(&self, recipient_id: Uuid) -> Result<i64, RepositoryError>;

    async fn save(&self, notification: &Notification) -> Result<(), RepositoryError>;

    /// บันทึกภายใน transaction เดียวกับ business operation
    /// (การอนุมัติ/ปฏิเสธต้องไม่ทิ้ง notification ที่ไม่มีคำขอรองรับ)
    async fn save_in_tx(
        &self,
        tx: &DatabaseTransaction,
        notification: &Notification,
    ) -> Result<(), RepositoryError>;

    async fn mark_as_read(&self, id: Uuid) -> Result<(), RepositoryError>;

    async fn mark_all_as_read(&self, recipient_id: Uuid) -> Result<(), RepositoryError>;

    async fn delete_old_read(&self, days_old: i32) -> Result<u64, RepositoryError>;
}
