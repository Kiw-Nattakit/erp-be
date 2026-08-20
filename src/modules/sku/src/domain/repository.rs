//! SKU Repository Trait
//! 
//! Defines the contract for SKU persistence

use async_trait::async_trait;
use uuid::Uuid;

use super::{DomainError, Sku, SkuCode};
use super::error::RepositoryError;

/// Repository trait for SKU persistence
#[async_trait]
pub trait SkuRepository: Send + Sync {
    /// Find a SKU by its ID
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Sku>, RepositoryError>;
    
    /// Find a SKU by its code
    async fn find_by_code(&self, code: &SkuCode) -> Result<Option<Sku>, RepositoryError>;
    
    /// Find all SKUs
    async fn find_all(&self) -> Result<Vec<Sku>, RepositoryError>;
    
    /// Find all active SKUs
    async fn find_all_active(&self) -> Result<Vec<Sku>, RepositoryError>;
    
    /// Find SKUs by category
    async fn find_by_category(&self, category: &str) -> Result<Vec<Sku>, RepositoryError>;
    
    /// Save a new SKU
    async fn save(&self, sku: &Sku) -> Result<(), RepositoryError>;
    
    /// Update an existing SKU
    async fn update(&self, sku: &Sku) -> Result<(), RepositoryError>;
    
    /// Delete a SKU (soft delete by setting is_active = false)
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
    
    /// Check if a SKU code exists
    async fn exists_by_code(&self, code: &SkuCode) -> Result<bool, RepositoryError>;
}
