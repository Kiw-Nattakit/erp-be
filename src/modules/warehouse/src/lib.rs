//! Warehouse Module
//!
//! DDD module for warehouse management

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{
    CreateWarehouseCommand, DeleteWarehouseCommand, GetWarehouseByCodeQuery, GetWarehouseQuery,
    ListWarehousesQuery, PaginatedWarehouseResponse, UpdateWarehouseCommand, WarehouseResponse,
    WarehouseService,
};
pub use domain::{DomainError as WarehouseDomainError, Warehouse, WarehouseRepository};
pub use infrastructure::PostgresWarehouseRepository;
pub use presentation::create_router;
