//! Purchase Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid status: {0}")]
    InvalidStatus(String),
    
    #[error("Negative quantity: {0}")]
    NegativeQuantity(i64),
    
    #[error("PR not found: {0}")]
    PRNotFound(String),
    
    #[error("PO not found: {0}")]
    PONotFound(String),
    
    #[error("GR not found: {0}")]
    GRNotFound(String),
    
    #[error("Duplicate PR number: {0}")]
    DuplicatePRNumber(String),
    
    #[error("Duplicate PO number: {0}")]
    DuplicatePONumber(String),
    
    #[error("Duplicate GR number: {0}")]
    DuplicateGRNumber(String),
    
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
            RepositoryError::NotFound(s) => DomainError::PRNotFound(s),
            RepositoryError::Duplicate(s) => DomainError::DuplicatePRNumber(s),
        }
    }
}
