//! Service Job Order module (Group → Vessel → Project → Job)
//!
//! แทนโมดูล `job_order` เดิม ด้วยโครงข้อมูลจริงของงานหน้างาน (marine service)
//! ดู `docs/LEGACY_SUPPORT_PROCESS.md`

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

pub use application::{dto::*, ServiceJobService};
pub use domain::{
    DomainError, ItemKind, JobAction, JobStatus, ReportStatus, ReportTemplate, ServiceJob, WorkType,
};
pub use infrastructure::PostgresServiceJobRepository;
pub use presentation::create_router;
