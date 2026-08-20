//! Common types shared across all modules
//!
//! This crate should be used sparingly. Only types that are truly
//! common to all bounded contexts belong here.

pub mod queries;

pub use queries::DataCenterQuery;
