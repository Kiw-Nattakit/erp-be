//! Domain Layer - Pure business logic

pub mod entity;
pub mod error;
pub mod value_object;

pub use entity::InventoryItem;
pub use error::{DomainError, RepositoryError};
pub use value_object::{Quantity, Sku};
