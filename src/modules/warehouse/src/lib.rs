//! Warehouse Module
//! 
//! DDD module for warehouse management

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{DomainError as WarehouseDomainError, Warehouse, WarehouseRepository};
pub use application::{
    WarehouseService,
    CreateWarehouseCommand, UpdateWarehouseCommand, DeleteWarehouseCommand,
    GetWarehouseQuery, GetWarehouseByCodeQuery, ListWarehousesQuery,
    WarehouseResponse, PaginatedWarehouseResponse,
};
pub use infrastructure::PostgresWarehouseRepository;
pub use presentation::create_router;
