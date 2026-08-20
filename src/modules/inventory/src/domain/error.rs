//! Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid SKU: {0}")]
    InvalidSku(String),
    #[error("Quantity cannot be negative: {0}")]
    NegativeQuantity(i32),
    #[error("Insufficient quantity: available {available}, requested {requested}")]
    InsufficientQuantity { available: i32, requested: i32 },
    #[error("Invalid item name")]
    InvalidItemName,
    #[error("Item not found: {0}")]
    ItemNotFound(String),
    #[error("Validation: {0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),
    #[error("Not found: {0}")]
    NotFound(String),
}
