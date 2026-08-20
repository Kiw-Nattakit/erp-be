//! Supplier Module

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

pub use domain::{DomainError as SupplierDomainError, Supplier, SupplierCode, SupplierRepository};
pub use application::{
    SupplierService,
    CreateSupplierCommand, UpdateSupplierCommand, DeleteSupplierCommand,
    GetSupplierQuery, GetSupplierByCodeQuery, ListSuppliersQuery,
    SupplierResponse, PaginatedSupplierResponse,
};
pub use infrastructure::PostgresSupplierRepository;
pub use presentation::create_router;
