//! Job Order Module

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{JobOrder, JobOrderStatus, Priority, DomainError};
pub use application::{CreateJobOrderDto, JobOrderResponse, CreateJobOrderCommand};
pub use infrastructure::PostgresJobOrderRepository;
pub use presentation::create_router;
