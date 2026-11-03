//! Job Order Module

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{
    CreateJobOrderCommand, CreateJobOrderDto, JobOrderResponse, JobOrderService,
};
pub use domain::{DomainError, JobOrder, JobOrderStatus, Priority};
pub use infrastructure::PostgresJobOrderRepository;
pub use presentation::create_router;
