//! Inventory Module
//! 
//! A bounded context for managing inventory items.

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{InventoryItem, Quantity, Sku, DomainError, RepositoryError};
pub use application::{CreateItemDto, ItemResponse, CreateItemCommand};
pub use infrastructure::PostgresInventoryRepository;
pub use presentation::{create_router, create_v1_router};
