//! HRM Module - Human Resource Management & Leave Management
//!
//! This module provides:
//! - Employee management
//! - Leave type management
//! - Leave balance tracking
//! - Leave request submission and management
//! - Multi-level approval workflow
//! - Notification system

pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use domain::{
    Employee, DomainError, RepositoryError,
    LeaveType, LeaveBalance, LeaveRequest, LeaveApproval, ApprovalChain, Notification,
    LeaveStatus, ApprovalStatus, NotificationType,
};
pub use application::{
    ApprovalService, LeaveService,
    dto::*,
    command::CreateEmployeeCommand,
};
pub use infrastructure::PostgresEmployeeRepository;
pub use presentation::rest::create_router;
