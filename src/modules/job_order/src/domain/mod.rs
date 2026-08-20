//! Domain Layer - Pure business logic

pub mod entity;
pub mod error;

pub use entity::{JobOrder, JobOrderStatus, Priority};
pub use error::DomainError;
