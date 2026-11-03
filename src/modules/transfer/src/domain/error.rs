//! Transfer Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Invalid status: {0}")]
    InvalidStatus(String),

    #[error("Transfer not found: {0}")]
    TransferNotFound(String),

    #[error("Duplicate transfer number: {0}")]
    DuplicateTransferNumber(String),

    #[error("Insufficient stock for transfer: {0}")]
    InsufficientStock(String),

    #[error("Repository error: {0}")]
    Repository(#[from] sea_orm::DbErr),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("Not found: {0}")]
    NotFound(String),
}

impl From<RepositoryError> for DomainError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::Database(e) => {
                DomainError::Validation(format!("Database error: {}", e))
            }
            RepositoryError::NotFound(s) => DomainError::TransferNotFound(s),
        }
    }
}
