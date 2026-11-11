//! Service Job Order domain layer

pub mod entity;
pub mod error;
pub mod report;

pub use entity::{JobAction, JobStatus, ServiceJob, WorkType};
pub use error::{DomainError, RepositoryError};
pub use report::{ItemKind, ReportItem, ReportSection, ReportStatus, ReportTemplate};
