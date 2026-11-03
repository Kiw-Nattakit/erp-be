//! Leave Request Entity

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value_objects::LeaveStatus;
use super::DomainError;

/// Leave request representing an employee's leave application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRequest {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_days: Decimal,
    pub reason: Option<String>,
    pub status: LeaveStatus,
    pub rejection_reason: Option<String>,
    pub contact_phone: Option<String>,
    pub contact_email: Option<String>,
    pub assigned_person_id: Option<Uuid>,
    pub submitted_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
    pub processed_by: Option<Uuid>,
    pub version: i32,
}

impl LeaveRequest {
    /// Create a new leave request
    pub fn new(
        employee_id: Uuid,
        leave_type_id: Uuid,
        start_date: NaiveDate,
        end_date: NaiveDate,
        total_days: Decimal,
        reason: Option<String>,
        contact_phone: Option<String>,
        contact_email: Option<String>,
        assigned_person_id: Option<Uuid>,
    ) -> Result<Self, DomainError> {
        // Validate dates
        if end_date < start_date {
            return Err(DomainError::Validation(
                "End date cannot be before start date".to_string(),
            ));
        }

        // Validate total days
        if total_days <= dec!(0) {
            return Err(DomainError::Validation(
                "Total days must be greater than zero".to_string(),
            ));
        }

        // Validate total days matches date range
        let calculated_days = Self::calculate_working_days(start_date, end_date);
        if total_days > calculated_days {
            return Err(DomainError::Validation(format!(
                "Total days ({}) exceeds working days in range ({})",
                total_days, calculated_days
            )));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            employee_id,
            leave_type_id,
            start_date,
            end_date,
            total_days,
            reason: reason
                .map(|r| r.trim().to_string())
                .filter(|r| !r.is_empty()),
            status: LeaveStatus::Pending,
            rejection_reason: None,
            contact_phone,
            contact_email,
            assigned_person_id,
            submitted_at: now,
            processed_at: None,
            processed_by: None,
            version: 1,
        })
    }

    /// Restore a leave request from database
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        employee_id: Uuid,
        leave_type_id: Uuid,
        start_date: NaiveDate,
        end_date: NaiveDate,
        total_days: Decimal,
        reason: Option<String>,
        status: LeaveStatus,
        rejection_reason: Option<String>,
        contact_phone: Option<String>,
        contact_email: Option<String>,
        assigned_person_id: Option<Uuid>,
        submitted_at: DateTime<Utc>,
        processed_at: Option<DateTime<Utc>>,
        processed_by: Option<Uuid>,
        version: i32,
    ) -> Self {
        Self {
            id,
            employee_id,
            leave_type_id,
            start_date,
            end_date,
            total_days,
            reason,
            status,
            rejection_reason,
            contact_phone,
            contact_email,
            assigned_person_id,
            submitted_at,
            processed_at,
            processed_by,
            version,
        }
    }

    /// Calculate working days between two dates (excluding weekends)
    pub fn calculate_working_days(start_date: NaiveDate, end_date: NaiveDate) -> Decimal {
        let mut count = 0;
        let mut current = start_date;

        while current <= end_date {
            let weekday = current.weekday();
            // Weekdays: Monday (1) to Friday (5)
            if weekday.num_days_from_monday() < 5 {
                count += 1;
            }
            current = current.succ_opt().unwrap_or(current);
        }

        Decimal::from(count)
    }

    /// Get the year of the leave request
    pub fn year(&self) -> i32 {
        self.start_date.year()
    }

    /// Check if request is still pending
    pub fn is_pending(&self) -> bool {
        self.status == LeaveStatus::Pending
    }

    /// Check if request can be cancelled
    pub fn can_cancel(&self) -> bool {
        self.status == LeaveStatus::Pending
    }

    /// Cancel the request
    pub fn cancel(&mut self) -> Result<(), DomainError> {
        if !self.can_cancel() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot cancel request with status: {}",
                self.status
            )));
        }

        self.status = LeaveStatus::Cancelled;
        self.processed_at = Some(Utc::now());
        self.version += 1;
        Ok(())
    }

    /// Approve the request
    pub fn approve(&mut self, approver_id: Uuid) -> Result<(), DomainError> {
        if !self.is_pending() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot approve request with status: {}",
                self.status
            )));
        }

        self.status = LeaveStatus::Approved;
        self.processed_at = Some(Utc::now());
        self.processed_by = Some(approver_id);
        self.version += 1;
        Ok(())
    }

    /// Reject the request
    pub fn reject(&mut self, approver_id: Uuid, reason: String) -> Result<(), DomainError> {
        if !self.is_pending() {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot reject request with status: {}",
                self.status
            )));
        }

        self.status = LeaveStatus::Rejected;
        self.rejection_reason = Some(reason);
        self.processed_at = Some(Utc::now());
        self.processed_by = Some(approver_id);
        self.version += 1;
        Ok(())
    }

    /// Update the request (only if pending)
    pub fn update(
        &mut self,
        start_date: NaiveDate,
        end_date: NaiveDate,
        total_days: Decimal,
        reason: Option<String>,
        contact_phone: Option<String>,
        contact_email: Option<String>,
        assigned_person_id: Option<Uuid>,
    ) -> Result<(), DomainError> {
        if !self.can_cancel() {
            return Err(DomainError::InvalidStatus(
                "Cannot update request that is not pending".to_string(),
            ));
        }

        // Validate dates
        if end_date < start_date {
            return Err(DomainError::Validation(
                "End date cannot be before start date".to_string(),
            ));
        }

        if total_days <= dec!(0) {
            return Err(DomainError::Validation(
                "Total days must be greater than zero".to_string(),
            ));
        }

        self.start_date = start_date;
        self.end_date = end_date;
        self.total_days = total_days;
        self.reason = reason
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        self.contact_phone = contact_phone;
        self.contact_email = contact_email;
        self.assigned_person_id = assigned_person_id;
        self.version += 1;

        Ok(())
    }

    /// Check optimistic lock version
    pub fn check_version(&self, expected_version: i32) -> Result<(), DomainError> {
        if self.version != expected_version {
            return Err(DomainError::ConcurrentModification {
                entity: "LeaveRequest".to_string(),
                id: self.id.to_string(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_leave_request() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 17).unwrap();

        let request = LeaveRequest::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            start,
            end,
            dec!(3),
            Some("Family emergency".to_string()),
            None,
            None,
            None,
        )
        .unwrap();

        assert_eq!(request.status, LeaveStatus::Pending);
        assert_eq!(request.total_days, dec!(3));
    }

    #[test]
    fn test_invalid_date_range() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 17).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();

        let result = LeaveRequest::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            start,
            end,
            dec!(3),
            None,
            None,
            None,
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_cancel_request() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 17).unwrap();

        let mut request = LeaveRequest::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            start,
            end,
            dec!(3),
            None,
            None,
            None,
            None,
        )
        .unwrap();

        request.cancel().unwrap();
        assert_eq!(request.status, LeaveStatus::Cancelled);
    }

    #[test]
    fn test_reject_request() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 17).unwrap();

        let mut request = LeaveRequest::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            start,
            end,
            dec!(3),
            None,
            None,
            None,
            None,
        )
        .unwrap();

        let approver_id = Uuid::new_v4();
        request
            .reject(approver_id, "Insufficient reason".to_string())
            .unwrap();
        assert_eq!(request.status, LeaveStatus::Rejected);
        assert_eq!(
            request.rejection_reason,
            Some("Insufficient reason".to_string())
        );
    }

    #[test]
    fn test_calculate_working_days() {
        // Monday to Friday = 5 working days
        let start = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(); // Monday
        let end = NaiveDate::from_ymd_opt(2024, 1, 19).unwrap(); // Friday
        assert_eq!(LeaveRequest::calculate_working_days(start, end), dec!(5));

        // Monday to Sunday = 5 working days (weekend excluded)
        let end2 = NaiveDate::from_ymd_opt(2024, 1, 21).unwrap(); // Sunday
        assert_eq!(LeaveRequest::calculate_working_days(start, end2), dec!(5));
    }
}
