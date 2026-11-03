//! Leave Balance Entity

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Leave balance tracking employee's leave quota
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveBalance {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub leave_type_id: Uuid,
    pub year: i32,
    pub entitled_days: Decimal,
    pub used_days: Decimal,
    pub pending_days: Decimal,
    pub carried_forward_days: Decimal,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LeaveBalance {
    /// Create a new leave balance
    pub fn new(
        employee_id: Uuid,
        leave_type_id: Uuid,
        year: i32,
        entitled_days: Decimal,
        carried_forward_days: Option<Decimal>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            employee_id,
            leave_type_id,
            year,
            entitled_days,
            used_days: dec!(0),
            pending_days: dec!(0),
            carried_forward_days: carried_forward_days.unwrap_or(dec!(0)),
            version: 1,
            created_at: now,
            updated_at: now,
        }
    }

    /// Restore a leave balance from database
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        employee_id: Uuid,
        leave_type_id: Uuid,
        year: i32,
        entitled_days: Decimal,
        used_days: Decimal,
        pending_days: Decimal,
        carried_forward_days: Decimal,
        version: i32,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            employee_id,
            leave_type_id,
            year,
            entitled_days,
            used_days,
            pending_days,
            carried_forward_days,
            version,
            created_at,
            updated_at,
        }
    }

    /// Calculate available days (total - used - pending)
    pub fn available_days(&self) -> Decimal {
        self.entitled_days + self.carried_forward_days - self.used_days - self.pending_days
    }

    /// Calculate total allocated days (entitled + carried forward)
    pub fn total_allocated(&self) -> Decimal {
        self.entitled_days + self.carried_forward_days
    }

    /// Calculate used percentage
    pub fn used_percentage(&self) -> Decimal {
        let total = self.total_allocated();
        if total.is_zero() {
            dec!(0)
        } else {
            (self.used_days / total) * dec!(100)
        }
    }

    /// Check if can deduct given days
    pub fn can_deduct(&self, days: Decimal) -> bool {
        self.available_days() >= days
    }

    /// Deduct days from balance (used when leave is approved)
    pub fn deduct(&mut self, days: Decimal) -> Result<(), super::DomainError> {
        if !self.can_deduct(days) {
            return Err(super::DomainError::InsufficientBalance {
                requested: days,
                available: self.available_days(),
            });
        }
        
        self.used_days += days;
        self.version += 1;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Add pending days (when leave request is submitted)
    pub fn add_pending(&mut self, days: Decimal) -> Result<(), super::DomainError> {
        // Check if adding this pending would exceed available
        let potential_available = self.available_days() - days;
        if potential_available < dec!(0) {
            return Err(super::DomainError::InsufficientBalance {
                requested: days,
                available: self.available_days(),
            });
        }
        
        self.pending_days += days;
        self.version += 1;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Release pending days (when leave is rejected or cancelled)
    pub fn release_pending(&mut self, days: Decimal) {
        self.pending_days = (self.pending_days - days).max(dec!(0));
        self.version += 1;
        self.updated_at = Utc::now();
    }

    /// Convert reserved days into used days (when leave is approved).
    ///
    /// The days were already reserved by [`Self::add_pending`] when the request
    /// was submitted, so this must **not** go through [`Self::can_deduct`] -
    /// availability has already been reduced by the reservation.
    pub fn consume_pending(&mut self, days: Decimal) -> Result<(), super::DomainError> {
        if days <= dec!(0) {
            return Err(super::DomainError::Validation(
                "Days to consume must be greater than zero".to_string(),
            ));
        }

        if self.pending_days < days {
            return Err(super::DomainError::InsufficientBalance {
                requested: days,
                available: self.available_days() + self.pending_days,
            });
        }

        self.pending_days -= days;
        self.used_days += days;
        self.version += 1;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Cancel pending days (for request cancellation)
    pub fn cancel_pending(&mut self, days: Decimal) {
        self.release_pending(days);
    }

    /// Adjust entitled days (manual adjustment by admin)
    pub fn adjust_entitled(&mut self, new_entitled: Decimal) {
        self.entitled_days = new_entitled;
        self.version += 1;
        self.updated_at = Utc::now();
    }

    /// Add carried forward days (year-end rollover)
    pub fn add_carried_forward(&mut self, days: Decimal, max_days: Option<Decimal>) {
        let mut new_carried = self.carried_forward_days + days;
        
        // Cap at max carry forward if specified
        if let Some(max) = max_days {
            if new_carried > max {
                new_carried = max;
            }
        }
        
        self.carried_forward_days = new_carried;
        self.version += 1;
        self.updated_at = Utc::now();
    }

    /// Reset for new year
    pub fn reset_for_new_year(&mut self, new_entitled: Decimal, carry_forward: bool, max_carry_forward: Option<Decimal>) {
        if carry_forward {
            // Carry forward remaining available days
            let remaining = self.available_days();
            self.add_carried_forward(remaining, max_carry_forward);
            self.used_days = dec!(0);
            self.pending_days = dec!(0);
        } else {
            // Start fresh
            self.used_days = dec!(0);
            self.pending_days = dec!(0);
            self.carried_forward_days = dec!(0);
        }
        
        self.entitled_days = new_entitled;
        self.year += 1;
        self.version += 1;
        self.updated_at = Utc::now();
    }

    /// Check optimistic lock version
    pub fn check_version(&self, expected_version: i32) -> Result<(), super::DomainError> {
        if self.version != expected_version {
            return Err(super::DomainError::ConcurrentModification {
                entity: "LeaveBalance".to_string(),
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
    fn test_create_leave_balance() {
        let balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        assert_eq!(balance.entitled_days, dec!(30));
        assert_eq!(balance.used_days, dec!(0));
        assert_eq!(balance.pending_days, dec!(0));
        assert_eq!(balance.available_days(), dec!(30));
    }

    #[test]
    fn test_deduct_balance() {
        let mut balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        balance.deduct(dec!(5)).unwrap();
        assert_eq!(balance.used_days, dec!(5));
        assert_eq!(balance.available_days(), dec!(25));
    }

    #[test]
    fn test_insufficient_balance() {
        let mut balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        let result = balance.deduct(dec!(35));
        assert!(result.is_err());
    }

    #[test]
    fn test_add_pending() {
        let mut balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        balance.add_pending(dec!(5)).unwrap();
        assert_eq!(balance.pending_days, dec!(5));
        assert_eq!(balance.available_days(), dec!(25)); // 30 - 0 - 5 = 25
    }

    #[test]
    fn test_release_pending() {
        let mut balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        balance.add_pending(dec!(5)).unwrap();
        balance.release_pending(dec!(5));
        assert_eq!(balance.pending_days, dec!(0));
        assert_eq!(balance.available_days(), dec!(30));
    }

    #[test]
    fn test_version_increment() {
        let mut balance = LeaveBalance::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2024,
            dec!(30),
            None,
        );

        let initial_version = balance.version;
        balance.deduct(dec!(5)).unwrap();
        assert_eq!(balance.version, initial_version + 1);
    }
}
