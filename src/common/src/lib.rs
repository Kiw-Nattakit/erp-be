//! Common types shared across all modules
//!
//! This crate should be used sparingly. Only types that are truly
//! common to all bounded contexts belong here.

pub mod auth_context;
pub mod password;
pub mod queries;

pub use auth_context::RequestUser;
pub use queries::DataCenterQuery;
