//! SKU Domain Module
//! 
//! Pure domain logic - no infrastructure dependencies

pub mod entity;
pub mod error;
pub mod repository;

pub use entity::{Sku, SkuCode, Quantity};
pub use error::{DomainError, RepositoryError};
pub use repository::SkuRepository;
