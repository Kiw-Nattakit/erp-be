//! Service Job domain errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("ไม่พบข้อมูล: {0}")]
    NotFound(String),

    #[error("ข้อมูลซ้ำ: {0}")]
    Duplicate(String),

    #[error("เปลี่ยนสถานะไม่ได้: {from} → {to}")]
    InvalidTransition { from: String, to: String },

    #[error("ต้องปิดงาน Survey ของเรือ {vessel} ก่อนทำการติดตั้ง (หรือใช้สิทธิ์อนุมัติข้าม)")]
    SurveyRequired { vessel: String },

    #[error("ต้องแนบไฟล์ผลงานอย่างน้อย 1 ไฟล์ก่อนปิดงาน")]
    AttachmentRequired,

    #[error("เรือถูกระงับบริการ {from} ถึง {to} — ต้องปลดระงับหรืออนุมัติข้ามก่อน")]
    VesselSuspended { from: String, to: String },

    #[error("รายงานผลยังกรอกไม่ครบ: {}", .missing.join(", "))]
    ReportIncomplete { missing: Vec<String> },

    #[error("รายงานผลถูกส่งแล้ว แก้ไขไม่ได้")]
    ReportAlreadySubmitted,

    #[error("ข้อมูลไม่ถูกต้อง: {0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Duplicate: {0}")]
    Duplicate(String),
}

impl From<RepositoryError> for DomainError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::Database(e) => DomainError::Validation(format!("database error: {e}")),
            RepositoryError::NotFound(s) => DomainError::NotFound(s),
            RepositoryError::Duplicate(s) => DomainError::Duplicate(s),
        }
    }
}
