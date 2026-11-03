//! Supplier Module

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::{
    CreateSupplierCommand, DeleteSupplierCommand, GetSupplierByCodeQuery, GetSupplierQuery,
    ListSuppliersQuery, PaginatedSupplierResponse, SupplierResponse, SupplierService,
    UpdateSupplierCommand,
};
pub use domain::{DomainError as SupplierDomainError, Supplier, SupplierCode, SupplierRepository};
pub use infrastructure::PostgresSupplierRepository;
pub use presentation::create_router;
