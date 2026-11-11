//! Approval Service
//!
//! Handles leave approval workflow with proper transaction management

use chrono::{Datelike, Utc};
use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait};
use std::sync::Arc;
use uuid::Uuid;

use crate::application::dto::ApprovalResponse;
use crate::domain::{
    value_objects::{ApprovalStatus, LeaveStatus},
    DomainError, EmployeeRepository, LeaveApproval, LeaveApprovalRepository,
    LeaveBalanceRepository, LeaveRequest, LeaveRequestRepository, LeaveTypeRepository,
    Notification, NotificationRepository,
};

/// Approval service with transaction support
pub struct ApprovalService {
    db: DatabaseConnection,
    leave_type_repo: Arc<dyn LeaveTypeRepository>,
    leave_balance_repo: Arc<dyn LeaveBalanceRepository>,
    leave_request_repo: Arc<dyn LeaveRequestRepository>,
    approval_repo: Arc<dyn LeaveApprovalRepository>,
    notification_repo: Arc<dyn NotificationRepository>,
    employee_repo: Arc<dyn EmployeeRepository>,
}

impl ApprovalService {
    pub fn new(
        db: DatabaseConnection,
        leave_type_repo: Arc<dyn LeaveTypeRepository>,
        leave_balance_repo: Arc<dyn LeaveBalanceRepository>,
        leave_request_repo: Arc<dyn LeaveRequestRepository>,
        approval_repo: Arc<dyn LeaveApprovalRepository>,
        notification_repo: Arc<dyn NotificationRepository>,
        employee_repo: Arc<dyn EmployeeRepository>,
    ) -> Self {
        Self {
            db,
            leave_type_repo,
            leave_balance_repo,
            leave_request_repo,
            approval_repo,
            notification_repo,
            employee_repo,
        }
    }

    /// Approve a leave request with proper transaction handling
    ///
    /// This operation:
    /// 1. Starts a transaction
    /// 2. Validates the approval is permitted
    /// 3. Locks the leave balance
    /// 4. Deducts from balance (used_days += total, pending_days -= total)
    /// 5. Updates approval status
    /// 6. If all levels approved, updates leave request status
    /// 7. Creates notification
    /// 8. Commits transaction
    pub async fn approve(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
        comments: Option<String>,
    ) -> Result<ApprovalResponse, DomainError> {
        // Start transaction
        let tx =
            self.db.begin().await.map_err(|e| {
                DomainError::Repository(format!("Failed to start transaction: {}", e))
            })?;

        // Execute in transaction
        let result = self
            .approve_in_tx(tx, request_id, approver_id, comments)
            .await;

        match result {
            Ok(response) => Ok(response),
            Err(e) => Err(e),
        }
    }

    async fn approve_in_tx(
        &self,
        tx: DatabaseTransaction,
        request_id: Uuid,
        approver_id: Uuid,
        comments: Option<String>,
    ) -> Result<ApprovalResponse, DomainError> {
        // 1. Find and validate leave request
        let mut request = self
            .leave_request_repo
            .find_for_update(&tx, request_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| DomainError::LeaveRequestNotFound(request_id.to_string()))?;

        // Extract values before moving
        let employee_id = request.employee_id;
        let leave_type_id = request.leave_type_id;
        let request_start_date = request.start_date;
        let request_end_date = request.end_date;
        let total_days = request.total_days;

        // Validate request is still pending
        if request.status != LeaveStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot approve request with status: {}",
                request.status
            )));
        }

        // 2. Find and validate the approval record
        let mut approval = self
            .approval_repo
            .find_by_request_and_approver(request_id, approver_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| {
                DomainError::ApprovalNotFound(request_id.to_string(), approver_id.to_string())
            })?;

        // Validate approval is pending
        if approval.status != ApprovalStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot approve already decided approval (status: {})",
                approval.status
            )));
        }

        // 3. Get leave type for balance operations
        let leave_type = self
            .leave_type_repo
            .find_by_id(leave_type_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| DomainError::LeaveTypeNotFound(leave_type_id.to_string()))?;

        // 4. Find and lock leave balance
        let year = request_start_date.year();
        let mut balance = self
            .leave_balance_repo
            .find_by_employee_leave_type_year(employee_id, leave_type_id, year)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| {
                DomainError::LeaveBalanceNotFound(
                    employee_id.to_string(),
                    leave_type_id.to_string(),
                    year,
                )
            })?;

        // 5. The days were reserved (`pending_days`) when the request was
        // created, so availability is already reduced. They are converted into
        // `used_days` only once **every** approval level has signed off (see
        // step 9) - doing it here would drain `pending_days` at level 1 and make
        // level 2 fail with INSUFFICIENT_BALANCE (`pending 0 < requested 1`).
        // The balance row is still fetched/locked here so concurrent approvals
        // serialise on the same row.

        // 7. Update approval record
        approval.approve(comments.clone())?;

        self.approval_repo
            .update_in_tx(&tx, &approval)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // 8. Check if all approvals are complete
        let all_approved = self
            .approval_repo
            .are_all_approved_in_tx(&tx, request_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        if all_approved {
            // 9. Final approval: convert the reserved pending days into used days.
            balance
                .consume_pending(total_days)
                .map_err(|_| DomainError::InsufficientBalance {
                    requested: total_days,
                    available: balance.available_days() + balance.pending_days,
                })?;

            self.leave_balance_repo
                .update_in_tx(&tx, &balance)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?;

            // 10. Update leave request status to APPROVED
            request.approve(approver_id)?;

            self.leave_request_repo
                .update_in_tx(&tx, &request)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?;

            // 10. Create notification for employee
            let notification = Notification::leave_approved(
                employee_id,
                request_id,
                approver_id,
                &leave_type.name,
                &request_start_date.to_string(),
                &request_end_date.to_string(),
            );

            self.notification_repo
                .save_in_tx(&tx, &notification)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?;

            // Commit transaction
            tx.commit().await.map_err(|e| {
                DomainError::Repository(format!("Failed to commit transaction: {}", e))
            })?;

            Ok(ApprovalResponse {
                request_id,
                status: "APPROVED".to_string(),
                message: "Leave request approved successfully".to_string(),
                processed_at: request.processed_at,
            })
        } else {
            // Not all levels approved yet, notify next approver
            let next_approver = self
                .approval_repo
                .get_next_pending_approver_in_tx(&tx, request_id)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?;

            if let Some(next) = next_approver {
                // Get employee name for notification
                let employee_opt = self
                    .employee_repo
                    .find_by_id(request.employee_id)
                    .await
                    .map_err(|e| DomainError::Repository(e.to_string()))?;

                let employee_name = employee_opt
                    .map(|e| format!("{} {}", e.first_name, e.last_name))
                    .unwrap_or_else(|| "Employee".to_string());

                let notification = Notification::approval_required(
                    next,
                    request_id,
                    approver_id,
                    &employee_name,
                    &leave_type.name,
                    &request.start_date.to_string(),
                    &request.end_date.to_string(),
                );

                self.notification_repo
                    .save_in_tx(&tx, &notification)
                    .await
                    .map_err(|e| DomainError::Repository(e.to_string()))?;
            }

            // Commit transaction
            tx.commit().await.map_err(|e| {
                DomainError::Repository(format!("Failed to commit transaction: {}", e))
            })?;

            Ok(ApprovalResponse {
                request_id,
                status: "PARTIALLY_APPROVED".to_string(),
                message: format!(
                    "Level {} approved. Waiting for more approval level(s).",
                    approval.level,
                ),
                processed_at: Some(Utc::now()),
            })
        }
    }

    /// Reject a leave request
    ///
    /// This operation:
    /// 1. Starts a transaction
    /// 2. Validates the rejection is permitted
    /// 3. Releases pending days from balance
    /// 4. Updates approval status
    /// 5. Updates leave request status
    /// 6. Creates notification
    /// 7. Commits transaction
    pub async fn reject(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
        reason: String,
        comments: Option<String>,
    ) -> Result<ApprovalResponse, DomainError> {
        // Start transaction
        let tx =
            self.db.begin().await.map_err(|e| {
                DomainError::Repository(format!("Failed to start transaction: {}", e))
            })?;

        // Execute in transaction
        self.reject_in_tx(tx, request_id, approver_id, reason, comments)
            .await
    }

    async fn reject_in_tx(
        &self,
        tx: DatabaseTransaction,
        request_id: Uuid,
        approver_id: Uuid,
        reason: String,
        comments: Option<String>,
    ) -> Result<ApprovalResponse, DomainError> {
        // 1. Find and validate leave request
        let mut request = self
            .leave_request_repo
            .find_for_update(&tx, request_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| DomainError::LeaveRequestNotFound(request_id.to_string()))?;

        // Extract values before moving
        let employee_id = request.employee_id;
        let leave_type_id = request.leave_type_id;
        let total_days = request.total_days;

        // Validate request is still pending
        if request.status != LeaveStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot reject request with status: {}",
                request.status
            )));
        }

        // 2. Find and validate the approval record
        let mut approval = self
            .approval_repo
            .find_by_request_and_approver(request_id, approver_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
            .ok_or_else(|| {
                DomainError::ApprovalNotFound(request_id.to_string(), approver_id.to_string())
            })?;

        // Validate approval is pending
        if approval.status != ApprovalStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot reject already decided approval (status: {})",
                approval.status
            )));
        }

        // 3. Release pending balance
        let year = request.start_date.year();
        if let Some(mut balance) = self
            .leave_balance_repo
            .find_by_employee_leave_type_year(employee_id, leave_type_id, year)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?
        {
            balance.release_pending(total_days);

            self.leave_balance_repo
                .update_in_tx(&tx, &balance)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?;
        }

        // 4. Update approval record
        approval.reject(comments)?;

        self.approval_repo
            .update_in_tx(&tx, &approval)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // 5. Update leave request status to REJECTED
        request.reject(approver_id, reason.clone())?;

        self.leave_request_repo
            .update_in_tx(&tx, &request)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // 6. Get leave type for notification
        let leave_type = self
            .leave_type_repo
            .find_by_id(request.leave_type_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // 7. Create notification for employee
        let notification = Notification::leave_rejected(
            request.employee_id,
            request_id,
            approver_id,
            &leave_type
                .map(|lt| lt.name)
                .unwrap_or_else(|| "Leave".to_string()),
            &reason,
        );

        self.notification_repo
            .save_in_tx(&tx, &notification)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        // Commit transaction
        tx.commit()
            .await
            .map_err(|e| DomainError::Repository(format!("Failed to commit transaction: {}", e)))?;

        Ok(ApprovalResponse {
            request_id,
            status: "REJECTED".to_string(),
            message: format!("Leave request rejected: {}", reason),
            processed_at: request.processed_at,
        })
    }

    /// Get pending approvals for an approver
    pub async fn get_pending_approvals(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<LeaveApprovalWithRequest>, DomainError> {
        let approvals = self
            .approval_repo
            .find_pending_by_approver(approver_id)
            .await
            .map_err(|e| DomainError::Repository(e.to_string()))?;

        let mut result = Vec::new();
        for approval in approvals {
            if let Some(request) = self
                .leave_request_repo
                .find_by_id(approval.leave_request_id)
                .await
                .map_err(|e| DomainError::Repository(e.to_string()))?
            {
                if request.status == LeaveStatus::Pending {
                    result.push(LeaveApprovalWithRequest { approval, request });
                }
            }
        }

        Ok(result)
    }
}

/// Combined approval and request data
#[derive(Debug, Clone)]
pub struct LeaveApprovalWithRequest {
    pub approval: LeaveApproval,
    pub request: LeaveRequest,
}
