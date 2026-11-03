//! Data Center Module

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{CreateDataCenterCommand, CreateDataCenterDto, DataCenterResponse};
pub use domain::{DataCenter, DomainError};
pub use infrastructure::PostgresDataCenterRepository;
pub use presentation::create_router;
