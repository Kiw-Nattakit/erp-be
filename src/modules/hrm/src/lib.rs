//! HRM Module - Human Resource Management & Leave Management
//!
//! This module provides:
//! - Employee management
//! - Leave type management
//! - Leave balance tracking
//! - Leave request submission and management
//! - Multi-level approval workflow
//! - Notification system

// ค่า enum ของโดเมนมี `from_str(&str) -> Self` แบบ lenient (ไม่คืน Result)
// ซึ่งตั้งใจให้ต่างจาก `std::str::FromStr` → ปิด lint นี้ทั้ง crate
#![allow(clippy::should_implement_trait)]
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
