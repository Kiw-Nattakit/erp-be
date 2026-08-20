//! Leave Approval Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::ApprovalStatus;
use super::DomainError;

/// Leave approval record for each level in the approval chain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveApproval {
    pub id: Uuid,
    pub leave_request_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub status: ApprovalStatus,
    pub decision_at: Option<DateTime<Utc>>,
    pub comments: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LeaveApproval {
    /// Create a new leave approval record
    pub fn new(
        leave_request_id: Uuid,
        level: i32,
        approver_id: Uuid,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            leave_request_id,
            level,
            approver_id,
            status: ApprovalStatus::Pending,
            decision_at: None,
            comments: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Restore a leave approval from database
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        leave_request_id: Uuid,
        level: i32,
        approver_id: Uuid,
        status: ApprovalStatus,
        decision_at: Option<DateTime<Utc>>,
        comments: Option<String>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            leave_request_id,
            level,
            approver_id,
            status,
            decision_at,
            comments,
            created_at,
            updated_at,
        }
    }

    /// Check if this is the current pending approval
    pub fn is_pending(&self) -> bool {
        self.status == ApprovalStatus::Pending
    }

    /// Check if this approval has been decided
    pub fn is_decided(&self) -> bool {
        self.status.is_decided()
    }

    /// Approve this level
    pub fn approve(&mut self, comments: Option<String>) -> Result<(), DomainError> {
        if !self.is_pending() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot approve already decided approval (current status: {})",
                self.status
            )));
        }

        self.status = ApprovalStatus::Approved;
        self.decision_at = Some(Utc::now());
        self.comments = comments;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Reject this approval
    pub fn reject(&mut self, comments: Option<String>) -> Result<(), DomainError> {
        if !self.is_pending() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot reject already decided approval (current status: {})",
                self.status
            )));
        }

        self.status = ApprovalStatus::Rejected;
        self.decision_at = Some(Utc::now());
        self.comments = comments;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Get level as ordinal string (1st, 2nd, 3rd, etc.)
    pub fn level_ordinal(&self) -> String {
        match self.level {
            1 => "1st".to_string(),
            2 => "2nd".to_string(),
            3 => "3rd".to_string(),
            n => format!("{}th", n),
        }
    }
}

/// Approval chain configuration for an employee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalChain {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub level: i32,
    pub approver_id: Uuid,
    pub is_active: bool,
    pub effective_from: Option<chrono::NaiveDate>,
    pub effective_to: Option<chrono::NaiveDate>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ApprovalChain {
    /// Create a new approval chain entry
    pub fn new(
        employee_id: Uuid,
        leave_type_id: Uuid,
        level: i32,
        approver_id: Uuid,
        effective_from: Option<chrono::NaiveDate>,
        effective_to: Option<chrono::NaiveDate>,
        reason: Option<String>,
    ) -> Result<Self, DomainError> {
        // Validate level
        if level < 1 {
            return Err(DomainError::Validation(
                "Approval level must be at least 1".to_string(),
            ));
        }

        // Validate effective dates
        if let (Some(from), Some(to)) = (effective_from, effective_to) {
            if to < from {
                return Err(DomainError::Validation(
                    "Effective to date cannot be before effective from date".to_string(),
                ));
            }
        }

        // Prevent self-approval
        if employee_id == approver_id {
            return Err(DomainError::Validation(
                "Cannot set employee as their own approver".to_string(),
            ));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            employee_id,
            leave_type_id,
            level,
            approver_id,
            is_active: true,
            effective_from,
            effective_to,
            reason,
            created_at: now,
            updated_at: now,
        })
    }

    /// Restore from database
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        employee_id: Uuid,
        leave_type_id: Uuid,
        level: i32,
        approver_id: Uuid,
        is_active: bool,
        effective_from: Option<chrono::NaiveDate>,
        effective_to: Option<chrono::NaiveDate>,
        reason: Option<String>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            employee_id,
            leave_type_id,
            level,
            approver_id,
            is_active,
            effective_from,
            effective_to,
            reason,
            created_at,
            updated_at,
        }
    }

    /// Check if the chain is effective on a given date
    pub fn is_effective(&self, date: chrono::NaiveDate) -> bool {
        if !self.is_active {
            return false;
        }

        // Check effective_from
        if let Some(from) = self.effective_from {
            if date < from {
                return false;
            }
        }

        // Check effective_to
        if let Some(to) = self.effective_to {
            if date > to {
                return false;
            }
        }

        true
    }

    /// Check if effective today
    pub fn is_effective_today(&self) -> bool {
        let today = chrono::Utc::now().date_naive();
        self.is_effective(today)
    }

    /// Deactivate the approval chain
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    /// Activate the approval chain
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    /// Update effective dates
    pub fn update_dates(
        &mut self,
        effective_from: Option<chrono::NaiveDate>,
        effective_to: Option<chrono::NaiveDate>,
    ) -> Result<(), DomainError> {
        if let (Some(from), Some(to)) = (effective_from, effective_to) {
            if to < from {
                return Err(DomainError::Validation(
                    "Effective to date cannot be before effective from date".to_string(),
                ));
            }
        }

        self.effective_from = effective_from;
        self.effective_to = effective_to;
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_approval() {
        let approval = LeaveApproval::new(
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
        );

        assert_eq!(approval.level, 1);
        assert_eq!(approval.status, ApprovalStatus::Pending);
    }

    #[test]
    fn test_approve_approval() {
        let mut approval = LeaveApproval::new(
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
        );

        approval.approve(Some("Approved".to_string())).unwrap();
        assert_eq!(approval.status, ApprovalStatus::Approved);
        assert!(approval.decision_at.is_some());
    }

    #[test]
    fn test_reject_approval() {
        let mut approval = LeaveApproval::new(
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
        );

        approval.reject(Some("Not enough information".to_string())).unwrap();
        assert_eq!(approval.status, ApprovalStatus::Rejected);
    }

    #[test]
    fn test_cannot_reapprove() {
        let mut approval = LeaveApproval::new(
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
        );

        approval.approve(None).unwrap();
        let result = approval.approve(None);
        assert!(result.is_err());
    }

    #[test]
    fn test_approval_chain_effective_today() {
        let chain = ApprovalChain::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
            None,
            None,
            None,
        )
        .unwrap();

        assert!(chain.is_active);
        assert!(chain.is_effective_today());
    }

    #[test]
    fn test_approval_chain_with_date_range() {
        let today = chrono::Utc::now().date_naive();
        let next_week = today + chrono::Duration::days(7);
        let next_month = today + chrono::Duration::days(30);

        let chain = ApprovalChain::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            1,
            Uuid::new_v4(),
            Some(next_week),
            Some(next_month),
            Some("Manager on leave".to_string()),
        )
        .unwrap();

        assert!(!chain.is_effective(today)); // Before effective date
        assert!(chain.is_effective(next_week)); // On effective date
    }

    #[test]
    fn test_self_approval_prevention() {
        let employee_id = Uuid::new_v4();
        let result = ApprovalChain::new(
            employee_id,
            Uuid::new_v4(),
            1,
            employee_id, // Same as employee_id
            None,
            None,
            None,
        );

        assert!(result.is_err());
    }
}
