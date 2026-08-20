//! Supplier Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid supplier code: {0}")]
    InvalidSupplierCode(String),
    
    #[error("Invalid supplier name: {0}")]
    InvalidSupplierName(String),
    
    #[error("Invalid email: {0}")]
    InvalidSupplierEmail(String),
    
    #[error("Invalid tax ID: {0}")]
    InvalidTaxId(String),
    
    #[error("Supplier not found: {0}")]
    SupplierNotFound(String),
    
    #[error("Duplicate supplier code: {0}")]
    DuplicateSupplierCode(String),
    
    #[error("Cannot deactivate supplier with orders: {0}")]
    CannotDeactivateWithOrders(String),
    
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
            RepositoryError::NotFound(s) => DomainError::SupplierNotFound(s),
            RepositoryError::Duplicate(s) => DomainError::DuplicateSupplierCode(s),
        }
    }
}
