//! Data Center Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataCenter {
    pub id: Uuid,
    pub name: String,
    pub location: String,
    pub capacity: i32,
    pub current_usage: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DataCenter {
    pub fn new(
        name: String,
        location: String,
        capacity: i32,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidName);
        }
        if capacity <= 0 {
            return Err(DomainError::InvalidCapacity);
        }
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            name: name.trim().to_string(),
            location: location.trim().to_string(),
            capacity,
            current_usage: 0,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn usage_percentage(&self) -> f64 {
        if self.capacity == 0 { return 0.0; }
        (self.current_usage as f64 / self.capacity as f64) * 100.0
    }

    pub fn is_available(&self, required: i32) -> bool {
        (self.capacity - self.current_usage) >= required
    }

    pub fn allocate(&mut self, amount: i32) -> Result<(), DomainError> {
        if amount <= 0 {
            return Err(DomainError::InvalidAllocation);
        }
        if !self.is_available(amount) {
            return Err(DomainError::InsufficientCapacity {
                available: self.capacity - self.current_usage,
                requested: amount,
            });
        }
        self.current_usage += amount;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn release(&mut self, amount: i32) -> Result<(), DomainError> {
        if amount <= 0 {
            return Err(DomainError::InvalidAllocation);
        }
        if self.current_usage >= amount {
            self.current_usage -= amount;
        } else {
            self.current_usage = 0;
        }
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_dc() -> DataCenter {
        DataCenter::new("DC-1".to_string(), "Building A".to_string(), 100).unwrap()
    }

    #[test]
    fn test_create_data_center() {
        let dc = create_test_dc();
        assert_eq!(dc.name, "DC-1");
        assert_eq!(dc.capacity, 100);
        assert_eq!(dc.current_usage, 0);
    }

    #[test]
    fn test_allocate_success() {
        let mut dc = create_test_dc();
        dc.allocate(30).unwrap();
        assert_eq!(dc.current_usage, 30);
    }

    #[test]
    fn test_allocate_exceeds_capacity() {
        let mut dc = create_test_dc();
        let result = dc.allocate(150);
        assert!(result.is_err());
    }

    #[test]
    fn test_release() {
        let mut dc = create_test_dc();
        dc.current_usage = 50;
        dc.release(20).unwrap();
        assert_eq!(dc.current_usage, 30);
    }
}
