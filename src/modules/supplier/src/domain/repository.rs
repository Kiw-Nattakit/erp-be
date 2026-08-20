//! Supplier Repository Trait

use async_trait::async_trait;
use uuid::Uuid;

use super::{DomainError, Supplier, SupplierCode};
use super::error::RepositoryError;

#[async_trait]
pub trait SupplierRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, RepositoryError>;
    async fn find_by_code(&self, code: &SupplierCode) -> Result<Option<Supplier>, RepositoryError>;
    async fn find_all(&self) -> Result<Vec<Supplier>, RepositoryError>;
    async fn find_all_active(&self) -> Result<Vec<Supplier>, RepositoryError>;
    async fn save(&self, supplier: &Supplier) -> Result<(), RepositoryError>;
    async fn update(&self, supplier: &Supplier) -> Result<(), RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
    async fn exists_by_code(&self, code: &SupplierCode) -> Result<bool, RepositoryError>;
}
