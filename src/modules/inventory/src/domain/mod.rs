//! Domain Layer - Pure business logic

pub mod entity;
pub mod value_object;
pub mod error;

pub use entity::InventoryItem;
pub use value_object::{Quantity, Sku};
pub use error::{DomainError, RepositoryError};
