//! Data Center Query Trait
//!
//! This trait allows other modules to READ data_center information.
//! Commands (modify data_center) stay within the data_center module.

use uuid::Uuid;

/// Read-only query interface for Data Center data.
/// Other modules can use this to check capacity, availability, etc.
pub trait DataCenterQuery: Send + Sync {
    /// Check if a data center has enough capacity
    fn check_capacity(&self, dc_id: Uuid, required: i32) -> Result<bool, QueryError>;
    
    /// Get current usage percentage
    fn get_usage(&self, dc_id: Uuid) -> Result<f64, QueryError>;
}

/// Query error type
#[derive(Debug, Clone)]
pub enum QueryError {
    NotFound(String),
    Database(String),
}
