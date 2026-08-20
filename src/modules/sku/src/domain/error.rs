//! SKU Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid SKU code: {0}")]
    InvalidSkuCode(String),
    
    #[error("Invalid SKU name: {0}")]
    InvalidSkuName(String),
    
    #[error("Invalid SKU unit: {0}")]
    InvalidSkuUnit(String),
    
    #[error("SKU not found: {0}")]
    SkuNotFound(String),
    
    #[error("Duplicate SKU code: {0}")]
    DuplicateSkuCode(String),
    
    #[error("Negative quantity: {0}")]
    NegativeQuantity(i64),
    
    #[error("Cannot deactivate SKU with inventory: {0}")]
    CannotDeactivateWithInventory(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Duplicate entry: {0}")]
    Duplicate(String),
}

impl From<RepositoryError> for DomainError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::Database(e) => DomainError::Validation(format!("Database error: {}", e)),
            RepositoryError::NotFound(s) => DomainError::SkuNotFound(s),
            RepositoryError::Duplicate(s) => DomainError::DuplicateSkuCode(s),
        }
    }
}
