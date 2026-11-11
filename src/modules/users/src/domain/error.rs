//! Users Domain Errors

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Invalid username: {0}")]
    InvalidUsername(String),

    #[error("Invalid role: {0}")]
    InvalidRole(String),

    #[error("Invalid module: {0}")]
    InvalidModule(String),

    #[error("Invalid password: {0}")]
    InvalidPassword(String),

    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Username already exists: {0}")]
    DuplicateUsername(String),

    /// กันไม่ให้ระบบไม่เหลือ admin ที่ใช้งานได้เลย
    #[error("Cannot remove the last active administrator")]
    LastAdmin,

    /// ห้ามผู้ใช้ปิดใช้งาน/ลดสิทธิ์ตัวเอง
    #[error("You cannot change your own access: {0}")]
    CannotModifySelf(String),

    #[error("Validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Duplicate entry: {0}")]
    Duplicate(String),
}

impl From<RepositoryError> for DomainError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::Database(e) => DomainError::Validation(format!("Database error: {e}")),
            RepositoryError::NotFound(s) => DomainError::UserNotFound(s),
            RepositoryError::Duplicate(s) => DomainError::DuplicateUsername(s),
        }
    }
}
