//! Leave Type Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Leave type representing different categories of leave
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveType {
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LeaveType {
    /// Create a new leave type
    pub fn new(
        code: String,
        name: String,
        description: Option<String>,
        default_days: i32,
        is_paid: bool,
        requires_approval: bool,
        min_days_notice: i32,
        max_consecutive_days: Option<i32>,
        carry_forward: bool,
        max_carry_forward_days: Option<i32>,
        approval_levels: i32,
    ) -> Result<Self, super::DomainError> {
        // Validate code
        if code.is_empty() || code.len() > 50 {
            return Err(super::DomainError::Validation(
                "Leave type code must be between 1 and 50 characters".to_string(),
            ));
        }

        // Validate name
        if name.trim().is_empty() {
            return Err(super::DomainError::Validation(
                "Leave type name cannot be empty".to_string(),
            ));
        }

        // Validate default days
        if default_days < 0 {
            return Err(super::DomainError::Validation(
                "Default days cannot be negative".to_string(),
            ));
        }

        // Validate approval levels
        if approval_levels < 0 {
            return Err(super::DomainError::Validation(
                "Approval levels cannot be negative".to_string(),
            ));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            code: code.to_uppercase(),
            name: name.trim().to_string(),
            description: description
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty()),
            default_days,
            is_paid,
            is_active: true,
            requires_approval,
            min_days_notice,
            max_consecutive_days,
            carry_forward,
            max_carry_forward_days,
            approval_levels,
            created_at: now,
            updated_at: now,
        })
    }

    /// Restore a leave type from database
    pub fn restore(
        id: Uuid,
        code: String,
        name: String,
        description: Option<String>,
        default_days: i32,
        is_paid: bool,
        is_active: bool,
        requires_approval: bool,
        min_days_notice: i32,
        max_consecutive_days: Option<i32>,
        carry_forward: bool,
        max_carry_forward_days: Option<i32>,
        approval_levels: i32,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            code,
            name,
            description,
            default_days,
            is_paid,
            is_active,
            requires_approval,
            min_days_notice,
            max_consecutive_days,
            carry_forward,
            max_carry_forward_days,
            approval_levels,
            created_at,
            updated_at,
        }
    }

    /// Deactivate the leave type
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    /// Activate the leave type
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    /// Check if leave requires approval
    pub fn requires_approval_for(&self) -> bool {
        self.requires_approval && self.approval_levels > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_leave_type() {
        let leave_type = LeaveType::new(
            "SICK".to_string(),
            "ลาป่วย".to_string(),
            Some("การลาป่วย".to_string()),
            30,
            true,
            true,
            1,
            None,
            false,
            None,
            1,
        )
        .unwrap();

        assert_eq!(leave_type.code, "SICK");
        assert_eq!(leave_type.name, "ลาป่วย");
        assert_eq!(leave_type.default_days, 30);
        assert!(leave_type.is_active);
    }

    #[test]
    fn test_create_leave_type_empty_name() {
        let result = LeaveType::new(
            "SICK".to_string(),
            "".to_string(),
            None,
            30,
            true,
            true,
            1,
            None,
            false,
            None,
            1,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_deactivate_leave_type() {
        let mut leave_type = LeaveType::new(
            "SICK".to_string(),
            "ลาป่วย".to_string(),
            None,
            30,
            true,
            true,
            1,
            None,
            false,
            None,
            1,
        )
        .unwrap();

        assert!(leave_type.is_active);
        leave_type.deactivate();
        assert!(!leave_type.is_active);
    }
}
