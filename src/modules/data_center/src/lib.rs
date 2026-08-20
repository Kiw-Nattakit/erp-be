//! Data Center Module

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{DataCenter, DomainError};
pub use application::{CreateDataCenterDto, DataCenterResponse, CreateDataCenterCommand};
pub use infrastructure::PostgresDataCenterRepository;
pub use presentation::create_router;
