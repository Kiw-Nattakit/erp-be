//! Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid title")]
    InvalidTitle,
    #[error("Invalid status transition")]
    InvalidStatusTransition,
    #[error("Item not found: {0}")]
    ItemNotFound(String),
    #[error("Validation: {0}")]
    Validation(String),
    #[error("Duplicate: {0}")]
    Duplicate(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),
    #[error("Not found: {0}")]
    NotFound(String),
}
