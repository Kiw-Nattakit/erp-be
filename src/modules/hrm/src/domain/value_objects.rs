//! Leave Status Value Object

use serde::{Deserialize, Serialize};

/// Status of a leave request
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaveStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

impl LeaveStatus {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "PENDING" => Some(Self::Pending),
            "APPROVED" => Some(Self::Approved),
            "REJECTED" => Some(Self::Rejected),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Convert to string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// Check if the request can be modified
    pub fn can_modify(&self) -> bool {
        matches!(self, Self::Pending)
    }

    /// Check if the request is final (no further action needed)
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Approved | Self::Rejected | Self::Cancelled)
    }

    /// Check if the request is pending approval
    pub fn is_pending(&self) -> bool {
        matches!(self, Self::Pending)
    }
}

impl Default for LeaveStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl std::fmt::Display for LeaveStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Approval status for each approval level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}

impl ApprovalStatus {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "PENDING" => Some(Self::Pending),
            "APPROVED" => Some(Self::Approved),
            "REJECTED" => Some(Self::Rejected),
            _ => None,
        }
    }

    /// Convert to string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
        }
    }

    /// Check if this is a final decision
    pub fn is_decided(&self) -> bool {
        matches!(self, Self::Approved | Self::Rejected)
    }
}

impl Default for ApprovalStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl std::fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Notification types for leave management
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationType {
    LeaveRequestSubmitted,
    LeaveApproved,
    LeaveRejected,
    LeaveCancelled,
    LeaveReminder,
    ApprovalRequired,
    ApprovalCompleted,
}

impl NotificationType {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "LEAVE_REQUEST_SUBMITTED" => Some(Self::LeaveRequestSubmitted),
            "LEAVE_APPROVED" => Some(Self::LeaveApproved),
            "LEAVE_REJECTED" => Some(Self::LeaveRejected),
            "LEAVE_CANCELLED" => Some(Self::LeaveCancelled),
            "LEAVE_REMINDER" => Some(Self::LeaveReminder),
            "APPROVAL_REQUIRED" => Some(Self::ApprovalRequired),
            "APPROVAL_COMPLETED" => Some(Self::ApprovalCompleted),
            _ => None,
        }
    }

    /// Convert to string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LeaveRequestSubmitted => "LEAVE_REQUEST_SUBMITTED",
            Self::LeaveApproved => "LEAVE_APPROVED",
            Self::LeaveRejected => "LEAVE_REJECTED",
            Self::LeaveCancelled => "LEAVE_CANCELLED",
            Self::LeaveReminder => "LEAVE_REMINDER",
            Self::ApprovalRequired => "APPROVAL_REQUIRED",
            Self::ApprovalCompleted => "APPROVAL_COMPLETED",
        }
    }
}

impl Default for NotificationType {
    fn default() -> Self {
        Self::LeaveRequestSubmitted
    }
}

impl std::fmt::Display for NotificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leave_status_from_str() {
        assert_eq!(LeaveStatus::from_str("PENDING"), Some(LeaveStatus::Pending));
        assert_eq!(
            LeaveStatus::from_str("approved"),
            Some(LeaveStatus::Approved)
        );
        assert_eq!(LeaveStatus::from_str("INVALID"), None);
    }

    #[test]
    fn test_leave_status_as_str() {
        assert_eq!(LeaveStatus::Pending.as_str(), "PENDING");
        assert_eq!(LeaveStatus::Approved.as_str(), "APPROVED");
    }

    #[test]
    fn test_leave_status_can_modify() {
        assert!(LeaveStatus::Pending.can_modify());
        assert!(!LeaveStatus::Approved.can_modify());
        assert!(!LeaveStatus::Rejected.can_modify());
    }

    #[test]
    fn test_approval_status_from_str() {
        assert_eq!(
            ApprovalStatus::from_str("PENDING"),
            Some(ApprovalStatus::Pending)
        );
        assert_eq!(
            ApprovalStatus::from_str("Approved"),
            Some(ApprovalStatus::Approved)
        );
        assert_eq!(
            ApprovalStatus::from_str("REJECTED"),
            Some(ApprovalStatus::Rejected)
        );
    }

    #[test]
    fn test_notification_type() {
        assert_eq!(
            NotificationType::from_str("LEAVE_APPROVED"),
            Some(NotificationType::LeaveApproved)
        );
        assert_eq!(NotificationType::LeaveApproved.as_str(), "LEAVE_APPROVED");
    }
}
