//! Domain Error Types

use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    // General validation errors
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Repository error: {0}")]
    Repository(String),
    
    // Leave Management specific errors
    #[error("Leave type not found: {0}")]
    LeaveTypeNotFound(String),
    
    #[error("Leave balance not found for employee {0} and leave type {1} in year {2}")]
    LeaveBalanceNotFound(String, String, i32),
    
    #[error("Leave request not found: {0}")]
    LeaveRequestNotFound(String),
    
    #[error("Employee not found: {0}")]
    EmployeeNotFound(String),
    
    #[error("Insufficient balance: requested {requested}, available {available}")]
    InsufficientBalance {
        requested: Decimal,
        available: Decimal,
    },
    
    #[error("Invalid status: {0}")]
    InvalidStatus(String),
    
    #[error("Not authorized to perform this action")]
    NotAuthorized,
    
    #[error("Self-approval is not allowed")]
    SelfApprovalNotAllowed,
    
    #[error("Approval not found for request {0} and approver {1}")]
    ApprovalNotFound(String, String),
    
    #[error("Concurrent modification detected for {entity} with id {id}")]
    ConcurrentModification {
        entity: String,
        id: String,
    },
    
    #[error("Overlapping leave request exists")]
    OverlappingLeave,
    
    #[error("Minimum notice period not met: requires {required} days notice")]
    MinimumNoticeNotMet { required: i32 },
    
    #[error("Exceeds maximum consecutive days: {max} days")]
    ExceedsMaxConsecutiveDays { max: i32 },
    
    #[error("Cannot perform action: {0}")]
    InvalidAction(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Duplicate entry: {0}")]
    Duplicate(String),
    
    #[error("Concurrent modification: {0}")]
    ConcurrentModification(String),
}
