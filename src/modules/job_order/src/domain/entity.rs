//! Job Order Entity

use chrono::{DateTime, NaiveDate, Utc};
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

    /// แปลงจาก string ที่รับมาจาก API/DB (รับทั้ง snake_case และชื่อ enum)
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "pending" => Some(JobOrderStatus::Pending),
            "in_progress" | "inprogress" => Some(JobOrderStatus::InProgress),
            "completed" | "done" => Some(JobOrderStatus::Completed),
            "cancelled" | "canceled" => Some(JobOrderStatus::Cancelled),
            _ => None,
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

impl Priority {
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    pub fn from_i32(value: i32) -> Self {
        match value {
            0 => Priority::Low,
            1 => Priority::Normal,
            2 => Priority::High,
            _ => Priority::Critical,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOrder {
    pub id: Uuid,
    pub order_number: String,
    pub title: String,
    pub description: Option<String>,
    pub status: JobOrderStatus,
    pub priority: Priority,
    /// ผู้รับผิดชอบ (อ้าง employees)
    pub assignee_id: Option<Uuid>,
    /// กำหนดเสร็จ (ระดับวัน)
    pub due_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl JobOrder {
    pub fn new(
        order_number: String,
        title: String,
        priority: Priority,
    ) -> Result<Self, DomainError> {
        Self::with_description(order_number, title, None, priority)
    }

    pub fn with_description(
        order_number: String,
        title: String,
        description: Option<String>,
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
            description: description
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            status: JobOrderStatus::Pending,
            priority,
            assignee_id: None,
            due_date: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// แก้ไขรายละเอียดได้ตราบใดที่งานยังไม่จบ/ไม่ถูกยกเลิก
    pub fn update_details(
        &mut self,
        title: String,
        description: Option<String>,
        priority: Priority,
        assignee_id: Option<Uuid>,
        due_date: Option<NaiveDate>,
    ) -> Result<(), DomainError> {
        if matches!(
            self.status,
            JobOrderStatus::Completed | JobOrderStatus::Cancelled
        ) {
            return Err(DomainError::InvalidStatusTransition);
        }
        if title.trim().is_empty() {
            return Err(DomainError::InvalidTitle);
        }

        self.title = title.trim().to_string();
        self.description = description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        self.priority = priority;

        // กันกำหนดเสร็จย้อนหลัง (ตรวจเฉพาะตอนตั้ง/เปลี่ยนค่า)
        if let Some(due) = due_date {
            if due < Utc::now().date_naive() && self.due_date != Some(due) {
                return Err(DomainError::Validation(
                    "Due date cannot be in the past".to_string(),
                ));
            }
        }
        self.assignee_id = assignee_id;
        self.due_date = due_date;

        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn change_status(&mut self, new_status: JobOrderStatus) -> Result<(), DomainError> {
        // Validate transition
        let valid = matches!(
            (self.status, new_status),
            (JobOrderStatus::Pending, JobOrderStatus::InProgress)
                | (JobOrderStatus::Pending, JobOrderStatus::Cancelled)
                | (JobOrderStatus::InProgress, JobOrderStatus::Completed)
                | (JobOrderStatus::InProgress, JobOrderStatus::Cancelled)
        );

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
