//! HRM Domain Layer
//!
//! Handles employee management and leave management business logic

pub mod entity;
pub mod repository;
pub mod error;
pub mod value_objects;

// Entity modules
pub mod leave_type;
pub mod leave_balance;
pub mod leave_request;
pub mod leave_approval;
pub mod notification;

// Re-exports
pub use entity::{Employee, EmployeeStatus};
pub use leave_type::LeaveType;
pub use leave_balance::LeaveBalance;
pub use leave_request::LeaveRequest;
pub use leave_approval::{LeaveApproval, ApprovalChain};
pub use notification::Notification;
pub use value_objects::{LeaveStatus, ApprovalStatus, NotificationType};
pub use error::{DomainError, RepositoryError};
pub use repository::{
    EmployeeRepository, 
    LeaveTypeRepository,
    LeaveBalanceRepository,
    LeaveRequestRepository,
    LeaveApprovalRepository,
    ApprovalChainRepository,
    NotificationRepository,
};
