//! HRM Module - Human Resource Management & Leave Management
//!
//! This module provides:
//! - Employee management
//! - Leave type management
//! - Leave balance tracking
//! - Leave request submission and management
//! - Multi-level approval workflow
//! - Notification system

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

// Re-exports
pub use application::{command::CreateEmployeeCommand, dto::*, ApprovalService, LeaveService};
pub use domain::{
    ApprovalChain, ApprovalStatus, DomainError, Employee, LeaveApproval, LeaveBalance,
    LeaveRequest, LeaveStatus, LeaveType, Notification, NotificationType, RepositoryError,
};
pub use infrastructure::PostgresEmployeeRepository;
pub use presentation::rest::create_router;
