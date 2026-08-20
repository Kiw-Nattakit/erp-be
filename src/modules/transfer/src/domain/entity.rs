//! Transfer Entity

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Transfer status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferStatus {
    Pending,
    InTransit,
    Completed,
    Cancelled,
}

impl TransferStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TransferStatus::Pending => "PENDING",
            TransferStatus::InTransit => "IN_TRANSIT",
            TransferStatus::Completed => "COMPLETED",
            TransferStatus::Cancelled => "CANCELLED",
        }
    }
}

/// Transfer line item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferLineItem {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub requested_quantity: f64,
    pub transferred_quantity: f64,
}

/// Warehouse transfer aggregate root
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarehouseTransfer {
    pub id: Uuid,
    pub transfer_number: String,
    pub from_warehouse_id: Uuid,
    pub to_warehouse_id: Uuid,
    pub status: TransferStatus,
    pub line_items: Vec<TransferLineItem>,
    pub initiated_by: String,
    pub approved_by: Option<String>,
    pub initiated_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WarehouseTransfer {
    /// Create a new transfer
    pub fn new(
        transfer_number: String,
        from_warehouse_id: Uuid,
        to_warehouse_id: Uuid,
        line_items: Vec<TransferLineItem>,
        initiated_by: String,
        notes: Option<String>,
    ) -> Result<Self, crate::domain::DomainError> {
        if from_warehouse_id == to_warehouse_id {
            return Err(crate::domain::DomainError::Validation(
                "Source and destination warehouse must be different".to_string(),
            ));
        }
        
        if line_items.is_empty() {
            return Err(crate::domain::DomainError::Validation(
                "Transfer must have at least one line item".to_string(),
            ));
        }
        
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            transfer_number,
            from_warehouse_id,
            to_warehouse_id,
            status: TransferStatus::Pending,
            line_items,
            initiated_by,
            approved_by: None,
            initiated_at: now,
            approved_at: None,
            completed_at: None,
            notes,
            created_at: now,
            updated_at: now,
        })
    }
    
    /// Approve the transfer
    pub fn approve(&mut self, approved_by: String) -> Result<(), crate::domain::DomainError> {
        if self.status != TransferStatus::Pending {
            return Err(crate::domain::DomainError::InvalidStatus(
                format!("Cannot approve transfer in status: {:?}", self.status),
            ));
        }
        
        self.status = TransferStatus::InTransit;
        self.approved_by = Some(approved_by);
        self.approved_at = Some(Utc::now());
        self.updated_at = Utc::now();
        Ok(())
    }
    
    /// Complete the transfer
    pub fn complete(&mut self) -> Result<(), crate::domain::DomainError> {
        if self.status != TransferStatus::InTransit {
            return Err(crate::domain::DomainError::InvalidStatus(
                format!("Cannot complete transfer in status: {:?}", self.status),
            ));
        }
        
        self.status = TransferStatus::Completed;
        self.completed_at = Some(Utc::now());
        self.updated_at = Utc::now();
        Ok(())
    }
    
    /// Cancel the transfer
    pub fn cancel(&mut self, reason: String) -> Result<(), crate::domain::DomainError> {
        if self.status == TransferStatus::Completed {
            return Err(crate::domain::DomainError::InvalidStatus(
                "Cannot cancel completed transfer".to_string(),
            ));
        }
        
        self.status = TransferStatus::Cancelled;
        self.notes = Some(format!("Cancelled: {}", reason));
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_transfer() {
        let items = vec![TransferLineItem {
            id: Uuid::new_v4(),
            sku_id: Uuid::new_v4(),
            requested_quantity: 10.0,
            transferred_quantity: 0.0,
        }];
        
        let transfer = WarehouseTransfer::new(
            "TRF-001".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            items,
            "user1".to_string(),
            None,
        ).unwrap();
        
        assert_eq!(transfer.status, TransferStatus::Pending);
    }
    
    #[test]
    fn test_cannot_transfer_to_same_warehouse() {
        let warehouse_id = Uuid::new_v4();
        let result = WarehouseTransfer::new(
            "TRF-001".to_string(),
            warehouse_id,
            warehouse_id,
            vec![],
            "user1".to_string(),
            None,
        );
        
        assert!(result.is_err());
    }
}
