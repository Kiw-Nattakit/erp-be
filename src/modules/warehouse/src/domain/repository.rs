//! Warehouse Repository Trait
//! 
//! Defines the contract for warehouse persistence

use async_trait::async_trait;
use uuid::Uuid;

use super::{DomainError, Warehouse};
use super::error::RepositoryError;

/// Repository trait for warehouse persistence
/// 
/// This trait is implemented in the infrastructure layer using SeaORM
#[async_trait]
pub trait WarehouseRepository: Send + Sync {
    /// Find a warehouse by its ID
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, RepositoryError>;
    
    /// Find a warehouse by its code
    async fn find_by_code(&self, code: &str) -> Result<Option<Warehouse>, RepositoryError>;
    
    /// Find all warehouses
    async fn find_all(&self) -> Result<Vec<Warehouse>, RepositoryError>;
    
    /// Find all active warehouses
    async fn find_all_active(&self) -> Result<Vec<Warehouse>, RepositoryError>;
    
    /// Save a new warehouse
    async fn save(&self, warehouse: &Warehouse) -> Result<(), RepositoryError>;
    
    /// Update an existing warehouse
    async fn update(&self, warehouse: &Warehouse) -> Result<(), RepositoryError>;
    
    /// Delete a warehouse (soft delete by setting is_active = false)
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
    
    /// Check if a warehouse code exists
    async fn exists_by_code(&self, code: &str) -> Result<bool, RepositoryError>;
}
