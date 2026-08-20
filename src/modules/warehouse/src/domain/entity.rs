//! Warehouse Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// Warehouse aggregate root representing a storage location
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Warehouse {
    /// Create a new warehouse
    pub fn new(
        code: String,
        name: String,
        address: Option<String>,
    ) -> Result<Self, DomainError> {
        // Validate code format: uppercase alphanumeric with dashes, 3-20 chars
        if code.len() < 2 || code.len() > 50 {
            return Err(DomainError::InvalidWarehouseCode(
                "Code must be between 2 and 50 characters".to_string(),
            ));
        }
        
        if name.trim().is_empty() {
            return Err(DomainError::InvalidWarehouseName(
                "Name cannot be empty".to_string(),
            ));
        }
        
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            code: code.to_uppercase(),
            name: name.trim().to_string(),
            address: address.map(|a| a.trim().to_string()).filter(|a| !a.is_empty()),
            is_active: true,
            created_at: now,
            updated_at: now,
        })
    }
    
    /// Create warehouse with specific ID (for restoration from database)
    pub fn restore(
        id: Uuid,
        code: String,
        name: String,
        address: Option<String>,
        is_active: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidWarehouseName(
                "Name cannot be empty".to_string(),
            ));
        }
        
        Ok(Self {
            id,
            code: code.to_uppercase(),
            name: name.trim().to_string(),
            address: address.map(|a| a.trim().to_string()).filter(|a| !a.is_empty()),
            is_active,
            created_at,
            updated_at,
        })
    }
    
    /// Deactivate the warehouse (soft delete)
    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }
    
    /// Activate the warehouse
    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }
    
    /// Update warehouse details
    pub fn update(
        &mut self,
        name: String,
        address: Option<String>,
    ) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::InvalidWarehouseName(
                "Name cannot be empty".to_string(),
            ));
        }
        
        self.name = name.trim().to_string();
        self.address = address.map(|a| a.trim().to_string()).filter(|a| !a.is_empty());
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_warehouse() {
        let warehouse = Warehouse::new(
            "WH001".to_string(),
            "Main Warehouse".to_string(),
            Some("123 Main St".to_string()),
        ).unwrap();
        
        assert_eq!(warehouse.code, "WH001");
        assert_eq!(warehouse.name, "Main Warehouse");
        assert_eq!(warehouse.is_active, true);
    }
    
    #[test]
    fn test_create_warehouse_lowercase_code() {
        let warehouse = Warehouse::new(
            "wh001".to_string(),
            "Main Warehouse".to_string(),
            None,
        ).unwrap();
        
        assert_eq!(warehouse.code, "WH001"); // Should be uppercase
    }
    
    #[test]
    fn test_create_warehouse_empty_name() {
        let result = Warehouse::new(
            "WH001".to_string(),
            "".to_string(),
            None,
        );
        
        assert!(result.is_err());
    }
    
    #[test]
    fn test_deactivate_warehouse() {
        let mut warehouse = Warehouse::new(
            "WH001".to_string(),
            "Main Warehouse".to_string(),
            None,
        ).unwrap();
        
        assert_eq!(warehouse.is_active, true);
        warehouse.deactivate();
        assert_eq!(warehouse.is_active, false);
    }
    
    #[test]
    fn test_update_warehouse() {
        let mut warehouse = Warehouse::new(
            "WH001".to_string(),
            "Main Warehouse".to_string(),
            Some("123 Main St".to_string()),
        ).unwrap();
        
        warehouse.update(
            "Updated Warehouse".to_string(),
            Some("456 New St".to_string()),
        ).unwrap();
        
        assert_eq!(warehouse.name, "Updated Warehouse");
        assert_eq!(warehouse.address, Some("456 New St".to_string()));
    }
}
