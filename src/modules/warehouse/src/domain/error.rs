//! Warehouse Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid warehouse code: {0}")]
    InvalidWarehouseCode(String),

    #[error("Invalid warehouse name: {0}")]
    InvalidWarehouseName(String),

    #[error("Warehouse not found: {0}")]
    WarehouseNotFound(String),

    #[error("Duplicate warehouse code: {0}")]
    DuplicateWarehouseCode(String),

    #[error("Cannot deactivate warehouse with inventory: {0}")]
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
            RepositoryError::Database(e) => {
                DomainError::Validation(format!("Database error: {}", e))
            }
            RepositoryError::NotFound(s) => DomainError::WarehouseNotFound(s),
            RepositoryError::Duplicate(s) => DomainError::DuplicateWarehouseCode(s),
        }
    }
}
