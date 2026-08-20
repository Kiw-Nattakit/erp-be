//! Supplier Domain Module

pub mod entity;
pub mod error;
pub mod repository;

pub use entity::{Supplier, SupplierCode};
pub use error::{DomainError, RepositoryError};
pub use repository::SupplierRepository;
