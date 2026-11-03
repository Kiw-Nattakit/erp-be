//! Inventory Module
//!
//! A bounded context for managing inventory items.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{CreateItemCommand, CreateItemDto, ItemResponse};
pub use domain::{DomainError, InventoryItem, Quantity, RepositoryError, Sku};
pub use infrastructure::PostgresInventoryRepository;
pub use presentation::{create_router, create_v1_router};
