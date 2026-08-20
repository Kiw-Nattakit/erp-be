//! Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid name")]
    InvalidName,
    #[error("Invalid capacity")]
    InvalidCapacity,
    #[error("Invalid allocation")]
    InvalidAllocation,
    #[error("Insufficient capacity: available {available}, requested {requested}")]
    InsufficientCapacity { available: i32, requested: i32 },
    #[error("Item not found: {0}")]
    ItemNotFound(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),
    #[error("Not found: {0}")]
    NotFound(String),
}
