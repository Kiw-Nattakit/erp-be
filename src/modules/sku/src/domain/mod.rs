//! SKU Domain Module
//!
//! Pure domain logic - no infrastructure dependencies

pub mod entity;
pub mod error;
pub mod repository;

pub use entity::{Quantity, Sku, SkuCode};
pub use error::{DomainError, RepositoryError};
pub use repository::SkuRepository;
