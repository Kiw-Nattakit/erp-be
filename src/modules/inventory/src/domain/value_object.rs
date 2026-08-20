//! Value Objects

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Sku(String);

impl Sku {
    pub fn new(value: &str) -> Result<Self, super::DomainError> {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.len() < 3 {
            return Err(super::DomainError::InvalidSku("SKU too short".to_string()));
        }
        if trimmed.len() > 20 {
            return Err(super::DomainError::InvalidSku("SKU too long".to_string()));
        }
        Ok(Sku(trimmed.to_uppercase()))
    }
    pub fn value(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Quantity(i32);

impl Quantity {
    pub fn new(value: i32) -> Result<Self, super::DomainError> {
        if value < 0 {
            return Err(super::DomainError::NegativeQuantity(value));
        }
        Ok(Quantity(value))
    }
    pub fn value(&self) -> i32 {
        self.0
    }
    pub fn zero() -> Self {
        Quantity(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sku_valid() {
        let sku = Sku::new("ABC-123").unwrap();
        assert_eq!(sku.value(), "ABC-123");
    }

    #[test]
    fn test_sku_uppercase() {
        let sku = Sku::new("abc-123").unwrap();
        assert_eq!(sku.value(), "ABC-123");
    }

    #[test]
    fn test_quantity_valid() {
        let qty = Quantity::new(100).unwrap();
        assert_eq!(qty.value(), 100);
    }

    #[test]
    fn test_quantity_negative() {
        let result = Quantity::new(-5);
        assert!(result.is_err());
    }
}
