//! Transfer Repository Trait
//! 
//! Defines the contract for transfer persistence

use async_trait::async_trait;
use uuid::Uuid;

use super::{DomainError, WarehouseTransfer};
use super::error::RepositoryError;

/// Repository trait for transfer persistence
#[async_trait]
pub trait TransferRepository: Send + Sync {
    /// Find a transfer by its ID
    async fn find_by_id(&self, id: Uuid) -> Result<Option<WarehouseTransfer>, RepositoryError>;
    
    /// Find a transfer by its number
    async fn find_by_number(&self, number: &str) -> Result<Option<WarehouseTransfer>, RepositoryError>;
    
    /// Find all transfers
    async fn find_all(&self) -> Result<Vec<WarehouseTransfer>, RepositoryError>;
    
    /// Find transfers by status
    async fn find_by_status(&self, status: &str) -> Result<Vec<WarehouseTransfer>, RepositoryError>;
    
    /// Save a new transfer
    async fn save(&self, transfer: &WarehouseTransfer) -> Result<(), RepositoryError>;
    
    /// Update an existing transfer
    async fn update(&self, transfer: &WarehouseTransfer) -> Result<(), RepositoryError>;
    
    /// Delete a transfer
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
