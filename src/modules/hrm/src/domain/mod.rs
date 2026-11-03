//! HRM Domain Layer
//!
//! Handles employee management and leave management business logic

pub mod entity;
pub mod error;
pub mod repository;
pub mod value_objects;

// Entity modules
pub mod leave_approval;
pub mod leave_balance;
pub mod leave_request;
pub mod leave_type;
pub mod notification;

// Re-exports
pub use entity::{Employee, EmployeeStatus};
pub use error::{DomainError, RepositoryError};
pub use leave_approval::{ApprovalChain, LeaveApproval};
pub use leave_balance::LeaveBalance;
pub use leave_request::LeaveRequest;
pub use leave_type::LeaveType;
pub use notification::Notification;
pub use repository::{
    ApprovalChainRepository, EmployeeRepository, LeaveApprovalRepository, LeaveBalanceRepository,
    LeaveRequestRepository, LeaveTypeRepository, NotificationRepository,
};
pub use value_objects::{ApprovalStatus, LeaveStatus, NotificationType};
