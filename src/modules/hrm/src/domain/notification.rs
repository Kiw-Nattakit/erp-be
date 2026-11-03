//! Notification Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::NotificationType;
use super::DomainError;

/// System notification for users
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub recipient_id: Uuid,
    pub sender_id: Option<Uuid>,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub delivery_method: String,
    pub is_delivered: bool,
    pub delivered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl Notification {
    /// Create a new notification
    pub fn new(
        recipient_id: Uuid,
        notification_type: NotificationType,
        title: String,
        message: String,
        sender_id: Option<Uuid>,
        reference_type: Option<String>,
        reference_id: Option<Uuid>,
    ) -> Result<Self, DomainError> {
        // Validate title
        if title.trim().is_empty() {
            return Err(DomainError::Validation(
                "Notification title cannot be empty".to_string(),
            ));
        }

        // Validate message
        if message.trim().is_empty() {
            return Err(DomainError::Validation(
                "Notification message cannot be empty".to_string(),
            ));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            recipient_id,
            sender_id,
            notification_type,
            title: title.trim().to_string(),
            message: message.trim().to_string(),
            reference_type,
            reference_id,
            is_read: false,
            read_at: None,
            delivery_method: "SYSTEM".to_string(),
            is_delivered: true,
            delivered_at: Some(now),
            created_at: now,
        })
    }

    /// Create a leave request submitted notification
    pub fn leave_request_submitted(
        recipient_id: Uuid,
        request_id: Uuid,
        leave_type_name: &str,
        start_date: &str,
        end_date: &str,
        total_days: &str,
    ) -> Self {
        Self::new(
            recipient_id,
            NotificationType::LeaveRequestSubmitted,
            "คำขอลาใหม่".to_string(),
            format!(
                "คุณได้รับคำขอลา{} ตั้งแต่วันที่ {} ถึง {} ({} วัน) กรุณาดำเนินการอนุมัติ",
                leave_type_name, start_date, end_date, total_days
            ),
            None,
            Some("LEAVE_REQUEST".to_string()),
            Some(request_id),
        )
        .unwrap()
    }

    /// Create a leave approved notification
    pub fn leave_approved(
        recipient_id: Uuid,
        request_id: Uuid,
        approver_id: Uuid,
        leave_type_name: &str,
        start_date: &str,
        end_date: &str,
    ) -> Self {
        Self::new(
            recipient_id,
            NotificationType::LeaveApproved,
            "คำขอลาได้รับการอนุมัติแล้ว".to_string(),
            format!(
                "คำขอลา{} ของคุณ ({} ถึง {}) ได้รับการอนุมัติแล้ว",
                leave_type_name, start_date, end_date
            ),
            Some(approver_id),
            Some("LEAVE_REQUEST".to_string()),
            Some(request_id),
        )
        .unwrap()
    }

    /// Create a leave rejected notification
    pub fn leave_rejected(
        recipient_id: Uuid,
        request_id: Uuid,
        approver_id: Uuid,
        leave_type_name: &str,
        reason: &str,
    ) -> Self {
        Self::new(
            recipient_id,
            NotificationType::LeaveRejected,
            "คำขอลาถูกปฏิเสธ".to_string(),
            format!("คำขอลา{} ของคุณถูกปฏิเสธ: {}", leave_type_name, reason),
            Some(approver_id),
            Some("LEAVE_REQUEST".to_string()),
            Some(request_id),
        )
        .unwrap()
    }

    /// Create an approval required notification
    pub fn approval_required(
        recipient_id: Uuid,
        request_id: Uuid,
        sender_id: Uuid,
        employee_name: &str,
        leave_type_name: &str,
        start_date: &str,
        end_date: &str,
    ) -> Self {
        Self::new(
            recipient_id,
            NotificationType::ApprovalRequired,
            "มีคำขอลารอการอนุมัติ".to_string(),
            format!(
                "{} ขอลา{} ตั้งแต่วันที่ {} ถึง {} กรุณาตรวจสอบและอนุมัติ",
                employee_name, leave_type_name, start_date, end_date
            ),
            Some(sender_id),
            Some("LEAVE_REQUEST".to_string()),
            Some(request_id),
        )
        .unwrap()
    }

    /// Restore from database
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        recipient_id: Uuid,
        sender_id: Option<Uuid>,
        notification_type: NotificationType,
        title: String,
        message: String,
        reference_type: Option<String>,
        reference_id: Option<Uuid>,
        is_read: bool,
        read_at: Option<DateTime<Utc>>,
        delivery_method: String,
        is_delivered: bool,
        delivered_at: Option<DateTime<Utc>>,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            recipient_id,
            sender_id,
            notification_type,
            title,
            message,
            reference_type,
            reference_id,
            is_read,
            read_at,
            delivery_method,
            is_delivered,
            delivered_at,
            created_at,
        }
    }

    /// Mark notification as read
    pub fn mark_as_read(&mut self) {
        if !self.is_read {
            self.is_read = true;
            self.read_at = Some(Utc::now());
        }
    }

    /// Mark notification as unread
    pub fn mark_as_unread(&mut self) {
        self.is_read = false;
        self.read_at = None;
    }

    /// Check if notification is unread
    pub fn is_unread(&self) -> bool {
        !self.is_read
    }

    /// Get time since creation
    pub fn time_since_created(&self) -> chrono::Duration {
        Utc::now() - self.created_at
    }

    /// Check if notification is recent (within given hours)
    pub fn is_recent(&self, hours: i64) -> bool {
        let duration = self.time_since_created();
        duration.num_hours() < hours
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_notification() {
        let notification = Notification::new(
            Uuid::new_v4(),
            NotificationType::LeaveRequestSubmitted,
            "Test Title".to_string(),
            "Test Message".to_string(),
            None,
            None,
            None,
        )
        .unwrap();

        assert!(!notification.is_read);
        assert_eq!(
            notification.notification_type,
            NotificationType::LeaveRequestSubmitted
        );
    }

    #[test]
    fn test_mark_as_read() {
        let mut notification = Notification::new(
            Uuid::new_v4(),
            NotificationType::LeaveRequestSubmitted,
            "Test Title".to_string(),
            "Test Message".to_string(),
            None,
            None,
            None,
        )
        .unwrap();

        assert!(notification.is_unread());
        notification.mark_as_read();
        assert!(!notification.is_unread());
        assert!(notification.read_at.is_some());
    }

    #[test]
    fn test_leave_approved_notification() {
        let notification = Notification::leave_approved(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "ลาป่วย",
            "2024-01-15",
            "2024-01-17",
        );

        assert_eq!(
            notification.notification_type,
            NotificationType::LeaveApproved
        );
        assert!(notification.title.contains("อนุมัติ"));
    }

    #[test]
    fn test_leave_rejected_notification() {
        let notification = Notification::leave_rejected(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "ลาป่วย",
            "ไม่มีเหตุผลที่เพียงพอ",
        );

        assert_eq!(
            notification.notification_type,
            NotificationType::LeaveRejected
        );
        assert!(notification.message.contains("ไม่มีเหตุผลที่เพียงพอ"));
    }

    #[test]
    fn test_approval_required_notification() {
        let notification = Notification::approval_required(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "สมชาย มากมาย",
            "ลากิจ",
            "2024-01-15",
            "2024-01-16",
        );

        assert_eq!(
            notification.notification_type,
            NotificationType::ApprovalRequired
        );
        assert!(notification.message.contains("สมชาย"));
    }

    #[test]
    fn test_empty_title_rejected() {
        let result = Notification::new(
            Uuid::new_v4(),
            NotificationType::LeaveRequestSubmitted,
            "".to_string(),
            "Test Message".to_string(),
            None,
            None,
            None,
        );

        assert!(result.is_err());
    }
}
