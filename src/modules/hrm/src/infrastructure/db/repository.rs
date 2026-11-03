//! Postgres repository implementations for the HRM leave-management aggregates.
//!
//! Replaces the earlier placeholder file where every method returned
//! `Ok(None)` / `Ok(vec![])` (i.e. the API "worked" but never stored anything).

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};
use uuid::Uuid;

use crate::domain::repository::{
    ApprovalChainRepository, LeaveApprovalRepository, LeaveBalanceRepository,
    LeaveRequestRepository, LeaveTypeRepository, NotificationRepository,
};
use crate::domain::value_objects::{ApprovalStatus, LeaveStatus, NotificationType};
use crate::domain::{
    ApprovalChain, LeaveApproval, LeaveBalance, LeaveRequest, LeaveType, Notification,
    RepositoryError,
};

use super::leave_entity::{
    approval_chains, leave_approvals, leave_balances, leave_requests, leave_types, notifications,
};

// ============================================================================
// helpers
// ============================================================================

fn db_err(error: DbErr) -> RepositoryError {
    let message = error.to_string();
    if message.contains("duplicate key") || message.contains("unique constraint") {
        RepositoryError::Duplicate(message)
    } else {
        RepositoryError::Database(message)
    }
}

fn to_utc(value: chrono::NaiveDateTime) -> DateTime<Utc> {
    DateTime::from_naive_utc_and_offset(value, Utc)
}

fn to_naive(value: DateTime<Utc>) -> chrono::NaiveDateTime {
    value.naive_utc()
}

fn opt_to_utc(value: Option<chrono::NaiveDateTime>) -> Option<DateTime<Utc>> {
    value.map(to_utc)
}

fn opt_to_naive(value: Option<DateTime<Utc>>) -> Option<chrono::NaiveDateTime> {
    value.map(to_naive)
}

fn tz_to_utc(value: DateTime<chrono::FixedOffset>) -> DateTime<Utc> {
    value.with_timezone(&Utc)
}

fn opt_tz_to_utc(value: Option<DateTime<chrono::FixedOffset>>) -> Option<DateTime<Utc>> {
    value.map(tz_to_utc)
}

fn tz_from(value: DateTime<Utc>) -> DateTime<chrono::FixedOffset> {
    value.fixed_offset()
}

fn opt_tz_from(value: Option<DateTime<Utc>>) -> Option<DateTime<chrono::FixedOffset>> {
    value.map(tz_from)
}

// ============================================================================
// Leave Type
// ============================================================================

fn leave_type_to_domain(model: leave_types::Model) -> LeaveType {
    LeaveType::restore(
        model.id,
        model.code,
        model.name,
        model.description,
        model.default_days,
        model.is_paid,
        model.is_active,
        model.requires_approval,
        model.min_days_notice,
        model.max_consecutive_days,
        model.carry_forward,
        model.max_carry_forward_days,
        model.approval_levels,
        to_utc(model.created_at),
        to_utc(model.updated_at),
    )
}

fn leave_type_active(leave_type: &LeaveType) -> leave_types::ActiveModel {
    leave_types::ActiveModel {
        id: Set(leave_type.id),
        code: Set(leave_type.code.clone()),
        name: Set(leave_type.name.clone()),
        description: Set(leave_type.description.clone()),
        default_days: Set(leave_type.default_days),
        is_paid: Set(leave_type.is_paid),
        is_active: Set(leave_type.is_active),
        requires_approval: Set(leave_type.requires_approval),
        min_days_notice: Set(leave_type.min_days_notice),
        max_consecutive_days: Set(leave_type.max_consecutive_days),
        carry_forward: Set(leave_type.carry_forward),
        max_carry_forward_days: Set(leave_type.max_carry_forward_days),
        approval_levels: Set(leave_type.approval_levels),
        created_at: Set(to_naive(leave_type.created_at)),
        updated_at: Set(to_naive(Utc::now())),
    }
}

/// Repository for `leave_types`.
#[derive(Clone)]
pub struct PostgresLeaveTypeRepository {
    db: DatabaseConnection,
}

impl PostgresLeaveTypeRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl LeaveTypeRepository for PostgresLeaveTypeRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveType>, RepositoryError> {
        Ok(leave_types::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_type_to_domain))
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<LeaveType>, RepositoryError> {
        Ok(leave_types::Entity::find()
            .filter(leave_types::Column::Code.eq(code))
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_type_to_domain))
    }

    async fn find_all(&self) -> Result<Vec<LeaveType>, RepositoryError> {
        let rows = leave_types::Entity::find()
            .order_by_asc(leave_types::Column::Code)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_type_to_domain).collect())
    }

    async fn find_active(&self) -> Result<Vec<LeaveType>, RepositoryError> {
        let rows = leave_types::Entity::find()
            .filter(leave_types::Column::IsActive.eq(true))
            .order_by_asc(leave_types::Column::Code)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_type_to_domain).collect())
    }

    async fn save(&self, leave_type: &LeaveType) -> Result<(), RepositoryError> {
        leave_types::Entity::insert(leave_type_active(leave_type))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, leave_type: &LeaveType) -> Result<(), RepositoryError> {
        leave_type_active(leave_type)
            .update(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = leave_types::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        if result.rows_affected == 0 {
            return Err(RepositoryError::NotFound(id.to_string()));
        }
        Ok(())
    }
}

// ============================================================================
// Leave Balance
// ============================================================================

fn leave_balance_to_domain(model: leave_balances::Model) -> LeaveBalance {
    LeaveBalance::restore(
        model.id,
        model.employee_id,
        model.leave_type_id,
        model.year,
        model.entitled_days,
        model.used_days,
        model.pending_days,
        model.carried_forward_days,
        model.version,
        to_utc(model.created_at),
        to_utc(model.updated_at),
    )
}

fn leave_balance_active(balance: &LeaveBalance) -> leave_balances::ActiveModel {
    leave_balances::ActiveModel {
        id: Set(balance.id),
        employee_id: Set(balance.employee_id),
        leave_type_id: Set(balance.leave_type_id),
        year: Set(balance.year),
        entitled_days: Set(balance.entitled_days),
        used_days: Set(balance.used_days),
        pending_days: Set(balance.pending_days),
        carried_forward_days: Set(balance.carried_forward_days),
        version: Set(balance.version),
        created_at: Set(to_naive(balance.created_at)),
        updated_at: Set(to_naive(Utc::now())),
    }
}

/// Repository for `leave_balances`.
#[derive(Clone)]
pub struct PostgresLeaveBalanceRepository {
    db: DatabaseConnection,
}

impl PostgresLeaveBalanceRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl LeaveBalanceRepository for PostgresLeaveBalanceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveBalance>, RepositoryError> {
        Ok(leave_balances::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_balance_to_domain))
    }

    async fn find_by_employee_leave_type_year(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
        year: i32,
    ) -> Result<Option<LeaveBalance>, RepositoryError> {
        Ok(leave_balances::Entity::find()
            .filter(leave_balances::Column::EmployeeId.eq(employee_id))
            .filter(leave_balances::Column::LeaveTypeId.eq(leave_type_id))
            .filter(leave_balances::Column::Year.eq(year))
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_balance_to_domain))
    }

    async fn find_by_employee_year(
        &self,
        employee_id: Uuid,
        year: i32,
    ) -> Result<Vec<LeaveBalance>, RepositoryError> {
        let rows = leave_balances::Entity::find()
            .filter(leave_balances::Column::EmployeeId.eq(employee_id))
            .filter(leave_balances::Column::Year.eq(year))
            .order_by_asc(leave_balances::Column::LeaveTypeId)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_balance_to_domain).collect())
    }

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<LeaveBalance>, RepositoryError> {
        let rows = leave_balances::Entity::find()
            .filter(leave_balances::Column::EmployeeId.eq(employee_id))
            .order_by_desc(leave_balances::Column::Year)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_balance_to_domain).collect())
    }

    async fn save(&self, balance: &LeaveBalance) -> Result<(), RepositoryError> {
        leave_balances::Entity::insert(leave_balance_active(balance))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, balance: &LeaveBalance) -> Result<(), RepositoryError> {
        leave_balance_active(balance)
            .update(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn upsert(&self, balance: &LeaveBalance) -> Result<(), RepositoryError> {
        let existing = leave_balances::Entity::find()
            .filter(leave_balances::Column::EmployeeId.eq(balance.employee_id))
            .filter(leave_balances::Column::LeaveTypeId.eq(balance.leave_type_id))
            .filter(leave_balances::Column::Year.eq(balance.year))
            .one(&self.db)
            .await
            .map_err(db_err)?;

        match existing {
            Some(_) => self.update(balance).await,
            None => self.save(balance).await,
        }
    }

    async fn find_for_update(
        &self,
        tx: &DatabaseTransaction,
        id: Uuid,
    ) -> Result<Option<LeaveBalance>, RepositoryError> {
        Ok(leave_balances::Entity::find_by_id(id)
            .lock_exclusive()
            .one(tx)
            .await
            .map_err(db_err)?
            .map(leave_balance_to_domain))
    }

    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        balance: &LeaveBalance,
    ) -> Result<(), RepositoryError> {
        leave_balance_active(balance)
            .update(tx)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

// ============================================================================
// Leave Request
// ============================================================================

fn leave_request_to_domain(model: leave_requests::Model) -> LeaveRequest {
    LeaveRequest::restore(
        model.id,
        model.employee_id,
        model.leave_type_id,
        model.start_date,
        model.end_date,
        model.total_days,
        model.reason,
        LeaveStatus::from_str(&model.status).unwrap_or(LeaveStatus::Pending),
        model.rejection_reason,
        model.contact_phone,
        model.contact_email,
        model.assigned_person_id,
        to_utc(model.submitted_at),
        opt_to_utc(model.processed_at),
        model.processed_by,
        model.version,
    )
}

fn leave_request_active(request: &LeaveRequest) -> leave_requests::ActiveModel {
    leave_requests::ActiveModel {
        id: Set(request.id),
        employee_id: Set(request.employee_id),
        leave_type_id: Set(request.leave_type_id),
        start_date: Set(request.start_date),
        end_date: Set(request.end_date),
        total_days: Set(request.total_days),
        reason: Set(request.reason.clone()),
        status: Set(request.status.as_str().to_string()),
        rejection_reason: Set(request.rejection_reason.clone()),
        contact_phone: Set(request.contact_phone.clone()),
        contact_email: Set(request.contact_email.clone()),
        assigned_person_id: Set(request.assigned_person_id),
        submitted_at: Set(to_naive(request.submitted_at)),
        processed_at: Set(opt_to_naive(request.processed_at)),
        processed_by: Set(request.processed_by),
        version: Set(request.version),
        created_at: Set(to_naive(request.submitted_at)),
        updated_at: Set(to_naive(Utc::now())),
    }
}

/// Repository for `leave_requests`.
#[derive(Clone)]
pub struct PostgresLeaveRequestRepository {
    db: DatabaseConnection,
}

impl PostgresLeaveRequestRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl LeaveRequestRepository for PostgresLeaveRequestRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveRequest>, RepositoryError> {
        Ok(leave_requests::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_request_to_domain))
    }

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<LeaveRequest>, RepositoryError> {
        let rows = leave_requests::Entity::find()
            .filter(leave_requests::Column::EmployeeId.eq(employee_id))
            .order_by_desc(leave_requests::Column::StartDate)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_request_to_domain).collect())
    }

    async fn find_by_employee_paged(
        &self,
        employee_id: Uuid,
        status: Option<LeaveStatus>,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<LeaveRequest>, i64), RepositoryError> {
        let mut query = leave_requests::Entity::find()
            .filter(leave_requests::Column::EmployeeId.eq(employee_id));

        if let Some(status) = status {
            query = query.filter(leave_requests::Column::Status.eq(status.as_str()));
        }

        let total = query.clone().count(&self.db).await.map_err(db_err)? as i64;

        let rows = query
            .order_by_desc(leave_requests::Column::StartDate)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(db_err)?;

        Ok((
            rows.into_iter().map(leave_request_to_domain).collect(),
            total,
        ))
    }

    async fn find_by_employee_status(
        &self,
        employee_id: Uuid,
        status: LeaveStatus,
    ) -> Result<Vec<LeaveRequest>, RepositoryError> {
        let rows = leave_requests::Entity::find()
            .filter(leave_requests::Column::EmployeeId.eq(employee_id))
            .filter(leave_requests::Column::Status.eq(status.as_str()))
            .order_by_desc(leave_requests::Column::StartDate)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_request_to_domain).collect())
    }

    async fn find_pending(&self) -> Result<Vec<LeaveRequest>, RepositoryError> {
        let rows = leave_requests::Entity::find()
            .filter(leave_requests::Column::Status.eq(LeaveStatus::Pending.as_str()))
            .order_by_desc(leave_requests::Column::SubmittedAt)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_request_to_domain).collect())
    }

    async fn find_by_date_range(
        &self,
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<LeaveRequest>, RepositoryError> {
        let rows = leave_requests::Entity::find()
            .filter(leave_requests::Column::StartDate.lte(end_date))
            .filter(leave_requests::Column::EndDate.gte(start_date))
            .order_by_asc(leave_requests::Column::StartDate)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_request_to_domain).collect())
    }

    async fn find_overlapping(
        &self,
        employee_id: Uuid,
        start_date: NaiveDate,
        end_date: NaiveDate,
        exclude_id: Option<Uuid>,
    ) -> Result<Vec<LeaveRequest>, RepositoryError> {
        let mut query = leave_requests::Entity::find()
            .filter(leave_requests::Column::EmployeeId.eq(employee_id))
            .filter(leave_requests::Column::StartDate.lte(end_date))
            .filter(leave_requests::Column::EndDate.gte(start_date))
            .filter(leave_requests::Column::Status.is_in([
                LeaveStatus::Pending.as_str(),
                LeaveStatus::Approved.as_str(),
            ]));

        if let Some(exclude) = exclude_id {
            query = query.filter(leave_requests::Column::Id.ne(exclude));
        }

        let rows = query.all(&self.db).await.map_err(db_err)?;
        Ok(rows.into_iter().map(leave_request_to_domain).collect())
    }

    async fn save(&self, request: &LeaveRequest) -> Result<(), RepositoryError> {
        leave_requests::Entity::insert(leave_request_active(request))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, request: &LeaveRequest) -> Result<(), RepositoryError> {
        leave_request_active(request)
            .update(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn find_for_update(
        &self,
        tx: &DatabaseTransaction,
        id: Uuid,
    ) -> Result<Option<LeaveRequest>, RepositoryError> {
        Ok(leave_requests::Entity::find_by_id(id)
            .lock_exclusive()
            .one(tx)
            .await
            .map_err(db_err)?
            .map(leave_request_to_domain))
    }

    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request: &LeaveRequest,
    ) -> Result<(), RepositoryError> {
        leave_request_active(request)
            .update(tx)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

// ============================================================================
// Leave Approval
// ============================================================================

fn leave_approval_to_domain(model: leave_approvals::Model) -> LeaveApproval {
    LeaveApproval::restore(
        model.id,
        model.leave_request_id,
        model.level,
        model.approver_id,
        ApprovalStatus::from_str(&model.status).unwrap_or(ApprovalStatus::Pending),
        opt_to_utc(model.decision_at),
        model.comments,
        to_utc(model.created_at),
        to_utc(model.updated_at),
    )
}

fn leave_approval_active(approval: &LeaveApproval) -> leave_approvals::ActiveModel {
    leave_approvals::ActiveModel {
        id: Set(approval.id),
        leave_request_id: Set(approval.leave_request_id),
        level: Set(approval.level),
        approver_id: Set(approval.approver_id),
        status: Set(approval.status.as_str().to_string()),
        decision_at: Set(opt_to_naive(approval.decision_at)),
        comments: Set(approval.comments.clone()),
        created_at: Set(to_naive(approval.created_at)),
        updated_at: Set(to_naive(Utc::now())),
    }
}

/// Repository for `leave_approvals`.
#[derive(Clone)]
pub struct PostgresLeaveApprovalRepository {
    db: DatabaseConnection,
}

impl PostgresLeaveApprovalRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl LeaveApprovalRepository for PostgresLeaveApprovalRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<LeaveApproval>, RepositoryError> {
        Ok(leave_approvals::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_approval_to_domain))
    }

    async fn find_by_request(
        &self,
        request_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError> {
        let rows = leave_approvals::Entity::find()
            .filter(leave_approvals::Column::LeaveRequestId.eq(request_id))
            .order_by_asc(leave_approvals::Column::Level)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_approval_to_domain).collect())
    }

    async fn find_by_request_and_approver(
        &self,
        request_id: Uuid,
        approver_id: Uuid,
    ) -> Result<Option<LeaveApproval>, RepositoryError> {
        Ok(leave_approvals::Entity::find()
            .filter(leave_approvals::Column::LeaveRequestId.eq(request_id))
            .filter(leave_approvals::Column::ApproverId.eq(approver_id))
            .order_by_asc(leave_approvals::Column::Level)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(leave_approval_to_domain))
    }

    async fn find_pending_by_approver(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError> {
        let rows = leave_approvals::Entity::find()
            .filter(leave_approvals::Column::ApproverId.eq(approver_id))
            .filter(leave_approvals::Column::Status.eq(ApprovalStatus::Pending.as_str()))
            .order_by_asc(leave_approvals::Column::Level)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_approval_to_domain).collect())
    }

    async fn find_history_by_approver(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<LeaveApproval>, RepositoryError> {
        let rows = leave_approvals::Entity::find()
            .filter(leave_approvals::Column::ApproverId.eq(approver_id))
            .filter(leave_approvals::Column::Status.is_in([
                ApprovalStatus::Approved.as_str(),
                ApprovalStatus::Rejected.as_str(),
            ]))
            .order_by_desc(leave_approvals::Column::UpdatedAt)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(leave_approval_to_domain).collect())
    }

    async fn save(&self, approval: &LeaveApproval) -> Result<(), RepositoryError> {
        leave_approvals::Entity::insert(leave_approval_active(approval))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, approval: &LeaveApproval) -> Result<(), RepositoryError> {
        leave_approval_active(approval)
            .update(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update_in_tx(
        &self,
        tx: &DatabaseTransaction,
        approval: &LeaveApproval,
    ) -> Result<(), RepositoryError> {
        leave_approval_active(approval)
            .update(tx)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn are_all_approved(&self, request_id: Uuid) -> Result<bool, RepositoryError> {
        let rows = self.find_by_request(request_id).await?;
        Ok(!rows.is_empty()
            && rows
                .iter()
                .all(|approval| approval.status == ApprovalStatus::Approved))
    }

    async fn are_all_approved_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        let rows = leave_approvals::Entity::find()
            .filter(leave_approvals::Column::LeaveRequestId.eq(request_id))
            .all(tx)
            .await
            .map_err(db_err)?;

        Ok(!rows.is_empty()
            && rows
                .iter()
                .all(|row| row.status == ApprovalStatus::Approved.as_str()))
    }

    async fn get_next_pending_approver(
        &self,
        request_id: Uuid,
    ) -> Result<Option<Uuid>, RepositoryError> {
        Ok(leave_approvals::Entity::find()
            .filter(leave_approvals::Column::LeaveRequestId.eq(request_id))
            .filter(leave_approvals::Column::Status.eq(ApprovalStatus::Pending.as_str()))
            .order_by_asc(leave_approvals::Column::Level)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(|row| row.approver_id))
    }

    async fn get_next_pending_approver_in_tx(
        &self,
        tx: &DatabaseTransaction,
        request_id: Uuid,
    ) -> Result<Option<Uuid>, RepositoryError> {
        Ok(leave_approvals::Entity::find()
            .filter(leave_approvals::Column::LeaveRequestId.eq(request_id))
            .filter(leave_approvals::Column::Status.eq(ApprovalStatus::Pending.as_str()))
            .order_by_asc(leave_approvals::Column::Level)
            .one(tx)
            .await
            .map_err(db_err)?
            .map(|row| row.approver_id))
    }
}

// ============================================================================
// Approval Chain
// ============================================================================

fn approval_chain_to_domain(model: approval_chains::Model) -> ApprovalChain {
    ApprovalChain::restore(
        model.id,
        model.employee_id,
        model.leave_type_id,
        model.level,
        model.approver_id,
        model.is_active,
        model.effective_from,
        model.effective_to,
        model.reason,
        to_utc(model.created_at),
        to_utc(model.updated_at),
    )
}

fn approval_chain_active(chain: &ApprovalChain) -> approval_chains::ActiveModel {
    approval_chains::ActiveModel {
        id: Set(chain.id),
        employee_id: Set(chain.employee_id),
        leave_type_id: Set(chain.leave_type_id),
        level: Set(chain.level),
        approver_id: Set(chain.approver_id),
        is_active: Set(chain.is_active),
        effective_from: Set(chain.effective_from),
        effective_to: Set(chain.effective_to),
        reason: Set(chain.reason.clone()),
        created_at: Set(to_naive(chain.created_at)),
        updated_at: Set(to_naive(Utc::now())),
    }
}

/// Repository for `approval_chains`.
#[derive(Clone)]
pub struct PostgresApprovalChainRepository {
    db: DatabaseConnection,
}

impl PostgresApprovalChainRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl ApprovalChainRepository for PostgresApprovalChainRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ApprovalChain>, RepositoryError> {
        Ok(approval_chains::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(approval_chain_to_domain))
    }

    async fn find_by_employee(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError> {
        let rows = approval_chains::Entity::find()
            .filter(approval_chains::Column::EmployeeId.eq(employee_id))
            .order_by_asc(approval_chains::Column::Level)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(approval_chain_to_domain).collect())
    }

    async fn find_by_employee_and_leave_type(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError> {
        let rows = approval_chains::Entity::find()
            .filter(approval_chains::Column::EmployeeId.eq(employee_id))
            .filter(approval_chains::Column::LeaveTypeId.eq(leave_type_id))
            .order_by_asc(approval_chains::Column::Level)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(approval_chain_to_domain).collect())
    }

    async fn find_active_for_employee(
        &self,
        employee_id: Uuid,
        leave_type_id: Uuid,
    ) -> Result<Vec<ApprovalChain>, RepositoryError> {
        let today = Utc::now().date_naive();
        let rows = approval_chains::Entity::find()
            .filter(approval_chains::Column::EmployeeId.eq(employee_id))
            .filter(approval_chains::Column::LeaveTypeId.eq(leave_type_id))
            .filter(approval_chains::Column::IsActive.eq(true))
            .filter(
                approval_chains::Column::EffectiveFrom
                    .is_null()
                    .or(approval_chains::Column::EffectiveFrom.lte(today)),
            )
            .filter(
                approval_chains::Column::EffectiveTo
                    .is_null()
                    .or(approval_chains::Column::EffectiveTo.gte(today)),
            )
            .order_by_asc(approval_chains::Column::Level)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(approval_chain_to_domain).collect())
    }

    async fn save(&self, chain: &ApprovalChain) -> Result<(), RepositoryError> {
        approval_chains::Entity::insert(approval_chain_active(chain))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, chain: &ApprovalChain) -> Result<(), RepositoryError> {
        approval_chain_active(chain)
            .update(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = approval_chains::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        if result.rows_affected == 0 {
            return Err(RepositoryError::NotFound(id.to_string()));
        }
        Ok(())
    }
}

// ============================================================================
// Notification
// ============================================================================

fn notification_to_domain(model: notifications::Model) -> Notification {
    Notification::restore(
        model.id,
        model.recipient_id,
        model.sender_id,
        NotificationType::from_str(&model.notification_type).unwrap_or_default(),
        model.title,
        model.message,
        model.reference_type,
        model.reference_id,
        model.is_read,
        opt_tz_to_utc(model.read_at),
        model.delivery_method,
        model.is_delivered,
        opt_tz_to_utc(model.delivered_at),
        tz_to_utc(model.created_at),
    )
}

fn notification_active(notification: &Notification) -> notifications::ActiveModel {
    notifications::ActiveModel {
        id: Set(notification.id),
        recipient_id: Set(notification.recipient_id),
        sender_id: Set(notification.sender_id),
        notification_type: Set(notification.notification_type.as_str().to_string()),
        title: Set(notification.title.clone()),
        message: Set(notification.message.clone()),
        reference_type: Set(notification.reference_type.clone()),
        reference_id: Set(notification.reference_id),
        is_read: Set(notification.is_read),
        read_at: Set(opt_tz_from(notification.read_at)),
        delivery_method: Set(notification.delivery_method.clone()),
        is_delivered: Set(notification.is_delivered),
        delivered_at: Set(opt_tz_from(notification.delivered_at)),
        created_at: Set(tz_from(notification.created_at)),
    }
}

/// Repository for `notifications`.
#[derive(Clone)]
pub struct PostgresNotificationRepository {
    db: DatabaseConnection,
}

impl PostgresNotificationRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl NotificationRepository for PostgresNotificationRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Notification>, RepositoryError> {
        Ok(notifications::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .map(notification_to_domain))
    }

    async fn find_by_recipient(
        &self,
        recipient_id: Uuid,
    ) -> Result<Vec<Notification>, RepositoryError> {
        let rows = notifications::Entity::find()
            .filter(notifications::Column::RecipientId.eq(recipient_id))
            .order_by_desc(notifications::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(notification_to_domain).collect())
    }

    async fn find_by_recipient_paged(
        &self,
        recipient_id: Uuid,
        unread_only: bool,
        offset: u64,
        limit: u64,
    ) -> Result<(Vec<Notification>, i64), RepositoryError> {
        let mut query = notifications::Entity::find()
            .filter(notifications::Column::RecipientId.eq(recipient_id));

        if unread_only {
            query = query.filter(notifications::Column::IsRead.eq(false));
        }

        let total = query.clone().count(&self.db).await.map_err(db_err)? as i64;

        let rows = query
            .order_by_desc(notifications::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(db_err)?;

        Ok((
            rows.into_iter().map(notification_to_domain).collect(),
            total,
        ))
    }

    async fn find_unread_by_recipient(
        &self,
        recipient_id: Uuid,
    ) -> Result<Vec<Notification>, RepositoryError> {
        let rows = notifications::Entity::find()
            .filter(notifications::Column::RecipientId.eq(recipient_id))
            .filter(notifications::Column::IsRead.eq(false))
            .order_by_desc(notifications::Column::CreatedAt)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(notification_to_domain).collect())
    }

    async fn find_recent_by_recipient(
        &self,
        recipient_id: Uuid,
        limit: i32,
    ) -> Result<Vec<Notification>, RepositoryError> {
        let rows = notifications::Entity::find()
            .filter(notifications::Column::RecipientId.eq(recipient_id))
            .order_by_desc(notifications::Column::CreatedAt)
            .limit(limit.max(0) as u64)
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(rows.into_iter().map(notification_to_domain).collect())
    }

    async fn count_unread(&self, recipient_id: Uuid) -> Result<i64, RepositoryError> {
        let count = notifications::Entity::find()
            .filter(notifications::Column::RecipientId.eq(recipient_id))
            .filter(notifications::Column::IsRead.eq(false))
            .count(&self.db)
            .await
            .map_err(db_err)?;
        Ok(count as i64)
    }

    async fn save(&self, notification: &Notification) -> Result<(), RepositoryError> {
        notifications::Entity::insert(notification_active(notification))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn save_in_tx(
        &self,
        tx: &DatabaseTransaction,
        notification: &Notification,
    ) -> Result<(), RepositoryError> {
        notifications::Entity::insert(notification_active(notification))
            .exec(tx)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn mark_as_read(&self, id: Uuid) -> Result<(), RepositoryError> {
        let existing = notifications::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;

        let mut active: notifications::ActiveModel = existing.into();
        active.is_read = Set(true);
        active.read_at = Set(Some(tz_from(Utc::now())));
        active.update(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn mark_all_as_read(&self, recipient_id: Uuid) -> Result<(), RepositoryError> {
        notifications::Entity::update_many()
            .col_expr(
                notifications::Column::IsRead,
                sea_orm::sea_query::Expr::value(true),
            )
            .col_expr(
                notifications::Column::ReadAt,
                sea_orm::sea_query::Expr::value(tz_from(Utc::now())),
            )
            .filter(notifications::Column::RecipientId.eq(recipient_id))
            .filter(notifications::Column::IsRead.eq(false))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn delete_old_read(&self, days_old: i32) -> Result<u64, RepositoryError> {
        let cutoff = Utc::now() - chrono::Duration::days(days_old.max(0) as i64);
        let result = notifications::Entity::delete_many()
            .filter(notifications::Column::IsRead.eq(true))
            .filter(notifications::Column::CreatedAt.lt(tz_from(cutoff)))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.rows_affected)
    }
}
