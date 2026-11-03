//! SKU Entity and Value Objects

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// Value object for SKU Code
/// Format: ^[A-Z0-9-]{3,20}$ (Uppercase alphanumeric, 3-20 chars)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SkuCode(String);

impl SkuCode {
    pub fn new(code: impl Into<String>) -> Result<Self, DomainError> {
        let code = code.into().to_uppercase();

        if code.len() < 3 {
            return Err(DomainError::InvalidSkuCode(
                "SKU code must be at least 3 characters".to_string(),
            ));
        }

        if code.len() > 20 {
            return Err(DomainError::InvalidSkuCode(
                "SKU code must not exceed 20 characters".to_string(),
            ));
        }

        // Check format: only uppercase alphanumeric and dashes
        if !code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(DomainError::InvalidSkuCode(
                "SKU code must contain only uppercase letters, numbers, and dashes".to_string(),
            ));
        }

        Ok(Self(code))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SkuCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Value object for Quantity
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Serialize, Deserialize, Copy)]
pub struct Quantity(i64);

impl Quantity {
    pub fn new(value: i64) -> Result<Self, DomainError> {
        if value < 0 {
            return Err(DomainError::NegativeQuantity(value));
        }
        Ok(Self(value))
    }

    pub fn zero() -> Self {
        Self(0)
    }

    pub fn value(&self) -> i64 {
        self.0
    }

    pub fn is_zero(&self) -> bool {
        self.0 == 0
    }

    pub fn is_positive(&self) -> bool {
        self.0 > 0
    }
}

impl std::ops::Add for Quantity {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl std::ops::Sub for Quantity {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl std::ops::AddAssign for Quantity {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl std::ops::SubAssign for Quantity {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

/// SKU Entity representing a stock keeping unit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sku {
    pub id: Uuid,
    pub sku_code: SkuCode,
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
    pub category: Option<String>,
    pub reorder_point: Quantity,
    pub safety_stock: Quantity,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Sku {
    /// Create a new SKU
    pub fn new(
        sku_code: SkuCode,
        name: String,
        unit: String,
        category: Option<String>,
        reorder_point: Quantity,
        safety_stock: Quantity,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSkuName(
                "Name cannot be empty".to_string(),
            ));
        }

        if unit.trim().is_empty() {
            return Err(DomainError::InvalidSkuUnit(
                "Unit cannot be empty".to_string(),
            ));
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            sku_code,
            name: name.trim().to_string(),
            description: None,
            unit: unit.trim().to_uppercase(),
            category: category
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty()),
            reorder_point,
            safety_stock,
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }

    /// Create SKU with specific ID (for database restoration)
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        sku_code: SkuCode,
        name: String,
        description: Option<String>,
        unit: String,
        category: Option<String>,
        reorder_point: Quantity,
        safety_stock: Quantity,
        is_active: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSkuName(
                "Name cannot be empty".to_string(),
            ));
        }

        Ok(Self {
            id,
            sku_code,
            name: name.trim().to_string(),
            description,
            unit: unit.trim().to_uppercase(),
            category: category
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty()),
            reorder_point,
            safety_stock,
            is_active,
            created_at,
            updated_at,
        })
    }

    /// Deactivate the SKU (soft delete)
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    /// Activate the SKU
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    /// Update SKU details
    pub fn update_details(
        &mut self,
        name: String,
        description: Option<String>,
        category: Option<String>,
        unit: String,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidSkuName(
                "Name cannot be empty".to_string(),
            ));
        }

        if unit.trim().is_empty() {
            return Err(DomainError::InvalidSkuUnit(
                "Unit cannot be empty".to_string(),
            ));
        }

        self.name = name.trim().to_string();
        self.description = description
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty());
        self.category = category
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty());
        self.unit = unit.trim().to_uppercase();
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Update inventory settings
    pub fn update_inventory_settings(
        &mut self,
        reorder_point: Quantity,
        safety_stock: Quantity,
    ) -> Result<(), DomainError> {
        if safety_stock > reorder_point {
            return Err(DomainError::Validation(
                "Safety stock cannot exceed reorder point".to_string(),
            ));
        }

        self.reorder_point = reorder_point;
        self.safety_stock = safety_stock;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Check if current quantity is below reorder point
    pub fn is_below_reorder_point(&self, current_qty: &Quantity) -> bool {
        current_qty.value() < self.reorder_point.value()
    }

    /// Check if current quantity is at or below safety stock
    pub fn is_at_or_below_safety_stock(&self, current_qty: &Quantity) -> bool {
        current_qty.value() <= self.safety_stock.value()
    }

    /// Check if current quantity is zero (stockout)
    pub fn is_stockout(&self, current_qty: &Quantity) -> bool {
        current_qty.is_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sku_code_validation() {
        assert!(SkuCode::new("ABC-123").is_ok());
        assert!(SkuCode::new("AB").is_err()); // Too short
        assert!(SkuCode::new("THISISAVeryLongCode12345").is_err()); // Too long
        assert!(SkuCode::new("abc-123").is_ok()); // Converted to uppercase
        assert!(SkuCode::new("abc 123").is_err()); // Invalid character
    }

    #[test]
    fn test_quantity_operations() {
        let q1 = Quantity::new(10).unwrap();
        let q2 = Quantity::new(5).unwrap();

        assert_eq!((q1.clone() + q2.clone()).value(), 15);
        assert_eq!((q1 - q2).value(), 5);
        assert!(Quantity::new(-1).is_err());
    }

    #[test]
    fn test_create_sku() {
        let sku = Sku::new(
            SkuCode::new("TEST-001").unwrap(),
            "Test Product".to_string(),
            "PCS".to_string(),
            Some("Electronics".to_string()),
            Quantity::new(100).unwrap(),
            Quantity::new(50).unwrap(),
        )
        .unwrap();

        assert_eq!(sku.name, "Test Product");
        assert_eq!(sku.unit, "PCS");
        assert!(sku.is_active);
    }

    #[test]
    fn test_sku_inventory_settings() {
        let mut sku = Sku::new(
            SkuCode::new("TEST-001").unwrap(),
            "Test Product".to_string(),
            "PCS".to_string(),
            None,
            Quantity::new(100).unwrap(),
            Quantity::new(50).unwrap(),
        )
        .unwrap();

        // Valid update
        sku.update_inventory_settings(Quantity::new(200).unwrap(), Quantity::new(100).unwrap())
            .unwrap();

        // Invalid: safety stock > reorder point
        let result =
            sku.update_inventory_settings(Quantity::new(50).unwrap(), Quantity::new(100).unwrap());
        assert!(result.is_err());
    }
}
