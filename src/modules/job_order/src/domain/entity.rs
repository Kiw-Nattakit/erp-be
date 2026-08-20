//! Job Order Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobOrderStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

impl JobOrderStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobOrderStatus::Pending => "pending",
            JobOrderStatus::InProgress => "in_progress",
            JobOrderStatus::Completed => "completed",
            JobOrderStatus::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOrder {
    pub id: Uuid,
    pub order_number: String,
    pub title: String,
    pub description: Option<String>,
    pub status: JobOrderStatus,
    pub priority: Priority,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl JobOrder {
    pub fn new(
        order_number: String,
        title: String,
        priority: Priority,
    ) -> Result<Self, DomainError> {
        if title.trim().is_empty() {
            return Err(DomainError::InvalidTitle);
        }
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            order_number,
            title: title.trim().to_string(),
            description: None,
            status: JobOrderStatus::Pending,
            priority,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn change_status(&mut self, new_status: JobOrderStatus) -> Result<(), DomainError> {
        // Validate transition
        let valid = match (self.status, new_status) {
            (JobOrderStatus::Pending, JobOrderStatus::InProgress) => true,
            (JobOrderStatus::Pending, JobOrderStatus::Cancelled) => true,
            (JobOrderStatus::InProgress, JobOrderStatus::Completed) => true,
            (JobOrderStatus::InProgress, JobOrderStatus::Cancelled) => true,
            _ => false,
        };
        
        if !valid {
            return Err(DomainError::InvalidStatusTransition);
        }
        
        self.status = new_status;
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_order() -> JobOrder {
        JobOrder::new("JO-001".to_string(), "Fix bug".to_string(), Priority::High).unwrap()
    }

    #[test]
    fn test_create_order() {
        let order = create_test_order();
        assert_eq!(order.title, "Fix bug");
        assert_eq!(order.status, JobOrderStatus::Pending);
    }

    #[test]
    fn test_change_status() {
        let mut order = create_test_order();
        order.change_status(JobOrderStatus::InProgress).unwrap();
        assert_eq!(order.status, JobOrderStatus::InProgress);
    }

    #[test]
    fn test_invalid_transition() {
        let mut order = create_test_order();
        let result = order.change_status(JobOrderStatus::Completed);
        assert!(result.is_err());
    }
}
