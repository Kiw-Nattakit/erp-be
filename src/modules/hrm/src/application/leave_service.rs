//! Leave management application service.
//!
//! Owns the use cases behind the `/api/modules/hrm/*` endpoints that are not
//! part of the approval workflow (which lives in [`super::approval_service`]).

use std::sync::Arc;

use chrono::{Datelike, Utc};
use common::pagination::{Page, PageQuery};
use sea_orm::DatabaseConnection;
use uuid::Uuid;

use crate::domain::repository::{
    ApprovalChainRepository, EmployeeRepository, LeaveApprovalRepository, LeaveBalanceRepository,
    LeaveRequestRepository, LeaveTypeRepository, NotificationRepository,
};
use crate::domain::value_objects::NotificationType;
use crate::domain::{
    ApprovalChain, DomainError, LeaveApproval, LeaveBalance, LeaveRequest, LeaveType, Notification,
};

use super::dto::{
    ApprovalChainResponse, ApprovalWithDetailsResponse, CreateLeaveRequestDto, CreateLeaveTypeDto,
    LeaveBalanceResponse, LeaveRequestResponse, LeaveTypeResponse, NotificationResponse,
    UpdateLeaveRequestDto, UpdateLeaveTypeDto,
};

pub struct LeaveService {
    leave_type_repo: Arc<dyn LeaveTypeRepository>,
    balance_repo: Arc<dyn LeaveBalanceRepository>,
    request_repo: Arc<dyn LeaveRequestRepository>,
    approval_repo: Arc<dyn LeaveApprovalRepository>,
    chain_repo: Arc<dyn ApprovalChainRepository>,
    notification_repo: Arc<dyn NotificationRepository>,
    employee_repo: Arc<dyn EmployeeRepository>,
}

impl LeaveService {
    pub fn new(
        _db: DatabaseConnection,
        leave_type_repo: Arc<dyn LeaveTypeRepository>,
        balance_repo: Arc<dyn LeaveBalanceRepository>,
        request_repo: Arc<dyn LeaveRequestRepository>,
        approval_repo: Arc<dyn LeaveApprovalRepository>,
        chain_repo: Arc<dyn ApprovalChainRepository>,
        notification_repo: Arc<dyn NotificationRepository>,
        employee_repo: Arc<dyn EmployeeRepository>,
    ) -> Self {
        Self {
            leave_type_repo,
            balance_repo,
            request_repo,
            approval_repo,
            chain_repo,
            notification_repo,
            employee_repo,
        }
    }

    fn repo_err(error: crate::domain::RepositoryError) -> DomainError {
        DomainError::Repository(error.to_string())
    }

    async fn employee_name(&self, employee_id: Uuid) -> String {
        match self.employee_repo.find_by_id(employee_id).await {
            Ok(Some(employee)) => employee.full_name(),
            _ => employee_id.to_string(),
        }
    }

    async fn leave_type_name(&self, leave_type_id: Uuid) -> String {
        match self.leave_type_repo.find_by_id(leave_type_id).await {
            Ok(Some(leave_type)) => leave_type.name,
            _ => leave_type_id.to_string(),
        }
    }

    // ------------------------------------------------------------------
    // Leave types
    // ------------------------------------------------------------------

    pub async fn list_leave_types(
        &self,
        active_only: bool,
    ) -> Result<Vec<LeaveTypeResponse>, DomainError> {
        let rows = if active_only {
            self.leave_type_repo.find_active().await
        } else {
            self.leave_type_repo.find_all().await
        }
        .map_err(Self::repo_err)?;

        Ok(rows.iter().map(LeaveTypeResponse::from).collect())
    }

    pub async fn get_leave_type(&self, id: Uuid) -> Result<LeaveTypeResponse, DomainError> {
        let leave_type = self
            .leave_type_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveTypeNotFound(id.to_string()))?;

        Ok(LeaveTypeResponse::from(&leave_type))
    }

    pub async fn create_leave_type(
        &self,
        dto: CreateLeaveTypeDto,
    ) -> Result<LeaveTypeResponse, DomainError> {
        if let Some(existing) = self
            .leave_type_repo
            .find_by_code(&dto.code)
            .await
            .map_err(Self::repo_err)?
        {
            return Err(DomainError::Validation(format!(
                "Leave type code '{}' already exists (id {})",
                dto.code, existing.id
            )));
        }

        let leave_type = LeaveType::new(
            dto.code,
            dto.name,
            dto.description,
            dto.default_days,
            dto.is_paid,
            dto.requires_approval,
            dto.min_days_notice,
            dto.max_consecutive_days,
            dto.carry_forward,
            dto.max_carry_forward_days,
            dto.approval_levels,
        )?;

        self.leave_type_repo
            .save(&leave_type)
            .await
            .map_err(Self::repo_err)?;

        Ok(LeaveTypeResponse::from(&leave_type))
    }

    pub async fn update_leave_type(
        &self,
        id: Uuid,
        dto: UpdateLeaveTypeDto,
    ) -> Result<LeaveTypeResponse, DomainError> {
        let mut leave_type = self
            .leave_type_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveTypeNotFound(id.to_string()))?;

        if let Some(name) = dto.name {
            if name.trim().is_empty() {
                return Err(DomainError::Validation(
                    "Leave type name cannot be empty".to_string(),
                ));
            }
            leave_type.name = name;
        }
        if let Some(description) = dto.description {
            leave_type.description = Some(description);
        }
        if let Some(default_days) = dto.default_days {
            if default_days < 0 {
                return Err(DomainError::Validation(
                    "Default days cannot be negative".to_string(),
                ));
            }
            leave_type.default_days = default_days;
        }
        if let Some(is_paid) = dto.is_paid {
            leave_type.is_paid = is_paid;
        }
        if let Some(is_active) = dto.is_active {
            leave_type.is_active = is_active;
        }
        if let Some(requires_approval) = dto.requires_approval {
            leave_type.requires_approval = requires_approval;
        }
        if let Some(min_days_notice) = dto.min_days_notice {
            leave_type.min_days_notice = min_days_notice;
        }
        if dto.max_consecutive_days.is_some() {
            leave_type.max_consecutive_days = dto.max_consecutive_days;
        }
        if let Some(carry_forward) = dto.carry_forward {
            leave_type.carry_forward = carry_forward;
        }
        if dto.max_carry_forward_days.is_some() {
            leave_type.max_carry_forward_days = dto.max_carry_forward_days;
        }
        if let Some(approval_levels) = dto.approval_levels {
            if approval_levels < 1 {
                return Err(DomainError::Validation(
                    "Approval levels must be at least 1".to_string(),
                ));
            }
            leave_type.approval_levels = approval_levels;
        }
        leave_type.updated_at = Utc::now();

        self.leave_type_repo
            .update(&leave_type)
            .await
            .map_err(Self::repo_err)?;

        Ok(LeaveTypeResponse::from(&leave_type))
    }

    pub async fn delete_leave_type(&self, id: Uuid) -> Result<(), DomainError> {
        // Soft delete: deactivate instead of removing history.
        let mut leave_type = self
            .leave_type_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveTypeNotFound(id.to_string()))?;

        leave_type.deactivate();
        self.leave_type_repo
            .update(&leave_type)
            .await
            .map_err(Self::repo_err)?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Leave balances
    // ------------------------------------------------------------------

    pub async fn list_balances(
        &self,
        employee_id: Uuid,
        year: Option<i32>,
    ) -> Result<Vec<LeaveBalanceResponse>, DomainError> {
        let year = year.unwrap_or_else(|| Utc::now().year());
        let balances = self
            .balance_repo
            .find_by_employee_year(employee_id, year)
            .await
            .map_err(Self::repo_err)?;

        let mut response = Vec::with_capacity(balances.len());
        for balance in &balances {
            if let Some(leave_type) = self
                .leave_type_repo
                .find_by_id(balance.leave_type_id)
                .await
                .map_err(Self::repo_err)?
            {
                response.push(LeaveBalanceResponse::from_balance(balance, &leave_type));
            }
        }
        Ok(response)
    }

    /// Create the balance row for (employee, leave type, year) if missing,
    /// using the leave type's `default_days` as entitlement.
    async fn ensure_balance(
        &self,
        employee_id: Uuid,
        leave_type: &LeaveType,
        year: i32,
    ) -> Result<LeaveBalance, DomainError> {
        if let Some(balance) = self
            .balance_repo
            .find_by_employee_leave_type_year(employee_id, leave_type.id, year)
            .await
            .map_err(Self::repo_err)?
        {
            return Ok(balance);
        }

        let balance = LeaveBalance::new(
            employee_id,
            leave_type.id,
            year,
            rust_decimal::Decimal::from(leave_type.default_days),
            None,
        );

        self.balance_repo
            .save(&balance)
            .await
            .map_err(Self::repo_err)?;

        Ok(balance)
    }

    // ------------------------------------------------------------------
    // Leave requests
    // ------------------------------------------------------------------

    async fn to_response(&self, request: &LeaveRequest) -> LeaveRequestResponse {
        let employee_name = self.employee_name(request.employee_id).await;
        let leave_type_name = self.leave_type_name(request.leave_type_id).await;
        LeaveRequestResponse::from_request(request, &employee_name, &leave_type_name)
    }

    pub async fn list_requests(
        &self,
        employee_id: Uuid,
        status: Option<&str>,
        page: PageQuery,
    ) -> Result<Page<LeaveRequestResponse>, DomainError> {
        let status = match status {
            Some(raw) => Some(
                crate::domain::value_objects::LeaveStatus::from_str(raw)
                    .ok_or_else(|| DomainError::Validation(format!("Unknown status: {raw}")))?,
            ),
            None => None,
        };

        let pagination = page.pagination();
        let (rows, total) = self
            .request_repo
            .find_by_employee_paged(employee_id, status, pagination.offset(), pagination.limit())
            .await
            .map_err(Self::repo_err)?;

        let mut response = Vec::with_capacity(rows.len());
        for request in &rows {
            response.push(self.to_response(request).await);
        }

        Ok(Page::new(response, total, pagination))
    }

    pub async fn get_request(&self, id: Uuid) -> Result<LeaveRequestResponse, DomainError> {
        let request = self
            .request_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveRequestNotFound(id.to_string()))?;

        let response = self.to_response(&request).await;
        Ok(response)
    }

    pub async fn create_request(
        &self,
        employee_id: Uuid,
        dto: CreateLeaveRequestDto,
    ) -> Result<LeaveRequestResponse, DomainError> {
        let leave_type = self
            .leave_type_repo
            .find_by_id(dto.leave_type_id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveTypeNotFound(dto.leave_type_id.to_string()))?;

        if !leave_type.is_active {
            return Err(DomainError::InvalidAction(format!(
                "Leave type '{}' is inactive",
                leave_type.name
            )));
        }

        // Minimum notice period
        if leave_type.min_days_notice > 0 {
            let notice = (dto.start_date - Utc::now().date_naive()).num_days();
            if notice < leave_type.min_days_notice as i64 {
                return Err(DomainError::MinimumNoticeNotMet {
                    required: leave_type.min_days_notice,
                });
            }
        }

        // Max consecutive days
        if let Some(max) = leave_type.max_consecutive_days {
            let requested = dto.total_days;
            if requested > rust_decimal::Decimal::from(max) {
                return Err(DomainError::ExceedsMaxConsecutiveDays { max });
            }
        }

        let request = LeaveRequest::new(
            employee_id,
            dto.leave_type_id,
            dto.start_date,
            dto.end_date,
            dto.total_days,
            dto.reason,
            dto.contact_phone,
            dto.contact_email,
            dto.assigned_person_id,
        )?;

        // No overlapping pending/approved leave
        let overlapping = self
            .request_repo
            .find_overlapping(employee_id, request.start_date, request.end_date, None)
            .await
            .map_err(Self::repo_err)?;
        if !overlapping.is_empty() {
            return Err(DomainError::OverlappingLeave);
        }

        // Resolve approvers before writing anything, so a misconfigured chain
        // cannot leave a pending request with nobody able to approve it.
        let chain = self
            .chain_repo
            .find_active_for_employee(employee_id, dto.leave_type_id)
            .await
            .map_err(Self::repo_err)?;

        let approvers: Vec<(i32, Uuid)> = if !chain.is_empty() {
            chain
                .iter()
                .filter(|entry| entry.approver_id != employee_id)
                .map(|entry| (entry.level, entry.approver_id))
                .collect()
        } else if let Some(assigned) = request.assigned_person_id {
            // Fallback: single level approval assigned explicitly on the request.
            vec![(1, assigned)]
        } else {
            Vec::new()
        };

        if approvers.is_empty() {
            return Err(DomainError::Validation(
                "No approval chain configured for this employee/leave type. \
                 Set up an approval chain or provide assigned_person_id."
                    .to_string(),
            ));
        }

        // Reserve the days in the balance
        let year = request.start_date.year();
        let mut balance = self.ensure_balance(employee_id, &leave_type, year).await?;
        balance
            .add_pending(request.total_days)
            .map_err(|error| DomainError::Validation(error.to_string()))?;
        self.balance_repo
            .update(&balance)
            .await
            .map_err(Self::repo_err)?;

        self.request_repo
            .save(&request)
            .await
            .map_err(Self::repo_err)?;

        for (level, approver_id) in &approvers {
            let approval = LeaveApproval::new(request.id, *level, *approver_id);
            self.approval_repo
                .save(&approval)
                .await
                .map_err(Self::repo_err)?;
        }

        // Notify the first approver
        if let Some((_, first_approver)) = approvers.first() {
            let employee_name = self.employee_name(employee_id).await;
            let notification = Notification::approval_required(
                *first_approver,
                request.id,
                employee_id,
                &employee_name,
                &leave_type.name,
                &request.start_date.to_string(),
                &request.end_date.to_string(),
            );
            self.notification_repo
                .save(&notification)
                .await
                .map_err(Self::repo_err)?;
        }

        Ok(self.to_response(&request).await)
    }

    pub async fn update_request(
        &self,
        employee_id: Uuid,
        id: Uuid,
        dto: UpdateLeaveRequestDto,
    ) -> Result<LeaveRequestResponse, DomainError> {
        let mut request = self
            .request_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveRequestNotFound(id.to_string()))?;

        if request.employee_id != employee_id {
            return Err(DomainError::NotAuthorized);
        }
        if !request.is_pending() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot update request with status: {}",
                request.status
            )));
        }

        let previous_days = request.total_days;
        request.update(
            dto.start_date.unwrap_or(request.start_date),
            dto.end_date.unwrap_or(request.end_date),
            dto.total_days.unwrap_or(request.total_days),
            dto.reason.or_else(|| request.reason.clone()),
            dto.contact_phone.or_else(|| request.contact_phone.clone()),
            dto.contact_email.or_else(|| request.contact_email.clone()),
            dto.assigned_person_id.or(request.assigned_person_id),
        )?;

        let overlapping = self
            .request_repo
            .find_overlapping(
                request.employee_id,
                request.start_date,
                request.end_date,
                Some(request.id),
            )
            .await
            .map_err(Self::repo_err)?;
        if !overlapping.is_empty() {
            return Err(DomainError::OverlappingLeave);
        }

        let year = request.start_date.year();
        if let Some(mut balance) = self
            .balance_repo
            .find_by_employee_leave_type_year(request.employee_id, request.leave_type_id, year)
            .await
            .map_err(Self::repo_err)?
        {
            balance.release_pending(previous_days);
            balance
                .add_pending(request.total_days)
                .map_err(|error| DomainError::Validation(error.to_string()))?;
            self.balance_repo
                .update(&balance)
                .await
                .map_err(Self::repo_err)?;
        }

        request.version += 1;
        self.request_repo
            .update(&request)
            .await
            .map_err(Self::repo_err)?;

        Ok(self.to_response(&request).await)
    }

    pub async fn cancel_request(
        &self,
        employee_id: Uuid,
        id: Uuid,
    ) -> Result<LeaveRequestResponse, DomainError> {
        let mut request = self
            .request_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::LeaveRequestNotFound(id.to_string()))?;

        if request.employee_id != employee_id {
            return Err(DomainError::NotAuthorized);
        }

        request.cancel()?;

        let year = request.start_date.year();
        if let Some(mut balance) = self
            .balance_repo
            .find_by_employee_leave_type_year(request.employee_id, request.leave_type_id, year)
            .await
            .map_err(Self::repo_err)?
        {
            balance.cancel_pending(request.total_days);
            self.balance_repo
                .update(&balance)
                .await
                .map_err(Self::repo_err)?;
        }

        self.request_repo
            .update(&request)
            .await
            .map_err(Self::repo_err)?;

        Ok(self.to_response(&request).await)
    }

    // ------------------------------------------------------------------
    // Approval history / chain
    // ------------------------------------------------------------------

    pub async fn approval_history(
        &self,
        approver_id: Uuid,
    ) -> Result<Vec<ApprovalWithDetailsResponse>, DomainError> {
        let approvals = self
            .approval_repo
            .find_history_by_approver(approver_id)
            .await
            .map_err(Self::repo_err)?;

        let mut response = Vec::with_capacity(approvals.len());
        for approval in approvals {
            if let Some(request) = self
                .request_repo
                .find_by_id(approval.leave_request_id)
                .await
                .map_err(Self::repo_err)?
            {
                response.push(self.approval_details(&approval, &request).await);
            }
        }
        Ok(response)
    }

    pub async fn approval_details(
        &self,
        approval: &LeaveApproval,
        request: &LeaveRequest,
    ) -> ApprovalWithDetailsResponse {
        ApprovalWithDetailsResponse {
            approval_id: approval.id,
            request_id: request.id,
            level: approval.level,
            status: approval.status.as_str().to_string(),
            approver_id: approval.approver_id,
            approver_name: self.employee_name(approval.approver_id).await,
            employee_id: request.employee_id,
            employee_name: self.employee_name(request.employee_id).await,
            leave_type_name: self.leave_type_name(request.leave_type_id).await,
            start_date: request.start_date.to_string(),
            end_date: request.end_date.to_string(),
            total_days: request.total_days.to_string(),
            reason: request.reason.clone(),
            submitted_at: request.submitted_at.to_rfc3339(),
            decision_at: approval.decision_at.map(|value| value.to_rfc3339()),
            comments: approval.comments.clone(),
        }
    }

    pub async fn list_approval_chains(
        &self,
        employee_id: Uuid,
    ) -> Result<Vec<ApprovalChainResponse>, DomainError> {
        let chains = self
            .chain_repo
            .find_by_employee(employee_id)
            .await
            .map_err(Self::repo_err)?;

        let mut response = Vec::with_capacity(chains.len());
        for chain in &chains {
            let mut dto = ApprovalChainResponse::from(chain);
            dto.approver_name = self.employee_name(chain.approver_id).await;
            response.push(dto);
        }
        Ok(response)
    }

    pub async fn create_approval_chain(
        &self,
        dto: super::dto::CreateApprovalChainDto,
    ) -> Result<ApprovalChainResponse, DomainError> {
        let chain = ApprovalChain::new(
            dto.employee_id,
            dto.leave_type_id,
            dto.level,
            dto.approver_id,
            dto.effective_from,
            dto.effective_to,
            dto.reason,
        )?;

        self.chain_repo.save(&chain).await.map_err(Self::repo_err)?;

        let mut response = ApprovalChainResponse::from(&chain);
        response.approver_name = self.employee_name(chain.approver_id).await;
        Ok(response)
    }

    // ------------------------------------------------------------------
    // Notifications
    // ------------------------------------------------------------------

    pub async fn list_notifications(
        &self,
        recipient_id: Uuid,
        unread_only: bool,
        page: PageQuery,
    ) -> Result<Page<NotificationResponse>, DomainError> {
        let pagination = page.pagination();
        let (rows, total) = self
            .notification_repo
            .find_by_recipient_paged(
                recipient_id,
                unread_only,
                pagination.offset(),
                pagination.limit(),
            )
            .await
            .map_err(Self::repo_err)?;

        Ok(Page::new(
            rows.iter().map(NotificationResponse::from).collect(),
            total,
            pagination,
        ))
    }

    pub async fn unread_count(&self, recipient_id: Uuid) -> Result<i64, DomainError> {
        self.notification_repo
            .count_unread(recipient_id)
            .await
            .map_err(Self::repo_err)
    }

    pub async fn mark_notification_read(
        &self,
        recipient_id: Uuid,
        id: Uuid,
    ) -> Result<NotificationResponse, DomainError> {
        let notification = self
            .notification_repo
            .find_by_id(id)
            .await
            .map_err(Self::repo_err)?
            .ok_or_else(|| DomainError::NotFound(format!("Notification {id}")))?;

        if notification.recipient_id != recipient_id {
            return Err(DomainError::NotAuthorized);
        }

        self.notification_repo
            .mark_as_read(id)
            .await
            .map_err(Self::repo_err)?;

        let mut updated = notification;
        updated.mark_as_read();
        Ok(NotificationResponse::from(&updated))
    }

    pub async fn mark_all_notifications_read(&self, recipient_id: Uuid) -> Result<(), DomainError> {
        self.notification_repo
            .mark_all_as_read(recipient_id)
            .await
            .map_err(Self::repo_err)
    }

    /// Used by the leave-request confirmation flow.
    pub async fn notify(
        &self,
        recipient_id: Uuid,
        notification_type: NotificationType,
        title: &str,
        message: &str,
        reference_id: Option<Uuid>,
    ) -> Result<(), DomainError> {
        let notification = Notification::new(
            recipient_id,
            notification_type,
            title.to_string(),
            message.to_string(),
            None,
            Some("LEAVE_REQUEST".to_string()),
            reference_id,
        )?;
        self.notification_repo
            .save(&notification)
            .await
            .map_err(Self::repo_err)
    }
}
