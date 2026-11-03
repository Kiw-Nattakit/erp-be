//! Inventory Item Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DomainError, Quantity, Sku};

/// An inventory item representing a product.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: Uuid,
    pub sku: Sku,
    pub name: String,
    pub description: Option<String>,
    pub quantity: Quantity,
    pub location: String,
    pub warehouse_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl InventoryItem {
    pub fn new(
        sku: Sku,
        name: String,
        description: Option<String>,
        quantity: Quantity,
        location: String,
        warehouse_id: Uuid,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidItemName);
        }
        if location.trim().is_empty() {
            return Err(DomainError::Validation(
                "Location cannot be empty".to_string(),
            ));
        }
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            sku,
            name: name.trim().to_string(),
            description,
            quantity,
            location: location.trim().to_string(),
            warehouse_id,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn update(
        &mut self,
        name: String,
        description: Option<String>,
        location: String,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidItemName);
        }
        if location.trim().is_empty() {
            return Err(DomainError::Validation(
                "Location cannot be empty".to_string(),
            ));
        }
        self.name = name.trim().to_string();
        self.description = description;
        self.location = location.trim().to_string();
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn deduct(&mut self, amount: Quantity) -> Result<(), DomainError> {
        if self.quantity.value() < amount.value() {
            return Err(DomainError::InsufficientQuantity {
                available: self.quantity.value(),
                requested: amount.value(),
            });
        }
        self.quantity = Quantity::new(self.quantity.value() - amount.value())?;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn add_quantity(&mut self, amount: Quantity) -> Result<(), DomainError> {
        let new_value = self.quantity.value() + amount.value();
        self.quantity = Quantity::new(new_value)?;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn is_in_stock(&self) -> bool {
        self.quantity.value() > 0
    }

    /// Restore an entity from database (with pre-existing timestamps)
    #[allow(clippy::too_many_arguments)]
    pub fn restore(
        id: Uuid,
        sku: Sku,
        name: String,
        description: Option<String>,
        quantity: Quantity,
        location: String,
        warehouse_id: Uuid,
        created_at: chrono::DateTime<Utc>,
        updated_at: chrono::DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidItemName);
        }
        Ok(Self {
            id,
            sku,
            name: name.trim().to_string(),
            description,
            quantity,
            location,
            warehouse_id,
            created_at,
            updated_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_item(qty: i32) -> InventoryItem {
        InventoryItem::new(
            Sku::new("TEST-001").unwrap(),
            "Test Item".to_string(),
            Some("Description".to_string()),
            Quantity::new(qty).unwrap(),
            "Zone A-1".to_string(),
            Uuid::new_v4(),
        )
        .unwrap()
    }

    #[test]
    fn test_create_item() {
        let item = create_test_item(100);
        assert_eq!(item.name, "Test Item");
        assert_eq!(item.location, "Zone A-1");
        assert_eq!(item.quantity.value(), 100);
    }

    #[test]
    fn test_update_item() {
        let mut item = create_test_item(100);
        item.update(
            "Updated Name".to_string(),
            Some("New description".to_string()),
            "Zone B-2".to_string(),
        )
        .unwrap();
        assert_eq!(item.name, "Updated Name");
        assert_eq!(item.location, "Zone B-2");
    }

    #[test]
    fn test_add_quantity() {
        let mut item = create_test_item(100);
        item.add_quantity(Quantity::new(50).unwrap()).unwrap();
        assert_eq!(item.quantity.value(), 150);
    }
}
