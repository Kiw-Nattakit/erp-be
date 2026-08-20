//! Common Query Traits
//!
//! Read-only interfaces for modules to be used by the orchestrator.
//! Modules NEVER implement commands for other modules.

pub mod data_center;

pub use data_center::DataCenterQuery;
